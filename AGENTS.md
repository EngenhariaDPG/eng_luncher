# Instruções para quem mexe no código (pessoas e agentes)

Projeto: **Eng Launcher** — instala, atualiza, abre e desinstala os programas da suíte Eng. Leia o `README.md`.

## Regras do launcher

- **Toda regra fica em `crates/nucleo`**, com teste. `apps/desktop` só liga as telas ao núcleo; `ui/` só mostra.
- **Nunca executar um arquivo baixado sem conferir o SHA-256** do catálogo.
- **Nada pede administrador**: tudo em `HKCU` e `%LOCALAPPDATA%`, como os instaladores da suíte.
- **Dados do usuário nunca são apagados**: os desinstaladores da suíte guardam os dados; nos programas de `.zip`, o
  que está em `preservar` passa para a versão nova e fica na desinstalação.
- **Instalar por cima é atualizar** (ADR 0011 do ENG-CLAUDE): a identidade de um programa é a chave de desinstalação
  do Windows (`chave_desinstalacao`) e ela nunca muda.
- O launcher apaga uma pasta de programa só se foi ele que a criou (`%LOCALAPPDATA%\Programs\<nome>`).
- Mudou o formato do `catalogo.json` de um jeito incompatível → sobe `FORMATO` (ver `docs/catalogo.md`).
- O catálogo publicado é gerado por `ferramentas/publicar.py`; ninguém escreve SHA-256 à mão.

## Regras gerais da suíte

- **Código sempre comentado e fácil de manter**: `//!` no topo de todo arquivo Rust, `///` em todo item público,
  comentário explicando o *porquê* nas partes não óbvias. Arquivos curtos e funções curtas.
- Antes de cada commit: `cargo fmt --all`, `cargo clippy -p eng-launcher-nucleo --all-targets -- -D warnings`,
  `cargo test -p eng-launcher-nucleo` e, em `ui/`, `pnpm check && pnpm test`.
- Versão nova: a mesma no `Cargo.toml` da raiz, em `apps/desktop/tauri.conf.json`, em `ui/package.json` e no
  `CHANGELOG.md`.
- Trabalho por etapa: um ramo e um pull request por etapa.
- Nunca entram no repositório: dados de cliente, chaves, senhas ou tokens. Os instaladores só no ramo
  `instaladores` (nunca no `main`).
