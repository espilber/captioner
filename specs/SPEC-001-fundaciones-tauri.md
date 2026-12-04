# SPEC-001 — Fundaciones multiplataforma con Tauri 2

> Documento elaborado por Dos Cabezas y Media

## Estado

`aceptada`. Aprobada e iniciada el 2026-12-04, cerrada el mismo día con CI
en verde en las cuatro entradas. Excepción documentada: la ventana se lanzó en
macOS; Windows y Linux se validaron por empaquetado, no por ejecución.

## Problema y valor esperado

El proyecto no tiene todavía código ni estructura de repositorio. Antes de portar
el dominio o reconstruir la interfaz hace falta una base que compile, empaquete y
se pruebe en macOS, Windows y Linux. Sin ella, cada módulo nacería atado al Mac
actual y las diferencias de webview, rutas y empaquetado aparecerían tarde.

Valor esperado: un esqueleto mínimo verificable en macOS 15, Windows x64/ARM64 y
Linux sobre el
que puedan construirse las especificaciones siguientes.

## Alcance y exclusiones

**Incluye:**

- Workspace de Cargo con el crate de dominio separado de la app de escritorio.
- App Tauri 2 con una ventana vacía y el frontend Svelte 5 + Vite + TypeScript.
- Toolchain de Rust fijado y requisitos de Node documentados.
- Compilación, pruebas y empaquetado en macOS 15, Windows x64/ARM64 y Linux
  mediante CI.
- Guía de desarrollo (`docs/desarrollo.md`) y `.gitignore` ajustado.

**Excluye:**

- Lógica de dominio, geometría, subtítulos o proyectos (SPEC-002 y siguientes).
- Cualquier pantalla de los cuatro pasos.
- FFmpeg, transcripción, fuentes y exportación.
- Firma de código, notarización y binario universal de macOS (este último se
  aborda en M6).

## Requisitos

- [x] **R1. Workspace.** `Cargo.toml` de workspace con:
  - `crates/captioner-core`: biblioteca de dominio pura, sin dependencias de
    Tauri, Wry ni WebKit.
  - `apps/desktop/src-tauri`: crate de la app Tauri 2.
  - `apps/desktop`: frontend Svelte 5 + Vite + TypeScript.
- [x] **R2. Versiones y objetivos.** `rust-toolchain.toml` fija el canal
  estable y `rust-version` en `Cargo.toml` declara el mínimo soportado (1.85 o
  superior, requerido por *edition 2024*). Node se documenta como `>= 22`; el CI
  usa la LTS 22 y el Mac actual (26) debe funcionar. Los targets de compilación
  incluyen `x86_64-apple-darwin`, `aarch64-apple-darwin`,
  `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` y
  `x86_64-unknown-linux-gnu`.
- [x] **R3. Comprobaciones locales.** `cargo fmt --check`,
  `cargo clippy --workspace -- -D warnings` y `cargo test --workspace` pasan.
- [x] **R4. Frontend.** `npm ci` y `npm run build` producen el `dist/` que Tauri
  incrusta; no hay errores de TypeScript.
- [x] **R5. Empaquetado.** `cargo tauri build` (o el script equivalente) genera
  un paquete instalable en cada plataforma y arquitectura: `.app`/`.dmg` en
  macOS 15 o posterior, `.msi` o `.exe` para Windows x64 y Windows ARM64, y
  `.AppImage` o `.deb` en Linux.
- [x] **R6. Ventana.** Al abrir, la app muestra una ventana con el título
  «Captioner», tamaño mínimo 900 × 620 y una vista vacía con el acento ámbar
  `#FFC857`. Sin errores en la consola del webview.
- [x] **R7. Aislamiento del dominio.** `cargo tree -p captioner-core` no muestra
  `tauri`, `tauri-runtime`, `wry` ni `webkit2gtk`.
- [x] **R8. CI en GitHub Actions.** Workflow con matriz:

  | Sistema | Etiqueta | Arquitectura |
  | --- | --- | --- |
  | macOS 15 | `macos-15` | arm64 |
  | Windows | `windows-latest` | x64 |
  | Windows 11 | `windows-11-arm` | ARM64 |
  | Linux | `ubuntu-22.04` | x64 |

  Instala dependencias, cachea Cargo y npm, ejecuta las comprobaciones y sube
  los artefactos del paquete. Si `windows-11-arm` no está disponible para el
  repositorio, R8 se cumple con `aarch64-pc-windows-msvc` compilado en cruz y
  la limitación documentada. En M6 se añade `macos-15-intel` para el universal.
- [x] **R9. Repositorio.** `git init` en la rama `main`, `.gitignore` con
  Rust, Node, Tauri y artefactos, primer commit con el esqueleto y remoto
  `https://github.com/espilber/captioner.git`.

## Restricciones y dependencias

- **Rust no está instalado** en este Mac. `rustup` es requisito previo.
- **CI en GitHub Actions** (DEC-006): repositorio público
  `github.com/espilber/captioner`, ya creado y con `main` subido. El workflow
  todavía no existe; se añade en este desarrollo. `gh` está instalado y
  autenticado como `espilber`.
- **Linux** necesita las dependencias de Tauri 2: `libwebkit2gtk-4.1-dev`,
  `build-essential`, `curl`, `wget`, `file`, `libxdo-dev`, `libssl-dev`,
  `libayatana-appindicator3-dev` y `librsvg2-dev`.
