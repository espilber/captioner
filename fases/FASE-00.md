# FASE-00 — Fundaciones multiplataforma

> Documento elaborado por Dos Cabezas y Media

## Estado

Fase en curso. Iniciada el 2026-12-04. M1–M5 cerrados; M6 en validación
final con la release `v0.1.0-m6` publicada.

## Especificaciones incluidas

- SPEC-001 — Fundaciones multiplataforma con Tauri 2
- SPEC-002 — Formato de proyecto e importador del `project.json` v1
- SPEC-003 — Geometría, subtítulos y ASS
- SPEC-004 — Presets y planes de exportación
- SPEC-005 — Importar y encuadrar en la interfaz
- SPEC-006 — Exportación real con FFmpeg
- SPEC-007 — Transcripción local y edición de subtítulos
- SPEC-008 — Distribución multiplataforma

## Registro de trabajos

- 2026-12-04 SPEC-001: aprobada e iniciado el desarrollo del workspace, la shell
  Tauri 2 y el workflow de CI.
- 2026-12-04 SPEC-002: aprobada e iniciada. Implementados los tipos del dominio,
  el esquema `captioner.json`, la escritura atómica y el importador del v1, con
  20 pruebas. Validación local con el proyecto real correcta.
- 2026-12-04 SPEC-003: iniciada e implementada. Portadas la geometría de
  recorte, la construcción de tramos, los tiempos, el generador ASS y las
  métricas de fuente, con Anton incluida. 53 pruebas en local; pendiente el CI.
- 2026-12-04 SPEC-003: completada. Objetivo: núcleo de encuadre y subtítulos.
  Trabajo realizado: geometría, modelos y ajuste de tiempos, timecode, ASS con
  palabra activa, métricas OpenType y Anton. 53 pruebas y 180 eventos ASS desde
  el proyecto real; CI en verde.
- 2026-12-04 SPEC-004: iniciada e implementada. Portados los bitrates, la
  estimación, los siete presets y los planes de vídeo y póster para FFmpeg. 62
  pruebas en local; pendiente el CI.
- 2026-12-04 SPEC-005: iniciada e implementada. Comandos de proyecto y
  metadatos, biblioteca de recientes, shell con barra lateral y pestañas,
  importación desde el diálogo y previsualización del encuadre. 65 pruebas en
  local; pendiente el CI.
- 2026-12-04 SPEC-006: iniciada e implementada. Comando de exportación con
  FFmpeg, ASS y fuentes, progreso, cancelación, póster y pestaña Exportar.
  Ejecución real, prueba de la shell y CI en verde; pendiente solo la prueba
  interactiva de la pestaña.
- 2026-12-04 SPEC-006: completada. Objetivo: exportar MP4 y póster desde la app.
  Trabajo realizado: ejecución de FFmpeg con ASS y fuente, progreso, cancelación,
  póster y pestaña Exportar. Exportación real de 640 × 854 verificada, progreso y
  cancelación probados, CI en verde.
- 2026-12-04 SPEC-007: iniciada e implementada. Motor whisper-rs con Metal,
  descarga del modelo, extracción de audio, transcripción con tiempos por
  palabra, editor de tramos, seis fuentes y quemado ASS. 68 pruebas en local;
  pendiente el CI.
- 2026-12-04 SPEC-007: completada. Objetivo: transcribir y editar subtítulos.
  Trabajo realizado: whisper-rs con Metal, descarga del modelo, extracción de
  audio, cues con tiempos por palabra, editor, seis fuentes, ASS y quemado.
  68 pruebas, cancelación verificada y CI en verde.
- 2026-12-04 SPEC-005: completada. Objetivo: importar y encuadrar desde la app.
  Trabajo realizado: comandos de proyecto, metadatos con ffprobe, biblioteca de
  recientes, shell, importación real y previsualización con seis formatos, zoom
  y arrastre. 65 pruebas y CI en verde.
- 2026-12-04 SPEC-004: completada. Objetivo: contrato de exportación con FFmpeg.
  Trabajo realizado: bitrates Alta/Baja, estimación de tamaño, siete presets,
  plan de vídeo con perfil 640 y plan de póster. 62 pruebas y CI en verde.
- 2026-12-04 SPEC-002: completada. Objetivo: formato propio e importador del v1.
  Trabajo realizado: tipos y validación, lectura y escritura atómica, importador
  con avisos, fixture sintético y 20 pruebas. Validación exacta con 29 tramos y
  180 palabras; CI en verde en las cuatro entradas.
- 2026-12-04 SPEC-001: creado el workspace con `captioner-core`, la shell Tauri 2
  y el frontend Svelte 5. Añadido el workflow de CI y verificado el paquete y la
  ventana en macOS 15.
- 2026-12-04 SPEC-001: completada. Objetivo: base multiplataforma compilable.
  Trabajo realizado: workspace, shell Tauri 2, frontend Svelte 5, icono, workflow
  de CI y paquetes para macOS arm64, Windows x64/ARM64 y Linux x64. CI en verde;
  la ventana solo se lanzó en macOS y queda comprobarla en el resto al probar el
  paso Importar.
- 2026-12-05 SPEC-008: iniciada. macOS incluye FFmpeg 9.0 y ffprobe LGPL en
  recursos, los prefiere al arrancar y exporta con PATH=/usr/bin:/bin. Añadidos
  licencias, scripts de firma/notarización y documento de distribución. Windows y
  Linux siguen con FFmpeg del sistema; pendientes empaquetado, codificadores,
  firma e instaladores.

- 2026-12-05 SPEC-008: macOS verificado en el CI. Bundle de 60 MB con ffmpeg y
  ffprobe arm64 mínimo 15, licencias y comprobación de binarios; artefacto de
  52,4 MB. CI en verde en las cuatro entradas. Quedan Windows, Linux, firma real
  e instaladores.

- 2026-12-06 SPEC-008: FFmpeg estático en Windows x64/ARM64 y Linux, con smoke de
  libopenh264 en el CI. macOS firmado con Developer ID, notarizado y grapado;
  ZIP y DMG generados. Pendientes firma de Windows e instaladores en hardware.
- 2026-12-06 SPEC-008: generados los instaladores NSIS de Windows x64/ARM64 y
  publicada la release `v0.1.0-m6` con macOS firmado y Windows sin firmar, más
  `SHA256SUMS.txt`. Linux queda empaquetado, pendiente de prueba y publicación.
  SPEC-008 pasa a `en-validacion`.

- 2026-12-09 SPEC-008 / 0.1.1: corregida la pestaña de Subtítulos. La
  previsualización usa el recorte del proyecto, la fuente y el tamaño elegidos, y
  resalta la palabra activa; controles propios. macOS firmado, notarizado y
  grapado; Windows sin firmar. Release v0.1.1 publicada.

- 2026-12-09 0.1.2: previsualización de Subtítulos más grande, lista de tramos
  reducida y botón de reproducción con icono triángulo/pausa. macOS firmado,
  notarizado y grapado; Windows sin firmar. Release v0.1.2 publicada.
