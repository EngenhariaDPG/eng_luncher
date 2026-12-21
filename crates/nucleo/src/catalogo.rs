//! O catálogo: a lista do que o launcher oferece, publicada como `catalogo.json` nas Releases do
//! repositório `EngenhariaDPG/eng_luncher` (público, para baixar sem senha).
//!
//! O arquivo é gerado por `ferramentas/publicar.py` a partir de `catalogo/programas.json` — ninguém edita o
//! SHA-256 à mão. O formato está descrito em `docs/catalogo.md`.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

use crate::erro::{Erro, Resultado};
use crate::versao::Versao;

/// Versão do formato do `catalogo.json` que este launcher entende. Mudança incompatível → sobe o número.
pub const FORMATO: u32 = 1;

/// Endereço fixo do catálogo publicado (a Release "instaladores" é refeita a cada publicação).
pub const URL_CATALOGO: &str =
    "https://github.com/EngenhariaDPG/eng_luncher/releases/download/instaladores/catalogo.json";

/// Como o programa chega ao computador.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    /// Um `setup.exe` (NSIS) do próprio programa: o launcher baixa, confere e executa.
    /// O instalador se registra no Windows (chave de desinstalação), e é por ela que o launcher o encontra.
    Instalador,
    /// Um `.zip` sem instalador (ex.: JF Obras): o launcher extrai numa pasta e ele mesmo registra no Windows.
    Zip,
    /// Ainda sem nada para baixar: aparece na lista como "em breve".
    EmBreve,
}

/// Um programa do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Programa {
    /// Identificador fixo (ex.: `eng-crm`). Nunca muda, mesmo que o nome mude.
    pub id: String,
    /// Nome mostrado na tela.
    pub nome: String,
    /// Uma linha dizendo para que serve.
    pub descricao: String,
    pub tipo: Tipo,
    /// Versão publicada (ausente em "em breve").
    #[serde(default)]
    pub versao: Option<String>,
    /// De onde baixar (`https://`).
    #[serde(default)]
    pub url: Option<String>,
    /// SHA-256 do arquivo, em hexadecimal minúsculo: o arquivo só é usado se bater.
    #[serde(default)]
    pub sha256: Option<String>,
    /// Tamanho em bytes, para mostrar e para a barra de progresso.
    #[serde(default)]
    pub tamanho: Option<u64>,
    /// Nome da chave em `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\` (ex.: `Eng ERP`).
    /// É a identidade da instalação: o launcher lê a versão instalada e a pasta daqui.
    pub chave_desinstalacao: String,
    /// Executável relativo à pasta da instalação (ex.: `EngERP.exe`). Ausente = não abre sozinho.
    #[serde(default)]
    pub executavel: Option<String>,
    /// Só para `zip`: a pasta de cima dentro do `.zip` (ex.: `JF Obras`), que vira a pasta do programa.
    #[serde(default)]
    pub pasta_zip: Option<String>,
    /// Só para `zip`: arquivos ou pastas de dentro da pasta do programa que são do usuário (ex.: `JF Obras - dados`).
    /// Passam para a versão nova ao atualizar e ficam ao desinstalar.
    #[serde(default)]
    pub preservar: Vec<String>,
    /// Programa que precisa estar instalado antes (ex.: o Financeiro precisa do Eng ERP).
    #[serde(default)]
    pub depende_de: Option<String>,
    /// Programa que abre este (ex.: o Financeiro abre pelo Eng ERP).
    #[serde(default)]
    pub abre_por: Option<String>,
    /// Ícone dentro da interface (`/icones/<id>.png`).
    #[serde(default)]
    pub icone: Option<String>,
    /// Onde ler o que mudou na versão.
    #[serde(default)]
    pub novidades_url: Option<String>,
}

/// O catálogo inteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Catalogo {
    pub formato: u32,
    /// Data da publicação (`AAAA-MM-DD`), só para mostrar.
    pub publicado_em: String,
    pub programas: Vec<Programa>,
}

impl Catalogo {
    /// Lê e valida o JSON. Um catálogo inválido é recusado inteiro (não instala nada com dado errado).
    pub fn ler_json(texto: &str) -> Resultado<Catalogo> {
        let catalogo: Catalogo =
            serde_json::from_str(texto).map_err(|e| Erro::Catalogo(e.to_string()))?;
        catalogo.validar()?;
        Ok(catalogo)
    }

