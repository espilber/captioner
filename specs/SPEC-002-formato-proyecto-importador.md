# SPEC-002 — Formato de proyecto e importador del `project.json` v1

> Documento elaborado por Dos Cabezas y Media

## Estado

`aceptada`. Aprobada, implementada y validada el 2026-12-04, con CI en verde
en las cuatro entradas.

## Problema y valor esperado

La app nueva no puede depender del formato `Codable` de la app Swift, pero sí
debe abrir los proyectos ya creados sin pérdida de encuadre, subtítulos, fuente
ni ajustes. Este es el mayor riesgo de datos del proyecto: un importador
incompleto invalida trabajo real.

Valor esperado: un formato propio, versionado y validable, más un importador
verificado contra proyectos reales que garantice que nada se pierde al migrar.

## Alcance y exclusiones

**Incluye:**

- Esquema del formato nuevo (`captioner.json`) con su versión.
- Reglas de lectura, escritura y validación.
- Importador de una dirección desde `project.json` versión 1 de la 0.2.0.
- Casos de prueba con un proyecto sintético versionado y verificación local con
  un proyecto real (no versionado).
- Errores tipados y avisos de importación.

**Excluye:**

- Interfaz de importación (se define en la especificación del paso Importar).
- Migraciones futuras del formato nuevo (solo se deja la ruta preparada).
- Copia o movimiento del vídeo; el importador solo lee y escribe metadatos.
- Compatibilidad de escritura con el formato Swift.

## Esquema propuesto

Archivo `captioner.json`, junto a `project.json` y al vídeo. **No sustituye ni
modifica `project.json`**, de modo que la app Swift sigue pudiendo abrir el
estado importado. La app nueva considera `captioner.json` la fuente de verdad.

```json
{
  "schema": "captioner.project",
  "schemaVersion": 1,
  "name": "Proyecto de ejemplo",
  "createdAt": "2026-12-03T16:46:13Z",
  "updatedAt": "2026-12-03T17:22:41Z",
  "video": { "fileName": "losantos.mp4" },
  "frame": {
    "format": "1:1",
    "zoom": 1,
    "centerX": 0.5413490853658537,
    "centerY": 0.5
  },
  "subtitles": {
    "included": true,
    "font": "carter-one",
    "size": 38,
    "marginPercent": 16,
    "cues": [
      {
        "id": "4B49E167-8D1C-41B9-8313-08585319D66C",
        "start": 0.41999998688697815,
        "end": 1.940000057220459,
        "text": "de Ariza padre e hijo",
        "words": [
          { "text": "de", "start": 0.41999998688697815, "end": 0.6800000071525574 }
        ]
      }
    ]
  },
  "export": { "width": 720, "quality": "high", "poster": true },
  "lastStep": "frame",
  "importedFrom": {
    "file": "project.json",
    "version": 1,
    "updatedAt": "2026-12-03T17:22:41Z",
    "importedAt": "2026-12-04T09:00:00Z"
  }
}
```

- `video` es `null` si el proyecto no tiene vídeo.
- `lastStep` es `null` si el valor original no se reconoce.
- Las fechas son ISO 8601 en UTC con `Z`.
- Los tiempos son segundos con decimales de doble precisión.
- `importedFrom` solo aparece en documentos creados por el importador.

## Requisitos

- [x] **R1. Esquema.** El formato lleva `schema: "captioner.project"` y
  `schemaVersion: 1`. Una versión superior produce el error
  `VersiónDeEsquemaNoSoportada`, sin escribir nada.
- [x] **R2. Escritura atómica.** `captioner.json` se escribe en un temporal y se
  renombra al terminar; un fallo no deja un archivo parcial. El JSON se emite
  legible, con claves ordenadas y saltos de línea finales.
- [x] **R3. Lectura tolerante hacia delante.** Las claves desconocidas se ignoran;
  los valores de enumeración desconocidos en el formato nuevo son un error, no un
  valor por defecto silencioso.
- [x] **R4. Validación.** Al cargar se comprueba: tiempos finitos y no negativos,
  `start <= end` en tramos y palabras, `zoom` entre 1 y 4, `centerX`/`centerY`
  entre 0 y 1, `width` en 1080/720/640, `size` > 0 y `marginPercent` entre 0 y
  50. Los solapes entre tramos se permiten y se conservan.
- [x] **R5. Importador v1.** Lee `project.json` versión 1 (o menor) y produce el
  documento nuevo con esta correspondencia:

  | Campo v1 | Campo nuevo | Regla |
  | --- | --- | --- |
  | `name` | `name` | Igual |
  | `createdAt`, `updatedAt` | Iguales | ISO 8601 |
  | `videoFileName` | `video.fileName` | `null` si falta |
  | `formatRaw` | `frame.format` | `threeFour`→`3:4`, `fourFive`→`4:5`, `nineSixteen`→`9:16`, `square`→`1:1`, `fourThree`→`4:3`, `sixteenNine`→`16:9` |
  | `zoom`, `centerX`, `centerY` | `frame.*` | Igual |
  | `includeSubtitles` | `subtitles.included` | Igual |
  | `fontRaw` | `subtitles.font` | `carterOne`→`carter-one`, `anton`, `bebasNeue`→`bebas-neue`, `barlowCondensed`→`barlow-condensed`, `montserrat`, `lora` |
  | `subtitleSize` | `subtitles.size` | Igual |
  | `subtitleMarginPercent` | `subtitles.marginPercent` | Igual |
  | `cues` | `subtitles.cues` | Ids, textos, tiempos y palabras exactos |
  | `exportWidth` | `export.width` | Igual |
  | `exportQualityRaw` | `export.quality` | Igual (`high`/`low`) |
  | `exportPoster` | `export.poster` | Igual |
  | `lastStepRaw` | `lastStep` | `importVideo`→`import`, `frame`, `subtitles`, `export` |

