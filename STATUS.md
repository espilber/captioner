# Estado del proyecto

> Documento elaborado por Dos Cabezas y Media

## Resumen ejecutivo

La app cubre el flujo completo en macOS: importa, encuadra, transcribe en local,
edita los tramos y el estilo, y exporta MP4 con subtítulos quemados. La app de
macOS ya es autocontenida: lleva FFmpeg y ffprobe LGPL dentro y funciona sin
FFmpeg en el PATH. Windows y Linux compilan y se empaquetan, pero todavía usan el
FFmpeg del sistema.

## Estado general

**Ámbar.** M1–M5 están cerrados con CI en verde. M6 avanza en macOS, que ya es
autocontenido, pero Windows y Linux siguen dependiendo de FFmpeg del sistema y no
hay firma real ni instaladores probados en hardware. La app funciona; lo que
falta es la entrega completa.

## Avances desde la última actualización

- Se cerraron el stack (Rust + Tauri 2), el alcance multiplataforma desde el
  inicio, el formato de proyecto con importador y el frontend Svelte 5.
- Se fijaron macOS 15 como mínimo y Windows x64/ARM64 como objetivos (DEC-005).
- Se escribieron `PROJECT.md`, `docs/decisiones.md` y dos especificaciones.
- Se localizó un proyecto real de la app original (29 tramos y 180 palabras)
  para validar el importador.
- Se creó el repositorio público `espilber/captioner` y se subió la definición.
- Se montó el workspace Rust y la app Tauri 2 con frontend Svelte 5; el paquete
  de macOS se genera y la ventana se verificó con captura.
- Se añadió el workflow de CI y la primera compilación salió en verde en las
  cuatro entradas, con artefactos para macOS arm64, Windows x64/ARM64 y Linux.
- SPEC-001 cerrada como aceptada, con la excepción de que la ventana solo se lanzó
  en macOS.
- SPEC-002 implementada y aceptada: tipos, esquema, escritura atómica e
  importador, con 20 pruebas, validación exacta contra el proyecto real y CI en
  verde.
- SPEC-003 implementada y aceptada: geometría, tramos, tiempos, ASS y métricas
  de fuente, con 53 pruebas, 180 eventos reales y CI en verde.
- SPEC-004 implementada y aceptada: bitrates, estimación, presets y planes de
  vídeo y póster, con 62 pruebas y CI en verde. M2 cerrado.
- SPEC-005 implementada y aceptada: importación real, biblioteca de recientes y
  previsualización del encuadre, con 65 pruebas y CI en verde. M3 cerrado.
- SPEC-006 implementada y aceptada: exportación real con FFmpeg, ASS y fuente
  incluida, progreso, cancelación, póster y pestaña Exportar. MP4 de 640 × 854 y
  póster verificados desde la interfaz. M5 cerrado.
- SPEC-007 implementada y aceptada: descarga del modelo, transcripción local,
  editor de tramos, seis fuentes y subtítulos quemados. 3 tramos y 18 palabras
  desde voz real, edición, cancelación y exportación verificadas. M4 cerrado.
- SPEC-008 avanzada: FFmpeg y ffprobe estáticos LGPL en macOS, Windows x64/ARM64
  y Linux; el CI codifica H.264 con `libopenh264` en Windows y Linux.
- macOS firmado con Developer ID, notarizado, grapado y aceptado por Gatekeeper.
  Generados ZIP (25 MB) y DMG (28 MB) en `dist/`.

## Situación por área

| Área | Situación |
| --- | --- |
| Definición | Cerrada para arrancar; quedan decisiones menores en `PROJECT.md` |
| Dominio | Formatos, datos, geometría, subtítulos, ASS, exportación y transcripción; 68 pruebas en verde |
| Interfaz | Importar, Encuadrar, Subtítulos y Exportar operativas en macOS |
| Uso real | Importar, encuadrar, transcribir, editar subtítulos y exportar funciona en macOS |
| Entrega | FFmpeg estático incluido en macOS, Windows y Linux |
| Firma | macOS firmado, notarizado y grapado; Windows pendiente de certificado |
| Multimedia | Sin verificar los codificadores de Windows y Linux |
| Transcripción | Motor recomendado (`whisper-rs`), pendiente de confirmar |
| Infraestructura | Repositorio público con `main`; CI en verde y artefactos por plataforma |
| Compatibilidad | macOS 15 (Apple Silicon; universal en M6) y Windows x64/ARM64 decididos; Linux pendiente |

