//! As ações que a interface chama: carregar o catálogo, instalar (ou atualizar), abrir e desinstalar.
//!
//! Instalar por cima de uma versão antiga é a própria atualização (regra da suíte, ADR 0011 do ENG-CLAUDE: todo
//! instalador novo é uma atualização do que já está instalado). Por isso "Instalar" e "Atualizar" usam a mesma
//! função, [`instalar`].

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::baixar;
use crate::caminhos;
use crate::catalogo::{Catalogo, Programa, Tipo, URL_CATALOGO};
use crate::erro::{Erro, Resultado};
use crate::estado::{situacao, Situacao};
use crate::registro::{NovaInstalacao, Registro};
use crate::versao::tem_atualizacao;
use crate::zipar;

/// De onde veio o catálogo mostrado.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Origem {
    /// Baixado agora.
    Internet,
    /// Sem internet (ou catálogo publicado com problema): a última cópia boa guardada neste computador.
    Guardado { motivo: String },
}

/// Em que passo está uma instalação (a tela mostra a barra e o texto).
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "etapa", rename_all = "snake_case")]
pub enum Progresso {
    Baixando {
        baixados: u64,
        total: Option<u64>,
    },
    /// Download terminado e SHA-256 conferido; o instalador do programa está aberto (ou o .zip sendo extraído).
    Instalando,
}

/// Baixa o catálogo; se não der, usa a cópia guardada. Só falha se não houver nenhum dos dois.
pub fn carregar_catalogo() -> Resultado<(Catalogo, Origem)> {
    carregar_catalogo_de(URL_CATALOGO, &caminhos::catalogo_guardado())
}

/// [`carregar_catalogo`] com endereço e cópia escolhidos (para testes).
pub fn carregar_catalogo_de(url: &str, guardado: &Path) -> Resultado<(Catalogo, Origem)> {
    let online = baixar::texto(url).and_then(|t| Catalogo::ler_json(&t).map(|c| (c, t)));
    match online {
        Ok((catalogo, texto)) => {
            // guarda a cópia boa para a próxima vez sem internet (falhar aqui não impede de mostrar)
            if let Some(pasta) = guardado.parent() {
                let _ = std::fs::create_dir_all(pasta);
            }
            let _ = std::fs::write(guardado, texto);
            Ok((catalogo, Origem::Internet))
        }
        Err(erro_online) => {
            let texto = std::fs::read_to_string(guardado)
                .map_err(|_| erro_online_sem_copia(&erro_online))?;
            let catalogo = Catalogo::ler_json(&texto)?;
            Ok((
                catalogo,
                Origem::Guardado {
                    motivo: erro_online.to_string(),
                },
            ))
        }
    }
}

fn erro_online_sem_copia(erro: &Erro) -> Erro {
    Erro::Rede {
        oque: "o catálogo".into(),
        detalhe: format!("{erro}. Ainda não há cópia guardada neste computador: conecte à internet e tente de novo"),
    }
}

/// Instala ou atualiza o programa `id`. Devolve a situação depois de instalar.
pub fn instalar(
    catalogo: &Catalogo,
    id: &str,
    registro: &dyn Registro,
    progresso: &mut dyn FnMut(Progresso),
) -> Resultado<Situacao> {
    let programa = catalogo.programa(id)?;
    match situacao(programa, catalogo, registro) {
        Situacao::NaoInstalado | Situacao::Desatualizado { .. } => {}
        Situacao::EmDia { .. } => {
            return Err(Erro::AcaoInvalida(format!(
                "{} já está na versão mais nova",
                programa.nome
            )))
        }
        Situacao::EmBreve => {
            return Err(Erro::AcaoInvalida(format!(
                "{} ainda não tem versão para baixar",
                programa.nome
            )))
        }
        Situacao::FaltaDependencia { nome } => {
            return Err(Erro::AcaoInvalida(format!(
                "instale o {nome} antes de {}",
                programa.nome
            )))
        }
    }

    let arquivo = baixar_conferido(programa, progresso)?;
    progresso(Progresso::Instalando);
    let resultado = match programa.tipo {
        Tipo::Instalador => executar_instalador(programa, &arquivo, registro),
        Tipo::Zip => instalar_zip(programa, &arquivo, registro),
        Tipo::EmBreve => unreachable!("conferido acima"),
    };
    // o arquivo baixado não é mais necessário, deu certo ou não
    let _ = std::fs::remove_file(&arquivo);
    resultado?;
    Ok(situacao(programa, catalogo, registro))
}

