//! `EngLauncher.exe`: a janela que instala, atualiza, abre e desinstala os programas da suíte Eng.
//!
//! Este arquivo só liga a interface (`ui/`) ao núcleo (`crates/nucleo`): toda regra está no núcleo.
//! Os comandos que a tela chama são [`listar`], [`instalar`], [`abrir`] e [`desinstalar`].
//!
//! Linha de comando: `EngLauncher.exe --desinstalar <id>` abre a janela já perguntando se quer desinstalar aquele
//! programa (é o que o Windows chama para os programas de `.zip`, em "Aplicativos instalados").

// sem a janela preta do console no Windows (na build de release)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eng_launcher_nucleo::acoes::{self, Origem, Progresso};
use eng_launcher_nucleo::catalogo::Catalogo;
use eng_launcher_nucleo::estado::{self, ProgramaNaTela, Situacao};
use eng_launcher_nucleo::registro::{self, Registro};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, State};

/// Estado guardado entre um comando e outro.
struct Estado {
    /// O último catálogo carregado (as ações usam este, para instalar exatamente o que a tela mostrou).
    catalogo: Mutex<Option<Catalogo>>,
    /// Acesso ao registro do Windows.
    registro: Arc<dyn Registro>,
    /// `--desinstalar <id>` da linha de comando, entregue à tela uma vez.
    pedido_inicial: Mutex<Option<String>>,
}

/// O que a tela recebe ao abrir ou ao clicar em "Verificar atualizações".
#[derive(Serialize)]
struct Lista {
    programas: Vec<ProgramaNaTela>,
    origem: Origem,
    publicado_em: String,
    versao_launcher: &'static str,
    /// Programa a desinstalar pedido pela linha de comando (só na primeira chamada).
    pedido_desinstalar: Option<String>,
}

/// Evento de progresso enviado à tela durante uma instalação (`progresso`).
#[derive(Clone, Serialize)]
struct EventoProgresso {
    id: String,
    progresso: Progresso,
}

/// Erros chegam à tela como texto pronto para mostrar.
type R<T> = Result<T, String>;

/// Carrega o catálogo (internet ou cópia guardada) e devolve a lista com a situação de cada programa.
#[tauri::command]
async fn listar(estado: State<'_, Estado>) -> R<Lista> {
    let (catalogo, origem) = tauri::async_runtime::spawn_blocking(acoes::carregar_catalogo)
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let programas = estado::lista(&catalogo, estado.registro.as_ref());
    let publicado_em = catalogo.publicado_em.clone();
    *estado.catalogo.lock().unwrap() = Some(catalogo);
    Ok(Lista {
        programas,
        origem,
        publicado_em,
        versao_launcher: env!("CARGO_PKG_VERSION"),
        pedido_desinstalar: estado.pedido_inicial.lock().unwrap().take(),
    })
}

/// Cópia do catálogo carregado (as ações rodam fora da thread da janela).
fn catalogo_atual(estado: &State<'_, Estado>) -> R<Catalogo> {
    estado
        .catalogo
        .lock()
        .unwrap()
        .clone()
        .ok_or_else(|| "o catálogo ainda não foi carregado".to_string())
}

/// Instala ou atualiza `id`, mandando o progresso pelo evento `progresso`. Devolve a situação nova.
#[tauri::command]
async fn instalar(app: AppHandle, estado: State<'_, Estado>, id: String) -> R<Situacao> {
    let catalogo = catalogo_atual(&estado)?;
    let registro = estado.registro.clone();
    tauri::async_runtime::spawn_blocking(move || {
        acoes::instalar(&catalogo, &id, registro.as_ref(), &mut |progresso| {
            let _ = app.emit(
                "progresso",
                EventoProgresso {
                    id: id.clone(),
                    progresso,
                },
            );
        })
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/// Abre o programa `id`.
#[tauri::command]
fn abrir(estado: State<'_, Estado>, id: String) -> R<()> {
    let catalogo = catalogo_atual(&estado)?;
    acoes::abrir(&catalogo, &id, estado.registro.as_ref()).map_err(|e| e.to_string())
}

/// Desinstala `id` (a tela já pediu confirmação). Devolve a situação nova.
#[tauri::command]
async fn desinstalar(estado: State<'_, Estado>, id: String) -> R<Situacao> {
    let catalogo = catalogo_atual(&estado)?;
    let registro = estado.registro.clone();
    tauri::async_runtime::spawn_blocking(move || {
        acoes::desinstalar(&catalogo, &id, registro.as_ref())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())
}

/// Lê `--desinstalar <id>` da linha de comando.
fn pedido_da_linha_de_comando() -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter()
        .position(|a| a == "--desinstalar")
        .and_then(|i| args.get(i + 1).cloned())
}

fn main() {
    let estado = Estado {
        catalogo: Mutex::new(None),
        registro: Arc::from(registro::do_sistema()),
        pedido_inicial: Mutex::new(pedido_da_linha_de_comando()),
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(estado)
        .invoke_handler(tauri::generate_handler![
            listar,
            instalar,
            abrir,
            desinstalar
        ])
        .run(tauri::generate_context!())
        .expect("não foi possível abrir a janela do Eng Launcher");
}
