# Decisiones

> Documento elaborado por Dos Cabezas y Media

Identificadores estables. Las decisiones de la app original se citan como
`original-DEC-xxx` y viven en
[`../../the-captioner/docs/decisiones.md`](../../the-captioner/docs/decisiones.md).

## DEC-001 — Núcleo en Rust y escritorio con Tauri 2

**Decidido el 2026-12-04.**

La migración se hace en **Rust**. El dominio —geometría, subtítulos, tiempos,
proyectos, presets y planes de exportación— vive en un crate Rust sin interfaz,
testeable con `cargo test`. La app de escritorio usa **Tauri 2** con un frontend
web y el webview del sistema. FFmpeg y la transcripción se ejecutan desde Rust.

**Por qué.** El webview reproduce vídeo de forma nativa y acelerada en las tres
plataformas; reimplementar un reproductor con FFmpeg a textura habría sido el
mayor coste técnico de la migración. Tauri aporta ventana, diálogos, arrastrar y
soltar, empaquetado y actualizaciones con un binario pequeño, y deja el núcleo
en Rust puro para conservar las pruebas de `CaptionerKit`.

**Consecuencia.**

- La interfaz se reescribe: no habrá paridad visual con SwiftUI, solo de flujo y
  resultado. El frontend se concreta en DEC-004.
- La frontera Rust↔web (comandos Tauri, eventos de progreso) debe diseñarse para
  que el dominio no dependa de Tauri.
- El tamaño y el comportamiento dependen del webview de cada sistema; hay que
  fijar versiones mínimas.
- La previsualización usa el vídeo original o el del proyecto; el recorte se
  dibuja con CSS sobre el lienzo, no con un decodificador propio.

## DEC-002 — Las tres plataformas desde el inicio

**Decidido el 2026-12-04.**

macOS, Windows y Linux se abordan desde el primer hito. Cada módulo se compila y
se prueba en las tres plataformas antes de darse por terminado. macOS sigue
siendo la referencia de paridad porque allí vive la 0.2.0.

**Por qué.** Evita descubrir tarde diferencias de codificadores, rutas,
tipografías, webview y empaquetado. El usuario prefiere asumir el coste inicial
de toolchain y CI antes que rehacer decisiones multiplataforma al final.

**Consecuencia.**

- El hito M1 incluye toolchain y compilación en las plataformas y arquitecturas
  soportadas (DEC-005), no solo en el Mac actual.
- Cada criterio de aceptación se verifica por plataforma; no vale «funciona en
  macOS».
- La matriz de CI y el empaquetado pesan más en la planificación inicial.
- Los codificadores de vídeo disponibles cambian por SO y hay que resolverlos
  desde el principio.

## DEC-003 — Formato propio de proyecto con importador del v1

**Decidido el 2026-12-04.**

La app nueva usa un **formato propio, versionado desde el primer día**. Se
escribe un **importador de una sola dirección** para los `project.json` versión 1
de la app Swift. La app nueva no vuelve a escribir el formato antiguo.

**Por qué.** Un formato propio permite modelar el proyecto sin las ataduras de
`Codable` y sus valores `rawValue`, preparar migraciones y validar al cargar. El
importador garantiza que los proyectos ya creados se abren sin pérdida de
encuadre, subtítulos, fuente ni ajustes.

**Consecuencia.**

- El formato nuevo se escribe en `captioner.json`, junto al `project.json`
  original, **sin sustituirlo**: la app Swift sigue abriendo el estado importado
  y la migración no destruye nada.
- Los cambios hechos en la app nueva no se reflejan en el formato antiguo; ambos
  archivos pueden divergir y `captioner.json` es la fuente de verdad de la app
  nueva.
- Hay que conservar el significado de formatos, calidades, pasos y fuentes de la
  0.2.0 al importar, con proyectos reales como casos de prueba.
- El formato nuevo lleva su propia versión y una ruta de migración desde la
  primera entrega.
- Se necesita una especificación del esquema antes de implementar el guardado.

## DEC-004 — Frontend Svelte 5 con Vite y TypeScript

**Decidido el 2026-12-04.**

La interfaz web de Tauri se escribe en **Svelte 5 con Vite y TypeScript**. No se
usa SvelteKit ni renderizado en servidor: la app es una SPA que Tauri empaqueta.

**Por qué.** Componentes pequeños, reactividad por runas y sin runtime pesado.
Vite da recarga rápida durante el desarrollo y Tauri integra su `dist/` sin
fricción. La UI del editor —pasos, inspector, listas y rejilla— se mantiene con
menos código que en React.

**Consecuencia.**

- El estado de la interfaz se organiza con runas de Svelte; no se añade una
  librería de estado salvo que el tamaño lo justifique.
- Los tipos de los comandos Tauri se declaran en TypeScript y se mantienen
  alineados con el dominio Rust.
- La galería de fuentes, el inspector y la rejilla de formatos se construyen como
  componentes propios con el acento ámbar.
- El CI compila el frontend con Node LTS 22; el Mac actual (Node 26) también debe
  funcionar.

## DEC-005 — macOS 15 y Windows en x64 y ARM64

**Decidido el 2026-12-04.**

