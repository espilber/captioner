# The Captioner — migración multiplataforma

> Documento elaborado por Dos Cabezas y Media

Nombre de trabajo del proyecto: **captioner-rust**. Nombre comercial previsto:
**Captioner** (heredado de la app original). La carpeta conserva el nombre
técnico.

## Objetivo

Llevar The Captioner, hoy una app nativa de macOS en Swift 6 y SwiftUI
(versión 0.2.0), a una base de código única en Rust que funcione en macOS,
Windows y Linux, conservando el comportamiento y los resultados de la app
actual.

El proyecto no busca redefinir el producto: busca que la misma herramienta
—vídeo vertical o cuadrado, subtítulos con la palabra activa resaltada y
exportación MP4— deje de depender de macOS y de Swift.

Base decidida el 2026-12-04: **Rust + Tauri 2** (núcleo Rust puro y frontend web),
las **tres plataformas desde el primer hito** y un **formato de proyecto propio
con importador** de los `project.json` de la 0.2.0. El detalle está en
[docs/decisiones.md](docs/decisiones.md).

## Resultado esperado

Una app de escritorio instalable en las tres plataformas que permita:

- crear y reabrir proyectos autocontenidos por vídeo, con biblioteca de
  recientes y autoguardado;
- importar un vídeo local y encuadrarlo en los seis formatos (3:4, 4:5, 9:16,
  1:1, 4:3 y 16:9) con recorte, zoom y posición;
- transcribir el audio en local, con tiempos por palabra, idioma seleccionable
  y edición de tramos y tiempos;
- exportar MP4 H.264/AAC con subtítulos quemados opcionales y póster JPEG,
  con las resoluciones, calidades y presets de la 0.2.0;
- importar los `project.json` de la 0.2.0 a un formato propio versionado, sin
  pérdida de encuadre, subtítulos, fuente ni ajustes.

**Criterio de paridad.** Un paso de la migración se considera terminado cuando
reproduce el comportamiento y el resultado observable de la 0.2.0 —geometría,
textos, tiempos, formato de salida y parámetros de exportación—, no solo su
aspecto, y funciona en las plataformas y arquitecturas soportadas. La app Swift sigue siendo la
referencia mientras exista.

## Alcance inicial

Detalle en [docs/alcance-inicial.md](docs/alcance-inicial.md).

**Dentro:**

- Migración funcional completa de los cuatro pasos: Importar, Encuadrar,
  Subtítulos y Exportar.
- Proyectos autocontenidos, biblioteca de hasta 10 recientes y autoguardado.
- Transcripción local con tiempos por palabra y modelo descargable.
- Exportación con FFmpeg: recorte, escala, subtítulos ASS con libass, audio AAC,
  póster JPEG y progreso cancelable.
- Seis fuentes OFL incluidas y presets de red social.
- Empaquetado por plataforma, sin exigir Homebrew ni dependencias del sistema.

**Fuera:**

- Funciones que no existen en la 0.2.0 (multipista, efectos, publicación directa,
  traducción automática).
- Versión web o móvil.
- Nube, cuentas, sincronización o servidor.
- Importación de SRT/ASS o de fuentes externas.
- Volver a escribir el formato `project.json` de la app Swift: la migración es
  de ida, aunque el importador debe leerlo completo.

## Áreas implicadas

| Área | Responsabilidad | Estado |
| --- | --- | --- |
| Producto y UX | Flujos de los cuatro pasos, biblioteca, galería de fuentes, presets y textos | Por definir |
| Núcleo de dominio (Rust) | Geometría de recorte, cues y tiempos, ASS, proyectos, presets y validaciones; código puro y testeable | Por definir |
| Multimedia | FFmpeg, codificadores, libass, póster, progreso y cancelación | Por definir |
| Transcripción | Motor local, modelos, descarga, idioma y tokens | Por definir |
| Plataforma y empaquetado | Ventana, arrastrar y soltar, diálogos, rutas, firma y notarización por SO | Por definir |
| Calidad y paridad | Pruebas del núcleo, comparación de exportaciones y comprobación visual | Por definir |

No hay responsables asignados todavía; se registrarán cuando el proyecto lo
requiera.

## Restricciones y dependencias

