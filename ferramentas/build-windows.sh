#!/usr/bin/env bash
# Compila o Eng Launcher para Windows a partir do Linux (x86_64-pc-windows-gnu, mingw) e monta o pacote
# `dist-windows/EngLauncher-<versão>.zip` com o EngLauncher.exe, a DLL do WebView2 e o LEIA-ME.
#
# Uso (na raiz do repositório): ferramentas/build-windows.sh
# Requer: mingw-w64, zip, Node 22 + pnpm e `rustup target add x86_64-pc-windows-gnu`.
set -euo pipefail
cd "$(dirname "$0")/.."
VERSAO=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
ALVO=x86_64-pc-windows-gnu
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-target-windows}"

# 1) as telas (o Tauri embute ui/dist no executável)
(cd ui && pnpm install --frozen-lockfile && pnpm build)
# 2) o executável
cargo build --release --target "$ALVO" -p eng-launcher-app --features custom-protocol

R="$CARGO_TARGET_DIR/$ALVO/release"
SAIDA="dist-windows/Eng Launcher"
rm -rf dist-windows && mkdir -p "$SAIDA"
cp "$R/EngLauncher.exe" "$SAIDA/"
# o compilador GNU não embute o carregador do WebView2 no .exe: a DLL vai ao lado
cp "$(find "$R" -name WebView2Loader.dll | head -1)" "$SAIDA/"
cp publicacao/LEIA-ME.txt "$SAIDA/"
(cd dist-windows && zip -qr "EngLauncher-$VERSAO.zip" "Eng Launcher")
ls -la dist-windows
