# SPEC-003 — Geometría, subtítulos y ASS

> Documento elaborado por Dos Cabezas y Media

## Estado

`aceptada`. Implementada y validada el 2026-12-04, con CI en verde en las
cuatro entradas.

## Problema y valor esperado

La migración necesita el núcleo que decide qué parte del vídeo se ve y cómo se
ven los subtítulos. Sin él no se puede previsualizar el encuadre ni exportar un
MP4 con la palabra activa resaltada. La app Swift ya tiene este comportamiento
validado; aquí se porta con los mismos casos y resultados.

Valor esperado: geometría y subtítulos independientes de la interfaz, probados
sin Tauri y comparables con `CaptionerKit`.

## Alcance y exclusiones

**Incluye:**

- `CropGeometry`: zoom, centro, arrastre, límites, rectángulo de exportación.
- Modelos de subtítulos y `SubtitleBuilder`: segmentos a tramos, pausas, fin de
  frase, límite de longitud, fusión y solapes.
- `SubtitleTiming`: reparto por longitud, retiming, coincidencia de texto y
  palabra activa.
- `Timecode`: formatos corto, preciso y editable, y parseo.
- `AssBuilder`: un evento por palabra, palabra activa, saltos explícitos,
  recorte de solapes, escape y tiempos ASS.
- `FontMetrics`: lectura de métricas OpenType y parche para libass.
- Fuente Anton incluida con su licencia OFL para calibrar las pruebas.

**Excluye:**

- Plan de exportación de FFmpeg, póster y codificadores (M5).
- Las otras cinco fuentes (M4).
- Interfaz, previsualización y transcripción.
- Cambios en el formato de proyecto: ya cerrado en SPEC-002.

## Requisitos

- [x] **R1. Geometría.** `CropGeometry` reproduce `CaptionerKit`: tamaños mínimos
  de 1, zoom entre 1 y 4, centro limitado para no dejar bordes, arrastre en
  puntos de lienzo, `crop_rect`, `display_size`, `video_offset` y
  `export_rect` con píxeles pares dentro del original.
- [x] **R2. Formato de salida.** `VideoFormat` conserva proporciones y tamaños,
  incluido 3:4 a 640 → 854 y 16:9 a 720 → 404.
- [x] **R3. Tramos.** `SubtitleBuilder` corta por pausa (> 0,65 s), fin de frase,
  duración (> 7 s) y longitud (> 84 caracteres), fusiona tramos contiguos
  (≤ 0,35 s) sin cruzar frases y elimina solapes.
- [x] **R4. Tiempos.** `SubtitleTiming` reparte por longitud de palabra,
  reajusta al mover un tramo, conserva los tiempos si el texto coincide y
  devuelve la palabra activa, incluida la más cercana en un hueco.
- [x] **R5. Timecode.** Formatea y parsea `2.5`, `0:02.10`, `1:02:03.45` y
  `2,5`, rechazando valores vacíos, negativos o no finitos.
- [x] **R6. ASS.** El documento usa `PlayRes` de 1080, calcula tamaño y margen
  sobre el alto real, escribe un `Dialogue` por palabra, corta cada tramo en el
  inicio del siguiente, no solapa eventos y resalta la palabra activa con
  `\1c`; los saltos `\N` son explícitos y el texto se escapa.
- [x] **R7. Fuentes.** `FontMetrics` lee `head` y `OS/2`, calcula `typo_scale` y
  `win_scale`, y genera una copia con las métricas `win` igualadas a las
  tipográficas. Anton está incluida con su licencia.

## Restricciones y dependencias

- Paridad con la app Swift 0.2.0: mismos valores y mismos textos de ASS.
- El ASS se calcula siempre sobre 1080; libass lo escala a 720 y 640.
- Las fuentes son OFL y se incluyen con su licencia; no se usan las del sistema.
- El conteo de caracteres es por grafemas, no por bytes ni por escalares, para
  que acentos y emoji no cambien los cortes.
- La geometría usa `f64`; las pruebas admiten 1e-9 por las divisiones.

## Casos límite

- Origen horizontal en lienzo vertical y al contrario.
- Zoom fuera de rango y centro pegado a las esquinas.
- Origen de tamaño impar: el recorte de exportación debe ser par y caber.
- Segmentos solapados y palabras con duración mínima.
- Texto con acentos, `¿¡`, emoji y puntuación pegada.
- Tramos sin palabras: el tiempo se reparte por longitud.
- Saltos de línea explícitos y varias palabras en la misma línea.
- Fuente sin métricas tipográficas: se usa `win_scale`.
- Fuente con tablas `head` u `OS/2` truncadas: `FontMetrics` devuelve `None`.

## Criterios de aceptación

- [x] Las 53 pruebas del núcleo pasan: geometría, subtítulos, tiempo, ASS,
  formato y métricas.
- [x] Anton da `typo_scale` ≈ 1,5054 y `win_scale` ≈ 1,7334; el parche iguala
  ambas y el ASS de 3:4 sube de 61 a 92 con la escala tipográfica.
- [x] El proyecto real genera 180 eventos `Dialogue`, uno por palabra, con
  cabecera 1080 × 1080 para 1:1.
- [x] El ASS conserva los acentos y el resaltado ámbar `#FFC857` en formato
  `&H57C8FF`.
- [x] El CI pasa en macOS 15, Windows x64/ARM64 y Linux.

## Plan de implementación

1. Portar `CropGeometry` y sus pruebas.
2. Portar modelos, `SubtitleBuilder`, `SubtitleTiming` y `Timecode`.
3. Portar `AssBuilder` y `FontMetrics`.
4. Añadir Anton y su licencia como recurso de pruebas.
5. Generar el ASS de un proyecto real y comprobar el número de eventos.
6. Ejecutar formato, Clippy y pruebas; validar en el CI.

## Evidencias y pruebas

Evidencia local del 2026-12-04:

- 53 pruebas en verde: 4 unitarias de formatos, 8 de geometría, 10 de ASS, 16
  del formato de proyecto y 15 de subtítulos y tiempos.
- `cargo fmt` y `cargo clippy --workspace --all-targets -- -D warnings` limpios.
- Anton: `typo_scale` ≈ 1,5054 y `win_scale` ≈ 1,7334; parche verificado.
- Proyecto real: 180 eventos `Dialogue`, 194 líneas de ASS, `PlayResX/Y` de
  1080 y fuente Carter One con su escala propia.
- CI en verde: [ejecución 47325158912](https://github.com/espilber/captioner/actions/runs/47325158912),
  con las 53 pruebas en macOS 15, Windows x64, Windows ARM64 y Linux.

## Resultado de la validación

**Aceptada el 2026-12-04.** Los siete requisitos y los cinco criterios están
verificados en local y en el CI. La geometría, los tramos y el ASS coinciden con
los valores de referencia de la app Swift.

## Desviaciones y decisiones

- Solo se incluye Anton en este bloque; las otras cinco fuentes se añaden con la
  galería (M4).
- Las pruebas de geometría comparan con tolerancia 1e-9 en lugar de igualdad
  exacta de bits, porque el resultado depende de divisiones en coma flotante.