- [x] **R6. Valores ausentes o inválidos del v1.** Se aplican los mismos valores
  por defecto que la app Swift y se registra un aviso no fatal: formato `3:4`,
  calidad `high`, ancho 1080, fuente `anton`, paso `null`, zoom 1, centro 0.5,
  subtítulos incluidos, póster desactivado, tamaño 38 y margen 16. Un `id` de
  tramo que no sea UUID válido es un error, igual que en Swift.
- [x] **R7. No destructivo.** El importador no modifica ni borra `project.json`
  ni el vídeo. La suma de comprobación de ambos queda igual antes y después.
- [x] **R8. Reimportación.** Si ya existe `captioner.json`, el importador no lo
  sobrescribe salvo petición explícita; la interfaz decidirá cómo preguntarlo.
- [x] **R9. Avisos.** El resultado de importar informa del número de tramos y
  palabras, del archivo de origen y de la lista de valores corregidos.

## Restricciones y dependencias

- Depende de SPEC-001 para el crate de dominio y las pruebas.
- Los tipos de enumeración nuevos deben ser estables desde la primera escritura;
  renombrarlos exigirá una migración de esquema.
- El proyecto real de validación contiene una transcripción de terceros: se usa
  solo en local y **no se versiona**. El fixture del repositorio será sintético.
- `project.json` usa fechas sin fracciones de segundo y UUID en mayúsculas; el
  lector debe aceptar ambas formas y el escritor mantener la representación.
- El formato no guarda miniaturas ni cachés.

## Casos límite

- Proyecto sin vídeo (`videoFileName` nulo) pero con subtítulos.
- Proyecto sin tramos.
- Texto con acentos, `ñ`, `¿¡`, emojis y saltos de línea internos.
- Tramos solapados y palabras con `end == start`.
- `version` mayor que 1: rechazo con mensaje, sin escribir.
- `project.json` corrupto o con claves obligatorias ausentes: error tipado con la
  ruta, sin escribir.
- `captioner.json` ya existente y más nuevo que el `project.json` importado.
- Carpeta con espacios o caracteres no ASCII.
- Diferencias de coma flotante: el ciclo leer→escribir→leer debe conservar los
  mismos `f64`.

## Criterios de aceptación

- [x] Importar el proyecto real de validación produce 29 tramos y 180 palabras,
  conserva los 29 UUID,
  el texto exacto, los tiempos, `1:1`, 720, `high`, póster activo, fuente
  `carter-one`, zoom 1, centro (0,5413…, 0,5) y paso `frame`.
- [x] Leer `captioner.json`, volver a escribirlo y releerlo da un documento
  semánticamente idéntico (incluidos los `f64`).
- [x] Los archivos de origen conservan su suma de comprobación tras importar.
- [x] Un `project.json` con `version: 2` devuelve `VersiónDeEsquemaNoSoportada` y
  no crea archivos.
- [x] Un JSON corrupto devuelve un error con la ruta y no deja `captioner.json`.
- [x] Las claves desconocidas del formato nuevo se ignoran sin fallar.
- [x] Las pruebas pasan en todas las plataformas y arquitecturas del CI, con rutas que contienen
  espacios y acentos.

## Plan de implementación

1. Definir los tipos del dominio y las enumeraciones estables.
2. Implementar lectura, validación y escritura atómica del formato nuevo.
3. Escribir el fixture sintético y las pruebas de ida y vuelta.
4. Implementar el importador v1 con la tabla de correspondencia y los avisos.
5. Añadir las pruebas de errores y de no modificación de origen.
6. Validar manualmente con el proyecto real y registrar la evidencia.

## Evidencias y pruebas

Evidencia local del 2026-12-04:

- 20 pruebas en verde: 4 unitarias de formatos y tamaños y 16 de integración del
  documento y el importador.
- Importación del proyecto real: 29 tramos, 180 palabras, ids, textos, tiempos y
  palabras idénticos, sin avisos. La suma de comprobación del `project.json`
  original no cambia y no se crea ni toca el vídeo.
- El documento resultante declara `1:1`, 720, `high`, `carter-one` y paso
  `frame`, como el original.
- Se detectó una deriva de 1 ulp en algunos `f64` por el parseo rápido de
  `serde_json`; se activó `float_roundtrip` y una prueba comprueba los bits.
- `cargo fmt`, Clippy con `-D warnings` y todas las pruebas pasan en local.
- CI en verde: [ejecución 47322131406](https://github.com/espilber/captioner/actions/runs/47322131406),
  con las 20 pruebas en macOS 15, Windows x64, Windows ARM64 y Linux.

## Resultado de la validación

**Aceptada el 2026-12-04.** Los nueve requisitos y los siete criterios están
verificados en local y en el CI. La importación del proyecto real conserva ids,
textos, tiempos y palabras de forma exacta, y el origen no se modifica.

## Desviaciones y decisiones

- Se escribe un archivo nuevo en lugar de sustituir `project.json`. Conserva la
  posibilidad de abrir el proyecto con la app Swift, aunque los cambios hechos en
  la app nueva no se reflejen allí.
- El importador no acepta escribir el formato antiguo: la migración sigue siendo
  de ida en cuanto a cambios.