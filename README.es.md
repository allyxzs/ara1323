# ARA 1323 · Explorador de Fotografía Antigua

[English](README.md) · [Português](README.pt-BR.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1323 logo" width="120">

> ¿Cuántos apretones de manos de Daguerre a Polaroid?

Descubre conexiones y curiosidades de la fotografía antigua, bajo la lupa. Arma un pequeño grafo de personas, procesos y lugares, halla el camino de conexión más corto entre dos nodos, clasifica los centros más conectados y sortea una curiosidad con semilla.

## Qué hace

- Camino más corto por búsqueda en anchura, con saltos y componentes conectados.
- Ranking de centros por grado; curiosidad determinista elegida por semilla.
- Analizador JSON propio en Rust solo con std; CLI, API JSON e interfaz web trilingüe.

## Demo sin conexión (salida real)

```text
ARA 1323 · Old Photography Explorer — offline demo (fictional fixed graph)
Path Daguerre -> Polaroid: Daguerre -> Paris -> Kodak -> Eastman -> Polaroid (4 hops)
Best-connected hub: Kodak (degree 3).
Curiosity (seed 7): Albumen prints are coated with egg white; a big studio used thousands of eggs a day.
Graph: 8 nodes, 8 edges, 1 component(s).
```

## Entrada de ejemplo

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

## Cómo ejecutarlo

Requires Rust (stable, no external crates). Zero dependencies, standard library only.

```sh
./bin/ara1323 demo
./bin/ara1323 explore exemplo/rede.json
./bin/ara1323 grafico assets/grafico.svg
./bin/ara1323 serve          # http://127.0.0.1:13230/
make check
```

The web UI is complete in English (default), Portuguese and Spanish, with a visible EN/PT/ES selector; the choice is saved in `localStorage`. The CLI accepts `--lang en|pt|es`.

## API local

- `GET /api/health` → `{"ok":true,"agente":"ara1323","porta":13230}`
- `GET /api/demo` → deterministic offline demo as JSON
- `POST /api/explore` → JSON body like the example above

## Captura de la interfaz

![Captura de la interfaz](assets/print.png)

## Gráfico

![Gráfico](assets/grafico.svg)

## Pruebas

```sh
make test
make check   # tests + deterministic chart diff + demo + example
```

Tests cover the core logic, the HTTP API and the trilingual UI/READMEs (same i18n key set in EN/PT/ES, selector, English default, saved preference).

## Privacidad

Local and private: the server binds only to `127.0.0.1:13230`, there is no external network, no CDN, no telemetry and no account. Your input never leaves this machine.

## Límites honestos

Las aristas son las que declares: el explorador halla caminos en tu grafo, no verifica relaciones históricas. Las curiosidades son datos cortos y conocidos, no investigación con fuentes; verifica antes de publicar.

## Licencia

MIT © 2026 allyxzs — see [LICENSE](LICENSE). Part of the ARA 13xx family (Culture, Memory & Future).
