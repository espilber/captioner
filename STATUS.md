# Estado del proyecto

> Documento elaborado por Dos Cabezas y Media

## Resumen ejecutivo

La app cubre el flujo completo en macOS: importa, encuadra, transcribe en local,
edita los tramos y el estilo, y exporta MP4 con subtítulos quemados. macOS y
Windows incluyen FFmpeg estático y funcionan sin FFmpeg en el PATH; Linux también
empaqueta los binarios. La release pública **v0.1.0-m6** ya está publicada con
macOS firmado y notarizado y Windows x64/ARM64 sin firmar. Quedan la firma de
Windows, las pruebas en hardware real y el binario universal de macOS.

## Estado general

**Ámbar.** M1–M5 están cerrados con CI en verde. M6 ha publicado la release
`v0.1.0-m6` con macOS firmado/notarizado y Windows x64/ARM64 sin firmar; Linux
está empaquetado pero no publicado. Faltan la firma de Windows, probar los
instaladores en hardware real y el universal de macOS. La app funciona; lo que
falta es cerrar la validación de entrega.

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
- Instaladores NSIS de Windows x64 (87 MB) y ARM64 (58 MB) generados y publicados
  sin firmar, con `SHA256SUMS.txt` y aviso de SmartScreen.
- Release pública `v0.1.0-m6` con macOS y Windows:
  <https://github.com/espilber/captioner/releases/tag/v0.1.0-m6>. Linux queda
  empaquetado en el CI, pendiente de prueba y publicación.

## Situación por área

| Área | Situación |
| --- | --- |
| Definición | Cerrada para arrancar; quedan decisiones menores en `PROJECT.md` |
| Dominio | Formatos, datos, geometría, subtítulos, ASS, exportación y transcripción; 68 pruebas en verde |
| Interfaz | Importar, Encuadrar, Subtítulos y Exportar operativas en macOS |
| Uso real | Importar, encuadrar, transcribir, editar subtítulos y exportar funciona en macOS |
| Entrega | Release `v0.1.0-m6` con macOS y Windows; Linux empaquetado sin publicar |
| Firma | macOS firmado, notarizado y grapado; Windows pendiente de certificado |
| Multimedia | H.264 con VideoToolbox en macOS y `libopenh264` en Windows/Linux; verificado en CI, hardware pendiente |
| Transcripción | `whisper-rs` con Large v3 Turbo; implementado y cerrado (SPEC-007) |
| Infraestructura | Repositorio público con `main`; CI en verde y artefactos por plataforma |
| Compatibilidad | macOS 15 Apple Silicon, Windows x64/ARM64 y Linux x64; universal de macOS y hardware Linux pendientes |

## Hitos y entregables

| Hito | Estado |
| --- | --- |
| M1 — Fundaciones multiplataforma | Completado el 2026-12-04 (SPEC-001 aceptada) |
| M2 — Núcleo y datos | Completado el 2026-12-04 (SPEC-002, SPEC-003 y SPEC-004) |
| M3 — Importar y encuadrar | Completado el 2026-12-04 (SPEC-005) |
| M4 — Subtítulos | Completado el 2026-12-04 (SPEC-007) |
| M5 — Exportación | Completado el 2026-12-04 (SPEC-006) |
| M6 — Distribución | Casi completado: release `v0.1.0-m6` publicada; pendientes firma Windows, pruebas en hardware y universal de macOS |

## Acciones y responsables

| Acción | Responsable | Estado |
| --- | --- | --- |
| Aprobar SPEC-001 y SPEC-002 | David | Hecho 2026-12-04 |
| Crear `espilber/captioner` (público) y subir el primer commit | David | Hecho 2026-12-04 |
| Publicar la release `v0.1.0-m6` | David | Hecho 2026-12-06 |
| Probar los instaladores de Windows y Linux en hardware | Por definir | Pendiente |
| Decidir firma de Windows (OV) o mantener sin firmar | David | Pendiente |
| Preparar el binario universal de macOS | Por definir | Pendiente |
| Publicar Linux y cerrar SPEC-008 | Por definir | Pendiente |

