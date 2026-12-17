# ARA 1331 · Literature Guide

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![ARA 1331 demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1331 logo" width="120">

> **Stories and literary routes.** Turn a shelf of books into a guided
> reading trail — stops per work, estimated time, and a narrator for
> every stop. Local, private, in Rust with zero external crates.

Family **13xx · Culture, Memory & Future**. The interface is trilingual:
English by default, with Português and Español in the selector (your
choice is saved in `localStorage`).

## What it does

- Builds a **reading trail** from your list of books: each work becomes a
  stop with position, theme, difficulty, estimated minutes and the exact
  day range it occupies at your pace.
- Four orderings: **thematic** (grouped by theme, then year),
  **chronological**, **by difficulty**, or your original **shelf order**.
- A short **guided narrative** for every stop, opening and closing the
  trail like a storyteller would.
- Totals up front: days on the trail, pages, hours of reading and the
  span of years your shelf covers.
- Adjustable pace (minutes per day) in the web UI — the whole trail
  re-plans instantly, locally.

Reading time uses a transparent heuristic: **1.8 min/page + 0.4 min per
difficulty level** (1–5). It is an estimate to plan with, not a promise
about your reading.

## Demo (offline, deterministic, reference date 2026-12-17)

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

![ARA 1331 interface](assets/print.png)

![Reading trail chart](assets/grafico.svg)

## Run it

Requires a Rust toolchain (`cargo`). No external crates, no network.

```sh
make demo        # deterministic offline demo
make serve       # web UI at http://127.0.0.1:13310
make test        # test suite
make grafico     # regenerate assets/grafico.svg
make check       # tests + chart diff + demo + example plan
./bin/ara1331 plan exemplo/livros.json          # your own shelf
./bin/ara1331 demo --lang pt                    # CLI title in Português
./bin/ara1331 --version
```

Your shelf is plain JSON (`exemplo/livros.json`):

```json
{"minutes_per_day": 35, "order": "thematic",
 "books": [{"title": "Dom Casmurro", "author": "Machado de Assis",
            "year": 1899, "pages": 256, "theme": "love", "difficulty": 3}]}
```

`order` accepts `thematic`, `chronological`, `difficulty`, `input`
(aliases `temática`, `cronológica`, `dificultad` also work). Years may be
negative for BC works.

## API (local only, 127.0.0.1:13310)

| Route | Description |
|---|---|
| `GET /` | Trilingual web UI (EN default, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1331","porta":13310}` |
| `GET /api/demo` | Demo trail as JSON |
| `POST /api/plan` | Body: the shelf JSON above → trail JSON with stops |

## Tests

15 integration tests cover the trail engine (ordering, day math, the
minutes heuristic, validation), JSON parsing, deterministic chart, the
trilingual page (equivalent EN/PT/ES dictionaries, selector,
`localStorage`, English default) and the three cross-linked READMEs.
CI runs on `ubuntu-24.04`: tests, demo, example plan and chart diff.

## Privacy

Local and private by design: the server binds only to `127.0.0.1:13310`,
there is no telemetry, no CDN, no external request of any kind, and your
reading list never leaves your machine.

## Honest limits

- Reading-time estimates are a simple heuristic; editions differ in page
  count and type size, and dense pages take longer than the formula says.
- The guided narratives are short templated sentences, not literary
  criticism; themes and difficulty levels are yours to assign.
- This guide plans reading — it does not contain the books themselves,
  fetch catalogs, or track your progress between sessions.

## License

MIT — Copyright (c) 2026 allyxzs. See [LICENSE](LICENSE).
