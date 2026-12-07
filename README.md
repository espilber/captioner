# captioner-rust

Creado: 2026-12-04

Repositorio: <https://github.com/espilber/captioner>

## Tipo de proyecto

App de escritorio multiplataforma. Migración de `the-captioner` (hoy una app
nativa de macOS en Swift y SwiftUI) a Rust.

## Tecnología

Rust con **Tauri 2** para el escritorio y un frontend web sobre el webview del
sistema. El dominio (geometría, subtítulos, proyectos y presets) vive en un crate
Rust sin interfaz. La exportación de vídeo se apoya en FFmpeg y la transcripción
es local.

Sistemas objetivo: **macOS 15 Sequoia o posterior**, **Windows x64 y ARM64** y
**Linux** (distribución pendiente). Las tres plataformas se abordan desde el
primer hito.

## Descripción

Utilidad de edición de vídeo para crear clips verticales y cuadrados con
subtítulos quemados y la palabra activa resaltada. Cada vídeo es un **proyecto**
autocontenido en su carpeta: copia del vídeo, encuadre, subtítulos y ajustes de
exportación. La transcripción del audio es local y la exportación produce MP4
con FFmpeg.

El objetivo de este proyecto es conservar el comportamiento de la app original
y llevarlo a macOS, Windows y Linux con una base de código Rust.

## Estado

Release **`v0.1.0-m6`** publicada: macOS firmado y notarizado; Windows x64/ARM64
sin firmar; Linux empaquetado sin publicar. M1–M5 cerrados. M6 está en validación
final por la firma de Windows, las pruebas en hardware real y el universal de
macOS.

## Estructura

- `PROJECT.md`: definición del proyecto, hitos y decisiones pendientes.
- `STATUS.md`: estado ejecutivo y seguimiento.
- `crates/captioner-core/`: dominio Rust puro, sin Tauri.
- `assets/fonts/`: fuentes OFL incluidas, con sus licencias.
- `apps/desktop/`: frontend Svelte 5 + Vite y shell Tauri 2.
- `docs/`: alcance, decisiones y documentación de desarrollo.
- `specs/`: especificaciones SDD de los desarrollos.
- `fases/`: fases del proyecto y su registro de trabajos.
- `.github/workflows/ci.yml`: matriz macOS 15, Windows x64/ARM64 y Linux.

## Documentación

- [Definición del proyecto](PROJECT.md).
- [Estado](STATUS.md).
- [Alcance inicial](docs/alcance-inicial.md).
- [Decisiones](docs/decisiones.md).
- [Desarrollo](docs/desarrollo.md).
- [FASE-00 — Fundaciones](fases/FASE-00.md).
- [SPEC-001 — Fundaciones Tauri 2](specs/SPEC-001-fundaciones-tauri.md).
- [SPEC-002 — Formato e importador](specs/SPEC-002-formato-proyecto-importador.md).
- [SPEC-003 — Geometría, subtítulos y ASS](specs/SPEC-003-nucleo-geometria-subtitulos-ass.md).
- [SPEC-004 — Presets y planes de exportación](specs/SPEC-004-presets-planes-exportacion.md).
- [SPEC-005 — Importar y encuadrar en la interfaz](specs/SPEC-005-importar-encuadrar-interfaz.md).
- [SPEC-006 — Exportación real con FFmpeg](specs/SPEC-006-exportacion-real.md).
- [SPEC-007 — Transcripción local y edición de subtítulos](specs/SPEC-007-transcripcion-local.md).
- [SPEC-008 — Distribución multiplataforma](specs/SPEC-008-distribucion.md).
- [Distribución por plataforma](docs/distribucion.md).

## Referencia

- App original: [`../the-captioner`](../the-captioner), en Swift 6 y SwiftUI.
  Versión de referencia para la paridad: **0.2.0**.
