#!/bin/sh
# Monta a versão web em site/web. Rode dentro de web/, no Git Bash.
set -e
export PATH="$HOME/.cargo/bin:$PATH" RUSTFLAGS='--cfg getrandom_backend="wasm_js"'
cargo build --release --locked --target wasm32-unknown-unknown
"${WASM_BINDGEN:-../.claude/ferramentas/wasm-bindgen/wasm-bindgen.exe}" --target web --no-typescript \
  --out-dir ../site/web target/wasm32-unknown-unknown/release/zapzap_web.wasm
