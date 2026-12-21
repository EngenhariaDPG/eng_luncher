//! O que está instalado neste computador.
//!
//! Todos os instaladores da suíte (NSIS) gravam uma chave de desinstalação do usuário em
//! `HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\<chave>`, com `DisplayVersion`, `InstallLocation` e
//! `UninstallString` (ADR 0011 do ENG-CLAUDE). O launcher lê essas chaves para saber versão e pasta, e grava a mesma
//! chave para os programas que ele instala a partir de `.zip` — assim o Windows ("Aplicativos instalados") e o
//! launcher enxergam a mesma coisa.
//!
//! A leitura fica atrás do trait [`Registro`] para os testes rodarem no Linux com [`RegistroMemoria`].

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::erro::Resultado;

/// Raiz das chaves de desinstalação do usuário (sem `HKCU\`).
pub const RAIZ_DESINSTALACAO: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

/// O que o Windows sabe de um programa instalado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instalacao {
    /// `DisplayVersion`.
    pub versao: String,
    /// `InstallLocation`: a pasta do programa.
    pub pasta: PathBuf,
    /// `UninstallString`: o comando que desinstala.
    pub desinstalar: Option<String>,
}

/// Dados para gravar a chave de um programa instalado pelo launcher (os de `.zip`).
#[derive(Debug, Clone)]
pub struct NovaInstalacao<'a> {
    pub nome: &'a str,
    pub versao: &'a str,
    pub pasta: &'a std::path::Path,
    /// Ícone mostrado em "Aplicativos instalados" (o próprio executável).
    pub icone: Option<PathBuf>,
    /// Comando de desinstalação (o launcher com `--desinstalar <id>`).
    pub desinstalar: String,
}

/// Acesso às chaves de desinstalação.
pub trait Registro: Send + Sync {
    /// Lê a chave `chave`; `None` se o programa não está instalado (ou a chave não tem versão/pasta).
    fn ler(&self, chave: &str) -> Option<Instalacao>;
    /// Grava (ou atualiza) a chave `chave`.
    fn gravar(&self, chave: &str, dados: &NovaInstalacao) -> Resultado<()>;
    /// Apaga a chave `chave` (só para os programas que o próprio launcher instalou, os de `.zip`).
    fn apagar(&self, chave: &str) -> Resultado<()>;
}

/// Registro de mentira, em memória, para os testes.
#[derive(Default)]
pub struct RegistroMemoria {
    chaves: Mutex<HashMap<String, Instalacao>>,
}

impl RegistroMemoria {
    /// Coloca uma instalação "existente" (simula um programa já instalado).
    pub fn com(self, chave: &str, versao: &str, pasta: &str) -> Self {
        self.chaves.lock().unwrap().insert(
            chave.to_string(),
            Instalacao {
                versao: versao.to_string(),
                pasta: PathBuf::from(pasta),
                desinstalar: None,
            },
        );
        self
    }
}

impl Registro for RegistroMemoria {
    fn ler(&self, chave: &str) -> Option<Instalacao> {
        self.chaves.lock().unwrap().get(chave).cloned()
    }

    fn gravar(&self, chave: &str, dados: &NovaInstalacao) -> Resultado<()> {
        self.chaves.lock().unwrap().insert(
            chave.to_string(),
            Instalacao {
                versao: dados.versao.to_string(),
                pasta: dados.pasta.to_path_buf(),
                desinstalar: Some(dados.desinstalar.clone()),
            },
        );
        Ok(())
    }

    fn apagar(&self, chave: &str) -> Resultado<()> {
        self.chaves.lock().unwrap().remove(chave);
        Ok(())
    }
}

/// O registro de verdade, no Windows.
#[cfg(windows)]
pub use windows::RegistroWindows;

#[cfg(windows)]
mod windows {
    use super::*;
    use crate::erro::Erro;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;

    /// Lê e grava em `HKCU` (sem pedir administrador: a suíte instala por usuário).
    #[derive(Default)]
    pub struct RegistroWindows;

    impl Registro for RegistroWindows {
        fn ler(&self, chave: &str) -> Option<Instalacao> {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let k = hkcu
                .open_subkey_with_flags(format!(r"{RAIZ_DESINSTALACAO}\{chave}"), KEY_READ)
                .ok()?;
            let versao: String = k.get_value("DisplayVersion").ok()?;
            let pasta: String = k.get_value("InstallLocation").ok()?;
            let desinstalar: Option<String> = k.get_value("UninstallString").ok();
            Some(Instalacao {
                versao,
                pasta: PathBuf::from(pasta),
                desinstalar,
            })
        }

        fn gravar(&self, chave: &str, d: &NovaInstalacao) -> Resultado<()> {
            let erro = |e: std::io::Error| Erro::Registro(e.to_string());
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let (k, _) = hkcu
                .create_subkey(format!(r"{RAIZ_DESINSTALACAO}\{chave}"))
                .map_err(erro)?;
            k.set_value("DisplayName", &d.nome).map_err(erro)?;
            k.set_value("DisplayVersion", &d.versao).map_err(erro)?;
            k.set_value("Publisher", &"Eng. Denys Pinto Gonçalves")
                .map_err(erro)?;
            k.set_value("InstallLocation", &d.pasta.to_string_lossy().to_string())
                .map_err(erro)?;
            k.set_value("UninstallString", &d.desinstalar)
                .map_err(erro)?;
            if let Some(icone) = &d.icone {
                k.set_value("DisplayIcon", &icone.to_string_lossy().to_string())
                    .map_err(erro)?;
            }
            // sem "Modificar"/"Reparar" na lista do Windows: quem cuida disso é o launcher
            k.set_value("NoModify", &1u32).map_err(erro)?;
            k.set_value("NoRepair", &1u32).map_err(erro)?;
            Ok(())
        }

        fn apagar(&self, chave: &str) -> Resultado<()> {
            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            match hkcu.delete_subkey_all(format!(r"{RAIZ_DESINSTALACAO}\{chave}")) {
                Ok(()) => Ok(()),
                // já não existia: o objetivo (não estar registrado) foi alcançado
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
                Err(e) => Err(Erro::Registro(e.to_string())),
            }
        }
    }
}

/// O registro deste sistema: o do Windows, ou (fora do Windows, só para desenvolvimento) um vazio em memória.
pub fn do_sistema() -> Box<dyn Registro> {
    #[cfg(windows)]
    {
        Box::new(RegistroWindows)
    }
    #[cfg(not(windows))]
    {
        Box::new(RegistroMemoria::default())
    }
}
