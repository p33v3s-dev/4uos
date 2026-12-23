# Projeto 1 — 4UOS, sistema operacional do zero

## Etapa 5 — Projeto lógico

Data: 23 de dezembro de 2026. Estado: **aprovada pelo criador em 2026-12-23**.

Aqui a gente define **módulos, interfaces, dados e fluxos** — a lógica do sistema, ainda sem amarrar pastas, versões de ferramenta ou comandos (etapa 6).

## Módulos e responsabilidades

| Módulo | Responsabilidade única | Requisitos |
|---|---|---|
| `bootloader` | Rodar no UEFI, carregar o kernel, obter framebuffer e mapa de memória, sair dos boot services e entregar o controle com um contrato claro (BootInfo). | RF-01 |
| `kernel/memoria` | Gerenciar memória física e virtual (páginas, alocador), isolar processos. | RF-10 |
| `kernel/interrupcoes` | Receber interrupções (teclado, mouse, temporizador) e despachar para os drivers. | RF-09, RF-10 |
| `kernel/processos` | Criar, agendar e encerrar processos; troca de contexto. | RF-10 |
| `kernel/chamadas` | Interface oficial dos programas com o kernel (chamadas de sistema). | RF-08, RF-10 |
| `drivers/tela` | Desenhar no framebuffer: pixels, retângulos, texto, imagens, animação da logo. | RF-02, RF-04, RF-06 |
| `drivers/teclado` | Ler PS/2, traduzir teclas e modificadoras (Ctrl+Alt+F1/F2); no bootloader, Esc via Simple Text Input do UEFI alterna o modo detalhado. | RF-03, RF-05, RF-09 |
| `drivers/mouse` | Ler PS/2, posição, botões e cursor. | RF-06, RF-09 |
| `drivers/relogio` | Ler RTC (data/hora) e temporizador (ritmo do sistema). | RF-07, RF-08 |
| `shell/login` | Tela de login, validação de senha e abertura da sessão. | RF-04, RF-05 |
| `shell/janelas` | Gerenciador de janelas: abrir, mover, focar, fechar, desenhar molduras. | RF-06 |
| `shell/barra` | Barra de tarefas: lançador, botões, ícones e relógio/data. | RF-07 |
| `shell/console` | Shell de texto: inicialmente só login com usuário e senha (comandos em entregas futuras); alterna com a tela gráfica via Ctrl+Alt+F2/F1 sem perder a sessão. | RF-11 |
| `userland/relogio` | Programa relógio: pede a hora ao kernel e desenha na própria janela. | RF-08 |

Regra de dependência: módulos de cima pedem aos de baixo por interfaces; nenhum programa acessa hardware direto; `unsafe` concentrado em módulos pequenos de hardware (RNF-01, RNF-02).

```mermaid
flowchart TB
    relogio["userland/relogio"] --> chamadas["kernel/chamadas"]
    shell["shell: login, janelas, barra"] --> chamadas
    chamadas --> processos["kernel/processos"]
    chamadas --> memoria["kernel/memoria"]
    interrupcoes["kernel/interrupcoes"] --> drivers["drivers: tela, teclado, mouse, relogio"]
    processos --> memoria
    boot["bootloader"] -->|"BootInfo"| memoria
    boot --> drivers
```

## Interfaces principais (contratos)

- **BootInfo** (bootloader → kernel): framebuffer (endereço, largura, altura, formato), mapa de memória, hora inicial do RTC. É o único contrato entre os dois; se mudar, os dois mudam juntos no mesmo repositório.
- **Eventos de entrada** (drivers → shell): tecla pressionada/solta com modificadoras; mouse moveu/clicou; tique do temporizador. O shell nunca lê hardware, só consome eventos.
- **Desenho** (shell/programas → driver de tela via kernel): desenhar retângulo, texto e imagem numa janela; o kernel compõe a tela final.
- **Chamadas de sistema** (programas → kernel): obter data/hora, desenhar na janela, ler eventos, encerrar. Lista curta, documentada e versionada.

## Dados lógicos

| Dado | Conteúdo | Observação |
|---|---|---|
| BootInfo | Framebuffer, mapa de memória, RTC inicial | Passa uma vez, no boot. |
| Usuário | Nome exibido, avatar, verificador de senha (hash, nunca texto puro) | D-02 define onde fica guardado. |
| Sessão | Usuário logado, janelas abertas, programa focado | Existe só após login válido. |
| Janela | Dono (processo), posição, tamanho, título, estado | Gerenciada pelo shell. |
| Evento | Tipo, tecla/botão, modificadoras, posição do mouse, instante | Fila única de entrada. |
| Relógio | Data e hora atuais | Fonte: RTC + temporizador. |

## Fluxos lógicos

1. **Boot:** bootloader monta o BootInfo → kernel inicializa memória, interrupções e drivers → logo animada → shell de login.
2. **Modo detalhado:** Esc na abertura (Simple Text Input do UEFI no bootloader; driver de teclado depois) → troca a vista para mensagens de boot; Esc de novo volta (RF-03). Ctrl+Alt+Del foi descartado: reinicia ou entra na BIOS.
3. **Login:** shell coleta a senha → kernel confere o verificador → sessão abre e a área de trabalho aparece (RF-04, RF-05).
4. **Abrir programa:** barra de tarefas pede ao kernel para criar o processo relógio → shell cria a janela → relógio pede a hora por chamada de sistema e desenha (RF-07, RF-08).
5. **Alternar console:** driver de teclado detecta Ctrl+Alt+F2 no login ou na área de trabalho → tela gráfica é guardada e o Shell de texto assume; Ctrl+Alt+F1 restaura a tela gráfica exatamente como estava (RF-11).

## Decisões de arquitetura (ADRs iniciais)

- **ADR-001 — Bootloader próprio UEFI:** aprender a entrega firmware→kernel; bootloader pronto esconderia a lição. Consequência: mais trabalho inicial, controle total do contrato BootInfo.
- **ADR-002 — Tudo em Rust `no_std`:** segurança de memória pelo compilador; assembly só dentro do Rust, isolado. Consequência: curva de aprendizado do Rust bare-metal, sem `std`.
- **ADR-003 — Desenho por software no framebuffer GOP:** sem aceleração de GPU no início; simples e didático. Consequência: animações e desfoque precisam ser econômicos.
- **ADR-004 — PS/2 + RTC antes de USB:** hardware clássico, documentado e presente no QEMU. Consequência: hardware real moderno fica para depois.
- **ADR-005 — Um repositório, módulos em pastas:** bootloader e kernel evoluem e são testados juntos. Consequência: disciplina de branches e versionamento único (a confirmar, D-03).

## Critério de saída da etapa 5

Módulos, interfaces, dados, fluxos e ADRs aprovados pelo criador. Só então segue para a etapa 6 (projeto físico: tecnologias, pastas, infraestrutura, segurança e plano de testes).
