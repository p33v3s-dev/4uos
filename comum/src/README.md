# `comum/src/` — Código-fonte do contrato

O `lib.rs` com os tipos `repr(C)` da entrega. Entra definição de tipos e documentação do contrato. Não entra lógica de boot nem de kernel.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `comum/src/` (código-fonte do contrato) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`lib.rs`](lib.rs) — O contrato entre bootloader e kernel: os tipos `BootInfo`, `EstadoAnimacao`, `RegiaoMemoria` e `HoraBoot`, todos `repr(C)` (layout fixo na memória, byte a byte igual nos dois programas). *(tipo: código)*

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../../docs/manual/09-mapa-do-projeto.md).
