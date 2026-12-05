# FFmpeg incluido en macOS

`ffmpeg` arm64 de FFmpeg 9.0, **LGPLv2.1+**, compilado el 2026-12-05 con mínimo
**macOS 15.0**. Sin GPL y sin x264. Vídeo con **VideoToolbox**
(`h264_videotoolbox`) y subtítulos con **libass** usando solo las fuentes de
`fontsdir`.

Configuración:

```text
--enable-libass --enable-videotoolbox --enable-static --disable-shared
--pkg-config-flags=--static --disable-doc --disable-ffplay --disable-ffprobe
--extra-cflags=-I/tmp/ffmpeg15/prefix/include -mmacosx-version-min=15.0
--extra-ldflags=-L/tmp/ffmpeg15/prefix/lib -liconv -mmacosx-version-min=15.0
```

Dependencias estáticas:

- FreeType 2.13.3
- FriBidi 1.0.16
- HarfBuzz 10.2.0
- libass 0.17.3, con `--disable-coretext --disable-fontconfig
  --disable-require-system-font-provider`
- VideoToolbox (framework del sistema)

`ffprobe` va aparte: build mínima también arm64 y mínimo 15. Ver
`FFPROBE-BUILD.md`.

## Tamaño y arquitectura

- `ffmpeg`: 23 MB, arm64.
- `ffprobe`: 20 MB, arm64.

El binario universal (arm64 + x86_64) queda pendiente: hay que compilar también
x86_64 y unir con `lipo`.

## Licencia

LGPLv2.1 o posterior. El texto está en `FFMPEG-LICENSE.txt`. El código fuente de
FFmpeg está en <https://ffmpeg.org/download.html>. Captioner ejecuta FFmpeg como
proceso separado. Para distribuir hay que entregar la licencia, los avisos y la
oferta de código fuente de las versiones exactas.