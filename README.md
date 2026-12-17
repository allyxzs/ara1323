# ARA 1323 · Old Photography Explorer

[Português](README.pt-BR.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1323 logo" width="120">

> How many handshakes from Daguerre to Polaroid?

Discovers connections and curiosities in old photography, under the magnifier. Build a small graph of people, processes and places, find the shortest connection path between two nodes, rank the best-connected hubs and draw a seeded curiosity.

## What it does

- Breadth-first shortest path with hop count and connected components.
- Hub ranking by degree; deterministic curiosity picked by seed.
- Hand-written JSON parser in std-only Rust; CLI, JSON API and trilingual web UI.

## Offline demo (real output)

```text
ARA 1323 · Old Photography Explorer — offline demo (fictional fixed graph)
Path Daguerre -> Polaroid: Daguerre -> Paris -> Kodak -> Eastman -> Polaroid (4 hops)
Best-connected hub: Kodak (degree 3).
Curiosity (seed 7): Albumen prints are coated with egg white; a big studio used thousands of eggs a day.
Graph: 8 nodes, 8 edges, 1 component(s).
```

## Example input

`exemplo/rede.json`:

```json
{
  "from": "Daguerre",
  "to": "Polaroid",
  "seed": 7,
  "nodes": [
    "Daguerre",
    "Talbot",
    "Paris",
    "Kodak",
    "Leica",
    "Polaroid",
    "Eastman",
    "Land"
  ],
  "edges": [
    [
      "Daguerre",
      "Paris"
    ],
    [
      "Talbot",
      "Paris"
    ],
    [
      "Paris",
      "Kodak"
    ],
    [
      "Kodak",
      "Eastman"
    ],
    [
      "Kodak",
      "Leica"
    ],
    [
      "Leica",
      "Polaroid"
    ],
    [
      "Polaroid",
      "Land"
    ],
    [
      "Eastman",
      "Polaroid"
    ]
  ]
}
```

## How to run

Requires Rust (stable, no external crates). Zero dependencies, standard library only.

```sh
./bin/ara1323 demo
./bin/ara1323 explore exemplo/rede.json
./bin/ara1323 grafico assets/grafico.svg
./bin/ara1323 serve          # http://127.0.0.1:13230/
make check
```

The web UI is complete in English (default), Portuguese and Spanish, with a visible EN/PT/ES selector; the choice is saved in `localStorage`. The CLI accepts `--lang en|pt|es`.

## Local API

- `GET /api/health` → `{"ok":true,"agente":"ara1323","porta":13230}`
- `GET /api/demo` → deterministic offline demo as JSON
- `POST /api/explore` → JSON body like the example above

## Screenshot

![Screenshot](assets/print.png)

## Chart

![Chart](assets/grafico.svg)

## Tests

```sh
make test
make check   # tests + deterministic chart diff + demo + example
```

Tests cover the core logic, the HTTP API and the trilingual UI/READMEs (same i18n key set in EN/PT/ES, selector, English default, saved preference).

## Privacy

Local and private: the server binds only to `127.0.0.1:13230`, there is no external network, no CDN, no telemetry and no account. Your input never leaves this machine.

## Honest limits

Edges are whatever you declare — the explorer finds paths in your graph, it does not verify historical relationships. Curiosities are short well-known facts, not sourced scholarship; verify before publishing.

## License

MIT © 2026 allyxzs — see [LICENSE](LICENSE). Part of the ARA 13xx family (Culture, Memory & Future).
