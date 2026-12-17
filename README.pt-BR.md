# ARA 1323 · Explorador de Fotografia Antiga

[English](README.md) · [Español](README.es.md)

![Demo](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1323 logo" width="120">

> Quantos apertos de mão de Daguerre à Polaroid?

Descobre conexões e curiosidades da fotografia antiga, sob a lupa. Monte um pequeno grafo de pessoas, processos e lugares, ache o caminho de conexão mais curto entre dois nós, ranqueie os centros mais conectados e sorteie uma curiosidade com semente.

## O que faz

- Caminho mais curto por busca em largura, com saltos e componentes conectados.
- Ranking de centros por grau; curiosidade determinística escolhida pela semente.
- Parser JSON próprio em Rust só com std; CLI, API JSON e interface web trilíngue.

## Demo offline (saída real)

```text
ARA 1323 · Old Photography Explorer — offline demo (fictional fixed graph)
Path Daguerre -> Polaroid: Daguerre -> Paris -> Kodak -> Eastman -> Polaroid (4 hops)
Best-connected hub: Kodak (degree 3).
Curiosity (seed 7): Albumen prints are coated with egg white; a big studio used thousands of eggs a day.
Graph: 8 nodes, 8 edges, 1 component(s).
```

## Entrada de exemplo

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

## Como rodar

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

## Print da interface

![Print da interface](assets/print.png)

## Gráfico

![Gráfico](assets/grafico.svg)

## Testes

```sh
make test
make check   # tests + deterministic chart diff + demo + example
```

Tests cover the core logic, the HTTP API and the trilingual UI/READMEs (same i18n key set in EN/PT/ES, selector, English default, saved preference).

## Privacidade

Local and private: the server binds only to `127.0.0.1:13230`, there is no external network, no CDN, no telemetry and no account. Your input never leaves this machine.

## Limites honestos

As arestas são as que você declarar — o explorador acha caminhos no seu grafo, não verifica relações históricas. As curiosidades são fatos curtos e conhecidos, não pesquisa com fontes; verifique antes de publicar.

## Licença

MIT © 2026 allyxzs — see [LICENSE](LICENSE). Part of the ARA 13xx family (Culture, Memory & Future).
