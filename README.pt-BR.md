# ARA 1331 · Guia de Literatura

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo do ARA 1331](assets/demo.gif)

<img src="assets/logo.svg" alt="Logo do ARA 1331" width="120">

> **Histórias e roteiros de literatura.** Transforme uma estante de
> livros numa trilha de leitura guiada — paradas por obra, tempo
> estimado e um narrador para cada parada. Local, privado, em Rust e
> sem nenhuma crate externa.

Família **13xx · Cultura, Memória & Futuro**. A interface é trilíngue:
inglês por padrão, com português e espanhol no seletor (a sua escolha
fica salva em `localStorage`).

## O que faz

- Monta uma **trilha de leitura** a partir da sua lista de livros: cada
  obra vira uma parada com posição, tema, dificuldade, minutos
  estimados e o intervalo exato de dias que ocupa no seu ritmo.
- Quatro ordens: **temática** (agrupada por tema, depois ano),
  **cronológica**, **por dificuldade** ou a **ordem da estante**.
- Uma **narrativa guiada** curta para cada parada, abrindo e fechando a
  trilha como um contador de histórias.
- Totais logo no topo: dias de trilha, páginas, horas de leitura e o
  arco de anos que a sua estante cobre.
- Ritmo ajustável (minutos por dia) na interface web — a trilha inteira
  se replaneja na hora, localmente.

O tempo de leitura usa uma heurística transparente: **1,8 min/página +
0,4 min por nível de dificuldade** (1–5). É uma estimativa para
planejar, não uma promessa sobre a sua leitura.

## Demo (offline, determinística, data de referência 2026-12-17)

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

![Interface do ARA 1331](assets/print.png)

![Gráfico da trilha de leitura](assets/grafico.svg)

## Como rodar

Requer a toolchain do Rust (`cargo`). Sem crates externas, sem rede.

```sh
make demo        # demo offline determinística
make serve       # interface web em http://127.0.0.1:13310
make test        # suíte de testes
make grafico     # regenera assets/grafico.svg
make check       # testes + diff do gráfico + demo + plano de exemplo
./bin/ara1331 plan exemplo/livros.json          # a sua estante
./bin/ara1331 demo --lang pt                    # título da CLI em português
./bin/ara1331 --version
```

A sua estante é JSON simples (`exemplo/livros.json`):

```json
{"minutes_per_day": 35, "order": "thematic",
 "books": [{"title": "Dom Casmurro", "author": "Machado de Assis",
            "year": 1899, "pages": 256, "theme": "love", "difficulty": 3}]}
```

`order` aceita `thematic`, `chronological`, `difficulty`, `input` (os
apelidos `temática`, `cronológica` e `dificultad` também funcionam).
Anos negativos valem para obras a.C.

## API (só local, 127.0.0.1:13310)

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue (EN padrão, PT, ES) |
| `GET /api/health` | `{"ok":true,"agente":"ara1331","porta":13310}` |
| `GET /api/demo` | Trilha da demo em JSON |
| `POST /api/plan` | Corpo: o JSON da estante acima → trilha em JSON com as paradas |

## Testes

15 testes de integração cobrem o motor da trilha (ordens, conta de
dias, heurística de minutos, validação), o parser JSON, o gráfico
determinístico, a página trilíngue (dicionários EN/PT/ES equivalentes,
seletor, `localStorage`, inglês padrão) e os três READMEs interligados.
O CI roda em `ubuntu-24.04`: testes, demo, plano de exemplo e diff do
gráfico.

## Privacidade

Local e privado por desenho: o servidor escuta só em `127.0.0.1:13310`,
não há telemetria, CDN nem requisição externa de qualquer tipo, e a sua
lista de leitura nunca sai da sua máquina.

## Limites honestos

- As estimativas de tempo são uma heurística simples; edições diferem
  em número de páginas e corpo da fonte, e páginas densas demoram mais
  do que a fórmula diz.
- As narrativas guiadas são frases curtas de modelo, não crítica
  literária; temas e níveis de dificuldade quem atribui é você.
- Este guia planeja a leitura — ele não contém os livros, não busca
  catálogos nem acompanha o seu progresso entre sessões.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