## Hitos y entregables

| Hito | Estado |
| --- | --- |
| M1 — Fundaciones multiplataforma | Completado el 2026-12-04 (SPEC-001 aceptada) |
| M2 — Núcleo y datos | Completado el 2026-12-04 (SPEC-002, SPEC-003 y SPEC-004) |
| M3 — Importar y encuadrar | Completado el 2026-12-04 (SPEC-005) |
| M4 — Subtítulos | Completado el 2026-12-04 (SPEC-007) |
| M5 — Exportación | Completado el 2026-12-04 (SPEC-006) |
| M6 — Distribución | En curso; FFmpeg incluido en las tres y macOS firmado/notarizado; pendiente firma Windows y hardware |

## Acciones y responsables

| Acción | Responsable | Estado |
| --- | --- | --- |
| Aprobar SPEC-001 y SPEC-002 | David | Hecho 2026-12-04 |
| Crear `espilber/captioner` (público) y subir el primer commit | David | Hecho 2026-12-04 |
| Instalar Rust y Node LTS de referencia | Por definir | Pendiente |
| Confirmar repositorio y CI | Por definir | Pendiente |
| Definir el fixture sintético del importador | Por definir | Pendiente |
| Preparar el binario universal de macOS (M6) | Por definir | Pendiente |
| Portar geometría de recorte y modelos de subtítulos | Por definir | Pendiente |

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
- [SPEC-001](specs/SPEC-001-fundaciones-tauri.md) — `aceptada`.
- [SPEC-002](specs/SPEC-002-formato-proyecto-importador.md) — `aceptada`.
- [SPEC-003](specs/SPEC-003-nucleo-geometria-subtitulos-ass.md) — `aceptada`.
- [SPEC-004](specs/SPEC-004-presets-planes-exportacion.md) — `aceptada`.
- [SPEC-005](specs/SPEC-005-importar-encuadrar-interfaz.md) — `aceptada`.
- [SPEC-006](specs/SPEC-006-exportacion-real.md) — `aceptada`.
- [SPEC-007](specs/SPEC-007-transcripcion-local.md) — `aceptada`.
- [SPEC-008](specs/SPEC-008-distribucion.md) — `en-desarrollo`.

## Próximos pasos

1. Firmar Windows con un certificado y publicar instaladores en GitHub o la web.
2. Probar los instaladores en hardware Windows y Linux.
3. Cerrar el binario universal de macOS y valorar reducir el tamaño de Linux.

## Historial resumido

- 2026-12-04: alta del proyecto, decisiones iniciales, `PROJECT.md`, decisiones,
  especificaciones de la fase 00 y primer estado.
- 2026-12-04: fijados macOS 15, Windows x64/ARM64 y macOS universal en M6
  (DEC-005).
- 2026-12-04: repositorio `espilber/captioner` público y CI con Actions
  (DEC-006).
- 2026-12-04: repositorio creado y `main` subido; GitHub CLI autenticado.
- 2026-12-04: esqueleto Tauri 2 + Svelte 5 compilado y verificado en macOS 15;
  CI en verde en macOS, Windows x64/ARM64 y Linux.
- 2026-12-04: SPEC-001 aceptada; M1 cerrado.
- 2026-12-04: SPEC-002 implementada, validada y aceptada con CI en verde.
- 2026-12-04: SPEC-003 aceptada; geometría, subtítulos y ASS cerrados con 53
  pruebas y CI en verde.
- 2026-12-04: SPEC-004 aceptada; M2 cerrado con 62 pruebas y CI en verde.
- 2026-12-04: SPEC-005 aceptada; M3 cerrado con 65 pruebas y CI en verde.
- 2026-12-04: SPEC-006 aceptada; M5 cerrado. Exportación real desde la interfaz,
  progreso y cancelación verificados, CI en verde.
- 2026-12-04: SPEC-007 aceptada; M4 cerrado. Transcripción, descarga, edición,
  cancelación y quemado verificados; CI en verde en las cuatro entradas.
- 2026-12-05: M6 iniciado. macOS autocontenido con FFmpeg/ffprobe, licencias,
  scripts de firma y exportación verificada sin FFmpeg en el PATH. CI en verde y
  bundle comprobado.
- 2026-12-06: FFmpeg estático en Windows/Linux; CI codifica H.264. macOS firmado,
  notarizado y grapado; ZIP y DMG generados.