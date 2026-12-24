# 00 — Visão geral: o que é um sistema operacional

*Anterior: [índice do manual](README.md) · Próximo:
[01 — Como usar](01-como-usar.md)*

## A ideia em uma frase

Um **sistema operacional** é o programa que acorda o computador, organiza
a casa e deixa você (e os outros programas) usar a máquina sem precisar
falar diretamente com os circuitos. Windows, macOS, Linux e FreeBSD são
sistemas operacionais. O **4UOS** é um sistema operacional construído do
zero, peça por peça, para o criador entender como tudo funciona nos
mínimos detalhes — do primeiro byte que o processador executa até um
programa rodando sobre o sistema.

Pense num prédio comercial:

- O **hardware** (processador, memória, tela, teclado, mouse, disco) é o
  prédio em si: concreto, fiação, encanamento. Sozinho, não faz nada.
- O **sistema operacional** é a administração do prédio: portaria que
  controla quem entra (login), zeladoria que distribui energia e água
  (memória e processador para cada programa), elevadores e corredores
  (janelas e barra de tarefas) e regras para ninguém invadir a sala do
  vizinho (isolamento entre programas).
- Os **programas** (navegador, editor, relógio) são as empresas que
  alugam salas: eles pedem serviços à administração em vez de mexer na
  fiação por conta própria.

Sem sistema operacional, cada programa teria que saber ligar a tela,
ler o teclado circuito a circuito e brigar com os outros pela memória.
Com ele, o programa só pede: “que horas são?”, “desenha isto na minha
janela”, “me avisa quando clicarem”. Quem sabe fazer é o sistema.

## As peças, uma por uma

Um sistema operacional não é um programa só: é uma cadeia de peças, cada
uma com um trabalho bem definido. No 4UOS são estas, na ordem em que
entram em cena quando você liga a máquina:

```mermaid
flowchart LR
    subgraph maquina["A máquina (real ou virtual)"]
        fw["1. Firmware UEFI"]
        bl["2. Bootloader"]
        ke["3. Kernel"]
        dr["4. Drivers"]
        sh["5. Ambiente gráfico<br/>e Shell de texto"]
        pr["6. Programas"]
    end
    fw -->|"carrega do disco"| bl
    bl -->|"carrega e entrega<br/>o controle"| ke
    ke -->|"comanda"| dr
    ke -->|"hospeda"| sh
    sh -->|"abre e gerencia"| pr
    dr -.->|"tela, teclado,<br/>mouse, relógio"| sh
```

### 1. Firmware UEFI — o porteiro que já mora no prédio

Antes de qualquer sistema operacional existir, a placa-mãe já tem um
programa gravado nela: o **firmware**. Nos computadores atuais ele se
chama **UEFI** (o substituto moderno da antiga BIOS). Quando você aperta
o botão de ligar, é o firmware que acorda primeiro: ele testa o hardware
básico, acende a tela, procura um disco com um sistema para iniciar e
carrega o primeiro programa dele.

**Analogia:** o porteiro do prédio, que já estava lá antes de qualquer
empresa se mudar. Ele abre a porta, acende as luzes do hall e entrega a
chave para quem vai administrar — depois sai de cena.

No 4UOS testado em máquina virtual, o firmware é o **OVMF** (a versão
aberta do UEFI usada pelo emulador QEMU). O firmware entrega ao nosso
bootloader três coisas preciosas: a **tela já acesa** (um pedaço de
memória chamado *framebuffer*, onde cada posição é um pixel), o **mapa
da memória** (quais regiões da RAM estão livres e quais estão ocupadas) e
serviços temporários de ajuda (ler o teclado, ler arquivos do disco,
esperar alguns milissegundos). Essa ajuda tem prazo de validade: quando o
kernel assume, ela acaba — e é exatamente aí que a aprendizagem começa.

### 2. Bootloader — o mensageiro que acende a abertura e entrega a chave

O **bootloader** é o primeiro código *nosso* que roda. O trabalho dele é
curto e crucial: preparar a máquina e entregar o controle ao kernel.
No 4UOS ele faz isto, nesta ordem:

1. Pede ao firmware a tela (o protocolo gráfico chamado **GOP**) e
   desenha a **tela de abertura**: fundo preto, a logo animada do P33V3S
   com a luz passando pelo rabo orbital, o nome “4UOS” e a dica
   “Pressione Esc para ver os detalhes”.