- **macOS:** mínimo **macOS 15 Sequoia**. La app debe funcionar en esa versión,
  no en macOS 26 como la app Swift.
- **Windows:** soporte de **x64 (Intel/AMD) y ARM64**, con paquete por
  arquitectura.
- **Linux:** distribución y arquitecturas pendientes de fijar.
- **Mac Intel:** soportado mediante binario **universal** (Apple Silicon + Intel)
  a partir de **M6**. M1–M5 se compilan y prueban en Apple Silicon.

**Por qué.** El usuario quiere un alcance real y no heredar el mínimo de la app
Swift, que exigía macOS 26. En Windows hay equipos ARM que deben quedar cubiertos
desde el principio, no como una adaptación posterior.

**Consecuencia.**

- El suelo de pruebas del webview es **WKWebView de macOS 15**; no se usan APIs
  de macOS 26. Tauri 2 soporta desde macOS 10.15, así que no hay impedimento
  técnico.
- Windows ARM64 exige el target `aarch64-pc-windows-msvc`, WebView2 ARM64,
  builds de FFmpeg para ARM64 y verificar el codificador de Media Foundation.
- La CI necesita compilar y empaquetar las dos arquitecturas de Windows. Si no
  hay runner ARM64 disponible, se compila en cruz y se documenta la limitación.
- Habrá instaladores separados por arquitectura; no se promete un instalador
  único para Windows.
- El binario universal de macOS se aborda en M6: `x86_64-apple-darwin` y
  `aarch64-apple-darwin` unidos con `lipo`, con FFmpeg universal. No cambia el
  mínimo de macOS 15 ni el trabajo de M1–M5.

## DEC-006 — Repositorio en GitHub y CI con GitHub Actions

**Decidido el 2026-12-04.**

El código se aloja en **GitHub**, bajo la cuenta **espilber**. La integración
continua usa **GitHub Actions** con runners hospedados:

| Sistema | Etiqueta | Arquitectura |
| --- | --- | --- |
| macOS 15 | `macos-15` | arm64 |
| macOS 15 Intel | `macos-15-intel` | x64, solo en M6 |
| Windows | `windows-latest` | x64 |
| Windows 11 | `windows-11-arm` | ARM64 |
| Linux | `ubuntu-22.04` | x64 |

**Por qué.** El usuario ya tiene cuenta y experiencia en GitHub. Actions compila
y empaqueta en las tres plataformas sin mantener máquinas propias y conserva los
artefactos de cada ejecución para descargarlos o adjuntarlos a una release.

**Consecuencia.**

- El workflow tiene una matriz: cada trabajo corre en un sistema y arquitectura;
  no hay una compilación única que cubra todo.
- macOS 14 está retirado desde noviembre de 2026; el suelo es `macos-15`. El
  runner Intel `macos-15-intel` tiene disponibilidad anunciada hasta agosto de
  2027, de modo que el universal de M6 debe probarse antes de esa fecha.
- Si `windows-11-arm` no estuviera disponible para el tipo de repositorio, se
  compila en cruz con `aarch64-pc-windows-msvc` y se documenta.
- Los minutos son gratuitos en repositorios públicos; en privados consumen cuota
  y macOS multiplica el consumo. La visibilidad está pendiente.
- El repositorio es **público**: `github.com/espilber/captioner`.
- GitHub CLI está instalado en `~/.local/bin/gh` (v2.106.1), autenticado como
  `espilber` y configurado como credential helper de git para HTTPS.
- Los secretos de firma vivirán en GitHub Secrets, nunca en el repositorio.

## DEC-007 — Transcripción local con whisper-rs y modelo turbo

**Decidido el 2026-12-04.**

La transcripción usa **whisper-rs 0.16** (bindings de whisper.cpp) con Metal en
macOS y CPU en el resto. El modelo por defecto es
**`ggml-large-v3-turbo-q5_0.bin`** (574 MB), descargado a `app_data/models/` la
primera vez. El idioma por defecto es español. Los tiempos por palabra salen de
los tokens con `token_timestamps`.

**Por qué.** Es local y multiplataforma, sin CoreML ni Python. Turbo cuantizado
se acerca al tamaño del modelo de la app original (627 MB) y es más rápido que
Large v3 completo, manteniendo calidad suficiente para español.

**Consecuencia.**

- La primera transcripción necesita red para descargar 574 MB; después funciona
  sin conexión.
- En macOS se usa Metal; en Windows y Linux, CPU hasta verificar GPU.
- `ffmpeg` extrae audio mono a 16 kHz antes de Whisper.
- El modelo se guarda fuera del binario y del repositorio.
- `CAPTIONER_WHISPER_MODEL` permite usar un modelo local y
  `CAPTIONER_WHISPER_URL` una URL distinta para pruebas.
- whisper-rs 0.16 tiene un fallo en `set_abort_callback_safe`; se usa el callback
  C con un `Arc<AtomicBool>` propio para cancelar.
- El ASS usa `WrapStyle: 0` de forma temporal para que libass ajuste las líneas
  largas; los saltos explícitos siguen funcionando.

## Pendientes

Las decisiones todavía abiertas se mantienen en
[`../PROJECT.md`](../PROJECT.md#decisiones-pendientes). Al cerrarse, se añaden a
este documento con el siguiente identificador libre.
