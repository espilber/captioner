# Distribución

> Documento elaborado por Dos Cabezas y Media

## Estado por plataforma

| Plataforma | App | FFmpeg incluido | Firma | Instalador probado |
| --- | --- | --- | --- | --- |
| macOS 15 arm64 | Sí | Sí, `ffmpeg` y `ffprobe` arm64 | Script listo; sin certificado en CI | `.app` local; `.dmg` en CI |
| Windows x64 | Sí | Pendiente | Pendiente | No |
| Windows ARM64 | Sí | Pendiente | Pendiente | No |
| Linux x64 | Sí | Pendiente | No aplica | No |

La app funciona en Windows y Linux con el `ffmpeg`/`ffprobe` del sistema. En
macOS prefiere siempre los binarios incluidos en `Contents/Resources/bin`.

## macOS

El bundle incluye:

- `Contents/Resources/bin/ffmpeg`: arm64, 23 MB, LGPL 9.0 con
  VideoToolbox y libass con fuentes solo desde `fontsdir`, mínimo macOS 15.
- `Contents/Resources/bin/ffprobe`: arm64, 20 MB, LGPL 9.0, build mínima,
  mínimo macOS 15.
- `Contents/Resources/licenses/ffmpeg/`: licencia, avisos y recetas de build.
- `Contents/Resources/fonts/`: las seis fuentes OFL y sus licencias.

La app fija `CAPTIONER_FFMPEG` y `CAPTIONER_FFPROBE` al arrancar si encuentra los
binarios en recursos. Así no depende del PATH ni de Homebrew.

### Firma y notarización

1. Exportar la app sin firmar con `npm run tauri build -- --bundles app,dmg`.
2. Firmar helpers y app:

   ```bash
   APPLE_SIGNING_IDENTITY="Developer ID Application: …" \
     scripts/sign-macos.sh target/release/bundle/macos/Captioner.app
   ```

3. Notarizar con un perfil de `notarytool`:

   ```bash
   NOTARY_PROFILE=captioner scripts/notarize-macos.sh \
     target/release/bundle/macos/Captioner.app
   ```

El orden importa: los ejecutables de `Resources/bin` deben firmarse antes que la
app. Tauri no los firma por su cuenta.

### Universal

Ambos binarios son arm64. Para el universal hay que compilar también `x86_64`
con el mismo configure y unirlos con `lipo`. Está pendiente en M6.

## Windows

La app compila y se empaqueta en x64 y ARM64. Todavía no incluye FFmpeg: usa el
del sistema o `CAPTIONER_FFMPEG`.

Pendiente:

- Elegir entre builds estáticas de BtbN (unos 139 MB por binario) o builds
  compartidas con DLLs.
- Verificar `h264_mf` (Media Foundation) en hardware real. Si falta, usar
  `libopenh264` como alternativa software.
- Firmar los `.exe` con `signtool` y un certificado de código.
- Probar los instaladores NSIS/MSI en Windows x64 y ARM64.

## Linux

La app compila y se empaqueta como `.deb` y `.AppImage`. Usa el FFmpeg del
sistema o `CAPTIONER_FFMPEG`.

Pendiente:

- Empaquetar FFmpeg LGPL y sus dependencias (estático o shared con
  `LD_LIBRARY_PATH`).
- Verificar codificación H.264: `h264_vaapi` necesita hardware y filtros de
  subida; `libopenh264` es la alternativa software.
- Probar el AppImage en una distribución real.

## Licencias

FFmpeg se distribuye bajo LGPLv2.1+ sin GPL ni libx264. Hay que entregar la
licencia, los avisos de las dependencias y la oferta de código fuente de las
versiones exactas. Las fuentes son OFL y llevan su licencia junto al TTF.