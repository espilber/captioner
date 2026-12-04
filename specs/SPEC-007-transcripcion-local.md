# SPEC-007 — Transcripción local y edición de subtítulos

> Documento elaborado por Dos Cabezas y Media

## Estado

`aceptada`. Implementada y validada el 2026-12-04, con ejecución real, descarga,
edición, quemado, cancelación y CI en verde.

## Problema y valor esperado

La app ya exporta, pero los subtítulos solo se podían crear a mano. La función
central de Captioner es transcribir el audio en local, repartir tiempos por
palabra y editarlos, para después quemarlos con la palabra activa en ámbar.

Valor esperado: transcribir un vídeo dentro de la app, corregir el texto y los
tiempos, elegir fuente y estilo, y exportar el MP4 con los subtítulos quemados.

## Alcance y exclusiones

**Incluye:**

- Estado y descarga del modelo con progreso.
- Extracción de audio mono a 16 kHz con FFmpeg.
- Transcripción con whisper-rs, idioma seleccionable y tiempos por palabra.
- Conversión de segmentos a tramos con `SubtitleBuilder` y guardado.
- Pestaña Subtítulos con progreso y cancelación.
- Edición de texto, inicio y fin; reparto y retiming de palabras; alta y borrado.
- Estilo: seis fuentes OFL, tamaño y margen.
- Exportación con ASS quemado y fuentes incluidas.

**Excluye:**

- Elegir o cambiar de modelo desde la interfaz.
- Traducir el audio a otro idioma.
- Previsualización de subtítulos sobre el vídeo con la palabra activa.
- Saltos de línea tipográficos medidos como en SwiftUI: se usa el ajuste de
  libass.
- Importar o exportar SRT/ASS.
- GPU en Windows y Linux.

## Requisitos

- [x] **R1. Modelo.** `model_status`, `download_model` y progreso; el archivo va a
  `app_data/models`, admite `CAPTIONER_WHISPER_MODEL` y `CAPTIONER_WHISPER_URL`.
- [x] **R2. Audio.** FFmpeg extrae `-vn -ac 1 -ar 16000` a WAV; se leen muestras
  enteras o float y se normalizan a `f32`.
- [x] **R3. Whisper.** whisper-rs con Metal en macOS, hilos según CPU, idioma,
  `token_timestamps`, sin contexto y sin traducción.
- [x] **R4. Tramos.** Los tokens se agrupan en palabras con sus tiempos; los
  segmentos pasan por `SubtitleBuilder` y se guardan como cues con UUID.
- [x] **R5. Interfaz.** Descarga con progreso, estado del modelo, idioma,
  transcribir, cancelar y errores legibles.
- [x] **R6. Edición.** Texto, inicio y fin; al cambiar el texto se reparten las
  palabras si no coinciden; al mover los tiempos se reajustan; alta y borrado.
- [x] **R7. Estilo.** Las seis fuentes incluidas, tamaño y margen guardados por
  proyecto; el ASS calibra cada fuente con `FontMetrics`.
- [x] **R8. Exportación.** El MP4 quema el ASS con `fontsdir`, un `Dialogue` por
  palabra y `WrapStyle: 0` para ajustar líneas largas.
- [x] **R9. Cancelación.** El callback de aborto usa un `Arc<AtomicBool>` y no
  bloquea ni cae la app.

## Restricciones y dependencias

- Depende de FFmpeg para extraer audio y de whisper-rs/whisper.cpp para el motor.
- whisper-rs necesita **CMake** en la máquina que compila; el CI lo tiene.
- Metal solo en macOS. Windows y Linux compilan CPU y quedan pendientes de
  probar en hardware.
- El modelo no se versiona: 574 MB.
- La app no está firmada; el modelo se guarda en datos de la app.

## Casos límite

- Modelo ausente o descarga incompleta.
- Vídeo sin audio o audio muy corto.
- Cancelación antes o durante la transcripción.
- Segmentos sin tiempos de token: se reparte el tiempo del segmento.
- Texto con acentos, `¿¡`, emoji y puntuación pegada.
- Cue con texto largo: libass ajusta en varias líneas.
- Cambiar de proyecto durante la transcripción.
- Modelo local de otro tamaño o cuantización.

## Criterios de aceptación

- [x] Descargar el modelo muestra progreso y deja el archivo en datos de la app.
- [x] Un vídeo de 8 s con voz española se transcribe en 3 tramos y 18 palabras
  con el modelo tiny de validación; el flujo produce cues y las guarda.
- [x] Editar el primer tramo a «Hola, mundo.» reparte las palabras y persiste en
  `captioner.json`.
- [x] Exportar con «Quemar subtítulos» genera `subs.ass` con 19 eventos, copia la
  fuente y produce un MP4 de 640 × 854 con la palabra activa en ámbar.
- [x] El fotograma exportado muestra el texto en dos líneas, dentro del encuadre.
- [x] El CI pasa en macOS 15, Windows x64/ARM64 y Linux
  ([ejecución 47417896975](https://github.com/espilber/captioner/actions/runs/47417896975)).
- [x] La cancelación se verifica con una prueba que activa el aborto al empezar:
  devuelve «transcripción cancelada», la app sigue viva y el proyecto no gana
  tramos.

## Plan de implementación

1. Añadir whisper-rs, hound y ureq; comprobar CMake.
2. Implementar estado y descarga del modelo con progreso.
3. Extraer audio, leer WAV y ejecutar Whisper con tokens.
4. Convertir tokens a palabras y segmentos a cues; guardar.
5. Construir la pestaña Subtítulos con descarga, progreso y editor.
6. Añadir estilo, fuentes y quemado en exportación.
7. Probar transcripción, edición, descarga y exportación reales.
8. Ejecutar formato, Clippy, pruebas y CI.

## Evidencias y pruebas

Evidencia local del 2026-12-04:

- Modelo tiny de 74 MB usado vía `CAPTIONER_WHISPER_MODEL`; Metal detectado.
- Voz sintética en español: 3 tramos, 18 palabras, guardados en el proyecto.
- Edición a «Hola, mundo.»: 2 palabras repartidas y JSON actualizado.
- Descarga desde la interfaz con `CAPTIONER_WHISPER_URL`: progreso de 9 MB a
  74 MB, estado «Listo» y botón habilitado.
- Exportación con ASS: 19 eventos, `Anton,92`, fuente copiada, MP4 640 × 854,
  H.264/AAC; fotograma con dos líneas y palabra activa ámbar.
- Diagnóstico y corrección de dos fallos: WAV PCM leído como float y el
  trampolín defectuoso de `set_abort_callback_safe` de whisper-rs 0.16.
- Prueba ignorada de cancelación: aborto inmediato, error «transcripción
  cancelada» y proyecto intacto.
- 68 pruebas en verde, Clippy y formato limpios.
- Pendiente: CI.

## Resultado de la validación

**Aceptada el 2026-12-04.** Los nueve requisitos y los siete criterios están
verificados en local y en el CI.

## Desviaciones y decisiones

- Modelo por defecto **large-v3-turbo q5_0** (574 MB) en lugar de Large v3
  completo: más rápido y cercano al peso del modelo CoreML original.
- `WrapStyle: 0` en lugar de saltos explícitos medidos: libass ajusta las líneas
  largas hasta portar la medición tipográfica. Los `\N` siguen funcionando.
- El callback de aborto seguro de whisper-rs 0.16 provoca un SIGSEGV; se usa el
  callback C con un puntero a `AtomicBool` y se libera al terminar.
- En la validación se usó el modelo tiny para no descargar 574 MB; la interfaz y
  el código usan el turbo por defecto.