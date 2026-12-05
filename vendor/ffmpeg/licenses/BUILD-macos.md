# Compilar el FFmpeg incluido (macOS)

Build arm64 con mínimo macOS 15, LGPL, VideoToolbox y libass sin proveedor de
fuentes del sistema. Reproducida el 2026-12-05 en macOS 27.2.1.

## Dependencias

Prefijo `/tmp/ffmpeg15/prefix`, todo estático:

- pkgconf 2.5.1
- FreeType 2.13.3 (`--without-harfbuzz` para evitar el ciclo)
- FriBidi 1.0.16
- HarfBuzz 10.2.0 con meson (`-Dglib=disabled -Dgobject=disabled -Dicu=disabled
  -Dcairo=disabled -Dfreetype=enabled`)
- libass 0.17.3 (`--disable-coretext --disable-fontconfig
  --disable-require-system-font-provider`)

Todas las builds usan `MACOSX_DEPLOYMENT_TARGET=15.0`, `CFLAGS`, `CXXFLAGS` y
`LDFLAGS` con `-mmacosx-version-min=15.0`.

## FFmpeg

```bash
./configure --prefix=/tmp/ffmpeg15/prefix \
  --enable-libass --enable-videotoolbox \
  --enable-static --disable-shared --pkg-config-flags=--static \
  --disable-doc --disable-ffplay --disable-ffprobe \
  --extra-cflags="-I/tmp/ffmpeg15/prefix/include -mmacosx-version-min=15.0" \
  --extra-ldflags="-L/tmp/ffmpeg15/prefix/lib -liconv -mmacosx-version-min=15.0"
make -j8 ffmpeg
strip ffmpeg
```

## ffprobe

Se compila desde el mismo tarball con una configuración mínima sin dependencias
externas; ver `FFPROBE-BUILD.md`.

## Universal

Falta compilar también `x86_64` y unir con `lipo`. Para x86_64 conviene
`--disable-x86asm` para no depender de nasm.