/// Baixa o arquivo do programa para a pasta de downloads, conferindo o SHA-256.
fn baixar_conferido(
    programa: &Programa,
    progresso: &mut dyn FnMut(Progresso),
) -> Resultado<PathBuf> {
    // os campos existem: o catálogo foi validado e o tipo não é "em breve"
    let url = programa.url.as_deref().unwrap_or_default();
    let sha = programa.sha256.as_deref().unwrap_or_default();
    let nome = url
        .rsplit('/')
        .next()
        .filter(|n| !n.is_empty())
        .unwrap_or("pacote");
    let destino = caminhos::downloads().join(format!("{}-{nome}", programa.id));
    baixar::arquivo(
        url,
        &destino,
        sha,
        &programa.nome,
        &mut |baixados, total| {
            progresso(Progresso::Baixando {
                baixados,
                total: total.or(programa.tamanho),
            })
        },
    )?;
    Ok(destino)
}

/// Abre o `setup.exe` do programa e espera fechar. O usuário vê as telas do instalador normalmente.
/// Depois confere no registro se a versão nova ficou instalada.
fn executar_instalador(
    programa: &Programa,
    setup: &Path,
    registro: &dyn Registro,
) -> Resultado<()> {
    let status = Command::new(setup).status()?;
    let publicada = programa.versao.as_deref().unwrap_or_default();
    let instalada = registro
        .ler(&programa.chave_desinstalacao)
        .map(|i| i.versao);
    match instalada {
        Some(v) if !tem_atualizacao(&v, publicada) => Ok(()),
        _ if !status.success() => Err(Erro::AcaoInvalida(format!(
            "o instalador do {} foi cancelado ou deu erro; nada mudou",
            programa.nome
        ))),
        _ => Err(Erro::AcaoInvalida(format!(
            "o instalador do {} terminou, mas a versão {publicada} não aparece instalada",
            programa.nome
        ))),
    }
}

/// Extrai o `.zip` em `%LOCALAPPDATA%\Programs\<nome>` e registra no Windows.
fn instalar_zip(programa: &Programa, zip: &Path, registro: &dyn Registro) -> Resultado<()> {
    let pasta = caminhos::pasta_programa(&programa.nome);
    // a pasta_zip existe: o catálogo foi validado
    zipar::instalar(
        zip,
        programa.pasta_zip.as_deref().unwrap_or_default(),
        &pasta,
        &programa.preservar,
    )?;
    let launcher = std::env::current_exe()?;
    registro.gravar(
        &programa.chave_desinstalacao,
        &NovaInstalacao {
            nome: &programa.nome,
            versao: programa.versao.as_deref().unwrap_or_default(),
            pasta: &pasta,
            icone: programa.executavel.as_ref().map(|e| pasta.join(e)),
            desinstalar: format!("\"{}\" --desinstalar {}", launcher.display(), programa.id),
        },
    )
}

/// Abre o programa `id` (ou o programa que abre ele, como o Eng ERP para o Financeiro).
pub fn abrir(catalogo: &Catalogo, id: &str, registro: &dyn Registro) -> Resultado<()> {
    let pedido = catalogo.programa(id)?;
    let programa = match pedido.abre_por.as_deref() {
        Some(outro) => catalogo.programa(outro)?,
        None => pedido,
    };
    let executavel = programa.executavel.as_deref().ok_or_else(|| {
        Erro::AcaoInvalida(format!("{} não tem um programa para abrir", programa.nome))
    })?;
    let instalacao = registro
        .ler(&programa.chave_desinstalacao)
        .ok_or_else(|| Erro::AcaoInvalida(format!("{} não está instalado", programa.nome)))?;
    let caminho = instalacao.pasta.join(executavel);
    if !caminho.exists() {
        return Err(Erro::AcaoInvalida(format!(
            "{} aparece instalado, mas {} não existe; instale de novo",
            programa.nome,
            caminho.display()
        )));
    }
    // abre e não espera: o programa segue a vida dele
    Command::new(&caminho)
        .current_dir(&instalacao.pasta)
        .spawn()?;
    Ok(())
}

