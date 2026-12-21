//! Download com progresso e conferência do SHA-256.
//!
//! O arquivo é baixado com o nome `<destino>.parcial` e só ganha o nome final depois que o SHA-256 bate com o do
//! catálogo. Assim um download interrompido ou adulterado nunca é confundido com um arquivo bom.

use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::erro::{Erro, Resultado};

/// Identificação do launcher nos pedidos HTTP (o GitHub pede um User-Agent).
const AGENTE: &str = concat!("EngLauncher/", env!("CARGO_PKG_VERSION"));

/// Tamanho do pedaço lido por vez: 64 KiB.
const PEDACO: usize = 64 * 1024;

/// Cliente HTTP com tempo limite para conectar (a leitura não tem limite: instaladores grandes demoram).
fn cliente() -> Resultado<reqwest::blocking::Client> {
    reqwest::blocking::Client::builder()
        .user_agent(AGENTE)
        .connect_timeout(Duration::from_secs(20))
        .timeout(None)
        .build()
        .map_err(|e| Erro::Rede {
            oque: "o cliente HTTP".into(),
            detalhe: e.to_string(),
        })
}

/// Baixa um texto curto (o catálogo), com tempo limite de 30 s.
pub fn texto(url: &str) -> Resultado<String> {
    let rede = |e: reqwest::Error| Erro::Rede {
        oque: "o catálogo".into(),
        detalhe: e.to_string(),
    };
    cliente()?
        .get(url)
        .timeout(Duration::from_secs(30))
        .send()
        .and_then(|r| r.error_for_status())
        .and_then(|r| r.text())
        .map_err(rede)
}

/// Baixa `url` para `destino`, chamando `progresso(baixados, total)` a cada pedaço, e confere o SHA-256.
/// `programa` é o nome usado nas mensagens de erro.
pub fn arquivo(
    url: &str,
    destino: &Path,
    sha256_esperado: &str,
    programa: &str,
    progresso: &mut dyn FnMut(u64, Option<u64>),
) -> Resultado<()> {
    let rede = |e: reqwest::Error| Erro::Rede {
        oque: programa.to_string(),
        detalhe: e.to_string(),
    };
    let mut resposta = cliente()?
        .get(url)
        .send()
        .and_then(|r| r.error_for_status())
        .map_err(rede)?;
    let total = resposta.content_length();

    let parcial = caminho_parcial(destino);
    if let Some(pasta) = destino.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    let mut saida = File::create(&parcial)?;
    let mut buffer = vec![0u8; PEDACO];
    let mut baixados = 0u64;
    loop {
        let n = resposta.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        saida.write_all(&buffer[..n])?;
        baixados += n as u64;
        progresso(baixados, total);
    }
    saida.flush()?;
    drop(saida);

    if !confere_sha256(&parcial, sha256_esperado)? {
        let _ = std::fs::remove_file(&parcial);
        return Err(Erro::ShaNaoConfere {
            programa: programa.to_string(),
        });
    }
    std::fs::rename(&parcial, destino)?;
    Ok(())
}

/// `destino` + `.parcial`.
fn caminho_parcial(destino: &Path) -> PathBuf {
    let mut nome = destino.as_os_str().to_owned();
    nome.push(".parcial");
    PathBuf::from(nome)
}

/// Calcula o SHA-256 de um arquivo, em hexadecimal minúsculo.
pub fn sha256_de(caminho: &Path) -> Resultado<String> {
    let mut arquivo = File::open(caminho)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0u8; PEDACO];
    loop {
        let n = arquivo.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hash.update(&buffer[..n]);
    }
    Ok(hex::encode(hash.finalize()))
}

/// `true` se o arquivo tem o SHA-256 esperado (comparação sem diferenciar maiúsculas).
pub fn confere_sha256(caminho: &Path, esperado: &str) -> Resultado<bool> {
    Ok(sha256_de(caminho)?.eq_ignore_ascii_case(esperado.trim()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sha256_conhecido() {
        let pasta = tempfile::tempdir().unwrap();
        let f = pasta.path().join("abc.txt");
        std::fs::write(&f, b"abc").unwrap();
        // SHA-256 de "abc" (FIPS 180-2, exemplo B.1)
        let esperado = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert_eq!(sha256_de(&f).unwrap(), esperado);
        assert!(confere_sha256(&f, &esperado.to_uppercase()).unwrap());
        assert!(!confere_sha256(&f, &"0".repeat(64)).unwrap());
    }

    #[test]
    fn parcial_ganha_sufixo() {
        assert_eq!(
            caminho_parcial(Path::new("a/b.exe")),
            PathBuf::from("a/b.exe.parcial")
        );
    }
}