2. Lê o arquivo do kernel (`EFI/BOOT/KERNEL.ELF`) da mesma partição do
   disco e copia cada pedaço dele para o endereço de memória que ele pede.
3. Toca os primeiros 24 frames da animação (de 60) no ritmo original.
4. Monta o **BootInfo** — o “envelope de entrega” com a tela acesa, o
   estado exato da animação, o mapa de memória e a hora do relógio.
5. Encerra os serviços de ajuda do firmware (**ExitBootServices**) e
   salta para o kernel. Daí em diante, o firmware não ajuda mais.

**Analogia:** o mensageiro que abre o escritório de manhã, acende as
luzes, deixa a papelada organizada sobre a mesa (o BootInfo) e vai
embora. Quem trabalha o dia todo é o kernel.

Detalhe importante: é o bootloader quem acende a abertura, mas é o kernel
quem a mantém rodando — igual ao Windows, onde a animação de abertura é
uma só, sem piscar, do ligar até o login. Como o BootInfo diz em que
frame a animação estava e onde a logo está na tela, o kernel continua do
frame seguinte, na mesma posição. Você não vê a troca de comando.

### 3. Kernel — o coração que manda na máquina

O **kernel** (núcleo, em inglês) é o coração do sistema operacional: o
programa que fica no comando da máquina o tempo todo, com permissão para
falar direto com o hardware. É ele quem, no futuro do 4UOS, vai gerenciar
a memória, as interrupções, o tempo e os processos — e quem hoje já faz
tudo o que você vê depois da abertura:

- continua a animação da logo sem piscar e mostra o **modo detalhado**
  quando você aperta **Esc**;
- faz o **fade** (escurecer/clarear suave) para a tela de **login** e
  confere a senha;
- desenha a **área de trabalho**, a barra de tarefas, o menu do lançador
  e a **janela do relógio**, que você arrasta com o mouse;
- lê **teclado e mouse PS/2** e o **relógio de hardware (RTC)** direto
  dos chips, sem firmware nenhum por baixo;
- alterna para o **Shell de texto** com Ctrl+Alt+F2 e volta com
  Ctrl+Alt+F1, sem perder a sessão.

**Analogia:** a administração do prédio trabalhando o dia inteiro. O
porteiro (firmware) e o mensageiro (bootloader) já foram embora; quem
resolve tudo agora é ela.

### 4. Drivers — os tradutores de cada aparelho

Cada aparelho fala uma “língua” própria, feita de portas, registros e
códigos numéricos. Um **driver** é o tradutor especializado de um
aparelho: ele sabe conversar com o hardware e entrega ao resto do
sistema informações já mastigadas (“a tecla A foi apertada”, “o mouse
andou 3 pixels para a direita”, “são 14:32:05”).

Os drivers do 4UOS hoje, todos dentro do kernel em `kernel/src/drivers/`:

| Driver | Aparelho | O que ele faz |
|---|---|---|
| `tela` | Framebuffer (a memória da tela) | Motor de desenho: compõe cada cena num quadro reserva e apresenta de uma vez, sem piscar; formas arredondadas com borda suave, sombras, fontes e papel de parede |
| `teclado` | Teclado PS/2 | Traduz os códigos de varredura do chip em teclas de verdade, com Shift, Caps Lock, Ctrl e Alt |
| `mouse` | Mouse PS/2 | Acorda o mouse, lê os pacotinhos de movimento e botões, mantém a posição do cursor |
| `relogio` | RTC (relógio de hardware) | Lê data e hora direto do chip que anda mesmo com o computador desligado |
| `serial` | Porta serial COM1 | Diário de bordo invisível: registra as etapas do boot para diagnóstico, sem aparecer na tela |

**Analogia:** cada driver é um intérprete que só traduz uma língua. O
resto do sistema nunca fala com o aparelho direto — sempre pelo
intérprete. Isso organiza o código e, no futuro, permite trocar o
aparelho sem reescrever o sistema inteiro.

### 5. Ambiente gráfico e Shell — os dois rostos do sistema

O **ambiente gráfico** (também chamado de *shell gráfico* no projeto) é
a parte que você vê e toca: tela de login, área de trabalho, janelas,
barra de tarefas, menu do lançador. No 4UOS o layout do login é idêntico
ao do Windows e a barra lembra a do KDE — familiaridade de propósito —
mas a arte, as cores roxas e os ícones são próprios, sem copiar nada da
Microsoft ou do KDE.

