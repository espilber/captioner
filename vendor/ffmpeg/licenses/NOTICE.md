# Avisos de licencias

El `ffmpeg` incluido es **LGPLv2.1 o posterior**: no lleva `--enable-gpl` ni
`libx264`. El vídeo se codifica con **VideoToolbox**, un framework de Apple.

Incluye, enlazadas estáticamente:

- **FFmpeg 9.0** — LGPLv2.1+.
- **libass 0.17.3** — ISC.
- **FreeType 2.13.3** — FreeType License / GPLv2.
- **FriBidi 1.0.16** — LGPLv2.1+.
- **HarfBuzz 10.2.0** — MIT.

`ffprobe` es una build mínima de FFmpeg 9.0 sin bibliotecas externas.

El texto de la LGPL está en `FFMPEG-LICENSE.txt`. Las fuentes y licencias de cada
proyecto están en sus repositorios oficiales. Para distribuir fuera de este Mac
hay que entregar estas licencias y la oferta de código fuente correspondiente.

Las seis fuentes de subtítulos son SIL Open Font License; sus licencias viajan
junto a los TTF en `Resources/fonts/licenses`.