- **Licencias.** El motor de vídeo debe seguir siendo distribuible: FFmpeg sin
  GPL y fuentes OFL. Cualquier codificador o librería GPL (por ejemplo
  `libx264`) queda fuera si la app se distribuye como binario cerrado.
- **Transcripción local.** Sin servicios en la nube; el modelo se descarga una
  vez y se guarda fuera del binario.
- **Autocontención.** FFmpeg viaja con la app en cada plataforma; no se depende
  de Homebrew, del PATH del usuario ni de códecs instalados.
- **Compatibilidad de datos.** El importador debe leer los `project.json`
  versión 1 de la 0.2.0 y conservar su significado. El formato nuevo se versiona
  desde la primera entrega y no se escribe el antiguo.
- **Sistemas soportados.** macOS 15 o posterior en Apple Silicon e Intel
  (universal desde M6); Windows x64 y ARM64; Linux por definir.
- **Repositorio y CI.** El código vive en `github.com/espilber/captioner`
  (público) y se compila con GitHub Actions en macOS 15, Windows x64/ARM64 y
  Linux.
- **Toolchain.** En este Mac no hay Rust instalado a fecha de hoy
  (`rustc`/`cargo` no están en el PATH); sí hay Node 26 y FFmpeg. Instalar
  Rust y preparar compilación en Windows y Linux es requisito previo al primer
  código.
- **Dependencias externas.** Builds de FFmpeg LGPL por plataforma, modelo de
  voz compatible con el motor elegido y, si se adopta, webview del sistema para
  la interfaz.

## Hitos generales

Propuesta sin fechas; se confirma al cerrar las decisiones pendientes.

| Hito | Resultado | Estado |
| --- | --- | --- |
| M1 — Fundaciones multiplataforma | Toolchain y CI en verde en macOS 15, Windows x64/ARM64 y Linux; shell Tauri vacío; formato e importador definidos | Completado 2026-12-04 |
| M2 — Núcleo y datos | Geometría, cues, tiempos, ASS, proyectos y presets portados y probados; esquema nuevo, importador de `project.json` v1, fixture sintético y validación con un proyecto real | Pendiente |
| M3 — Importar y encuadrar | Apertura de vídeo, metadatos, copia al proyecto, previsualización y encuadre en los seis formatos, en las plataformas y arquitecturas soportadas | Pendiente |
| M4 — Subtítulos | Transcripción local, inspector, tiempos, fuentes y resaltado | Pendiente |
| M5 — Exportación | MP4 con las tablas de la 0.2.0, progreso, cancelación y póster, por plataforma | Pendiente |
| M6 — Distribución | Binario universal de macOS (Apple Silicon + Intel), empaquetado, firma y notarización donde aplique; paridad verificada en macOS 15, Windows x64/ARM64 y Linux | Pendiente |

## Criterios generales de aceptación

- Un proyecto creado en la 0.2.0 se importa sin pérdida de encuadre, subtítulos,
  fuente ni ajustes de exportación, y el proyecto nuevo conserva ese estado.
- El formato propio lleva versión y rechaza o migra versiones desconocidas.
- La geometría de recorte coincide con `CropGeometry` para las mismas entradas
  (fuente, lienzo, zoom y centro).
- El ASS generado coincide en texto, tiempos, saltos de línea, color de palabra
  activa y métricas de fuente con el de la app Swift.
- Las exportaciones tienen la resolución, duración, códec, perfil, bitrate y
  audio esperados para cada formato y calidad.
- La app funciona sin conexión salvo la primera descarga del modelo.
- En cada plataforma soportada, la app se instala y se ejecuta sin dependencias
  externas: macOS 15 o posterior, Windows x64 y Windows ARM64 y Linux.
- La app no usa APIs exclusivas de macOS 26; su suelo de pruebas es macOS 15.
- El paquete de macOS es universal (Apple Silicon + Intel) en la entrega de M6.

## Decisiones tomadas

- **DEC-001** — Núcleo en Rust y escritorio con Tauri 2.
- **DEC-002** — Las tres plataformas desde el inicio.
- **DEC-003** — Formato propio de proyecto con importador del v1.
- **DEC-004** — Frontend Svelte 5 con Vite y TypeScript.
- **DEC-005** — macOS 15 Sequoia y Windows en x64 y ARM64.
- **DEC-006** — Repositorio en GitHub y CI con GitHub Actions.
- **DEC-007** — Transcripción local con whisper-rs y modelo turbo.

