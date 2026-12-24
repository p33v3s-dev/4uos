# `comum/` — O contrato bootloader↔kernel

A crate compartilhada com os tipos da entrega de controle (`BootInfo`). Entra só o contrato, sem dependências e sem `std`. Não entra comportamento: quem age é bootloader e kernel.

## Arquivos desta pasta

- [`Cargo.toml`](Cargo.toml) — Ficha da crate `comum`: sem dependências e sem `std`, para compilar nos dois alvos (UEFI do bootloader e bare-metal do kernel). *(tipo: configuração)*
- [`README.md`](README.md) — Explica a pasta `comum/` (o contrato bootloader↔kernel) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*

## Subpastas

- [`src/`](src/) — Código-fonte do contrato: O `lib.rs` com os tipos `repr(C)` da entrega.

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../docs/manual/09-mapa-do-projeto.md).
