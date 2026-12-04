# SPEC-005 — Importar y encuadrar en la interfaz

> Documento elaborado por Dos Cabezas y Media

## Estado

`aceptada`. Implementada y validada el 2026-12-04, con CI en verde en las
cuatro entradas.

## Problema y valor esperado

El núcleo ya sabe recortar, subtitular y exportar, pero la app todavía no abría un
vídeo ni enseñaba el encuadre. Sin este bloque no hay producto usable: el usuario
no puede crear un proyecto ni ver qué parte del vídeo saldrá.

Valor esperado: importar un vídeo desde la app, crear su proyecto, ver los
metadatos y ajustar el encuadre con el ratón y el teclado.

## Alcance y exclusiones

**Incluye:**

- Comandos de proyecto: leer metadatos, crear, abrir, guardar, listar y quitar
  recientes.
- Creación de la carpeta del proyecto en `~/Videos/Captioner`, copia del vídeo,
  nombre saneado y carpeta única.
- Biblioteca de hasta 10 proyectos recientes, persistente y no destructiva.
- Shell de la app: barra lateral, pestañas, estado vacío y estado de guardado.
- Previsualización del encuadre en los seis formatos, con zoom, arrastre,
  flechas, centrado y reproducción.
- Autoguardado del encuadre y reapertura del proyecto.

**Excluye:**

- Pestañas de Subtítulos y Exportar (siguientes fases).
- Reemplazar el vídeo de un proyecto existente.
- Arrastrar y soltar archivos sobre la ventana.
- Progreso de copia o de importación.
- Miniaturas en la biblioteca y orden manual.
- Transcripción, FFmpeg en ejecución y firma.

## Requisitos

- [x] **R1. Comandos.** `probe_video`, `create_project`, `open_project`,
  `save_project`, `list_recent` y `remove_recent` funcionan desde la interfaz y
  devuelven errores legibles.
- [x] **R2. Carpeta.** El proyecto se crea en `~/Videos/Captioner`, como la app
  original. El nombre sale del archivo, se sanean `/\\:*?"<>|`, se limita a 80
  caracteres y se añade un sufijo numérico si la carpeta existe.
- [x] **R3. Copia.** El vídeo se copia dentro del proyecto con su nombre original;
  el `project.json` de la app Swift no se toca y el proyecto nuevo escribe
  `captioner.json`.
- [x] **R4. Metadatos.** `ffprobe` devuelve ancho, alto, duración, fps, códec y
  presencia de audio. Se busca en `CAPTIONER_FFPROBE`, `~/.local/bin`,
  `/opt/homebrew/bin`, `/usr/local/bin` y el `PATH`.
- [x] **R5. Recientes.** La lista guarda hasta 10 entradas con carpeta, nombre y
  fecha de apertura. Quitar una entrada no borra la carpeta.
- [x] **R6. Shell.** Barra lateral con marca, Nuevo proyecto y biblioteca;
  pestañas superiores; estado vacío con la acción de importar; nombre del
  proyecto y estado de guardado en la cabecera.
- [x] **R7. Encuadre.** La previsualización usa la misma geometría que el núcleo:
  seis formatos, zoom 1–4, arrastre con puntero, flechas (10 px; 40 con Mayús),
  centrado y reproducción con tiempo actual.
- [x] **R8. Guardado.** Cambiar formato, zoom o centro guarda el documento con
  retardo; abrir el proyecto restaura el encuadre y el último paso.
- [x] **R9. Seguridad.** El diálogo de archivos usa el permiso
  `dialog:default`; el vídeo se sirve por el protocolo de assets habilitado.

## Restricciones y dependencias

- Depende de SPEC-002, SPEC-003 y SPEC-004.
- `ffprobe` no viaja todavía dentro del bundle: se usa el del sistema con el
  resolvedor. En M5 se empaqueta con FFmpeg.
- El asset protocol se habilita con ámbito amplio para desarrollo; se acotará al
  empaquetar.
- La app no está firmada; el diálogo del sistema y el acceso a archivos
  funcionan sin sandbox.
- El frontend usa Svelte 5 con runas y TypeScript.

## Casos límite

- Nombre de vídeo con caracteres prohibidos o vacío.
- Carpeta ya existente: se crea «Nombre 2».
- Vídeo sin audio o sin pista de vídeo.
- `ffprobe` ausente: error legible al importar.
- Proyecto cuya carpeta o vídeo desapareció: se abre con aviso y sin metadatos.
- Cambios rápidos de zoom o arrastre: el autoguardado se agrupa.
- Ruta con espacios o acentos.
- Ventana pequeña: el lienzo y el inspector se adaptan.

## Criterios de aceptación

- [x] Importar un MP4 desde el diálogo crea
  `~/Videos/Captioner/<nombre>/` con el vídeo copiado y `captioner.json`.
- [x] El vídeo de prueba de 1280 × 720, 5 s, 30 fps, H.264 y audio muestra esos
  metadatos en el inspector.
- [x] Cambiar a 1:1 y mover el encuadre queda guardado; al reabrir se mantiene.
- [x] Los seis formatos se dibujan con su proporción y el recorte coincide con
  `CropGeometry`.
- [x] La lista de recientes muestra el proyecto y quitarlo no borra la carpeta.
- [x] Las 65 pruebas pasan (62 del núcleo y 3 del backend) y el CI queda en verde
  en macOS 15, Windows x64/ARM64 y Linux.

## Plan de implementación

1. Comandos de proyecto y metadatos en la shell Tauri.
2. Biblioteca de recientes en la configuración de la app.
3. Shell, barra lateral, pestañas y estado vacío.
4. Vista de importar con diálogo del sistema.
5. Vista de encuadre con lienzo, formatos, zoom, arrastre y centrado.
6. Autoguardado y reapertura.
7. Pruebas del backend, formato, Clippy y CI.

## Evidencias y pruebas

Evidencia local del 2026-12-04:

- Importación real desde el diálogo: creó `captioner-demo`, copió el MP4 y
  escribió `captioner.json` con 3:4, zoom 1 y centro 0,5.
- El inspector mostró 1280 × 720, 5 s, 30 fps, H.264 y audio.
- Cambiar a 1:1 actualizó el documento en disco; el autoguardado cambió
  `updatedAt`.
- La biblioteca mostró los dos proyectos y la app arranca con el estado vacío
  tras limpiar las pruebas.
- 65 pruebas en verde (62 del núcleo y 3 del backend); Clippy y formato limpios.
- Se corrigió la carpeta por defecto: Tauri resolvía `~/Movies` y la paridad con
  la app original exige `~/Videos/Captioner`.
- CI en verde: [ejecución 47361696434](https://github.com/espilber/captioner/actions/runs/47361696434),
  con las 65 pruebas y el paquete en macOS 15, Windows x64/ARM64 y Linux.

## Resultado de la validación

**Aceptada el 2026-12-04.** Los nueve requisitos y los seis criterios están
verificados en local y en el CI. Queda la excepción conocida: la ventana se lanzó
en macOS; Windows y Linux se validan por empaquetado hasta probar el instalador
en hardware real.

## Desviaciones y decisiones

- La importación no muestra progreso de copia todavía; el vídeo se copia de forma
  síncrona dentro de una tarea bloqueante y la interfaz muestra «Preparando…».
- El encuadre se calcula también en TypeScript para mover el vídeo sin ida y
  vuelta al backend. La fuente de verdad sigue siendo `CropGeometry` en Rust y
  las pruebas cubren sus valores.
- El proyecto nuevo empieza en 3:4 con Anton, como los valores por defecto del
  formato aprobado.