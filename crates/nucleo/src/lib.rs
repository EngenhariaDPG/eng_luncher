//! Núcleo do Eng Launcher.
//!
//! Tudo o que o launcher decide fica aqui, longe da interface:
//!
//! - [`catalogo`]: o `catalogo.json` publicado nas Releases do repositório `eng_luncher` (o que existe para baixar);
//! - [`versao`]: comparação de versões (`1.2` = `1.2.0` < `1.10.0`);
//! - [`registro`]: o que está instalado neste computador (chaves de desinstalação do Windows, em `HKCU`);
//! - [`estado`]: junta catálogo + instalado e diz a situação de cada programa (instalar, abrir, atualizar...);
//! - [`baixar`]: download com progresso e conferência do SHA-256 antes de usar o arquivo;
//! - [`zipar`]: instalação dos programas que vêm em `.zip` (sem instalador próprio);
//! - [`acoes`]: as ações que a interface chama (instalar/atualizar, abrir e desinstalar);
//! - [`caminhos`]: as pastas que o launcher usa.
//!
//! A interface (Tauri) só chama as funções de [`acoes`] e mostra o resultado.

pub mod acoes;
pub mod baixar;
pub mod caminhos;
pub mod catalogo;
pub mod erro;
pub mod estado;
pub mod registro;
pub mod versao;
pub mod zipar;

pub use erro::{Erro, Resultado};
