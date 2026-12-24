# `bootloader/src/` — Código-fonte do bootloader

Um arquivo só, comentado passo a passo. Entra código Rust `no_std` do alvo UEFI. Não entra asset (fica em `bootloader/assets/`) nem código do kernel.

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `bootloader/src/` (código-fonte do bootloader) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`main.rs`](main.rs) — Todo o bootloader num arquivo só, comentado passo a passo: abre a tela GOP do firmware, toca a animação real da logo, lê o Esc (modo detalhado), carrega `EFI/BOOT/KERNEL.ELF` da partição EFI interpretando o ELF, monta o `BootInfo`, sai dos boot services e salta para o kernel sem apagar a tela. *(tipo: código)*

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../../docs/manual/09-mapa-do-projeto.md).
