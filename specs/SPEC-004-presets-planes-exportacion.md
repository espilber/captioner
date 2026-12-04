# SPEC-004 — Presets y planes de exportación

> Documento elaborado por Dos Cabezas y Media

## Estado

`aceptada`. Implementada y validada el 2026-12-04, con CI en verde en las
cuatro entradas.

## Problema y valor esperado

Con el encuadre y los subtítulos resueltos, falta el contrato con FFmpeg: qué
comando exacto produce cada formato, resolución y calidad, y qué presets de red
rellenan esos controles. Un error aquí produce archivos con otro tamaño, otro
bitrate o sin audio.

Valor esperado: comandos de exportación y póster deterministas, comparables con
la app Swift, antes de ejecutar FFmpeg desde la interfaz.

## Alcance y exclusiones

**Incluye:**

- Bitrates de vídeo, techo VBV, audio y estimación de tamaño por ancho y calidad.
- Presets de red social y su coincidencia con formato, ancho y calidad.
- `ExportPlan`: filtros de recorte y escala, perfil pequeño, audio AAC, quemado
  opcional de ASS y argumentos de progreso.
- `PosterPlan`: primer fotograma, recorte, escala, JPEG al 90 % y tamaño de salida.

**Excluye:**

- Ejecutar FFmpeg, leer su progreso, cancelar o recoger errores (M5).
- Escribir el ASS en la carpeta del proyecto y copiar fuentes (M5).
- Interfaz de Exportar y selector de presets.
- Firmas, notarización y distribución.

## Requisitos

- [x] **R1. Calidades.** Alta y Baja devuelven los bitrates aprobados por ancho:
  1080 → 2.500/1.750, 720 → 1.250/900 y 640 → 900/600 kb/s; techo VBV y audio
  según la tabla de la 0.2.0.
- [x] **R2. Estimación.** `ExportEstimate::bytes` usa vídeo + audio, duración y un
  3 % de margen; una duración no positiva devuelve 0.
- [x] **R3. Presets.** Los siete presets rellenan formato, ancho y calidad; la
  coincidencia exacta devuelve el preset y cualquier otra combinación, `None`.
- [x] **R4. Plan de vídeo.** Argumentos con `crop`, `scale` Lanczos, `setsar=1`,
  `h264_videotoolbox`, `yuv420p`, map de vídeo, bitrate, techo, `bufsize = 2 ×
  maxrate`, AAC o `-an`, `+faststart`, `-progress pipe:1` y destino final.
- [x] **R5. Perfil 640.** A 640 añade `-r 30`, H.264 Main 3.1 y audio a 44,1 kHz,
  manteniendo el bitrate de la calidad elegida y sin `libx264` ni `-crf`.
- [x] **R6. Subtítulos.** Si se pide quemar, añade `ass=<archivo>` y
  `fontsdir=<carpeta>` cuando hay carpeta de fuentes.
- [x] **R7. Póster.** Primer fotograma con el mismo recorte y escala, `-q:v 3`,
  `yuvj420p`, `-update 1` y salida JPEG al tamaño elegido.

## Restricciones y dependencias

- Paridad con `ExportPlan.swift` y `PosterPlan.swift` de la 0.2.0.
- El ancho de salida decide el bitrate; en 3:4 y 640 se mantiene 640 × 854.
- VideoToolbox es el codificador de macOS. Windows y Linux necesitan su propio
  codificador en una fase posterior; aquí el plan es explícito y no lo oculta.
- Las rutas se convierten a texto; en la ejecución real se pasarán como argumentos
  del proceso, no por shell.

## Casos límite

- Vídeo sin audio: se usa `-an` y no se añade AAC.
- Subtítulos sin `fontsdir`: solo `ass=archivo`.
- Cualquier combinación que no sea preset: `matching` devuelve `None`.
- Recorte impar: el plan usa el rectángulo par de `export_rect`.
- 640 en 3:4: salida 640 × 854 y `-ar 44100`.
- Rutas con espacios: no se parte el argumento; se pasa como una sola cadena.

## Criterios de aceptación

- [x] Las 62 pruebas del núcleo pasan, incluidas las 9 de exportación.
- [x] El filtro de un cuadrado 1080 es exactamente
  `crop=1080:1080:420:0,scale=1080:1080:flags=lanczos,setsar=1`.
- [x] Alta a 720 emite `1250k`, `1750k`, `3500k` y `160k`; Baja emite `900k`,
  `1250k`, `2500k` y `128k`.
- [x] 640 emite `main`, `3.1`, `30`, `44100` y no contiene `libx264` ni `-crf`.
- [x] El póster de 3:4 a 640 escala a 640 × 854 y usa `-q:v 3`.
- [x] El CI pasa en macOS 15, Windows x64/ARM64 y Linux.

## Plan de implementación

1. Añadir bitrates y estimación a `ExportQuality`.
2. Portar `SocialPreset` y su coincidencia.
3. Portar `ExportPlan` y `PosterPlan`.
4. Portar las pruebas de argumentos y el perfil pequeño.
5. Validar con formato, Clippy y CI.

## Evidencias y pruebas

Evidencia local del 2026-12-04:

- 62 pruebas en verde: 9 de exportación, 8 de geometría, 10 de ASS, 16 del
  formato de proyecto, 15 de subtítulos y 4 unitarias.
- Los filtros, bitrates, perfil de 640, audio y póster coinciden con los valores
  de referencia de la app Swift.
- `cargo fmt` y `cargo clippy --workspace --all-targets -- -D warnings` limpios.
- CI en verde: [ejecución 47342539307](https://github.com/espilber/captioner/actions/runs/47342539307),
  con las 62 pruebas en macOS 15, Windows x64, Windows ARM64 y Linux.

## Resultado de la validación

**Aceptada el 2026-12-04.** Los siete requisitos y los seis criterios están
verificados en local y en el CI. Los argumentos de FFmpeg coinciden con los de la
app Swift para las mismas entradas.

## Desviaciones y decisiones

- El plan sigue usando `h264_videotoolbox`, como la app Swift. El codificador de
  Windows y Linux se decidirá al ejecutar la exportación multiplataforma (M5), no
  se simula aquí.
- No se ejecuta FFmpeg en este bloque: la evidencia es el contrato de argumentos.