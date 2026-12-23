# Projeto 1 — 4UOS, sistema operacional do zero

## Etapa 6 — Projeto físico

Data: 23 de dezembro de 2026. Estado: **aprovada pelo criador em 2026-12-23**.

Aqui a lógica vira **coisa concreta**: tecnologias, pastas, imagem bootável, segurança e testes. Nada é instalado ou criado até o plano da etapa 7 ser aprovado.

## Tecnologias

| Peça | Escolha | Por quê |
|---|---|---|
| Linguagem | Rust `no_std` em tudo | Decisão do criador: o mais seguro (RNF-01). |
| Bootloader | Rust, alvo `x86_64-unknown-uefi`, crate `uefi` | Alvo UEFI oficial do Rust; interface segura com o firmware. |
| Kernel e drivers | Rust, alvo `x86_64-unknown-none` | Bare-metal sem `std`; controle total do hardware. |
| Programas | Rust `no_std`, binários próprios do 4UOS | Mesmo idioma do kernel; chamadas de sistema documentadas. |
| Assembly | Só dentro do Rust (`core::arch::asm`, `global_asm!`) | Pontos que o hardware exige, isolados e documentados. |
| Imagem bootável | Partição EFI em FAT com o bootloader em `EFI/BOOT/BOOTX64.EFI` e o kernel como arquivo | É o formato que o UEFI sabe iniciar. |
| Bancada de testes | QEMU + OVMF (firmware UEFI) | Emula o PC completo; sem KVM na VM, emulação por software. |
| Ferramentas a instalar | rustup (rustc/cargo + alvos), QEMU, OVMF, utilitários de imagem FAT | Hoje ausentes na VM; instalação é preparação da etapa 7, com aprovação. |

Versões exatas são fixadas e registradas no repositório na primeira entrega (arquivo de toolchain), para o build ser reproduzível.

## Estrutura de pastas prevista (repositório único, D-03)

```text
4uos/
├── README.md
├── LICENSE                  (BSD 2-Clause; nome/chave só aqui)
├── bootloader/              (Rust UEFI)
├── kernel/                  (memoria, interrupcoes, processos, chamadas)
├── drivers/                 (tela, teclado, mouse, relogio)
├── shell/                   (login, janelas, barra)
├── userland/
│   └── relogio/
├── assets/                  (logo e artes próprias, arquivos novos sempre)
├── docs/                    (etapas, ADRs, diagramas Mermaid)
├── tests/                   (unitarios, integracao, e2e no QEMU)
└── .github/workflows/       (CI: build + testes)
```

## Infraestrutura e processo

- Git local primeiro; repositório no GitHub `p33v3s-dev/4uos` quando o criador aprovar (nome aparentemente livre na checagem de 2026-12-23).
- `main` sagrada e íntegra; branches curtas `feat/`, `fix/`, `docs/`; merge só via PR com critério de aceite e CI verde.
- Conventional Commits; SemVer + tags + releases + CHANGELOG; rollback pela última tag boa.
- Build reproduzível: toolchain fixada, comandos documentados, imagem gerada por script versionado.

## Segurança física

- Senha guardada só como verificador (hash com sal); nunca texto puro em código, imagem ou repositório (RNF-03, D-02).
- `unsafe` mínimo, comentado e revisado; o compilador barra o resto (RNF-02).
- Artes e ícones próprios; nada de Microsoft/KDE (RNF-06).
- Credenciais fora do repositório; nada publicado sem mostrar e receber o “pode” (RN-05).

## Plano de testes (pirâmide)

| Nível | O que testa | Exemplo |
|---|---|---|
| Unitário | Lógica pura em Rust, fora do kernel | Conversão de data/hora do RTC; tradução de teclas. |
| Integração | Módulos conversando por interface | Driver de teclado gerando evento que o shell consome. |
| Ponta a ponta (QEMU) | A imagem boota e a tela responde | Boot até a logo animada; login com senha certa/errada; relógio abre e atualiza; Ctrl+Alt+F2 abre o Shell no login e na área de trabalho e Ctrl+Alt+F1 volta sem perder a sessão. |

Cada requisito RF tem pelo menos um teste correspondente (rastreabilidade requisito → teste, etapa 9).

## Critério de saída da etapa 6

Tecnologias, pastas, infraestrutura, segurança e plano de testes aprovados pelo criador. Só então segue para a etapa 7 (planejamento: entregas pequenas/MVP e plano exato para o “pode”).
