# SPEC-001 — Fundaciones multiplataforma con Tauri 2

> Documento elaborado por Dos Cabezas y Media

## Estado

`borrador`. Pendiente de aprobación. Sin implementación iniciada.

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

- [ ] **R1. Workspace.** `Cargo.toml` de workspace con:
  - `crates/captioner-core`: biblioteca de dominio pura, sin dependencias de
    Tauri, Wry ni WebKit.
  - `apps/desktop/src-tauri`: crate de la app Tauri 2.
  - `apps/desktop`: frontend Svelte 5 + Vite + TypeScript.
- [ ] **R2. Versiones y objetivos.** `rust-toolchain.toml` fija el canal
  estable y `rust-version` en `Cargo.toml` declara el mínimo soportado (1.85 o
  superior, requerido por *edition 2024*). Node se documenta como `>= 22`; el CI
  usa la LTS 22 y el Mac actual (26) debe funcionar. Los targets de compilación
  incluyen `x86_64-apple-darwin`, `aarch64-apple-darwin`,
  `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc` y
  `x86_64-unknown-linux-gnu`.
- [ ] **R3. Comprobaciones locales.** `cargo fmt --check`,
  `cargo clippy --workspace -- -D warnings` y `cargo test --workspace` pasan.
- [ ] **R4. Frontend.** `npm ci` y `npm run build` producen el `dist/` que Tauri
  incrusta; no hay errores de TypeScript.
- [ ] **R5. Empaquetado.** `cargo tauri build` (o el script equivalente) genera
  un paquete instalable en cada plataforma y arquitectura: `.app`/`.dmg` en
  macOS 15 o posterior, `.msi` o `.exe` para Windows x64 y Windows ARM64, y
  `.AppImage` o `.deb` en Linux.
- [ ] **R6. Ventana.** Al abrir, la app muestra una ventana con el título
  «Captioner», tamaño mínimo 900 × 620 y una vista vacía con el acento ámbar
  `#FFC857`. Sin errores en la consola del webview.
- [ ] **R7. Aislamiento del dominio.** `cargo tree -p captioner-core` no muestra
  `tauri`, `tauri-runtime`, `wry` ni `webkit2gtk`.
- [ ] **R8. CI en GitHub Actions.** Workflow con matriz:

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
- [ ] **R9. Repositorio.** `git init` en la rama `main`, `.gitignore` con
  Rust, Node, Tauri y artefactos, primer commit con el esqueleto y remoto
  `https://github.com/espilber/captioner.git`.

## Restricciones y dependencias

- **Rust no está instalado** en este Mac. `rustup` es requisito previo.
- **CI en GitHub Actions** (DEC-006): repositorio público
  `github.com/espilber/captioner`. Falta crearlo en GitHub. En este Mac no hay
  `gh` ni credenciales configuradas, así que el remoto se crea desde la web y se
  sube con `git`, o se instala la CLI.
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

- [ ] Un clon limpio compila siguiendo solo `docs/desarrollo.md` en macOS.
- [ ] El workflow de GitHub Actions queda en verde en macOS 15, Windows x64,
  Windows ARM64 y Linux, y produce un artefacto instalable por plataforma y
  arquitectura, descargable desde la ejecución.
- [ ] La app abre una ventana vacía con el título y el tamaño mínimo indicados.
- [ ] `cargo tree -p captioner-core` demuestra que el dominio no depende de Tauri.
- [ ] `cargo fmt --check`, `cargo clippy` y `cargo test` pasan en local y en CI.
- [ ] No hay secretos, rutas absolutas ni artefactos de build versionados.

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

Pendiente: no hay implementación.

## Resultado de la validación

Pendiente.

## Desviaciones y decisiones

- El binario universal de macOS y la firma se posponen a la fase de distribución.
- El proveedor de CI se confirma al publicar el repositorio; GitHub Actions es la
  opción de trabajo.