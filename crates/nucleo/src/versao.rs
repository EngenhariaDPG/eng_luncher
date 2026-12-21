//! Comparação de versões no formato `maior.menor.correção` (as versões da suíte Eng).
//!
//! Regras:
//! - partes que faltam valem zero: `1.2` = `1.2.0`;
//! - compara número a número, não texto: `1.10.0` > `1.9.0`;
//! - um sufixo depois de `-` ou `+` (ex.: `1.3.0-beta`) é ignorado na comparação.

use std::cmp::Ordering;

/// Uma versão já separada em números. `Versao::ler("2.57.0")` → `[2, 57, 0]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versao {
    partes: Vec<u64>,
    /// O texto original, para mostrar na tela exatamente como foi publicado.
    texto: String,
}

impl Versao {
    /// Lê uma versão. Devolve `None` se algum pedaço não for número (ex.: `"v2"` ou `"dois"`).
    pub fn ler(texto: &str) -> Option<Versao> {
        let limpo = texto.trim();
        // ignora sufixos de pré-lançamento ou de build
        let base = limpo.split(['-', '+']).next().unwrap_or("");
        if base.is_empty() {
            return None;
        }
        let partes = base
            .split('.')
            .map(|p| p.parse::<u64>().ok())
            .collect::<Option<Vec<u64>>>()?;
        Some(Versao {
            partes,
            texto: limpo.to_string(),
        })
    }

    /// O texto como foi publicado.
    pub fn texto(&self) -> &str {
        &self.texto
    }

    /// A parte `i` da versão; partes que não existem valem zero.
    fn parte(&self, i: usize) -> u64 {
        self.partes.get(i).copied().unwrap_or(0)
    }
}

impl Ord for Versao {
    fn cmp(&self, outra: &Self) -> Ordering {
        let n = self.partes.len().max(outra.partes.len());
        (0..n)
            .map(|i| self.parte(i).cmp(&outra.parte(i)))
            .find(|o| *o != Ordering::Equal)
            .unwrap_or(Ordering::Equal)
    }
}

impl PartialOrd for Versao {
    fn partial_cmp(&self, outra: &Self) -> Option<Ordering> {
        Some(self.cmp(outra))
    }
}

/// `true` quando `publicada` é mais nova que `instalada`.
/// Se alguma das duas não puder ser lida, não oferece atualização (melhor não mexer do que errar).
pub fn tem_atualizacao(instalada: &str, publicada: &str) -> bool {
    match (Versao::ler(instalada), Versao::ler(publicada)) {
        (Some(i), Some(p)) => p > i,
        _ => false,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn partes_que_faltam_valem_zero() {
        assert_eq!(
            Versao::ler("1.2")
                .unwrap()
                .cmp(&Versao::ler("1.2.0").unwrap()),
            Ordering::Equal
        );
    }

    #[test]
    fn compara_numero_e_nao_texto() {
        assert!(Versao::ler("1.10.0").unwrap() > Versao::ler("1.9.9").unwrap());
        assert!(Versao::ler("2.57.0").unwrap() > Versao::ler("2.56.1").unwrap());
    }

    #[test]
    fn sufixo_e_ignorado() {
        assert_eq!(
            Versao::ler("1.3.0-beta")
                .unwrap()
                .cmp(&Versao::ler("1.3").unwrap()),
            Ordering::Equal
        );
    }

    #[test]
    fn texto_invalido_nao_e_versao() {
        assert!(Versao::ler("v2").is_none());
        assert!(Versao::ler("").is_none());
        assert!(Versao::ler("1..2").is_none());
    }

    #[test]
    fn atualizacao_so_quando_publicada_e_maior() {
        assert!(tem_atualizacao("1.25.0", "1.26.0"));
        assert!(!tem_atualizacao("1.26.0", "1.26.0"));
        assert!(!tem_atualizacao("1.27.0", "1.26.0"));
        // versão instalada ilegível: não oferece atualização
        assert!(!tem_atualizacao("desconhecida", "1.26.0"));
    }
}
