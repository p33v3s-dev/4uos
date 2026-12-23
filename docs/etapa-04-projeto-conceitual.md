# Projeto 1 — 4UOS, sistema operacional do zero

## Etapa 4 — Projeto conceitual

Data: 23 de dezembro de 2026. Estado: **aprovada pelo criador em 2026-12-23**.

Aqui a gente desenha **o que o 4UOS é** e **como as peças se relacionam**, sem ainda decidir código, pastas ou tecnologias em detalhe (isso é das etapas 5 e 6).

## Domínio em uma frase

O 4UOS é a ponte entre o hardware e a pessoa: ele acorda a máquina, protege a entrada com login, organiza a tela em janelas e barra de tarefas, e deixa programas (começando pelo relógio) rodarem com segurança sobre o kernel.

## Atores e fronteiras

- **Usuário:** liga a máquina, digita a senha, usa mouse e teclado, abre programas.
- **Firmware UEFI:** entrega a máquina ao nosso bootloader (framebuffer, mapa de memória).
- **Hardware (emulado no QEMU):** processador x86-64, memória, tela (framebuffer), teclado e mouse PS/2, RTC (relógio), temporizador.
- **Programas (userland):** rodam sobre o kernel, sem acesso direto ao hardware; o primeiro é o relógio.

Fora da fronteira (não-objetivos): rede, USB, compatibilidade com Windows/Linux/FreeBSD, hardware real no início.

## Diagrama de contexto (C4, nível 1)

```mermaid
flowchart TB
    usuario["Usuário"]
    firmware["Firmware UEFI (OVMF)"]
    subgraph sistema["4UOS"]
        boot["Bootloader"]
        kernel["Kernel"]
        shell["Ambiente gráfico<br/>(login, janelas, barra de tarefas)"]
        relogio["Programa relógio"]
    end
    hardware["Hardware emulado (QEMU)<br/>CPU, memória, tela, PS/2, RTC"]
    firmware -->|"entrega framebuffer e mapa de memória"| boot
    boot -->|"carrega e entrega o controle"| kernel
    kernel -->|"desenha e recebe entrada"| shell
    shell -->|"abre e gerencia"| relogio
    usuario -->|"senha, mouse, teclado"| shell
    kernel <-->|"drivers"| hardware
    shell -->|"mostra data e hora"| usuario
```

## Conceitos do domínio

| Conceito | O que é, em português claro |
|---|---|
| Bootloader | O primeiro código nosso que roda: prepara tudo e entrega a máquina ao kernel. |
| Kernel | O coração do sistema: manda na memória, nas interrupções, no tempo e nos processos. |
| Framebuffer | A memória da tela: cada pixel é um número que a gente escreve para desenhar. |
| Driver | O tradutor entre o kernel e um hardware (teclado, mouse, relógio). |
| Processo | Um programa rodando, isolado dos outros, pedindo serviços ao kernel. |
| Chamada de sistema | O pedido oficial que um programa faz ao kernel (ex.: “que horas são?”). |
| Sessão | O período entre o login e a saída: é quando a área de trabalho existe. |
| Janela | Um retângulo da tela que pertence a um programa, gerenciado pelo ambiente gráfico. |
| Barra de tarefas | A faixa fixa com lançador, programas abertos e relógio/data. |
| Modo detalhado | A vista de mensagens de boot revelada com Ctrl+Alt+Del durante a abertura. |
| Shell (console) | A tela de texto de comandos, aberta com Ctrl+Alt+F2 a partir do login ou da área de trabalho; Ctrl+Alt+F1 volta à tela gráfica. É o segundo rosto do sistema: gráfico para usar, texto para comandar e aprender. |

## Fluxo principal (conceitual)

1. **Acordar:** firmware → bootloader → kernel assume, logo animada na tela (RF-01, RF-02).
2. **Observar (opcional):** Ctrl+Alt+Del mostra o modo detalhado (RF-03).
3. **Entrar:** tela de login valida a senha e abre a sessão (RF-04, RF-05).
4. **Usar:** área de trabalho com janelas e barra de tarefas; abrir o relógio, que pede a hora ao kernel e desenha na sua janela (RF-06 a RF-10).

## Regras conceituais

- Só o kernel fala direto com o hardware; programas pedem, nunca invadem (segurança, RNF-02/RNF-03).
- Sem login válido, não existe sessão nem área de trabalho (RF-05).
- A identidade visual é própria do P33V3S; familiaridade de layout não é cópia de arte (RNF-06).
- Cada conceito acima vira módulo e documento didático nas etapas seguintes (RNF-04).

## Critério de saída da etapa 4

Domínio, atores, fronteiras, diagrama de contexto, glossário e fluxo principal aprovados pelo criador. Só então segue para a etapa 5 (projeto lógico: módulos, interfaces, dados, fluxos e ADRs).