/// Desinstala o programa `id`.
///
/// - Programas com instalador: roda o desinstalador dele (o `UninstallString` do Windows) e espera terminar. Os
///   dados do usuário ficam (é o que os desinstaladores da suíte fazem).
/// - Programas de `.zip`: apaga a pasta do programa (menos os dados listados em `preservar`) e a chave no registro.
///
/// Recusa desinstalar um programa de que outro instalado depende (ex.: o Eng ERP com o Financeiro dentro).
pub fn desinstalar(catalogo: &Catalogo, id: &str, registro: &dyn Registro) -> Resultado<Situacao> {
    let programa = catalogo.programa(id)?;
    let instalacao = registro
        .ler(&programa.chave_desinstalacao)
        .ok_or_else(|| Erro::AcaoInvalida(format!("{} não está instalado", programa.nome)))?;
    if let Some(dependente) = catalogo.programas.iter().find(|p| {
        p.depende_de.as_deref() == Some(id) && registro.ler(&p.chave_desinstalacao).is_some()
    }) {
        return Err(Erro::AcaoInvalida(format!(
            "o {} está instalado dentro do {}: desinstale o {} antes",
            dependente.nome, programa.nome, dependente.nome
        )));
    }
    match programa.tipo {
        Tipo::Zip => desinstalar_zip(programa, &instalacao.pasta, registro)?,
        _ => executar_desinstalador(programa, &instalacao, registro)?,
    }
    Ok(situacao(programa, catalogo, registro))
}

/// Apaga a pasta de um programa de `.zip` — só se for a pasta que o próprio launcher criou — e a chave.
fn desinstalar_zip(programa: &Programa, pasta: &Path, registro: &dyn Registro) -> Resultado<()> {
    let esperada = caminhos::pasta_programa(&programa.nome);
    if pasta != esperada {
        // proteção: nunca apagar uma pasta que não foi o launcher que criou
        return Err(Erro::AcaoInvalida(format!(
            "{} está em {}, fora da pasta do launcher; desinstale pelo Windows",
            programa.nome,
            pasta.display()
        )));
    }
    // os dados do usuário dentro da pasta (`preservar`) ficam, como nos desinstaladores da suíte
    zipar::remover(pasta, &programa.preservar)?;
    registro.apagar(&programa.chave_desinstalacao)
}

/// Roda o desinstalador de um programa com instalador próprio e confere se saiu do registro.
fn executar_desinstalador(
    programa: &Programa,
    instalacao: &crate::registro::Instalacao,
    registro: &dyn Registro,
) -> Resultado<()> {
    let comando = instalacao.desinstalar.as_deref().ok_or_else(|| {
        Erro::AcaoInvalida(format!("{} não informa como desinstalar", programa.nome))
    })?;
    let (exe, mut args) = separar_comando(comando);
    // Desinstaladores NSIS se copiam para a pasta temporária e devolvem na hora; com `_?=<pasta>` rodam no lugar e
    // só terminam no fim, para o launcher saber o resultado (o próprio Desinstalar.exe fica e é apagado abaixo).
    let nsis_sem_args = args.is_empty();
    if nsis_sem_args {
        args.push(format!("_?={}", instalacao.pasta.display()));
    }
    Command::new(&exe).args(&args).status()?;
    if registro.ler(&programa.chave_desinstalacao).is_some() {
        return Err(Erro::AcaoInvalida(format!(
            "a desinstalação do {} foi cancelada; nada mudou",
            programa.nome
        )));
    }
    if nsis_sem_args {
        // sobra do modo `_?=`: o desinstalador e a pasta, se ficou vazia (nunca apaga pasta com arquivos)
        let _ = std::fs::remove_file(&exe);
        let _ = std::fs::remove_dir(&instalacao.pasta);
    }
    Ok(())
}

