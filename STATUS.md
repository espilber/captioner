# Estado del proyecto

> Documento elaborado por Dos Cabezas y Media

## Resumen ejecutivo

El proyecto queda definido y con la primera fase abierta, pero **todavía no hay
código**. Las decisiones de stack, plataformas, datos e interfaz están cerradas.
El siguiente paso es montar el esqueleto Tauri 2 y compilarlo en macOS 15,
Windows x64/ARM64 y Linux; hasta que eso ocurra no se puede portar dominio ni
interfaz.

## Estado general

**Ámbar.** La definición está al día y sin contradicciones, pero el arranque
técnico depende de tres cosas sin resolver: instalar Rust en este Mac, confirmar
el repositorio y el CI donde se compilarán macOS 15, Windows x64/ARM64 y Linux, y
verificar los codificadores de vídeo disponibles en Windows y Linux.

## Avances desde la última actualización

- Se cerraron el stack (Rust + Tauri 2), el alcance multiplataforma desde el
  inicio, el formato de proyecto con importador y el frontend Svelte 5.
- Se fijaron macOS 15 como mínimo y Windows x64/ARM64 como objetivos (DEC-005).
- Se escribieron `PROJECT.md`, `docs/decisiones.md` y dos especificaciones.
- Se localizó un proyecto real de la app original (29 tramos y 180 palabras)
  para validar el importador.
- Se creó el repositorio público `espilber/captioner` y se subió la definición.

## Situación por área

| Área | Situación |
| --- | --- |
| Definición | Cerrada para arrancar; quedan decisiones menores en `PROJECT.md` |
| Dominio | Sin código; esquema y correspondencia del importador definidos en SPEC-002 |
| Interfaz | Stack decidido; sin maquetas ni pantallas |
| Multimedia | Sin verificar los codificadores de Windows y Linux |
| Transcripción | Motor recomendado (`whisper-rs`), pendiente de confirmar |
| Infraestructura | `github.com/espilber/captioner` (público) creado y con `main` subido; workflow de Actions pendiente |
| Compatibilidad | macOS 15 (Apple Silicon; universal en M6) y Windows x64/ARM64 decididos; Linux pendiente |

## Hitos y entregables

| Hito | Estado |
| --- | --- |
| M1 — Fundaciones multiplataforma | En curso (SPEC-001) |
| M2 — Núcleo y datos | Pendiente |
| M3 — Importar y encuadrar | Pendiente |
| M4 — Subtítulos | Pendiente |
| M5 — Exportación | Pendiente |
| M6 — Distribución | Pendiente |

## Acciones y responsables

| Acción | Responsable | Estado |
| --- | --- | --- |
| Aprobar SPEC-001 y SPEC-002 | David | Hecho 2026-12-04 |
| Crear `espilber/captioner` (público) y subir el primer commit | David | Hecho 2026-12-04 |
| Instalar Rust y Node LTS de referencia | Por definir | Pendiente |
| Confirmar repositorio y CI | Por definir | Pendiente |
| Definir el fixture sintético del importador | Por definir | Pendiente |
| Preparar el binario universal de macOS (M6) | Por definir | Pendiente |

## Riesgos, bloqueos y dependencias

- **RISK-001. Licencias de codificadores.** Windows y Linux no tienen un
  equivalente directo a VideoToolbox; una elección con GPL impediría distribuir
  la app como binario cerrado. Mitigación: verificar Media Foundation y VAAPI
  antes de cerrar la exportación.
- **RISK-002. Paridad del importador.** Una pérdida sutil de tiempos o textos
  invalida proyectos reales. Mitigación: SPEC-002 con fixture y comparación
  exacta.
- **Dependencia. Toolchain.** Sin Rust instalado no empieza M1.
- **RISK-003. Windows ARM64.** El runner, WebView2 ARM64 y los builds de FFmpeg
  para ARM64 no están verificados. Mitigación: compilar en cruz al principio y
  probar en hardware ARM64 antes de cerrar M5.
- **RISK-004. macOS 15.** El webview de Sequoia es más antiguo que el del Mac de
  desarrollo; hay que probar reproducción y CSS en el suelo, no solo en local.
- **RISK-005. Universal de macOS.** En M6 hay que unir las dos arquitecturas y
  disponer de FFmpeg universal y firma válida para ambas; se probará en Intel.
- **Dependencia. Workflow de CI.** El repositorio ya existe, pero no hay
  workflow hasta que se implemente SPEC-001; de momento no se ejecuta nada.
- **Dependencia. Runner ARM64 de Windows.** `windows-11-arm` existe, pero hay que
  comprobar que está disponible para el tipo de repositorio elegido.
- **Dependencia. FFmpeg LGPL por plataforma.** Aún no hay builds elegidas.

## Decisiones pendientes

Las de `PROJECT.md`: motor de transcripción, empaquetado de FFmpeg, codificador
por plataforma, CI, distribución, sistema mínimo e identidad visual. Las cuatro
primeras condicionan M1–M5, no la definición.

## Fase en curso y especificaciones SDD activas

- [FASE-00](fases/FASE-00.md) — Fundaciones multiplataforma.
- [SPEC-001](specs/SPEC-001-fundaciones-tauri.md) — `en-desarrollo`.
- [SPEC-002](specs/SPEC-002-formato-proyecto-importador.md) — `lista-para-desarrollo`.

## Próximos pasos

1. Instalar `rustup` y comprobar la versión.
2. Crear el workspace y la ventana Tauri 2 con el frontend Svelte 5.
3. Añadir el workflow de CI para macOS 15, Windows x64/ARM64 y Linux.
4. Implementar el formato y el importador con el fixture sintético (SPEC-002).

## Historial resumido

- 2026-12-04: alta del proyecto, decisiones iniciales, `PROJECT.md`, decisiones,
  especificaciones de la fase 00 y primer estado.
- 2026-12-04: fijados macOS 15, Windows x64/ARM64 y macOS universal en M6
  (DEC-005).
- 2026-12-04: repositorio `espilber/captioner` público y CI con Actions
  (DEC-006).
- 2026-12-04: repositorio creado y `main` subido; GitHub CLI autenticado.