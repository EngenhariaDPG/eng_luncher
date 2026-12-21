//! As pastas que o launcher usa (todas do usuário: nada pede administrador).
//!
//! - dados do launcher: `%LOCALAPPDATA%\Eng Launcher` (cópia do último catálogo e os downloads);
//! - programas de `.zip`: `%LOCALAPPDATA%\Programs\<nome>` — o mesmo lugar onde os instaladores NSIS da suíte põem
//!   os deles (ex.: `%LOCALAPPDATA%\Programs\Eng ERP`).

use std::path::PathBuf;

/// `%LOCALAPPDATA%` (fora do Windows, a pasta temporária — só para desenvolvimento e testes).
fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
}

/// Pasta de dados do launcher.
pub fn dados() -> PathBuf {
    local_app_data().join("Eng Launcher")
}

/// Cópia do último catálogo baixado (usada quando não há internet).
pub fn catalogo_guardado() -> PathBuf {
    dados().join("catalogo.json")
}

/// Pasta onde ficam os instaladores baixados (apagados depois de instalar).
pub fn downloads() -> PathBuf {
    dados().join("downloads")
}

/// Pasta de instalação de um programa de `.zip`.
pub fn pasta_programa(nome: &str) -> PathBuf {
    local_app_data().join("Programs").join(nome)
}
