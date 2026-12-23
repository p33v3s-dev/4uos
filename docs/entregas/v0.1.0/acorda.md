# v0.1.0 — Acorda

Primeira entrega do 4UOS: o bootloader UEFI em Rust acorda a máquina
emulada, desenha a tela inicial e para com segurança. Critério de aceite
(etapa 7): **imagem boota no QEMU+OVMF e mostra a tela inicial do 4UOS** —
cumprido, com a prova em [`tela-inicial.png`](tela-inicial.png).

![Tela inicial do 4UOS no QEMU](tela-inicial.png)

## O que é UEFI, GOP e framebuffer

- **UEFI** é o firmware dos computadores atuais: o programa que mora na
  placa-mãe, acorda o hardware e procura um sistema para iniciar. Ele
  procura um arquivo chamado `EFI/BOOT/BOOTX64.EFI` numa partição FAT —
  esse arquivo é o nosso bootloader. Quando o encontra, carrega e chama a
  função `efi_main`, entregando uma **tabela do sistema** com os serviços
  do firmware.
- **GOP (Graphics Output Protocol)** é o protocolo de tela do UEFI. Como
  o UEFI não garante modo texto, a forma oficial de desenhar é pedir esse
  protocolo ao firmware (função `LocateProtocol`, pelo GUID dele).
- **Framebuffer** é a memória da tela: um bloco de memória onde cada
  número de 4 bytes é um pixel. Escrever um valor ali acende o pixel na
  cor correspondente. O GOP informa onde esse bloco fica, a resolução
  (no nosso teste, 1280×800), quantos pixels há por linha na memória e a
  ordem das cores (RGB ou BGR).

## O que o código faz

Arquivo único e didático: [`bootloader/src/main.rs`](../../../bootloader/src/main.rs),
Rust `no_std`, **sem dependências** — falar direto com o GOP nesta
primeira entrega ensina exatamente o que o firmware entrega (a crate
`uefi` pode entrar depois, com o contrato já entendido).

1. `efi_main` recebe a tabela do sistema e desliga o **watchdog** do
   firmware (sem isso, ele resetaria a máquina achando que travamos).
2. Pede o protocolo GOP com `LocateProtocol` e lê o modo de vídeo:
   endereço do framebuffer, resolução e formato de pixel.
3. Desenha por software: fundo roxo quase preto, esfera com olhos roxo
   neon (identidade própria, desenhada por código), o nome **4UOS**,
   o subtítulo **FOR-YOU-OS** e a versão, com uma fonte bitmap 5×7
   própria. Todo desenho recorta nas bordas da tela.
4. Para com segurança num loop de `hlt`: o processador dorme sem gastar
   energia e nunca devolvemos o controle ao firmware sem querer.

Regra do projeto cumprida: `unsafe` só onde o UEFI exige (ler as tabelas
do firmware, chamar `LocateProtocol`/watchdog e escrever pixels), cada
bloco com comentário em português explicando por que é necessário e por
que é seguro. Todo o desenho acima disso é Rust seguro.

## Ferramentas e versões instaladas

Instaladas na VM (Ubuntu 24.04) em 2026-12-23:

| Ferramenta | Versão |
|---|---|
| rustc | 1.100.1 (20ddd0171 2026-11-25) |
| cargo | 1.100.1 (3acc79c0c 2026-11-05) |
| Alvos Rust | `x86_64-unknown-uefi`, `x86_64-unknown-none` (e o da VM) |
| QEMU (`qemu-system-x86`) | 8.2.2 (1:8.2.2+ds-0ubuntu1.20) |
| OVMF | 2024.02-2ubuntu0.10 |
| mtools | 4.0.43-1build1 |
| dosfstools | 4.2-1.1build1 |

A toolchain Rust está fixada em [`rust-toolchain.toml`](../../../rust-toolchain.toml)
para o build ser reproduzível.

## Como compilar e testar

```bash
scripts/build-image.sh   # compila e gera build/4uos.img (FAT com EFI/BOOT/BOOTX64.EFI)
scripts/run-qemu.sh      # roda no QEMU+OVMF e salva o screenshot da tela
```

O `build-image.sh` compila o bootloader, cria um arquivo-imagem FAT de
64 MiB com `mkfs.fat` e copia o bootloader para `EFI/BOOT/BOOTX64.EFI`
com as mtools, sem montar nada. O `run-qemu.sh` emula um PC (QEMU, máquina
q35, 256 MiB) com o firmware OVMF, espera o bootloader desenhar, fotografa
a tela pelo monitor do QEMU (`screendump`) e encerra.

## Resultado

- Bootloader compilado: `bootloader.efi` com 4.608 bytes, sem warnings.
- Imagem `build/4uos.img` gerada com `EFI/BOOT/BOOTX64.EFI` dentro
  (conferido com `mdir`).
- QEMU+OVMF bootou a imagem e a tela inicial apareceu limpa, sem lixo:
  esfera roxo neon, **4UOS**, **FOR-YOU-OS**, **V0.1.0 - ACORDA** em
  1280×800. Prova: [`tela-inicial.png`](tela-inicial.png),
  conferida visualmente.

## Limitações honestas desta entrega

- Ainda não há kernel: o bootloader desenha e para. Carregar o kernel e
  sair dos boot services é a v0.2.0.
- A fonte bitmap só tem os caracteres da tela inicial; texto de verdade
  vem com o driver de tela nas próximas entregas.
- Emulação por software (a VM não tem `/dev/kvm`): funciona, só é mais
  lenta que hardware real — suficiente para esta fase.
