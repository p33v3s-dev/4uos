# Projeto 1 — 4UOS, sistema operacional do zero

## Etapa 3 — Elicitação de requisitos

Data: 23 de dezembro de 2026. Estado: **aprovada pelo criador em 2026-12-23**.

Nome do sistema: **4UOS** (*for-you-OS*, “para você”), escolhido pelo criador em 2026-12-23.

## Requisitos funcionais (RF)

| ID | Requisito | Critério de aceite |
|---|---|---|
| RF-01 | O 4UOS inicia por UEFI x86-64 com bootloader próprio, que carrega o kernel, obtém framebuffer (GOP) e mapa de memória, sai dos boot services e entrega o controle ao kernel. | No QEMU+OVMF, a imagem boota e o kernel assume a tela sem depender de bootloader de terceiros. |
| RF-02 | Tela de abertura com a logo animada do P33V3S rodando, sem círculo de carregamento embaixo da logo. | A animação roda contínua durante a abertura, inteira e sem corte, como no conceito aprovado. |
| RF-03 | Durante a abertura, **Esc** alterna o modo detalhado, com mensagens do que está acontecendo, como no Linux; Esc de novo volta à abertura. Esc foi escolhido pelo criador porque Ctrl+Alt+Del reinicia a máquina ou entra na BIOS. | Pressionar Esc mostra as mensagens de boot; Esc de novo volta à tela animada. |
| RF-04 | Tela de login idêntica à do Windows no layout: fundo desfocado em tela cheia, avatar circular central com a logo, nome do usuário, campo de senha com seta, “Esqueci minha senha”, “Opções de entrada” e ícones de acessibilidade, rede e energia no canto inferior direito — com arte e cores próprias. | A tela reproduz o layout do conceito aprovado, sem copiar artes, ícones ou marcas da Microsoft. |
| RF-05 | O login valida a senha do usuário antes de liberar a área de trabalho. | Senha correta entra; senha errada não entra e mostra aviso. A senha nunca é guardada em texto puro (ver decisão aberta D-02). |
| RF-06 | Área de trabalho gráfica com janelas que podem ser abertas, movidas, focadas e fechadas. | Abrir, arrastar, focar e fechar uma janela funciona com mouse e teclado. |
| RF-07 | Barra de tarefas parecida com a do KDE: lançador, botões dos programas abertos, ícones para abrir programas e relógio/data à direita. | A barra mostra programas abertos, permite abrir programas e exibe data e hora atualizadas. |
| RF-08 | Primeiro programa: relógio, mostrando data e hora em janela em estilo familiar ao Windows. | O relógio abre pela barra de tarefas e atualiza a cada segundo, a partir do RTC. |
| RF-09 | Entrada por teclado e mouse PS/2, incluindo teclas modificadoras (Ctrl, Alt) para Ctrl+Alt+F1/F2. | Digitar a senha, usar o mouse nas janelas e alternar o Shell funcionam no QEMU. |
| RF-10 | O kernel gerencia memória, interrupções, temporizador e processos, e oferece aos programas uma interface (chamadas de sistema) documentada. | O programa relógio roda como processo separado, usando só a interface documentada. |
| RF-11 | A qualquer momento na tela de login ou na área de trabalho, **Ctrl+Alt+F2** abre o Shell (console de texto) e **Ctrl+Alt+F1** volta à tela gráfica, como nos consoles virtuais do Linux. Inicialmente o Shell não faz nada além de logar com usuário e senha (decisão do criador, 2026-12-23); comandos vêm em entregas futuras. | Na tela de login e na área de trabalho, Ctrl+Alt+F2 mostra o Shell pedindo usuário e senha; login válido é aceito e inválido é recusado; Ctrl+Alt+F1 retorna exatamente à tela gráfica anterior, sem perder a sessão nem as janelas abertas. |

## Requisitos não funcionais (RNF)