Detalle y consecuencias en [docs/decisiones.md](docs/decisiones.md).

## Decisiones pendientes

Las recomendaciones son propuestas de trabajo, **no decisiones tomadas**. Al
confirmarse pasarán a `docs/decisiones.md` con su identificador `DEC-xxx`.

| Decisión | Recomendación | Motivo |
| --- | --- | --- |
| Motor de transcripción | `whisper-rs` (whisper.cpp) con modelo Large v3 en GGML; cuantización y tamaño a medir | Es la vía local y multiplataforma más directa; WhisperKit es solo Apple |
| Empaquetado de FFmpeg | Binario estático LGPL por plataforma, incluido y firmado con la app | Mantiene la autocontención y evita GPL |
| Codificador de vídeo por plataforma | VideoToolbox en macOS; Media Foundation en Windows y VAAPI en Linux, con alternativa por verificar | No hay un equivalente único; hay que comprobar calidad, disponibilidad y licencia de cada uno |
| Estrategia de migración | Portar módulo a módulo con pruebas de paridad, reutilizando los casos de `CaptionerKit` | Permite validar contra la 0.2.0 sin esperar a una reescritura completa |
| Distribución y firma | Sin firmar al principio; Developer ID y notarización en macOS, firma en Windows y paquete en Linux al publicar | No condiciona el desarrollo, pero sí la entrega a terceros |
| Linux | Definir distribución y arquitecturas | macOS 15, Mac universal en M6 y Windows x64/ARM64 ya están decididos (DEC-005); solo queda Linux |
| Identidad visual de la interfaz nueva | Mantener el acento ámbar `#FFC857` y la estructura de cuatro pasos; definir el resto al reescribir la UI | Hay paridad de flujo, no de aspecto; conviene decidir qué se conserva antes de maquetar |

## Próximo hito

M1 — Fundaciones multiplataforma, definido en
[SPEC-001](specs/SPEC-001-fundaciones-tauri.md) y
[SPEC-002](specs/SPEC-002-formato-proyecto-importador.md) (ambas en `borrador`).
En corto:

1. Aprobar las dos especificaciones.
2. Instalar Rust (`rustup`); Node 26 ya está disponible.
3. Crear el workspace, la app Tauri 2 y el frontend Svelte 5.
4. Montar la CI de macOS, Windows y Linux y verificar el paquete en las tres.
5. Implementar `captioner.json` y el importador con el proyecto real como
   validación.

## Documentación

- [Estado del proyecto](STATUS.md)
- [Alcance inicial](docs/alcance-inicial.md)
- [Decisiones](docs/decisiones.md)
- [FASE-00 — Fundaciones](fases/FASE-00.md)
- [SPEC-001 — Fundaciones Tauri 2](specs/SPEC-001-fundaciones-tauri.md)
- [SPEC-002 — Formato e importador](specs/SPEC-002-formato-proyecto-importador.md)
- [SPEC-003 — Geometría, subtítulos y ASS](specs/SPEC-003-nucleo-geometria-subtitulos-ass.md)
- [SPEC-004 — Presets y planes de exportación](specs/SPEC-004-presets-planes-exportacion.md)
- [SPEC-005 — Importar y encuadrar en la interfaz](specs/SPEC-005-importar-encuadrar-interfaz.md)
- [SPEC-006 — Exportación real con FFmpeg](specs/SPEC-006-exportacion-real.md)
- [SPEC-007 — Transcripción local y edición de subtítulos](specs/SPEC-007-transcripcion-local.md)
- [SPEC-008 — Distribución multiplataforma](specs/SPEC-008-distribucion.md)
- [Distribución por plataforma](docs/distribucion.md)
- App original: [`../the-captioner`](../the-captioner)
  - [Decisiones de la 0.2.0](../the-captioner/docs/decisiones.md)
  - [Fase evolutiva](../the-captioner/docs/fase-evolucion.md)
  - [Historias de usuario](../the-captioner/docs/STORIES.md)
