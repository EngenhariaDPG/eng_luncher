//! Instalação dos programas que vêm em `.zip` (sem instalador próprio, como o JF Obras e o Eng LaTeX 1.2).
//!
//! O `.zip` tem uma pasta de cima (ex.: `JF Obras/`) com o programa dentro. O conteúdo dela vai para a pasta do
//! programa. Para uma atualização não deixar o programa pela metade, extrai primeiro em `<pasta>.novo` e só
//! no fim troca: `<pasta>` vira `<pasta>.antigo`, `<pasta>.novo` vira `<pasta>`, e o antigo é apagado.
//!
//! **Dados do usuário dentro da pasta** (ex.: `JF Obras - dados`, ao lado do `JFObras.exe`): os nomes listados em
//! `preservar` no catálogo passam da pasta antiga para a nova na atualização, e ficam na desinstalação
//! ([`remover`]). Sem isso, atualizar o JF Obras apagaria as obras e visitas registradas.

use std::fs::File;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::erro::{Erro, Resultado};

/// Extrai do `.zip` o conteúdo da pasta `pasta_de_cima` para `destino` (trocando o que havia lá), levando para a
/// versão nova os itens de `preservar` que existiam na antiga.
pub fn instalar(
    zip: &Path,
    pasta_de_cima: &str,
    destino: &Path,
    preservar: &[String],
) -> Resultado<()> {
    let novo = com_sufixo(destino, ".novo");
    let antigo = com_sufixo(destino, ".antigo");
    // restos de uma tentativa anterior
    remover_se_existe(&novo)?;
    remover_se_existe(&antigo)?;

    extrair(zip, pasta_de_cima, &novo)?;
    if destino.exists() {
        copiar_preservados(destino, &novo, preservar)?;
    }

    if destino.exists() {
        std::fs::rename(destino, &antigo)?;
    }
    if let Err(e) = std::fs::rename(&novo, destino) {
        // não conseguiu pôr o novo no lugar: devolve o antigo para o programa continuar funcionando
        if antigo.exists() {
            let _ = std::fs::rename(&antigo, destino);
        }
        return Err(e.into());
    }
    remover_se_existe(&antigo)?;
    Ok(())
}

/// Copia os itens de `preservar` (arquivos ou pastas) de `antiga` para `nova`; o da antiga vence (são os dados do
/// usuário). Copia em vez de mover: se a troca falhar depois, a pasta antiga continua inteira.
fn copiar_preservados(antiga: &Path, nova: &Path, preservar: &[String]) -> Resultado<()> {
    for nome in preservar {
        let origem = antiga.join(nome);
        if !origem.exists() {
            continue;
        }
        let alvo = nova.join(nome);
        if alvo.is_dir() {
            std::fs::remove_dir_all(&alvo)?;
        } else if alvo.exists() {
            std::fs::remove_file(&alvo)?;
        }
        copiar(&origem, &alvo)?;
    }
    Ok(())
}

/// Cópia recursiva de arquivo ou pasta.
fn copiar(origem: &Path, alvo: &Path) -> Resultado<()> {
    if origem.is_dir() {
        std::fs::create_dir_all(alvo)?;
        for entrada in std::fs::read_dir(origem)? {
            let entrada = entrada?;
            copiar(&entrada.path(), &alvo.join(entrada.file_name()))?;
        }
    } else {
        std::fs::copy(origem, alvo)?;
    }
    Ok(())
}

/// Desinstala: apaga tudo da pasta menos os itens de `preservar`. A pasta só some se ficou vazia.
pub fn remover(pasta: &Path, preservar: &[String]) -> Resultado<()> {
    if !pasta.exists() {
        return Ok(());
    }
    for entrada in std::fs::read_dir(pasta)? {
        let entrada = entrada?;
        if preservar.iter().any(|p| entrada.file_name() == p.as_str()) {
            continue;
        }
        let caminho = entrada.path();
        if caminho.is_dir() {
            std::fs::remove_dir_all(&caminho)?;
        } else {
            std::fs::remove_file(&caminho)?;
        }
    }
    // só apaga a pasta se não sobrou nada (sem dados preservados)
    let _ = std::fs::remove_dir(pasta);
    Ok(())
}

