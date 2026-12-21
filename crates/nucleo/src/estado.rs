//! A situação de cada programa: junta o catálogo (o que existe) com o registro (o que está instalado) e diz
//! qual botão a tela mostra.

use serde::Serialize;

use crate::catalogo::{Catalogo, Programa, Tipo};
use crate::registro::Registro;
use crate::versao::tem_atualizacao;

/// Em que pé está um programa neste computador.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Situacao {
    /// Ainda não tem o que baixar.
    EmBreve,
    /// Pode instalar, mas precisa de outro antes (ex.: o Financeiro sem o Eng ERP).
    FaltaDependencia { nome: String },
    /// Não está instalado: botão "Instalar".
    NaoInstalado,
    /// Instalado e em dia: botão "Abrir".
    EmDia { instalada: String },
    /// Instalado, com versão nova publicada: botões "Atualizar" e "Abrir".
    Desatualizado {
        instalada: String,
        publicada: String,
    },
}

/// Um programa com a situação dele, do jeito que a tela recebe.
#[derive(Debug, Clone, Serialize)]
pub struct ProgramaNaTela {
    pub id: String,
    pub nome: String,
    pub descricao: String,
    pub icone: Option<String>,
    /// Versão publicada no catálogo.
    pub versao: Option<String>,
    pub tamanho: Option<u64>,
    pub novidades_url: Option<String>,
    /// `true` se tem um executável próprio para abrir (o Financeiro não tem: abre pelo Eng ERP).
    pub abre_sozinho: bool,
    /// Nome do programa que abre este, quando não abre sozinho.
    pub abre_por: Option<String>,
    pub situacao: Situacao,
}

/// A situação de um programa.
pub fn situacao(programa: &Programa, catalogo: &Catalogo, registro: &dyn Registro) -> Situacao {
    if programa.tipo == Tipo::EmBreve {
        return Situacao::EmBreve;
    }
    let publicada = programa.versao.clone().unwrap_or_default();
    if let Some(inst) = registro.ler(&programa.chave_desinstalacao) {
        return if tem_atualizacao(&inst.versao, &publicada) {
            Situacao::Desatualizado {
                instalada: inst.versao,
                publicada,
            }
        } else {
            Situacao::EmDia {
                instalada: inst.versao,
            }
        };
    }
    // não instalado: confere se o programa de que ele depende já está
    if let Some(dep) = programa
        .depende_de
        .as_deref()
        .and_then(|id| catalogo.programa(id).ok())
    {
        if registro.ler(&dep.chave_desinstalacao).is_none() {
            return Situacao::FaltaDependencia {
                nome: dep.nome.clone(),
            };
        }
    }
    Situacao::NaoInstalado
}

/// A lista inteira para a tela, na ordem do catálogo.
pub fn lista(catalogo: &Catalogo, registro: &dyn Registro) -> Vec<ProgramaNaTela> {
    catalogo
        .programas
        .iter()
        .map(|p| ProgramaNaTela {
            id: p.id.clone(),
            nome: p.nome.clone(),
            descricao: p.descricao.clone(),
            icone: p.icone.clone(),
            versao: p.versao.clone(),
            tamanho: p.tamanho,
            novidades_url: p.novidades_url.clone(),
            abre_sozinho: p.executavel.is_some(),
            abre_por: p
                .abre_por
                .as_deref()
                .and_then(|id| catalogo.programa(id).ok())
                .map(|a| a.nome.clone()),
            situacao: situacao(p, catalogo, registro),
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::catalogo::testes::exemplo;
    use crate::registro::RegistroMemoria;

    fn cat() -> Catalogo {
        Catalogo::ler_json(&exemplo()).unwrap()
    }

    fn sit(id: &str, reg: &RegistroMemoria) -> Situacao {
        let c = cat();
        situacao(c.programa(id).unwrap(), &c, reg)
    }

    #[test]
    fn sem_nada_instalado() {
        let reg = RegistroMemoria::default();
        assert_eq!(sit("eng-erp", &reg), Situacao::NaoInstalado);
        assert_eq!(sit("eng-bim", &reg), Situacao::EmBreve);
    }

    #[test]
    fn financeiro_espera_o_erp() {
        let reg = RegistroMemoria::default();
        assert_eq!(
            sit("eng-erp-financeiro", &reg),
            Situacao::FaltaDependencia {
                nome: "Eng ERP".into()
            }
        );
        let reg = reg.com("Eng ERP", "1.26.0", r"C:\Eng ERP");
        assert_eq!(sit("eng-erp-financeiro", &reg), Situacao::NaoInstalado);
    }

    #[test]
    fn versao_velha_pede_atualizacao() {
        let reg = RegistroMemoria::default().com("Eng ERP", "1.25.0", r"C:\Eng ERP");
        assert_eq!(
            sit("eng-erp", &reg),
            Situacao::Desatualizado {
                instalada: "1.25.0".into(),
                publicada: "1.26.0".into()
            }
        );
    }

    #[test]
    fn versao_igual_esta_em_dia() {
        let reg = RegistroMemoria::default().com("Eng ERP", "1.26.0", r"C:\Eng ERP");
        assert_eq!(
            sit("eng-erp", &reg),
            Situacao::EmDia {
                instalada: "1.26.0".into()
            }
        );
    }

    #[test]
    fn lista_diz_quem_abre_o_financeiro() {
        let lista = lista(&cat(), &RegistroMemoria::default());
        let fin = lista.iter().find(|p| p.id == "eng-erp-financeiro").unwrap();
        assert!(!fin.abre_sozinho);
        assert_eq!(fin.abre_por.as_deref(), Some("Eng ERP"));
    }
}
