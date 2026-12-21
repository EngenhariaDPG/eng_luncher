//! Confere um `catalogo.json` com as mesmas regras do launcher (usado por `ferramentas/publicar.py` antes de
//! publicar, para nunca ir para o ar um catálogo que o launcher recusaria).
//!
//! Uso: `cargo run -p eng-launcher-nucleo --example conferir_catalogo -- caminho/catalogo.json`

use eng_launcher_nucleo::catalogo::Catalogo;

fn main() {
    let caminho = std::env::args()
        .nth(1)
        .expect("informe o caminho do catalogo.json");
    let texto = std::fs::read_to_string(&caminho).expect("não foi possível ler o arquivo");
    match Catalogo::ler_json(&texto) {
        Ok(c) => println!(
            "catálogo válido: {} programas, publicado em {}",
            c.programas.len(),
            c.publicado_em
        ),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