/// Extrai as entradas de dentro de `pasta_de_cima/` para `destino`.
fn extrair(zip: &Path, pasta_de_cima: &str, destino: &Path) -> Resultado<()> {
    let mut arquivo = zip::ZipArchive::new(File::open(zip)?)?;
    std::fs::create_dir_all(destino)?;
    let mut extraidos = 0usize;
    for i in 0..arquivo.len() {
        let mut entrada = arquivo.by_index(i)?;
        // `enclosed_name` recusa caminhos perigosos (`../`, absolutos): proteção contra "zip slip"
        let Some(caminho) = entrada.enclosed_name() else {
            return Err(Erro::Zip(format!(
                "caminho inseguro dentro do .zip: {}",
                entrada.name()
            )));
        };
        let Some(relativo) = dentro_da_pasta(&caminho, pasta_de_cima) else {
            continue; // fora da pasta de cima: ignora
        };
        if relativo.as_os_str().is_empty() {
            continue; // a própria pasta de cima
        }
        let alvo = destino.join(&relativo);
        if entrada.is_dir() {
            std::fs::create_dir_all(&alvo)?;
        } else {
            if let Some(pai) = alvo.parent() {
                std::fs::create_dir_all(pai)?;
            }
            io::copy(&mut entrada, &mut File::create(&alvo)?)?;
            extraidos += 1;
        }
    }
    if extraidos == 0 {
        return Err(Erro::Zip(format!(
            "a pasta \"{pasta_de_cima}\" não existe dentro do .zip ou está vazia"
        )));
    }
    Ok(())
}

/// Se `caminho` está dentro de `pasta` (primeiro componente), devolve o resto do caminho.
fn dentro_da_pasta(caminho: &Path, pasta: &str) -> Option<PathBuf> {
    let mut partes = caminho.components();
    match partes.next() {
        Some(Component::Normal(primeira)) if primeira == pasta => {
            Some(partes.as_path().to_path_buf())
        }
        _ => None,
    }
}

/// `pasta` + sufixo no nome (ex.: `JF Obras` → `JF Obras.novo`).
fn com_sufixo(pasta: &Path, sufixo: &str) -> PathBuf {
    let mut nome = pasta.as_os_str().to_owned();
    nome.push(sufixo);
    PathBuf::from(nome)
}