O **Shell de texto** é o segundo rosto: uma tela preta de comandos, como
nos consoles virtuais do Linux, aberta com **Ctrl+Alt+F2** a partir do
login ou da área de trabalho. Nesta versão ele só faz login (qualquer
usuário, senha `4uos`); comandos são entregas futuras. **Ctrl+Alt+F1**
volta à tela gráfica exatamente como estava.

**Analogia:** a recepção bonita do prédio (gráfico, para usar) e a sala
de máquinas com o painel de comandos (texto, para comandar e aprender).

### 6. Programas — quem usa o sistema

Um **programa** é quem pede serviços ao sistema em vez de mandar na
máquina: o relógio, um editor, um navegador. O primeiro programa do 4UOS
é o **relógio**, que mostra a hora em janela analógica e digital, com a
data por extenso em português.

Honestidade: nesta versão o relógio ainda roda **dentro do kernel**, como
uma demonstração funcional da janela. Num sistema completo, cada
programa roda como **processo separado** — isolado dos outros, pedindo
serviços ao kernel por **chamadas de sistema** (“que horas são?”,
“desenha na minha janela”). Isso está planejado para a v0.7.0; a janela,
a barra e a interação que você usa hoje já são as de verdade.

**Analogia:** hoje o relógio é um funcionário da administração mostrando
as horas na recepção; no futuro ele será uma empresa alugando uma sala,
pedindo tudo pelo balcão oficial (as chamadas de sistema).

## Como as peças conversam

```mermaid
sequenceDiagram
    participant Voce as Você
    participant FW as Firmware UEFI
    participant BL as Bootloader
    participant KE as Kernel
    participant DR as Drivers
    participant SH as Ambiente gráfico

    Voce->>FW: liga a máquina
    FW->>BL: carrega BOOTX64.EFI e executa
    BL->>FW: pede a tela (GOP) e lê o KERNEL.ELF
    BL->>BL: acende a abertura animada (24 frames)
    BL->>KE: entrega o BootInfo e salta (ExitBootServices)
    KE->>DR: assume tela, teclado, mouse e relógio
    KE->>SH: continua a animação e faz fade para o login
    Voce->>SH: digita a senha 4uos
    SH->>Voce: área de trabalho com o relógio aberto
```

Repare no momento mais delicado: a entrega do bootloader para o kernel.
Antes dela, quem ajuda é o firmware; depois dela, o kernel está sozinho
com o hardware. É por isso que o BootInfo existe — é tudo o que o kernel
sabe sobre a máquina no instante em que assume. O capítulo
[04 — Arquitetura a fundo](04-arquitetura-a-fundo.md) disseca esse
momento quadro a quadro.

## A linguagem: tudo em Rust `no_std`

Bootloader, kernel, drivers e (no futuro) programas são escritos em
**Rust**, a linguagem escolhida pelo criador por ser a mais segura: o
compilador barra, antes mesmo de o programa rodar, uma família inteira de
erros de memória que historicamente causam travamentos e falhas de
segurança em sistemas operacionais.

O detalhe é o **`no_std`**: programas Rust comuns usam uma biblioteca
padrão (`std`) que pressupõe um sistema operacional por baixo para abrir
arquivos, alocar memória e imprimir texto. O kernel não tem ninguém por
baixo — ele *é* o sistema. Então o código usa só o núcleo mínimo da
linguagem (`core`) e implementa o resto na mão: desenho, fontes, relógio,
até a raiz quadrada. Os poucos trechos que precisam falar direto com o
hardware são marcados `unsafe` (inseguro, em inglês), mínimos, justificados
e comentados um a um — o resto é Rust seguro, vigiado pelo compilador.

## O que o 4UOS já faz (v0.3.0)

- **Liga por UEFI** com bootloader próprio, sem bootloader de terceiros.
- **Abertura animada** com a logo real (60 frames, ciclo de 5 segundos,
  luz contínua por todo o rabo orbital), sem círculo de carregamento,
  continuada pelo kernel **sem piscar**.
- **Esc** alterna o **modo detalhado** com mensagens reais do boot, na
  abertura e no login; Esc de novo volta. (Ctrl+Alt+Del foi descartado:
  reinicia a máquina ou entra na BIOS — não serve para só olhar.)
- **Login** com layout idêntico ao do Windows e arte própria: avatar
  circular com a logo real, campo de senha com bolinhas e seta, erro que
  treme o campo e mostra a dica. Senha de demonstração pública: **`4uos`**.
