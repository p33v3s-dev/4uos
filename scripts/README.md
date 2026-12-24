# `scripts/` — Scripts de construção e prova

Os comandos do projeto em forma de script comentado: gerar assets, compilar e montar a imagem, gerar a ISO e rodar no QEMU. Entra script executável didático. Não entra código do sistema nem artefato gerado (vai para `build/`, fora do Git).

## Arquivos desta pasta

- [`README.md`](README.md) — Explica a pasta `scripts/` (scripts de construção e prova) e lista seus arquivos, apontando para o mapa completo do projeto. *(tipo: documento)*
- [`build-image.sh`](build-image.sh) — Compila bootloader e kernel e monta a imagem FAT/EFI bootável (`build/4uos.img`) com `EFI/BOOT/BOOTX64.EFI` e `EFI/BOOT/KERNEL.ELF` dentro, usando mtools sem montar nada. *(tipo: código)*
- [`gerar-assets.py`](gerar-assets.py) — O gerador de todos os assets visuais: converte a arte real da logo, o GIF da animação e as fontes Noto Sans nos formatos crus que bootloader e kernel embutem (`.alpha`, `.rgb`, `.bin` e os `.rs` de dimensões). *(tipo: código)*
- [`gerar-iso.sh`](gerar-iso.sh) — Gera a ISO bootável UEFI da release (`build/4uos-<versão>.iso` + `.sha256`), empacotando a imagem EFI como CD El Torito com xorriso. *(tipo: código)*
- [`run-qemu.sh`](run-qemu.sh) — Roda a imagem no QEMU com firmware UEFI OVMF, sem janela, espera alguns segundos, fotografa a tela pelo monitor do QEMU (screendump) e encerra. *(tipo: código)*

Mapa completo, com cada pasta e cada arquivo do projeto: [docs/manual/09-mapa-do-projeto.md](../docs/manual/09-mapa-do-projeto.md).
