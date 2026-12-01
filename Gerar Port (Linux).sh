#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$ROOT_DIR/bloxorz-pc"
ENGINE_BIN="$PROJECT_DIR/target/release/bloxorz"
OUTPUT_BIN="$ROOT_DIR/Bloxorz"

echo "============================================================"
echo "        BLOXORZ PC PORT - GERADOR DE EXECUTAVEL (LINUX)     "
echo "============================================================"
echo ""
echo "Este assistente transforma o arquivo original do Bloxorz (.swf)"
echo "em um executavel nativo de Linux (./Bloxorz) pronto para jogar!"
echo ""

# -------------------------------------------------------------------------
# Passo 1: Escolher o arquivo .swf
# -------------------------------------------------------------------------
SWF_PATH="${1:-}"
if [ -n "$SWF_PATH" ] && [ -f "$SWF_PATH" ]; then
    echo "[1/3] Arquivo recebido: $SWF_PATH"
else
    echo "[1/3] Selecione o arquivo original do Bloxorz (.swf)..."
    if command -v zenity >/dev/null 2>&1 && [ -n "${DISPLAY:-${WAYLAND_DISPLAY:-}}" ]; then
        SWF_PATH="$(zenity --file-selection --title="Selecione o arquivo original do Bloxorz (.swf)" --file-filter="Arquivo Flash (*.swf) | *.swf" 2>/dev/null || true)"
    elif command -v kdialog >/dev/null 2>&1 && [ -n "${DISPLAY:-${WAYLAND_DISPLAY:-}}" ]; then
        SWF_PATH="$(kdialog --getopenfilename "$ROOT_DIR" "*.swf | Arquivo Flash (*.swf)" --title "Selecione o arquivo original do Bloxorz (.swf)" 2>/dev/null || true)"
    else
        read -r -p "Arraste ou digite o caminho do arquivo .swf aqui e aperte ENTER: " SWF_PATH
        SWF_PATH="${SWF_PATH%\"}"
        SWF_PATH="${SWF_PATH#\"}"
        SWF_PATH="${SWF_PATH%\'}"
        SWF_PATH="${SWF_PATH#\'}"
    fi
fi

if [ -z "$SWF_PATH" ] || [ ! -f "$SWF_PATH" ]; then
    echo ""
    echo "Operacao cancelada ou arquivo nao encontrado."
    exit 0
fi
echo "      Selecionado: $SWF_PATH"

# -------------------------------------------------------------------------
# Passo 2: Garantir que o motor nativo exista (pre-compilado ou via Cargo)
# -------------------------------------------------------------------------
echo ""
echo "[2/3] Preparando motor nativo..."

if [ ! -x "$ENGINE_BIN" ]; then
    if ! command -v cargo >/dev/null 2>&1; then
        echo ""
        echo "ERRO: O motor nativo nao foi encontrado e o Rust (cargo) nao esta instalado."
        echo "Baixe o pacote pronto na aba Releases do GitHub ou instale o Rust em https://rustup.rs"
        exit 1
    fi
    echo "      Compilando pela primeira vez (pode levar ~30s)..."
    (cd "$PROJECT_DIR" && cargo build --release --quiet)
fi
chmod +x "$ENGINE_BIN"

# -------------------------------------------------------------------------
# Passo 3: Extrair o SWF e gerar o executavel unico ./Bloxorz
# -------------------------------------------------------------------------
echo ""
echo "[3/3] Extraindo graficos, sons e as 33 fases e criando ./Bloxorz..."
"$ENGINE_BIN" --recomp "$SWF_PATH" "$OUTPUT_BIN"
chmod +x "$OUTPUT_BIN"

echo ""
echo "============================================================"
echo "  PRONTO! Seu jogo nativo de Linux foi criado:"
echo "  -> $OUTPUT_BIN"
echo "============================================================"
echo ""
read -r -p "Deseja abrir o Bloxorz agora? [S/n]: " OPEN_NOW
if [ -z "$OPEN_NOW" ] || [[ "$OPEN_NOW" =~ ^[SsYy]$ ]]; then
    "$OUTPUT_BIN" &
fi