## Riesgos, bloqueos y dependencias

- **RISK-001. Licencias de codificadores.** Resuelto con `libopenh264` en
  Windows/Linux y VideoToolbox en macOS, sin GPL. Queda revisar los avisos que
  viajan con el bundle.
- **RISK-002. Paridad del importador.** Una pérdida sutil de tiempos o textos
  invalida proyectos reales. Mitigación aplicada: SPEC-002 con fixture y
  comparación exacta; validado con 29 tramos y 180 palabras.
- **RISK-003. Windows ARM64.** El CI compila y empaqueta, pero no se ha probado
  en hardware ARM64 ni con WebView2 real. Mitigación: probar el instalador en un
  equipo Windows 11 ARM64.
- **RISK-004. macOS 15.** El webview de Sequoia es más antiguo que el del Mac de
  desarrollo; hay que probar reproducción y CSS en el suelo, no solo en local.
- **RISK-005. Universal de macOS.** `ffmpeg` y `ffprobe` siguen siendo arm64;
  falta compilar x86_64, unir con `lipo` y firmar el universal.
- **Dependencia. Firma de Windows.** Sin certificado OV/EV o Azure Trusted
  Signing, SmartScreen avisará hasta ganar reputación.
- **Dependencia. Hardware de prueba.** No hay validación en Windows ni Linux
  reales; el CI solo verifica compilación, empaquetado y codificación.

## Decisiones pendientes

- **Firma de Windows:** mantener la release sin firmar (situación actual) o
  comprar un certificado OV en PFX (~200–400 €/año) y reemplazar los assets.
- **Hardware de prueba:** qué equipos Windows x64/ARM64 y qué distribución Linux
  se usan para validar los instaladores.
- **Universal de macOS:** cuándo compilar x86_64 y unir `ffmpeg`/`ffprobe` con
  `lipo`; el runner Intel de Actions está disponible hasta 2027.
- **Linux:** publicar AppImage y/o `.deb`, con su SHA-256, y decidir si se
  reduce el tamaño del artefacto.
- **Identidad visual restante:** qué se conserva del diseño original además del
  acento ámbar y los cuatro pasos.

## Fase en curso y especificaciones SDD activas

- [FASE-00](fases/FASE-00.md) — Fundaciones multiplataforma.
- [SPEC-001](specs/SPEC-001-fundaciones-tauri.md) — `aceptada`.
- [SPEC-002](specs/SPEC-002-formato-proyecto-importador.md) — `aceptada`.
- [SPEC-003](specs/SPEC-003-nucleo-geometria-subtitulos-ass.md) — `aceptada`.
- [SPEC-004](specs/SPEC-004-presets-planes-exportacion.md) — `aceptada`.
- [SPEC-005](specs/SPEC-005-importar-encuadrar-interfaz.md) — `aceptada`.
- [SPEC-006](specs/SPEC-006-exportacion-real.md) — `aceptada`.
- [SPEC-007](specs/SPEC-007-transcripcion-local.md) — `aceptada`.
- [SPEC-008](specs/SPEC-008-distribucion.md) — `en-validacion`.

## Próximos pasos

1. Probar los instaladores de Windows x64/ARM64 y el paquete de Linux en hardware real.
2. Decidir la firma de Windows; si se compra OV, firmar y reemplazar los assets.
3. Preparar el binario universal de macOS y firmarlo.
4. Publicar Linux (AppImage/`.deb`) con su SHA-256.
5. Cerrar SPEC-008 y M6 con la evidencia de hardware.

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
- 2026-12-09: 0.1.1. La pestaña Subtítulos previsualiza el vídeo con el encuadre
  del proyecto y la palabra activa en ámbar; release publicada para macOS y
  Windows.
- 2026-12-09: 0.1.2. Previsualización más grande, lista de tramos reducida y
  controles con icono de reproducción/pausa. Release publicada.
- 2026-12-06: release pública `v0.1.0-m6` con macOS y Windows x64/ARM64;
  instaladores de Windows sin firmar y aviso de SmartScreen documentado.