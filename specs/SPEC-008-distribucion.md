# SPEC-008 — Distribución multiplataforma

> Documento elaborado por Dos Cabezas y Media

## Estado

`en-desarrollo`. macOS es autocontenido y está verificado. Windows y Linux
compilan y se empaquetan, pero siguen dependiendo del FFmpeg del sistema y no se
han probado en hardware real.

## Problema y valor esperado

La app funciona, pero para entregarla a terceros no puede depender del PATH ni de
Homebrew. Hay que incluir el motor de vídeo, cumplir las licencias LGPL, firmar y
notarizar donde haga falta, y probar los instaladores en cada plataforma.

Valor esperado: un paquete instalable que funcione sin instalar FFmpeg, con los
binarios correctos y las licencias entregadas.

## Alcance y exclusiones

**Incluye:**

- FFmpeg y ffprobe LGPL dentro del bundle de macOS y resolución preferente.
- Licencias, avisos y recetas de build junto a los binarios.
- Script de firma y notarización de macOS.
- Documento de distribución por plataforma.
- Comprobación del bundle en el CI de macOS.

**Excluye:**

- Empaquetar FFmpeg en Windows y Linux (pendiente).
- Certificados y credenciales reales de firma.
- Actualizaciones automáticas.
- Binario universal de macOS: ambos helpers son arm64; falta x86_64 y `lipo`.
- Modelo de voz dentro del bundle: se descarga aparte.

## Requisitos

- [x] **R1. macOS incluido.** `ffmpeg` y `ffprobe` arm64, mínimo macOS 15, en
  `Contents/Resources/bin`; la app fija `CAPTIONER_FFMPEG` y
  `CAPTIONER_FFPROBE` al arrancar.
- [x] **R2. Licencias.** `Contents/Resources/licenses/ffmpeg` con LGPL, avisos y
  recetas; las fuentes OFL ya viajan con el bundle.
- [x] **R3. Firma macOS.** `scripts/sign-macos.sh` firma helpers y app con
  hardened runtime y timestamp.
- [x] **R4. Notarización macOS.** `scripts/notarize-macos.sh` envía con
  `notarytool`, espera y grapa el ticket.
- [x] **R5. Bundle comprobado.** El CI de macOS verifica ambos binarios ejecutan
  `-version` y que existen las licencias.
- [ ] **R6. Windows.** Incluir FFmpeg LGPL x64/ARM64, verificar `h264_mf` o
  `libopenh264` y firmar los ejecutables.
- [ ] **R7. Linux.** Incluir FFmpeg LGPL, resolver el codificador H.264 sin GPL y
  probar el AppImage.
- [ ] **R8. Instaladores.** Probar `.dmg`, NSIS/MSI y AppImage en hardware real.

## Restricciones y dependencias

- FFmpeg debe ser LGPLv2.1+ sin GPL ni x264.
- En macOS los helpers se firman **antes** que la app.
- Las builds estáticas de BtbN pesan unos 139 MB por binario; las compartidas
  requieren DLLs o `LD_LIBRARY_PATH`.
- `h264_vaapi` necesita hardware y filtros de subida; `libopenh264` es la
  alternativa software. Hay que verificar cuál trae la build elegida.
- La firma y notarización necesitan certificados y credenciales que no están en
  el repositorio.
- El CI no puede probar la interfaz de Windows y Linux.

## Casos límite

- Un helper ausente o sin permiso de ejecución.
- Firma alterada al añadir o reemplazar helpers.
- Bundle sin licencias.
- macOS Intel: `ffprobe` arm64 no funciona; falta el universal.
- Windows ARM64 con `h264_mf` no disponible.
- Linux sin VAAPI ni software H.264.
- Gatekeeper y SmartScreen con paquetes sin firmar.

## Criterios de aceptación

- [x] La app de macOS incluye `ffmpeg` y `ffprobe`, y exporta un MP4 con
  `PATH=/usr/bin:/bin`, sin FFmpeg del sistema.
- [x] El bundle contiene la licencia y los avisos de FFmpeg.
- [x] El CI de macOS comprueba los binarios incluidos.
- [ ] Windows x64 y ARM64 exportan con FFmpeg incluido.
- [ ] Linux x64 exporta con FFmpeg incluido.
- [ ] La app firmada y notarizada pasa Gatekeeper en otro Mac.
- [ ] Los instaladores se han probado en cada plataforma.

## Plan de implementación

1. Copiar FFmpeg y ffprobe LGPL de macOS al repositorio.
2. Añadir staging, recursos y resolución preferente.
3. Verificar importación y exportación sin FFmpeg en el PATH.
4. Documentar licencias y firma; añadir scripts.
5. Comprobar el bundle en el CI.
6. Elegir y empaquetar FFmpeg para Windows y Linux.
7. Probar firmas e instaladores en hardware real.

## Evidencias y pruebas

Evidencia local del 2026-12-05:

- `ffmpeg` 9.0 arm64 de 23 MB y `ffprobe` 9.0 arm64 de 20 MB, ambos con
  mínimo macOS 15 y build LGPL con VideoToolbox y libass.
- Importación y exportación de un MP4 de 640 × 854 con `PATH=/usr/bin:/bin`;
  metadatos y codificación usaron los binarios incluidos.
- Licencias y recetas en `Resources/licenses/ffmpeg`.
- App de 60 MB; artefacto de macOS de 52,4 MB en el CI.
- CI en verde en las cuatro entradas
  ([ejecución 47452420465](https://github.com/espilber/captioner/actions/runs/47452420465)),
  con la comprobación de `ffmpeg`, `ffprobe`, `minos 15.0` y licencias.

## Resultado de la validación

macOS validado en local y en el CI. La aceptación completa queda pendiente de
Windows, Linux, firma real e instaladores.

## Desviaciones y decisiones

- macOS usa FFmpeg incluido; Windows y Linux siguen con el del sistema hasta
  resolver tamaño, DLLs y codificador.
- `ffprobe` se compiló aparte, mínimo y LGPL, porque el FFmpeg original no lo
  incluía.
- La build universal de macOS queda pendiente: faltan `ffmpeg` y `ffprobe` x86_64.