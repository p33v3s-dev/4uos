# Projeto 1 — 4UOS, sistema operacional do zero

## Etapa 7 — Planejamento e aprovação

Data: 23 de dezembro de 2026. Estado: rascunho para aprovação do criador. **Nada é executado antes do “pode”.**

## Entregas pequenas (MVP em fatias verificáveis)

| Entrega | O que entrega | Critério de aceite | Requisitos |
|---|---|---|---|
| v0.1.0 — Acorda | Ferramentas instaladas, repositório local estruturado, bootloader UEFI em Rust que desenha na tela (framebuffer) e para. | Imagem boota no QEMU+OVMF e mostra a tela inicial do 4UOS. | RF-01 (parcial) |
| v0.2.0 — Kernel assume | Bootloader carrega o kernel, entrega BootInfo, sai dos boot services; kernel continua a animação sem piscar e escreve mensagens próprias (Esc detalhado do kernel). | Kernel roda fora dos boot services, animação contínua na transição e mensagens reais no QEMU. | RF-01, RF-02, RF-03 |
| v0.1.2 — Esc detalhado | Esc alterna o modo detalhado na abertura (antecipado: Ctrl+Alt+Del reinicia ou entra na BIOS). | Esc mostra mensagens reais e Esc de novo volta, no QEMU. | RF-03 |
| v0.3.0 — Ambiente gráfico | A pedido do criador ("continua o kernel, quero o ambiente gráfico"), antecipa em demonstração funcional: login (senha pública `4uos`), área de trabalho estilo KDE, janela do relógio, mouse PS/2, RTC e Shell Ctrl+Alt+F2/F1. Hash de senha, interrupções e processo separado seguem nas entregas próprias. | Login → desktop → relógio arrastável → Shell e volta, no QEMU. | RF-02, RF-03, RF-04 (demo), RF-06, RF-07, RF-08 (demo), RF-09 (parcial), RF-11 |
| v0.4.0 — Entrada e relógio de hardware | Drivers PS/2 (teclado/mouse), RTC e temporizador; interrupções. | Teclas, mouse e hora lidos e mostrados em tela de diagnóstico. | RF-09, RF-10 (parcial) |
| v0.5.0 — Login | Tela de login idêntica ao Windows no layout, validação de senha (hash), Shell de texto com Ctrl+Alt+F2/F1 só com login. | Senha certa entra, errada não; Shell abre e volta sem perder a tela. | RF-04, RF-05, RF-11 |
| v0.6.0 — Área de trabalho | Janelas e barra de tarefas estilo KDE. | Abrir, mover, focar e fechar janela; barra mostra programas e hora. | RF-06, RF-07 |
| v0.7.0 — Relógio | Programa relógio como processo separado, via chamadas de sistema. | Relógio abre pela barra e atualiza a cada segundo. | RF-08, RF-10 |
| v1.0.0 — Experiência completa | As quatro telas do conceito aprovado, documentação e retrospectiva. | Fluxo completo: abertura → login → área de trabalho → relógio, com Shell alternável. | Todos |

Cada entrega: branch curta, testes, documentação didática da peça, merge na `main`, tag SemVer e CHANGELOG. Rollback é voltar à tag anterior.

**Regra da ISO (decidida pelo criador em 2026-12-23): toda release tem que ter uma ISO bootável UEFI anexada** (`4uos-<versão>.iso` + `.sha256`), gerada por `scripts/gerar-iso.sh` e testada como CD-ROM no QEMU+OVMF antes de publicar, para o criador baixar e testar em casa numa máquina virtual. Como testar: [docs/como-testar.md](../como-testar.md).

## Plano exato da primeira entrega (v0.1.0 — Acorda)

Se o criador disser “pode”, eu faço **só isto**, nesta ordem:

1. Instalar na VM: Rust via rustup (com alvos `x86_64-unknown-uefi` e `x86_64-unknown-none`), QEMU, OVMF e utilitários de imagem FAT. Registrar as versões instaladas.
2. Criar a pasta local do projeto com Git e a estrutura aprovada (`bootloader/`, `kernel/`, `drivers/`, `shell/`, `userland/`, `assets/`, `docs/`, `tests/`), README inicial e LICENSE BSD 2-Clause.
3. Copiar para `docs/` os documentos das etapas 1–7 já aprovados.
4. Escrever o bootloader UEFI mínimo em Rust: obtém o framebuffer GOP, desenha a tela inicial do 4UOS (fundo e nome/logo) e para com segurança.
5. Gerar a imagem bootável por script versionado e testar no QEMU+OVMF, capturando a tela como prova.
6. Documentar didaticamente o que foi feito (o que é UEFI, GOP, framebuffer) e mostrar tudo ao criador antes de qualquer publicação.

**Não** faz parte desta entrega: criar repositório no GitHub, publicar qualquer coisa, kernel, login, janelas ou relógio. Repositório público e publicação pedem aprovação separada, com tudo mostrado antes.

## Decisões que o plano assume (confirmar no “pode”)

- D-03: repositório único com pastas por módulo, começando **local**; GitHub `p33v3s-dev/4uos` só depois, com aprovação separada.
- D-04: instalar as ferramentas agora, como parte da v0.1.0.
- D-01 encerrada: Ctrl+Alt+Del descartado (reinicia/BIOS), modo detalhado é Esc. D-02 (onde guardar o verificador de senha) só precisa ser decidida na v0.5.0.

## Critério de saída da etapa 7

Entregas e plano exato da v0.1.0 aprovados pelo criador com o “pode”. Só então começa a etapa 8 (implementação em branch curta).
