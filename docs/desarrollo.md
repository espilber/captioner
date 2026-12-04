# Desarrollo

> Documento elaborado por Dos Cabezas y Media

## Requisitos

- **Rust** estable con `rustup`; el repositorio fija el canal en
  `rust-toolchain.toml`.
- **Node 22 LTS** o posterior (el CI usa 22; el Mac de desarrollo tiene 26).
- **macOS 15** o posterior para la app de escritorio.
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

## CI

GitHub Actions compila en `macos-15`, `windows-latest`, `windows-11-arm` y
`ubuntu-22.04`, sube un artefacto por plataforma y arquitectura y ejecuta
formato, Clippy y pruebas. No hay firma de código todavía.