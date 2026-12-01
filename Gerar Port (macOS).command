#!/usr/bin/env bash
# SPDX-License-Identifier: GPL-3.0-or-later
# Bloxorz PC Port — Copyright (C) 2026 Oficina-do-Berg (https://github.com/Oficina-do-Berg)

set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$ROOT_DIR/bloxorz-pc"
ENGINE_BIN="$PROJECT_DIR/target/release/bloxorz"
ICON_PNG="$PROJECT_DIR/assets/icon.png"
APP_BUNDLE="$ROOT_DIR/Bloxorz.app"

clear || true
echo "============================================================"
echo "        BLOXORZ PC PORT - GERADOR DE APP (macOS)            "
echo "============================================================"
echo ""
echo "Este assistente transforma o arquivo original do Bloxorz (.swf)"
echo "em um aplicativo nativo Bloxorz.app pronto para jogar!"
echo ""

# -------------------------------------------------------------------------
# Passo 1: Escolher o arquivo .swf via seletor nativo do Finder
# -------------------------------------------------------------------------
SWF_PATH="${1:-}"
if [ -n "$SWF_PATH" ] && [ -f "$SWF_PATH" ]; then
    echo "[1/3] Arquivo recebido: $SWF_PATH"
else
    echo "[1/3] Selecione o arquivo original do Bloxorz (.swf) no Finder..."
    SWF_PATH="$(osascript -e 'try' -e 'POSIX path of (choose file with prompt "Selecione o arquivo original do Bloxorz (.swf):" of type {"swf"})' -e 'on error' -e '""' -e 'end try')"
fi

if [ -z "$SWF_PATH" ] || [ ! -f "$SWF_PATH" ]; then
    echo ""
    echo "Operacao cancelada: nenhum arquivo foi selecionado."
    read -r -p "Pressione ENTER para fechar..."
    exit 0
fi
echo "      Selecionado: $SWF_PATH"

# -------------------------------------------------------------------------
# Passo 2: Garantir que o motor nativo exista (Universal Binary ou Cargo)
# -------------------------------------------------------------------------
echo ""
echo "[2/3] Preparando motor nativo..."

if [ ! -x "$ENGINE_BIN" ]; then
    if ! command -v cargo >/dev/null 2>&1; then
        echo ""
        echo "ERRO: O motor nativo nao foi encontrado e o Rust (cargo) nao esta instalado."
        echo "Baixe o pacote pronto na aba Releases do GitHub ou instale o Rust em https://rustup.rs"
        read -r -p "Pressione ENTER para fechar..."
        exit 1
    fi
    echo "      Compilando pela primeira vez (pode levar ~30s)..."
    (cd "$PROJECT_DIR" && cargo build --release --quiet)
fi
chmod +x "$ENGINE_BIN"

# Remove quarentena do Gatekeeper caso o usuario tenha baixado do GitHub
xattr -d com.apple.quarantine "$ENGINE_BIN" 2>/dev/null || true

# -------------------------------------------------------------------------
# Passo 3: Montar o aplicativo nativo Bloxorz.app
# -------------------------------------------------------------------------
echo ""
echo "[3/3] Extraindo graficos, sons e as 33 fases e criando Bloxorz.app..."

rm -rf "$APP_BUNDLE"
mkdir -p "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"

cp "$ENGINE_BIN" "$APP_BUNDLE/Contents/MacOS/bloxorz"
chmod +x "$APP_BUNDLE/Contents/MacOS/bloxorz"

"$ENGINE_BIN" --recomp-pack "$SWF_PATH" "$APP_BUNDLE/Contents/Resources/bloxorz.obrg"

# Gera icone nativo .icns a partir de icon.png usando ferramentas nativas do macOS
ICON_KEY=""
if [ -f "$ICON_PNG" ] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
    TMP_ICONSET="$(mktemp -d)/Bloxorz.iconset"
    mkdir -p "$TMP_ICONSET"
    for sz in 16 32 64 128 256; do
        sips -z "$sz" "$sz" "$ICON_PNG" --out "$TMP_ICONSET/icon_${sz}x${sz}.png" >/dev/null 2>&1 || true
    done
    sips -z 32 32   "$ICON_PNG" --out "$TMP_ICONSET/icon_16x16@2x.png"   >/dev/null 2>&1 || true
    sips -z 64 64   "$ICON_PNG" --out "$TMP_ICONSET/icon_32x32@2x.png"   >/dev/null 2>&1 || true
    sips -z 256 256 "$ICON_PNG" --out "$TMP_ICONSET/icon_128x128@2x.png" >/dev/null 2>&1 || true
    if iconutil -c icns "$TMP_ICONSET" -o "$APP_BUNDLE/Contents/Resources/Bloxorz.icns" >/dev/null 2>&1; then
        ICON_KEY="<key>CFBundleIconFile</key><string>Bloxorz</string>"
    fi
    rm -rf "$(dirname "$TMP_ICONSET")"
fi

cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>Bloxorz</string>
    <key>CFBundleDisplayName</key>
    <string>Bloxorz</string>
    <key>CFBundleIdentifier</key>
    <string>com.oficinadoberg.bloxorz</string>
    <key>CFBundleVersion</key>
    <string>1.0.0</string>
    <key>CFBundleShortVersionString</key>
    <string>1.0.0</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleExecutable</key>
    <string>bloxorz</string>
    ${ICON_KEY}
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>LSMinimumSystemVersion</key>
    <string>11.0</string>
</dict>
</plist>
EOF

# Assinatura ad-hoc local (exigida pelo macOS Apple Silicon)
xattr -cr "$APP_BUNDLE" 2>/dev/null || true
codesign --force --deep --sign - "$APP_BUNDLE" 2>/dev/null || true

echo ""
echo "============================================================"
echo "  PRONTO! Seu aplicativo nativo de macOS foi criado:"
echo "  -> $APP_BUNDLE"
echo "============================================================"
echo ""
echo "  Voce pode arrastar o Bloxorz.app para a pasta Aplicativos!"
echo ""
read -r -p "Deseja abrir o Bloxorz agora? [S/n]: " OPEN_NOW
if [ -z "$OPEN_NOW" ] || [[ "$OPEN_NOW" =~ ^[SsYy]$ ]]; then
    open "$APP_BUNDLE"
fi
