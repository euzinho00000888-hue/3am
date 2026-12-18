#!/usr/bin/env sh
# Instalador da 3AM
#   curl -fsSL https://raw.githubusercontent.com/euzinho00000888-hue/3am/main/install.sh | sh
set -e

REPO="${THREEAM_REPO:-euzinho00000888-hue/3am}"

msg() { printf '\033[1;35m3am>\033[0m %s\n' "$1"; }

IS_TERMUX=0
if [ -n "$TERMUX_VERSION" ] || [ -d /data/data/com.termux ]; then
  IS_TERMUX=1
fi

if ! command -v cargo >/dev/null 2>&1; then
  if [ "$IS_TERMUX" = "1" ]; then
    msg "Instalando Rust, clang e git no Termux..."
    pkg install -y rust clang git
  else
    msg "Rust não encontrado. Instale em https://rustup.rs e rode este script de novo."
    exit 1
  fi
fi

msg "Compilando a 3AM (no celular pode levar alguns minutos, vai tomar um café)..."
cargo install --git "https://github.com/$REPO" --force

BIN_DIR="${CARGO_HOME:-$HOME/.cargo}/bin"

if [ "$IS_TERMUX" = "1" ] && [ -n "$PREFIX" ]; then
  ln -sf "$BIN_DIR/threeam" "$PREFIX/bin/3am"
  msg "Pronto! Teste com:  3am version"
else
  ln -sf "$BIN_DIR/threeam" "$BIN_DIR/3am"
  msg "Pronto! Se '3am' não for encontrado, adicione ao PATH:"
  echo "    export PATH=\"$BIN_DIR:\$PATH\""
  msg "Teste com:  3am version"
fi
