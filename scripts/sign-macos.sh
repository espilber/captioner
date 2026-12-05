#!/usr/bin/env bash
# Firma los helpers y la app de macOS con Developer ID y hardened runtime.
# Uso: APPLE_SIGNING_IDENTITY="Developer ID Application: …" scripts/sign-macos.sh <ruta>/Captioner.app
set -euo pipefail

APP="${1:?falta la ruta de Captioner.app}"
IDENTITY="${APPLE_SIGNING_IDENTITY:?define APPLE_SIGNING_IDENTITY}"

BIN="$APP/Contents/Resources/bin"
for tool in ffmpeg ffprobe; do
  if [[ -f "$BIN/$tool" ]]; then
    echo "Firmando $tool"
    codesign --force --options runtime --timestamp --sign "$IDENTITY" "$BIN/$tool"
  fi
done

echo "Firmando la app"
codesign --force --options runtime --timestamp --sign "$IDENTITY" --deep "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"
spctl --assess --type execute --verbose=2 "$APP" || true