/// Separa `"C:\pasta\Desinstalar.exe" /S` em executável e argumentos (aspas no executável são opcionais).
fn separar_comando(comando: &str) -> (PathBuf, Vec<String>) {
    let c = comando.trim();
    let (exe, resto) = match c.strip_prefix('"') {
        Some(sem_aspa) => match sem_aspa.split_once('"') {
            Some((exe, resto)) => (exe, resto),
            None => (sem_aspa, ""),
        },
        None => c.split_once(' ').unwrap_or((c, "")),
    };
    (
        PathBuf::from(exe),
        resto.split_whitespace().map(String::from).collect(),
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::catalogo::testes::exemplo;
    use crate::registro::RegistroMemoria;

    fn cat() -> Catalogo {
        Catalogo::ler_json(&exemplo()).unwrap()
    }

    #[test]
    fn nao_instala_o_que_ja_esta_em_dia() {
        let reg = RegistroMemoria::default().com("Eng ERP", "1.26.0", "/x");
        let e = instalar(&cat(), "eng-erp", &reg, &mut |_| {}).unwrap_err();
        assert!(e.to_string().contains("versão mais nova"));
    }

    #[test]
    fn nao_instala_sem_a_dependencia() {
        let reg = RegistroMemoria::default();
        let e = instalar(&cat(), "eng-erp-financeiro", &reg, &mut |_| {}).unwrap_err();
        assert!(e.to_string().contains("instale o Eng ERP"));
    }

    #[test]
    fn nao_abre_o_que_nao_esta_instalado() {
        let e = abrir(&cat(), "eng-erp", &RegistroMemoria::default()).unwrap_err();
        assert!(e.to_string().contains("não está instalado"));
    }

    #[test]
    fn separa_o_comando_de_desinstalar() {
        let (exe, args) = separar_comando(r#""C:\Programs\Eng ERP\Desinstalar.exe""#);
        assert_eq!(exe, PathBuf::from(r"C:\Programs\Eng ERP\Desinstalar.exe"));
        assert!(args.is_empty());
        let (exe, args) = separar_comando(r#""C:\x\launcher.exe" --desinstalar jf-obras"#);
        assert_eq!(exe, PathBuf::from(r"C:\x\launcher.exe"));
        assert_eq!(args, vec!["--desinstalar", "jf-obras"]);
        let (exe, _) = separar_comando(r"C:\x\un.exe");
        assert_eq!(exe, PathBuf::from(r"C:\x\un.exe"));
    }

    #[test]
    fn nao_desinstala_o_erp_com_o_financeiro_dentro() {
        let reg = RegistroMemoria::default()
            .com("Eng ERP", "1.26.0", "/erp")
            .com("Eng ERP Financeiro", "1.6.0", "/erp/fin");
        let e = desinstalar(&cat(), "eng-erp", &reg).unwrap_err();
        assert!(e.to_string().contains("desinstale o Financeiro antes"));
    }

    #[test]
    fn zip_fora_da_pasta_do_launcher_nao_e_apagado() {
        let reg = RegistroMemoria::default().com("JF Obras", "1.0.0", "/algum/lugar/estranho");
        let e = desinstalar(&cat(), "jf-obras", &reg).unwrap_err();
        assert!(e.to_string().contains("fora da pasta do launcher"));
    }

    #[test]
    fn desinstala_zip_da_pasta_do_launcher() {
        let pasta = caminhos::pasta_programa("JF Obras");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::write(pasta.join("JFObras.exe"), b"x").unwrap();
        let reg = RegistroMemoria::default().com("JF Obras", "1.0.0", pasta.to_str().unwrap());
        assert_eq!(
            desinstalar(&cat(), "jf-obras", &reg).unwrap(),
            Situacao::NaoInstalado
        );
        assert!(!pasta.exists());
    }

    #[test]
    fn sem_internet_usa_a_copia_guardada() {
        let d = tempfile::tempdir().unwrap();
        let guardado = d.path().join("catalogo.json");
        std::fs::write(&guardado, exemplo()).unwrap();
        // endereço que não existe: cai na cópia
        let (c, origem) = carregar_catalogo_de("https://127.0.0.1:9/nada.json", &guardado).unwrap();
        assert_eq!(c.programas.len(), 4);
        assert!(matches!(origem, Origem::Guardado { .. }));
    }

    #[test]
    fn sem_internet_e_sem_copia_explica() {
        let d = tempfile::tempdir().unwrap();
        let e = carregar_catalogo_de(
            "https://127.0.0.1:9/nada.json",
            &d.path().join("nao-tem.json"),
        )
        .unwrap_err();
        assert!(e.to_string().contains("conecte à internet"));
    }
}
