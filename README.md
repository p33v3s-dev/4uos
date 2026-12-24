# 4UOS

**4UOS** pronuncia-se *for-you-OS* — “para você” em inglês, em estilo código (4 = *for*, U = *you*), no padrão macOS/iOS.

Um sistema operacional construído do zero, peça por peça, documentado de forma didática, para o criador entender como tudo funciona nos mínimos detalhes — do primeiro byte que o processador executa até um programa rodando sobre o sistema.

> Projeto de aprendizagem do [P33V3S](https://github.com/p33v3s-dev/p33v3s). Não é um produto para vender.

## Experiência final desejada

1. Tela de abertura com a logo animada do P33V3S, sem círculo de carregamento.
2. **Esc** durante a abertura alterna o modo detalhado, com mensagens do que está acontecendo (Esc foi escolhido pelo criador porque Ctrl+Alt+Del reinicia a máquina ou entra na BIOS).
3. Tela de login idêntica à do Windows no layout, com arte e cores próprias.
4. Área de trabalho com janelas e barra de tarefas parecida com a do KDE, começando pelo programa relógio.
5. **Ctrl+Alt+F2** abre o Shell (console de texto, inicialmente só com login) e **Ctrl+Alt+F1** volta à tela gráfica.

## Direção técnica

- x86-64, UEFI, bootloader próprio, framebuffer GOP.
- **Tudo em Rust `no_std`** — bootloader, kernel, drivers e programas; `unsafe` mínimo, justificado e comentado.
- QEMU + OVMF como bancada de testes; PS/2 e RTC para entrada e relógio.
- Licença BSD 2-Clause.

## Documentação

Seguimos a metodologia de 12 etapas do P33V3S:

- [Etapa 1 — Ideia e objetivo](docs/etapas/etapa-01-ideia-e-objetivo.md)
- [Etapa 2 — Pesquisa com evidências](docs/etapas/etapa-02-pesquisa.md)
- [Etapa 3 — Requisitos](docs/etapas/etapa-03-requisitos.md)
- [Etapa 4 — Projeto conceitual](docs/etapas/etapa-04-projeto-conceitual.md)
- [Etapa 5 — Projeto lógico](docs/etapas/etapa-05-projeto-logico.md)
- [Etapa 6 — Projeto físico](docs/etapas/etapa-06-projeto-fisico.md)
- [Etapa 7 — Planejamento](docs/etapas/etapa-07-planejamento.md)

## Como testar

Toda release tem uma ISO bootável UEFI anexada para testar em casa numa máquina virtual (VirtualBox, VMware ou QEMU). Passo a passo em [docs/como-testar.md](docs/como-testar.md).

## Estado

Etapas 1–7 aprovadas. Entrega atual: **v0.3.0 — Ambiente gráfico** — abertura animada sem piscar, fade para o login idêntico ao Windows no layout (senha de demonstração `4uos`), área de trabalho estilo KDE com barra de tarefas, janela do programa relógio arrastável, mouse PS/2, RTC e Shell de texto com Ctrl+Alt+F2/F1, testado no QEMU+OVMF. Detalhes em [docs/entregas/v0.3.0/ambiente-grafico.md](docs/entregas/v0.3.0/ambiente-grafico.md) e nas entregas anteriores em `docs/entregas/`.

![Área de trabalho do 4UOS no QEMU](docs/entregas/v0.3.0/area-de-trabalho.png)

![Boot animado do 4UOS no QEMU](docs/entregas/v0.1.0/boot-animado.gif)

## Licença

[BSD 2-Clause](LICENSE).
