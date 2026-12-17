# ARA 1331 · Guía de Literatura

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo de ARA 1331](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo de ARA 1331" width="120">

> **Historias y rutas literarias.** Convierte una estantería de libros
> en una ruta de lectura guiada: paradas por obra, tiempo estimado y un
> narrador para cada parada. Local, privado, en Rust y sin crates
> externas.

Familia **13xx · Cultura, Memoria y Futuro**. La interfaz es trilingüe:
inglés por defecto, con portugués y español en el selector (tu elección
se guarda en `localStorage`).

## Qué hace

- Construye una **ruta de lectura** desde tu lista de libros: cada obra
  se vuelve una parada con posición, tema, dificultad, minutos
  estimados y el rango exacto de días que ocupa a tu ritmo.
- Cuatro órdenes: **temático** (agrupado por tema y luego año),
  **cronológico**, **por dificultad** o el **orden de la estantería**.
- Una **narrativa guiada** breve para cada parada, que abre y cierra la
  ruta como un cuentacuentos.
- Totales al frente: días de ruta, páginas, horas de lectura y el arco
  de años que cubre tu estantería.
- Ritmo ajustable (minutos por día) en la interfaz web: toda la ruta se
  replanifica al instante, localmente.

El tiempo de lectura usa una heurística transparente: **1,8 min/página
+ 0,4 min por nivel de dificultad** (1–5). Es una estimación para
planificar, no una promesa sobre tu lectura.

## Demo (sin conexión, determinista, fecha de referencia 2026-12-17)

```console
$ ./bin/ara1331 demo
ARA 1331 — Literature Guide (demo, 2026-12-17)
Stop 1: The Odyssey — Homer (750 BC) · adventure · 541 pages · 2056 min · days 1-59
    The trail opens with The Odyssey by Homer (750 BC) — an adventure work to read slowly, noting how its voice answers the stops before it.
Stop 2: Grande Sertão: Veredas — João Guimarães Rosa (1956) · adventure · 624 pages · 2371 min · days 60-127
    Next stop: Grande Sertão: Veredas by João Guimarães Rosa (1956) — an adventure work to read slowly, noting how its voice answers the stops before it.
Stop 3: Frankenstein — Mary Shelley (1818) · creation · 280 pages · 840 min · days 128-151
    Next stop: Frankenstein by Mary Shelley (1818) — a creation work to read slowly, noting how its voice answers the stops before it.
Stop 4: Pride and Prejudice — Jane Austen (1813) · love · 432 pages · 1296 min · days 152-189
    Next stop: Pride and Prejudice by Jane Austen (1813) — a love work to read slowly, noting how its voice answers the stops before it.
Stop 5: Dom Casmurro — Machado de Assis (1899) · love · 256 pages · 768 min · days 190-211
    Next stop: Dom Casmurro by Machado de Assis (1899) — a love work to read slowly, noting how its voice answers the stops before it.
Stop 6: One Hundred Years of Solitude — Gabriel García Márquez (1967) · memory · 417 pages · 1418 min · days 212-252
    The trail closes with One Hundred Years of Solitude by Gabriel García Márquez (1967) — a memory work to read slowly, noting how its voice answers the stops before it.
6 stops · 2550 pages · 145.8 hours · 252 days (36.0 weeks) at 35 min/day · order thematic · longest Grande Sertão: Veredas · span 2717 years
```

![Interfaz de ARA 1331](assets/print.png)

![Gráfico de la ruta de lectura](assets/grafico.svg)

## Cómo ejecutarlo

Requiere la toolchain de Rust (`cargo`). Sin crates externas, sin red.

```sh
make demo        # demo determinista sin conexión
make serve       # interfaz web en http://127.0.0.1:13310
make test        # suite de pruebas
make grafico     # regenera assets/grafico.svg
make check       # pruebas + diff del gráfico + demo + plan de ejemplo
./bin/ara1331 plan exemplo/livros.json          # tu estantería
./bin/ara1331 demo --lang es                    # título de la CLI en español
./bin/ara1331 --version
```

Tu estantería es JSON sencillo (`exemplo/livros.json`):

```json
{"minutes_per_day": 35, "order": "thematic",
 "books": [{"title": "Dom Casmurro", "author": "Machado de Assis",
            "year": 1899, "pages": 256, "theme": "love", "difficulty": 3}]}
```

`order` acepta `thematic`, `chronological`, `difficulty`, `input`
(también funcionan los alias `temática`, `cronológica` y `dificultad`).
Los años negativos valen para obras a.C.

## API (solo local, 127.0.0.1:13310)

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe (EN por defecto, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1331","porta":13310}` |
| `GET /api/demo` | Ruta de la demo en JSON |
| `POST /api/plan` | Cuerpo: el JSON de la estantería → ruta en JSON con las paradas |

## Pruebas

15 pruebas de integración cubren el motor de la ruta (órdenes, cálculo
de días, heurística de minutos, validación), el parser JSON, el gráfico
determinista, la página trilingüe (diccionarios EN/PT/ES equivalentes,
selector, `localStorage`, inglés por defecto) y los tres READMEs
enlazados. El CI corre en `ubuntu-24.04`: pruebas, demo, plan de
ejemplo y diff del gráfico.

## Privacidad

Local y privado por diseño: el servidor escucha solo en
`127.0.0.1:13310`, no hay telemetría, CDN ni petición externa de ningún
tipo, y tu lista de lectura nunca sale de tu máquina.

## Límites honestos

- Las estimaciones de tiempo son una heurística simple; las ediciones
  difieren en páginas y tamaño de letra, y las páginas densas toman más
  de lo que dice la fórmula.
- Las narrativas guiadas son frases breves de plantilla, no crítica
  literaria; los temas y niveles de dificultad los asignas tú.
- Esta guía planifica la lectura: no contiene los libros, no busca
  catálogos ni sigue tu progreso entre sesiones.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Consulta [LICENSE](LICENSE).