    /// Procura um programa pelo `id`.
    pub fn programa(&self, id: &str) -> Resultado<&Programa> {
        self.programas
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| Erro::ProgramaDesconhecido(id.to_string()))
    }

    /// Confere as regras do formato (ver `docs/catalogo.md`).
    pub fn validar(&self) -> Resultado<()> {
        if self.formato != FORMATO {
            return Err(Erro::Catalogo(format!(
                "formato {} — este launcher entende o formato {FORMATO}; atualize o launcher",
                self.formato
            )));
        }
        let mut ids = HashSet::new();
        for p in &self.programas {
            if !ids.insert(p.id.as_str()) {
                return Err(Erro::Catalogo(format!("id repetido: {}", p.id)));
            }
            validar_programa(p)?;
        }
        // as referências a outros programas têm de existir
        for p in &self.programas {
            for alvo in [&p.depende_de, &p.abre_por].into_iter().flatten() {
                if !ids.contains(alvo.as_str()) {
                    return Err(Erro::Catalogo(format!(
                        "{} aponta para \"{alvo}\", que não existe",
                        p.id
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Regras de um programa sozinho.
fn validar_programa(p: &Programa) -> Resultado<()> {
    let falta = |campo: &str| Erro::Catalogo(format!("{}: falta \"{campo}\"", p.id));
    if p.chave_desinstalacao.trim().is_empty() {
        return Err(falta("chave_desinstalacao"));
    }
    if p.tipo == Tipo::EmBreve {
        return Ok(()); // nada para baixar: o resto é opcional
    }
    let versao = p.versao.as_deref().ok_or_else(|| falta("versao"))?;
    if Versao::ler(versao).is_none() {
        return Err(Erro::Catalogo(format!(
            "{}: versão ilegível \"{versao}\"",
            p.id
        )));
    }
    let url = p.url.as_deref().ok_or_else(|| falta("url"))?;
    if !url.starts_with("https://") {
        return Err(Erro::Catalogo(format!(
            "{}: o endereço tem de ser https://",
            p.id
        )));
    }
    let sha = p.sha256.as_deref().ok_or_else(|| falta("sha256"))?;
    if sha.len() != 64
        || !sha
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
    {
        return Err(Erro::Catalogo(format!(
            "{}: sha256 tem de ter 64 caracteres hexadecimais minúsculos",
            p.id
        )));
    }
    if p.tipo == Tipo::Zip {
        p.pasta_zip.as_deref().ok_or_else(|| falta("pasta_zip"))?;
        p.executavel.as_deref().ok_or_else(|| falta("executavel"))?;
    }
    // "preservar" é um nome dentro da pasta do programa, nunca um caminho (nada de "..\" ou "C:\")
    if p.preservar
        .iter()
        .any(|n| n.is_empty() || n.contains(['/', '\\', ':']) || n == "." || n == "..")
    {
        return Err(Erro::Catalogo(format!(
            "{}: \"preservar\" só aceita nomes simples",
            p.id
        )));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;

    /// Um catálogo mínimo e válido, para os testes partirem dele.
    pub(crate) fn exemplo() -> String {
        r#"{
          "formato": 1,
          "publicado_em": "2026-12-21",
          "programas": [
            { "id": "eng-erp", "nome": "Eng ERP", "descricao": "ERP", "tipo": "instalador",
              "versao": "1.26.0", "url": "https://exemplo/erp.exe",
              "sha256": "0000000000000000000000000000000000000000000000000000000000000000",
              "chave_desinstalacao": "Eng ERP", "executavel": "EngERP.exe" },
            { "id": "eng-erp-financeiro", "nome": "Financeiro", "descricao": "contas", "tipo": "instalador",
              "versao": "1.6.0", "url": "https://exemplo/fin.exe",
              "sha256": "1111111111111111111111111111111111111111111111111111111111111111",
              "chave_desinstalacao": "Eng ERP Financeiro", "depende_de": "eng-erp", "abre_por": "eng-erp" },
            { "id": "jf-obras", "nome": "JF Obras", "descricao": "obras", "tipo": "zip",
              "versao": "1.0.0", "url": "https://exemplo/obras.zip",
              "sha256": "2222222222222222222222222222222222222222222222222222222222222222",
              "chave_desinstalacao": "JF Obras", "executavel": "JFObras.exe", "pasta_zip": "JF Obras",
              "preservar": ["JF Obras - dados"] },
            { "id": "eng-bim", "nome": "Eng BIM", "descricao": "BIM", "tipo": "em_breve",
              "chave_desinstalacao": "Eng BIM" }
          ]
        }"#
        .to_string()
    }

    #[test]
    fn le_o_exemplo() {
        let c = Catalogo::ler_json(&exemplo()).unwrap();
        assert_eq!(c.programas.len(), 4);
        assert_eq!(c.programa("jf-obras").unwrap().tipo, Tipo::Zip);
    }

    #[test]
    fn recusa_formato_desconhecido() {
        let t = exemplo().replace("\"formato\": 1", "\"formato\": 2");
        assert!(Catalogo::ler_json(&t).is_err());
    }

    #[test]
    fn recusa_sha_errado() {
        let t = exemplo().replace(&"0".repeat(64), "abc");
        assert!(Catalogo::ler_json(&t).is_err());
    }

    #[test]
    fn recusa_http_sem_s() {
        let t = exemplo().replace("https://exemplo/erp.exe", "http://exemplo/erp.exe");
        assert!(Catalogo::ler_json(&t).is_err());
    }

    #[test]
    fn recusa_dependencia_que_nao_existe() {
        let t = exemplo().replace(
            "\"depende_de\": \"eng-erp\"",
            "\"depende_de\": \"eng-nada\"",
        );
        assert!(Catalogo::ler_json(&t).is_err());
    }

    #[test]
    fn preservar_nao_aceita_caminho() {
        let t = exemplo().replace("\"JF Obras - dados\"", "\"..\\\\fora\"");
        assert!(Catalogo::ler_json(&t).is_err());
    }

    #[test]
    fn zip_precisa_da_pasta() {
        let t = exemplo().replace(", \"pasta_zip\": \"JF Obras\"", "");
        assert!(Catalogo::ler_json(&t).is_err());
    }
}
