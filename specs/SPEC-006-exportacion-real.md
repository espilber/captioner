# SPEC-006 — Exportación real con FFmpeg

> Documento elaborado por Dos Cabezas y Media

## Estado

`en-validacion`. Implementada el 2026-12-04. La ejecución real, la ruta de la
shell y el CI están verificados; solo queda la prueba interactiva de la pestaña
Exportar, bloqueada por el cierre de sesión del Mac.

## Problema y valor esperado

La app ya encuadra, pero todavía no produce un archivo. Sin ejecutar FFmpeg no
hay producto entregable: los planes de exportación existen, pero nadie los lanza,
nadie ve el progreso y no se puede cancelar.

Valor esperado: exportar el MP4 y el póster desde la app, con progreso y
cancelación, y que el archivo resultante se pueda reproducir y compartir.

## Alcance y exclusiones

**Incluye:**

- Resolución de `ffmpeg` por entorno, rutas conocidas y `PATH`.
- Comando de exportación: guardar, sondear el vídeo, calcular el recorte, escribir
  el ASS, copiar la fuente y lanzar FFmpeg.
- Escritura a un temporal y renombrado al terminar; el MP4 parcial no se queda.
- Progreso por eventos, cancelación con muerte del proceso y aviso de error.
- Póster JPEG opcional al terminar el vídeo.
- Pestaña Exportar con preset, resolución, calidad, póster, progreso, cancelación
  y resultado.
- Pruebas de extremo a extremo con FFmpeg real, ignoradas en el CI.

**Excluye:**

- Firmar, notarizar o publicar.
- Verificar los codificadores de Windows y Linux en hardware real.
- Exportación por lotes o en cola.
- Subtítulos editables en la interfaz (M4): el ASS se genera, pero aún no hay
  tramos que editar.
- Progreso del póster más allá de un estado final.

## Requisitos

- [x] **R1. FFmpeg.** Se busca en `CAPTIONER_FFMPEG`, `~/.local/bin`,
  `/opt/homebrew/bin`, `/usr/local/bin` y el `PATH`.
- [x] **R2. Preparación.** El comando guarda el documento, sondea el vídeo, crea
  `export/`, calcula `CropGeometry` con el tamaño de salida y escribe `subs.ass`
  cuando hay tramos y los subtítulos están activados.
- [x] **R3. Fuentes.** Copia la fuente del proyecto a `export/fonts/`, calcula la
  escala tipográfica con `FontMetrics` y pasa `fontsdir` a libass.
- [x] **R4. Ejecución.** Lanza FFmpeg con el plan de la plataforma, en la carpeta
  `export/`, con salida y error capturados.
- [x] **R5. Temporal.** El MP4 se escribe como `.{stem}.part.mp4` y solo se
  renombra al terminar; un fallo o cancelación lo borra.
- [x] **R6. Progreso y cancelación.** Emite `export-progress` con porcentaje y
  segundos; cancelar mata el proceso y devuelve «exportación cancelada».
- [x] **R7. Póster.** Si está activo, genera el JPEG después del MP4; si falla,
  conserva el vídeo y devuelve un aviso.
- [x] **R8. Interfaz.** Pestaña Exportar con presets, 1080/720/640, Alta/Baja,
  póster, progreso, cancelar, resultado y «Mostrar en Finder».
- [x] **R9. Codificadores.** macOS usa VideoToolbox; Windows, Media Foundation;
  Linux, VAAPI. Los dos últimos quedan pendientes de verificar.

## Restricciones y dependencias

- Depende de SPEC-004 para los planes y de SPEC-005 para el proyecto y el vídeo.
- FFmpeg sigue siendo el del sistema; el empaquetado LGPL por plataforma es una
  dependencia de M6.
- El MP4 final mantiene el nombre del proyecto, el formato y el ancho.
- En macOS la app no tiene sandbox: FFmpeg puede escribir en la carpeta del
  proyecto.
- Los eventos de progreso se emiten desde una tarea bloqueante; no deben tocar la
  interfaz directamente.

## Casos límite

- Proyecto sin vídeo o vídeo desaparecido.
- FFmpeg ausente o sin el codificador esperado.
- Proyecto sin tramos: se exporta sin quemar subtítulos.
- Cancelación durante el vídeo: no queda MP4 parcial.
- Fallo del póster: el vídeo se conserva y se avisa.
- Dos exportaciones a la vez: la segunda se rechaza.
- Nombres con caracteres no válidos para el sistema de archivos.

## Criterios de aceptación

- [x] Las 67 pruebas pasan y la prueba ignorada de FFmpeg genera un MP4 real de
  640 × 854, H.264, con AAC, 5 s y póster.
- [x] La prueba ignorada de la shell exporta un proyecto completo, devuelve la
  ruta del MP4 y del póster y no deja archivos `.part.mp4`.
- [x] El ASS con `Hola mundo` se quema sin error y el MP4 conserva el audio.
- [ ] La pestaña Exportar completa una exportación con progreso, cancelación y
  resultado visible. El código compila y la ruta que invoca está probada, pero
  la sesión de macOS se bloqueó antes de la comprobación con clics.
- [x] El CI pasa en macOS 15, Windows x64/ARM64 y Linux
  ([ejecución 47366861995](https://github.com/espilber/captioner/actions/runs/47366861995)).

## Plan de implementación

1. Añadir el codificador explícito al plan de exportación.
2. Implementar el resolvedor de FFmpeg y el comando de exportación.
3. Escribir el ASS y copiar la fuente desde los recursos.
4. Añadir progreso, cancelación y póster.
5. Construir la pestaña Exportar y conectarla.
6. Probar con FFmpeg real y con la shell.
7. Ejecutar formato, Clippy, pruebas y CI.

## Evidencias y pruebas

Evidencia local del 2026-12-04:

- `cargo test --test ffmpeg_e2e -- --ignored`: genera un MP4 de 640 × 854,
  H.264, AAC, 5 s, con el ASS quemado y un póster JPEG.
- `cargo test -p captioner-desktop --lib -- --ignored`: exporta un proyecto
  completo desde la shell, devuelve vídeo y póster y no deja `.part.mp4`.
- Los recursos de la app incluyen `fonts/Anton-Regular.ttf` y su licencia.
- 67 pruebas en verde, Clippy y formato limpios.
- La interfaz de Exportar compila y está conectada al comando; la prueba con
  clics quedó pendiente por el bloqueo de la sesión.
- CI en verde: 67 pruebas y paquete en las cuatro entradas, con las pruebas
  ignoradas de FFmpeg fuera del CI por diseño.

## Resultado de la validación

Ejecución real y CI verificados. La aceptación queda condicionada únicamente a
la prueba interactiva de la pestaña Exportar.

## Desviaciones y decisiones

- El codificador se pasa explícitamente al plan: VideoToolbox en macOS,
  `h264_mf` en Windows y `h264_vaapi` en Linux. Los dos últimos no se han podido
  probar aquí y se confirmarán con el empaquetado multiplataforma.
- La sesión se bloqueó durante la prueba de la interfaz; no se simularon clics a
  ciegas. La lógica que ejecuta la exportación sí está cubierta por la prueba de
  la shell.