| ID | Requisito | Critério de aceite |
|---|---|---|
| RNF-01 | Tudo em Rust `no_std` (bootloader, kernel, drivers e programas); assembly só dentro do Rust, isolado e documentado. | Nenhum arquivo `.asm`/`.S` solto; trechos de assembly ficam em módulos pequenos com explicação. |
| RNF-02 | `unsafe` mínimo, justificado e comentado; o restante em Rust seguro. | Todo bloco `unsafe` tem comentário dizendo por que é necessário e por que é seguro. |
| RNF-03 | Segurança: senha nunca em texto puro; sem copiar artes, ícones ou marcas da Microsoft/KDE. | Revisão do código e das artes não encontra senha em texto puro nem material de terceiros. |
| RNF-04 | Didático: cada peça documentada em português claro, com diagramas, antes/durante/depois de construída. | O criador consegue explicar cada peça com as próprias palavras (retrospectiva da etapa 12). |
| RNF-05 | Entregas pequenas e verificáveis, testadas no QEMU+OVMF antes de avançar; `main` sempre íntegra, com rollback por tag. | Cada entrega tem critério de aceite demonstrado em teste; nenhuma entrega quebra a anterior. |
| RNF-06 | Visual super parecido com Windows/KDE na familiaridade e no capricho — se possível, até mais bonito — com identidade roxa própria do P33V3S. | As quatro telas seguem o conceito v5 aprovado pelo criador. |

## Regras de negócio (RN)

| ID | Regra |
|---|---|
| RN-01 | O 4UOS é projeto de aprendizagem: não é produto para vender e não é o futuro sistema desktop baseado em FreeBSD. |
| RN-02 | Licença BSD 2-Clause para o código próprio; nome e chave de identificação apenas no copyright da LICENSE; demais documentos dizem só “o criador”. |
| RN-03 | Bootloader e kernel no mesmo repositório próprio, em pastas por módulo (`bootloader/`, `kernel/`, `drivers/`, `userland/`, `docs/`, `tests/`) — a confirmar pelo criador (D-03). |
| RN-04 | Máquina virtual primeiro (QEMU+OVMF); hardware real só muito depois, com imagem separada. |
| RN-05 | Nada é publicado sem mostrar ao criador e receber o “pode”; artes nunca são substituídas, sempre arquivos novos com link no README. |

## Casos de uso principais

1. **Ligar o computador:** abertura com logo animada → (opcional) Esc mostra o modo detalhado e Esc de novo volta → tela de login → senha correta → área de trabalho.
2. **Abrir o relógio:** na área de trabalho, clicar no ícone do relógio na barra de tarefas → janela do relógio abre mostrando data e hora → fechar pela janela ou pela barra.
3. **Errar a senha:** digitar senha errada → aviso, permanece no login → tentar de novo.
4. **Abrir o Shell:** na tela de login ou na área de trabalho, pressionar Ctrl+Alt+F2 → console de texto abre → digitar comandos → Ctrl+Alt+F1 volta à tela gráfica como estava.

## Decisões abertas

- **D-01 (encerrada em 2026-12-23):** Ctrl+Alt+Del foi descartado pelo criador — reinicia a máquina ou entra na BIOS. O modo detalhado da abertura usa **Esc** (RF-03); comportamento pós-login fica para decidir na v0.5.0, sem essa combinação.
- **D-02:** como a senha é definida na primeira versão e onde/como é verificada sem texto puro (ex.: hash guardado em arquivo de configuração da imagem).
- **D-03:** confirmação da estrutura de repositório único com pastas por módulo, nome e visibilidade do repositório e momento de criá-lo.
- **D-04:** momento de instalar Rust, QEMU, OVMF e utilitários de imagem na VM (preparação da etapa 7).
- **D-05 (decidida pelo criador em 2026-12-23):** o Shell inicialmente só faz login com usuário e senha, sem comandos; comandos são entregas futuras.

## Critério de saída da etapa 3

Requisitos RF/RNF/RN, critérios de aceite, casos de uso e decisões abertas aprovados pelo criador. Só então segue para a etapa 4 (projeto conceitual).
