# Estado del proyecto

> Documento elaborado por Dos Cabezas y Media

## Resumen ejecutivo

La app ya cubre el flujo completo salvo la distribución: importa, encuadra,
transcribe en local con Whisper, permite editar los tramos y el estilo, y exporta
MP4 con los subtítulos quemados y la palabra activa en ámbar. La descarga del
modelo, la transcripción, la edición, el quemado y el CI de las fases anteriores
están verificados.

## Estado general

**Verde.** M1 está cerrado: la base compila y empaqueta en macOS 15, Windows
x64/ARM64 y Linux, con CI en verde y artefactos descargables. Los riesgos de
codificadores y transcripción siguen abiertos, pero no bloquean el siguiente
paso: el formato de proyecto y el importador (SPEC-002).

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
- SPEC-007 implementada: descarga del modelo, transcripción local con whisper-rs,
  editor de tramos, seis fuentes y subtítulos quemados. 3 tramos y 18 palabras
  desde voz real, edición y exportación verificadas.

## Situación por área

| Área | Situación |
| --- | --- |
| Definición | Cerrada para arrancar; quedan decisiones menores en `PROJECT.md` |
| Dominio | Formatos, datos, geometría, subtítulos, ASS y planes de exportación; 62 pruebas en verde |
| Interfaz | Barra lateral, pestañas, importar y encuadrar con vídeo real; Subtítulos y Exportar deshabilitadas |
| Uso real | Importar, encuadrar, transcribir, editar subtítulos y exportar funciona en macOS |
| Entrega | Paquetes para macOS arm64, Windows x64/ARM64 y Linux x64 desde el CI |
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
| M4 — Subtítulos | En curso; transcripción, descarga y edición implementadas, pendiente el CI de SPEC-007 |
| M5 — Exportación | Completado el 2026-12-04 (SPEC-006) |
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
- [SPEC-007](specs/SPEC-007-transcripcion-local.md) — `en-validacion`.

## Próximos pasos

1. Confirmar el CI de SPEC-007 y cerrar M4.
2. Empaquetar FFmpeg y el modelo, y preparar la distribución (M6).
3. Verificar los codificadores de Windows y Linux en hardware real.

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
- 2026-12-04: SPEC-007 implementada; transcripción, descarga, edición y quemado
  verificados. Pendiente CI y prueba interactiva de cancelación.