- **Área de trabalho** estilo KDE: papel de parede roxo com ondas, ícone
  do relógio, barra de tarefas translúcida com lançador, menu, botão da
  janela aberta e relógio/data atualizando pelo hardware.
- **Janela do relógio** analógico (ponteiro de segundos suave) e digital
  com data por extenso; arrastar pela barra de título, minimizar,
  maximizar/restaurar, fechar e reabrir.
- **Mouse PS/2** com cursor, clique e arrasto; **teclado PS/2** com
  Shift, Caps Lock, Ctrl e Alt.
- **Shell de texto** com Ctrl+Alt+F2 (só login) e volta com Ctrl+Alt+F1
  preservando a sessão e as janelas.
- **ISO bootável em toda release**, para testar em casa numa máquina
  virtual (VirtualBox, VMware ou QEMU), com SHA256 para conferir o
  download. Veja [como testar](../como-testar.md).

## O que o 4UOS ainda não faz (honesto)

Este é um sistema de aprendizagem no começo da estrada. Sem maquiagem:

- **A senha é de demonstração pública (`4uos`)**, mostrada na tela. A
  validação de verdade, com hash (a senha guardada como impressão
  digital, nunca em texto puro), é a entrega v0.5.0.
- **O relógio roda dentro do kernel**, não como processo separado. Não
  há ainda processos, chamadas de sistema nem isolamento entre programas
  (v0.7.0).
- **Sem interrupções**: teclado e mouse são lidos por *sondagem* — o
  kernel pergunta “chegou algo?” o tempo todo, em vez de ser avisado pelo
  hardware (v0.4.0). Funciona, mas gasta processador.
- **Sem gerenciador de memória**: o kernel lê o mapa de memória e mostra
  os números no modo detalhado, mas ainda não aloca nem pagina memória.
- **Sem rede, sem USB, sem disco**: depois do boot, o sistema não lê nem
  grava arquivos; nada do que você faz fica salvo ao desligar. “Esqueci
  minha senha”, “Opções de entrada” e os ícones de acessibilidade, rede
  e energia do login são visuais nesta versão, sem ação.
- **Máquina virtual primeiro**: o alvo é QEMU/VirtualBox/VMware com
  firmware UEFI. Hardware real fica para muito depois, com imagem
  separada — e teclado/mouse USB modernos ainda não são suportados
  (só PS/2, o padrão clássico presente nos emuladores).
- **Tela até 1920×1080**: o quadro reserva de desenho cobre até essa
  resolução; telas maiores mostram a cena no canto superior esquerdo.
- **Emulação sem aceleração é lenta**: sem KVM, desenhar cada quadro por
  software demora mais que no hardware real; o ponteiro de segundos, por
  exemplo, redesenha 4 vezes por segundo em vez de continuamente.

Nada disso é defeito escondido: é o plano. Cada limitação tem uma entrega
futura nomeada no [planejamento](../etapas/etapa-07-planejamento.md), e
a v0.3.0 antecipou em demonstração funcional peças previstas para
v0.4.0–v0.7.0 justamente para o criador ver o ambiente gráfico cedo —
sem fingir que estão prontas por dentro.

## Para onde o projeto vai

| Entrega | O que vem |
|---|---|
| v0.4.0 | Interrupções de verdade (teclado, mouse e temporizador avisando o kernel, sem sondagem) |
| v0.5.0 | Login com senha validada por hash, nunca em texto puro |
| v0.6.0 | Área de trabalho completa (a demonstração da v0.3.0 vira a peça oficial) |
| v0.7.0 | Programa relógio como processo separado, via chamadas de sistema |
| v1.0.0 | Experiência completa do conceito aprovado, documentação e retrospectiva |

Antes disso, o caminho já percorrido: v0.1.0 “Acorda” (bootloader desenha
na tela), v0.1.2 “Esc, modo detalhado”, v0.2.0 “Kernel assume” (a entrega
sem piscar) e v0.3.0 “Ambiente gráfico” (este manual). Os detalhes de
cada entrega, com telas reais, estão em
[`docs/entregas/`](../entregas/v0.3.0/ambiente-grafico.md).

---

*Anterior: [índice do manual](README.md) · Próximo:
[01 — Como usar](01-como-usar.md) — ligar, entrar e usar o sistema,
tela por tela.*
