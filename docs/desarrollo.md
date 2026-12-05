# Desarrollo

> Documento elaborado por Dos Cabezas y Media

## Requisitos

- **Rust** estable con `rustup`; el repositorio fija el canal en
  `rust-toolchain.toml`.
- **Node 22 LTS** o posterior (el CI usa 22; el Mac de desarrollo tiene 26).
- **macOS 15** o posterior para la app de escritorio.
- **CMake** y **libclang** para compilar whisper.cpp; en macOS vienen con Xcode.
- En Linux, las dependencias de Tauri 2:
  `libwebkit2gtk-4.1-dev`, `build-essential`, `curl`, `wget`, `file`,
  `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev` y `librsvg2-dev`.
- En Windows, WebView2 y el toolchain MSVC; para ARM64, WebView2 ARM64 y el
  target `aarch64-pc-windows-msvc`.

## Estructura

```text
Cargo.toml                  workspace
rust-toolchain.toml         canal de Rust
crates/captioner-core/      dominio puro, sin Tauri
apps/desktop/               frontend Svelte 5 + Vite
apps/desktop/src-tauri/     shell Tauri 2
.github/workflows/ci.yml    matriz macOS / Windows / Linux
```

## Comandos

```bash
# Dependencias del frontend (una vez)
npm ci --prefix apps/desktop

# Desarrollo con recarga
npm run tauri dev --prefix apps/desktop

# Comprobaciones
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Paquete local (macOS)
npm run tauri build --prefix apps/desktop -- --bundles app

# Paquete por plataforma y arquitectura (lo mismo que hace el CI)
npm run tauri build --prefix apps/desktop -- \
  --target aarch64-apple-darwin --bundles app,dmg
```

Los paquetes quedan en `target/<target>/release/bundle/`.

## Metadatos de vídeo

La app usa `ffprobe` y lo busca en este orden:

1. La variable `CAPTIONER_FFPROBE`.
2. `~/.local/bin/ffprobe`.
3. `/opt/homebrew/bin/ffprobe`.
4. `/usr/local/bin/ffprobe`.
5. El `PATH`.

`ffmpeg` se busca con el mismo criterio y admite `CAPTIONER_FFMPEG`. La
exportación usa VideoToolbox en macOS, `h264_mf` en Windows y `h264_vaapi` en
Linux; estos dos últimos están pendientes de verificar.

Todavía no viajan dentro del bundle; se empaquetarán en M6.

## Pruebas con FFmpeg real

```bash
cargo test --test ffmpeg_e2e -- --ignored --nocapture
cargo test -p captioner-desktop --lib -- --ignored --nocapture
```

La primera genera un MP4 y un póster desde un vídeo sintético; la segunda exporta
un proyecto completo a través de la ruta de la shell.


## Transcripción local

Whisper se compila con `whisper-rs`; hace falta **CMake** y **libclang** en la
máquina que compila. En macOS vienen con Xcode; en Linux se instalan con
`clang`, `libclang-dev` y `cmake`.

- Modelo por defecto: `ggml-large-v3-turbo-q5_0.bin` (574 MB) en
  `app_data/models/`.
- `CAPTIONER_WHISPER_MODEL=/ruta/modelo.bin` usa un modelo local.
- `CAPTIONER_WHISPER_URL=https://…` cambia la URL de descarga (pruebas).
- `CAPTIONER_WHISPER_THREADS=1` limita los hilos y `CAPTIONER_WHISPER_CPU=1`
  desactiva GPU para pruebas lentas.
- El modelo no se versiona y no viaja en el bundle.


## Binarios incluidos

`apps/desktop/src-tauri/bin/` contiene lo que se empaqueta en
`Contents/Resources/bin`:

- macOS: `ffmpeg` LGPL 9.0 con VideoToolbox y libass, y `ffprobe` 9.0. El
  staging los copia desde `vendor/ffmpeg/macos/`.
- Windows y Linux: pendiente; la app usa el FFmpeg del sistema.

El staging se ejecuta antes de compilar:

```bash
npm run stage:ffmpeg --prefix apps/desktop
```

La app fija `CAPTIONER_FFMPEG` y `CAPTIONER_FFPROBE` al arrancar si encuentra los
binarios en recursos. Las licencias están en `vendor/ffmpeg/licenses` y viajan en
el bundle.

## CI

GitHub Actions compila en `macos-15`, `windows-latest`, `windows-11-arm` y
`ubuntu-22.04`, sube un artefacto por plataforma y arquitectura y ejecuta
formato, Clippy y pruebas. No hay firma de código todavía.