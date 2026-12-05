#!/usr/bin/env bash
# Notariza y grapa el ticket de una app ya firmada.
# Uso: NOTARY_PROFILE=captioner scripts/notarize-macos.sh <ruta>/Captioner.app
set -euo pipefail

APP="${1:?falta la ruta de Captioner.app}"
PROFILE="${NOTARY_PROFILE:?define NOTARY_PROFILE}"
ZIP="$(mktemp -d)/Captioner.zip"

ditto -c -k --keepParent "$APP" "$ZIP"
KEYCHAIN_ARGS=()
if [[ -n "${NOTARY_KEYCHAIN:-}" ]]; then
  KEYCHAIN_ARGS=(--keychain "$NOTARY_KEYCHAIN")
fi
xcrun notarytool submit "$ZIP" --keychain-profile "$PROFILE" "${KEYCHAIN_ARGS[@]}" --wait
xcrun stapler staple "$APP"
spctl --assess --type execute --verbose=2 "$APP"
rm -rf "$(dirname "$ZIP")"