- **Windows** usa WebView2 (incluido en Windows 11) y el toolchain MSVC. La
  arquitectura ARM64 necesita WebView2 ARM64, el target
  `aarch64-pc-windows-msvc` y builds de FFmpeg para ARM64 en las fases
  siguientes.
- **macOS** tiene como mínimo **macOS 15 Sequoia**; el runner `macos-15` es el
  suelo de pruebas. M1–M5 producen Apple Silicon; el binario universal (Apple
  Silicon + Intel) se añade en M6 con `lipo` y FFmpeg universal.
- Sin firma de código: los paquetes del CI son de desarrollo.

## Casos límite

- **Node local 26 frente a Node 22 del CI.** El proyecto debe compilar con ambos;
  si una dependencia exige una versión concreta, se fija en `package.json`.
- **Runner macOS arm64.** El paquete generado no servirá para Intel en M1–M5; el
  universal se produce en M6 y se probará en un Mac Intel o en un runner x64.
- **Windows ARM64 sin runner.** Si el CI no ofrece una máquina ARM64, el paquete
  se compila en cruz y no se ejecuta en esa arquitectura hasta tener hardware o
  un runner disponible.
- **WebView2 en Windows ARM64.** Debe estar presente la versión ARM64; el
  instalador de desarrollo puede no incluirla.
- **WebKitGTK antiguo en Linux.** Diferencias de reproducción de vídeo o CSS; se
  documenta la versión mínima observada.
- **Sin acceso a red en compilación.** El CI cachea dependencias, pero la primera
  compilación necesita red.
- **Rutas con acentos o espacios.** El workspace y los scripts no deben asumir
  rutas ASCII.

## Criterios de aceptación

- [x] Un clon limpio compila siguiendo solo `docs/desarrollo.md` en macOS.
- [x] El workflow de GitHub Actions queda en verde en macOS 15, Windows x64,
  Windows ARM64 y Linux, y produce un artefacto instalable por plataforma y
  arquitectura, descargable desde la ejecución.
- [x] La app abre una ventana vacía con el título y el tamaño mínimo indicados.
- [x] `cargo tree -p captioner-core` demuestra que el dominio no depende de Tauri.
- [x] `cargo fmt --check`, `cargo clippy` y `cargo test` pasan en local y en CI.
- [x] No hay secretos, rutas absolutas ni artefactos de build versionados.

## Plan de implementación

1. Instalar `rustup`, verificar `cargo`/`rustc` y añadir los targets de
   Windows y Linux que falten.
2. Andamiar el frontend con la plantilla Tauri 2 + Svelte + TypeScript y
   reubicarlo en `apps/desktop`.
3. Crear `crates/captioner-core` con una función trivial y una prueba.
4. Convertir la raíz en workspace de Cargo y ajustar las rutas de Tauri.
5. Configurar ventana, título, tamaño mínimo y color de acento.
6. Escribir el workflow de GitHub Actions con matriz macOS 15, Windows
   x64/ARM64 y Linux, y cachés.
7. Documentar requisitos por plataforma y comandos en `docs/desarrollo.md`.
8. Inicializar git, hacer el primer commit y publicar en
   `github.com/espilber/captioner`.

## Evidencias y pruebas

Evidencia local del 2026-12-04:

- `rustc 1.100.1` instalado con `rustup`; `rust-toolchain.toml` fija el canal
  estable con `rustfmt` y `clippy`.
- `npm ci`, `npm run build`, `cargo fmt --all --check`, `cargo clippy
  --workspace --all-targets -- -D warnings` y `cargo test --workspace` pasan.
- `cargo tree -p captioner-core` muestra solo el propio crate: sin Tauri ni Wry.
- `npm run tauri build -- --bundles app` genera `Captioner.app` de 9,99 MiB.
- La ventana abre a 1200 × 800 con título «Captioner», mínimo 900 × 620, fondo
  oscuro y acento ámbar; comprobado con captura de pantalla.
- CI en verde: [ejecución 47318197607](https://github.com/espilber/captioner/actions/runs/47318197607).
  Artefactos publicados: macOS arm64 (5,6 MiB), Windows x64 (4,5 MiB), Windows
  ARM64 (1,7 MiB) y Linux x64 (216,8 MiB).
- El repositorio no contiene rutas personales, secretos ni artefactos de build.

## Resultado de la validación

**Aceptada el 2026-12-04.** Los nueve requisitos y los seis criterios de
aceptación están verificados por la evidencia local y por el CI. Queda una
excepción explícita: la ventana se ha abierto y capturado en macOS 15; en
Windows x64, Windows ARM64 y Linux se ha verificado la compilación y el paquete,
pero no el lanzamiento interactivo. Se probará al abordar el paso Importar (M3).

## Desviaciones y decisiones

- El binario universal de macOS y la firma se posponen a la fase de distribución.
- El CI es GitHub Actions (DEC-006), con `macos-15`, `windows-latest`,
  `windows-11-arm` y `ubuntu-22.04`, tal como se ejecutó.
- Las acciones del workflow se actualizaron a sus versiones mayores actuales
  (`checkout@v7`, `setup-node@v7`, `upload-artifact@v7`) para evitar el aviso
  de Node 20 retirado.