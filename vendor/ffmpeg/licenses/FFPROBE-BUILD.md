# ffprobe incluido en macOS

Binario **arm64** de ffprobe 9.0, LGPLv2.1+, compilado el 2026-12-05 desde el
tarball oficial con:

```bash
./configure --disable-gpl --disable-nonfree --disable-doc --disable-network \
  --disable-ffplay --disable-ffmpeg --disable-autodetect \
  --extra-cflags='-mmacosx-version-min=15.0' \
  --extra-ldflags='-mmacosx-version-min=15.0'
make -j8 ffprobe
strip ffprobe
```

No incluye bibliotecas externas ni GPL. Se usa solo para leer resolución,
duración, fps, códec y audio. En el binario universal de macOS habrá que
compilar también `x86_64` y unirlos con `lipo`.