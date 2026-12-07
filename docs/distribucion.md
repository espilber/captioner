# Distribución

> Documento elaborado por Dos Cabezas y Media

## Estado por plataforma

| Plataforma | App | FFmpeg incluido | Firma | Instalador probado |
| --- | --- | --- | --- | --- |
| macOS 15 arm64 | Sí | Sí, estático LGPL | Developer ID + notarizada y grapada | DMG/ZIP publicados; `.app` local |
| Windows x64 | Sí | Sí, estático LGPL | Pendiente de certificado | Instalador NSIS publicado sin firmar; hardware no |
| Windows ARM64 | Sí | Sí, estático LGPL | Pendiente de certificado | Instalador NSIS publicado sin firmar; hardware no |
| Linux x64 | Sí | Sí, estático LGPL | No aplica | Empaquetado, sin publicar |

Los tres sistemas empaquetan FFmpeg y ffprobe. macOS usa VideoToolbox; Windows y
Linux usan `libopenh264` como codificador H.264 software, verificado en el CI.

## macOS

El bundle incluye:

- `Contents/Resources/bin/ffmpeg`: arm64, LGPL 9.0 con VideoToolbox y libass,
  mínimo macOS 15.
- `Contents/Resources/bin/ffprobe`: arm64, LGPL 9.0, build mínima, mínimo 15.
- `Contents/Resources/licenses/ffmpeg/`: licencia, avisos y recetas.
- `Contents/Resources/fonts/`: las seis fuentes OFL y sus licencias.

La app fija `CAPTIONER_FFMPEG` y `CAPTIONER_FFPROBE` al arrancar si encuentra los
binarios en recursos. No depende del PATH ni de Homebrew.

### Firma y notarización

```bash
APP=target/release/bundle/macos/Captioner.app
APPLE_SIGNING_IDENTITY="Developer ID Application: David Dominguez M. (GNDT5E9V4A)" \
  scripts/sign-macos.sh "$APP"

NOTARY_PROFILE=captioner-notary \
NOTARY_KEYCHAIN="$HOME/Library/Keychains/captioner-notary.keychain-db" \
  scripts/notarize-macos.sh "$APP"
```

Estado del 2026-12-06: **notarización aceptada**, ticket grapado y `spctl`
responde `Notarized Developer ID`.

Artefactos locales:

- `dist/Captioner-0.1.0-macos-arm64.zip` (25 MB).
- `dist/Captioner-0.1.0-macos-arm64.dmg` (28 MB), firmado, notarizado y grapado.

El `ffmpeg` y `ffprobe` incluidos son arm64. El universal (arm64 + x86_64) sigue
pendiente: hay que compilar x86_64 y unir con `lipo`.

## Release v0.1.0-m6

Publicada el 2026-12-06:
<https://github.com/espilber/captioner/releases/tag/v0.1.0-m6>

Incluye:

- `Captioner-0.1.0-macos-arm64.dmg` y `.zip` (firmados y notarizados).
- `Captioner-0.1.0-windows-x64-setup.exe` (sin firmar).
- `Captioner-0.1.0-windows-arm64-setup.exe` (sin firmar).
- `SHA256SUMS.txt`.

Linux no se incluye todavía.

## Windows

Windows no necesita tienda: se distribuye como `.exe`/`.msi` desde GitHub
Releases o una web propia. Los paquetes del CI ya incluyen FFmpeg y ffprobe
estáticos; usan `libopenh264` si `h264_mf` no está disponible.

Para que Windows no muestre «editor desconocido» y SmartScreen no bloquee al
principio hace falta:

1. Un **certificado de firma de código** (OV o EV) de una CA reconocida, o Azure
   Trusted Signing.
2. Instalar `signtool` (Windows SDK).
3. Firmar, en este orden, los binarios y el instalador:

   ```powershell
   $env:WINDOWS_SIGNING_CERT = "C:\ruta\certificado.pfx"
   $env:WINDOWS_SIGNING_PASSWORD = "…"
   .\scripts\sign-windows.ps1 `
     "target\release\Captioner.exe" `
     "apps\desktop\src-tauri\bin\ffmpeg.exe" `
     "apps\desktop\src-tauri\bin\ffprobe.exe" `
     "target\release\bundle\nsis\Captioner_0.1.0_x64-setup.exe"
   ```

4. Publicar el instalador en GitHub Releases o en la web, con su SHA-256.

Sin certificado, el instalador funciona pero SmartScreen mostrará un aviso hasta
que gane reputación; conviene publicar el SHA-256 y explicarlo. Microsoft ya no
da trato preferente a los certificados EV, así que un OV es suficiente y más
barato. No hace falta Microsoft Store.

Estado actual: los instaladores de Windows están publicados **sin firmar** en la
release `v0.1.0-m6`, con el aviso de SmartScreen en las notas.

Firma recomendada: SHA-256, timestamp de DigiCert y verificación con
`signtool verify /pa`. La firma debe hacerse después de empaquetar y antes de
publicar.

## Linux

El AppImage y el `.deb` incluyen FFmpeg y ffprobe estáticos. `libopenh264`
codifica H.264 en software, sin GPL. El artefacto del CI ronda los 820 MB porque
los binarios estáticos de BtbN pesan 139 MB cada uno.

Pendiente: probar el AppImage en una distribución real, decidir si se publica
también un `.deb` y añadirlo a la release con su SHA-256. No hay firma de código
como en macOS o Windows.

## Licencias

FFmpeg se distribuye bajo LGPLv2.1+ sin GPL ni libx264. Hay que entregar la
licencia, los avisos de las dependencias y la oferta de código fuente. En macOS
están en `Resources/licenses/ffmpeg`; en Windows y Linux, el `LICENSE-BTBN.txt`
del staging viaja junto a los binarios. Las fuentes son OFL y llevan su licencia.