fn remover_se_existe(pasta: &Path) -> Resultado<()> {
    if pasta.exists() {
        std::fs::remove_dir_all(pasta)?;
    }
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    /// Monta um .zip de teste com `JF Obras/JFObras.exe`, `JF Obras/sub/x.txt` e um arquivo fora da pasta.
    fn zip_de_teste(caminho: &Path, conteudo_exe: &[u8]) {
        let mut z = zip::ZipWriter::new(File::create(caminho).unwrap());
        let op = SimpleFileOptions::default();
        z.add_directory("JF Obras/", op).unwrap();
        z.start_file("JF Obras/JFObras.exe", op).unwrap();
        z.write_all(conteudo_exe).unwrap();
        z.start_file("JF Obras/sub/x.txt", op).unwrap();
        z.write_all(b"x").unwrap();
        z.start_file("fora.txt", op).unwrap();
        z.write_all(b"fora").unwrap();
        z.finish().unwrap();
    }

    #[test]
    fn instala_so_a_pasta_de_cima() {
        let d = tempfile::tempdir().unwrap();
        let zip = d.path().join("obras.zip");
        zip_de_teste(&zip, b"v1");
        let destino = d.path().join("Programs").join("JF Obras");
        instalar(&zip, "JF Obras", &destino, &[]).unwrap();
        assert_eq!(std::fs::read(destino.join("JFObras.exe")).unwrap(), b"v1");
        assert!(destino.join("sub/x.txt").exists());
        assert!(!destino.join("fora.txt").exists());
    }

    #[test]
    fn atualizacao_troca_e_nao_deixa_restos() {
        let d = tempfile::tempdir().unwrap();
        let destino = d.path().join("JF Obras");
        let zip1 = d.path().join("v1.zip");
        zip_de_teste(&zip1, b"v1");
        instalar(&zip1, "JF Obras", &destino, &[]).unwrap();
        std::fs::write(destino.join("lixo-da-v1.txt"), b"?").unwrap();

        let zip2 = d.path().join("v2.zip");
        zip_de_teste(&zip2, b"v2");
        instalar(&zip2, "JF Obras", &destino, &[]).unwrap();
        assert_eq!(std::fs::read(destino.join("JFObras.exe")).unwrap(), b"v2");
        assert!(!destino.join("lixo-da-v1.txt").exists());
        assert!(!com_sufixo(&destino, ".novo").exists());
        assert!(!com_sufixo(&destino, ".antigo").exists());
    }

    #[test]
    fn pasta_errada_e_erro_e_mantem_o_antigo() {
        let d = tempfile::tempdir().unwrap();
        let destino = d.path().join("JF Obras");
        let zip = d.path().join("v1.zip");
        zip_de_teste(&zip, b"v1");
        instalar(&zip, "JF Obras", &destino, &[]).unwrap();
        assert!(instalar(&zip, "Outra Pasta", &destino, &[]).is_err());
        assert_eq!(std::fs::read(destino.join("JFObras.exe")).unwrap(), b"v1");
    }

    #[test]
    fn atualizacao_mantem_os_dados_do_usuario() {
        let d = tempfile::tempdir().unwrap();
        let destino = d.path().join("JF Obras");
        let preservar = vec!["JF Obras - dados".to_string()];
        let zip1 = d.path().join("v1.zip");
        zip_de_teste(&zip1, b"v1");
        instalar(&zip1, "JF Obras", &destino, &preservar).unwrap();
        let dados = destino.join("JF Obras - dados");
        std::fs::create_dir_all(dados.join("fotos")).unwrap();
        std::fs::write(dados.join("obras.sqlite"), b"minhas obras").unwrap();
        std::fs::write(dados.join("fotos/1.jpg"), b"foto").unwrap();

        let zip2 = d.path().join("v2.zip");
        zip_de_teste(&zip2, b"v2");
        instalar(&zip2, "JF Obras", &destino, &preservar).unwrap();
        assert_eq!(std::fs::read(destino.join("JFObras.exe")).unwrap(), b"v2");
        assert_eq!(
            std::fs::read(dados.join("obras.sqlite")).unwrap(),
            b"minhas obras"
        );
        assert_eq!(std::fs::read(dados.join("fotos/1.jpg")).unwrap(), b"foto");
    }

    #[test]
    fn remover_deixa_so_os_dados() {
        let d = tempfile::tempdir().unwrap();
        let destino = d.path().join("JF Obras");
        let zip = d.path().join("v1.zip");
        zip_de_teste(&zip, b"v1");
        let preservar = vec!["JF Obras - dados".to_string()];
        instalar(&zip, "JF Obras", &destino, &preservar).unwrap();
        std::fs::create_dir_all(destino.join("JF Obras - dados")).unwrap();
        std::fs::write(destino.join("JF Obras - dados/obras.sqlite"), b"x").unwrap();
        remover(&destino, &preservar).unwrap();
        assert!(!destino.join("JFObras.exe").exists());
        assert!(destino.join("JF Obras - dados/obras.sqlite").exists());

        // sem dados para preservar, a pasta some
        let outro = d.path().join("Outro");
        instalar(&zip, "JF Obras", &outro, &[]).unwrap();
        remover(&outro, &[]).unwrap();
        assert!(!outro.exists());
    }
}
