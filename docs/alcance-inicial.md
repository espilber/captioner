# Alcance inicial

## Objetivo

Migrar la app The Captioner, hoy nativa de macOS en Swift y SwiftUI (versión
0.2.0), a Rust con el mismo comportamiento funcional y hacerla multiplataforma
(macOS, Windows y Linux). La migración debe permitir editar proyectos de vídeo
con subtítulos, transcribir audio en local y exportar MP4 encuadrado con
subtítulos quemados.

Sistemas objetivo: **macOS 15 Sequoia o posterior**, **Windows x64 y ARM64** y
**Linux**.

La referencia de paridad es la 0.2.0 de `../the-captioner`: se considera
alcanzado un paso cuando reproduce su comportamiento y sus resultados, no solo
su interfaz.

## Funciones previstas

Derivadas de la app original `../the-captioner`:

- **Proyectos autocontenidos**: una carpeta por vídeo con una copia del vídeo,
  el encuadre, los subtítulos y los ajustes de exportación. Autoguardado al
  cambiar de paso, de proyecto o al cerrar.
- **Biblioteca de proyectos recientes** (máximo 10), con abrir, cerrar y quitar
  de la lista sin borrar la carpeta.
- **Importar**: leer resolución, duración, fps y audio; crear proyecto por
  nombre y ubicación, abrir uno existente o arrastrar un vídeo.
- **Encuadrar**: formatos 3:4, 4:5, 9:16, 1:1, 4:3 y 16:9; recorte con
  arrastre, zoom y pellizco; vista completa y centrado; reproducción y recorrido.
- **Subtítulos**: transcripción local con tiempos por palabra, selección de
  idioma, edición de tramos en un inspector, tamaño y margen, seis fuentes OFL
  incluidas y palabra activa en ámbar.
- **Exportar**: MP4 con VideoToolbox o el codificador equivalente por
  plataforma, anchos 1080/720/640, calidades Alta y Baja, audio AAC, subtítulos
  quemados opcionales, progreso y cancelación, y póster JPEG opcional.
- **Presets** de redes y plataformas que rellenan formato, resolución y calidad.
- **Paridad de datos**: leer los `project.json` existentes de la app Swift, si
  es viable, para no invalidar proyectos ya creados.

## Fuera de alcance inicial

- Añadir funciones nuevas que no existan ya en la app original (por ejemplo,
  edición multipista, efectos de vídeo o publicación directa en redes).
- Versiones móviles o web.
- Sincronización en la nube, cuentas de usuario o servidor.
- Sustituir las seis fuentes incluidas por fuentes instaladas en el sistema.
- Traducción automática de subtítulos a otros idiomas.

## Decisiones pendientes

**Cerradas el 2026-12-04** (detalle en [decisiones.md](decisiones.md)): lenguaje
Rust con Tauri 2, frontend Svelte 5, las tres plataformas desde el inicio y
formato de proyecto propio con importador del `project.json` v1.

Siguen abiertas:

- **Motor de transcripción local**: whisper.cpp/whisper-rs, Candle u otro, y
  qué modelo y cuantización se usan.
- **Empaquetado de FFmpeg**: binario incluido por plataforma, compilación
  propia o dependencia del sistema, y cómo se cumple la licencia LGPL.
- **Codificación de vídeo por plataforma**: VideoToolbox en macOS y qué
  equivalente se usa en Windows y Linux.
- **Infraestructura de compilación**: CI o máquinas propias para compilar y
  empaquetar en macOS 15, Windows x64/ARM64 y Linux.
- **Linux**: distribución y arquitecturas. macOS 15 en Apple Silicon e Intel
  (universal desde M6) ya está decidido.
- **Estrategia de migración**: reescritura por módulos con paridad verificada, o
  reescritura completa antes de publicar.
