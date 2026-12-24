# 04 — Arquitetura a fundo

*Anterior: [03 — Como criar a ISO e testar](03-como-criar-a-iso-e-testar.md)
· Próximo: [05 — Guia do código-fonte](05-guia-do-codigo-fonte.md)*

Este capítulo abre a caixa-preta: o boot quadro a quadro, o contrato de
entrega entre bootloader e kernel campo a campo, o mapa de memória, como
um pixel chega à tela, como a animação de 60 frames é guardada e
decodificada, como teclado e mouse PS/2 são lidos sem firmware, como o
tempo é medido, e como login, janelas, arrasto e Shell funcionam por
dentro. Tudo o que está aqui pode ser conferido no código — o capítulo
[05](05-guia-do-codigo-fonte.md) diz em qual arquivo e função cada peça
mora.

## Os componentes e quem fala com quem

```mermaid
flowchart TB
    subgraph firmware["Firmware UEFI (OVMF)"]
        gop["GOP<br/>tela/framebuffer"]
        sfs["SimpleFileSystem<br/>ler arquivos da partição FAT"]
        sti["Simple Text Input<br/>teclado do firmware"]
        bs["Boot Services<br/>memória, espera, protocolos"]
        rt["Runtime Services<br/>relógio RTC"]
    end

    subgraph boot["Bootloader (bootloader/src/main.rs)"]
        abertura1["Abertura animada<br/>+ Esc detalhado"]
        elf["Carregador de ELF<br/>do kernel"]
        entrega["BootInfo +<br/>ExitBootServices"]
    end

    comum["Crate comum<br/>contrato BootInfo"]

    subgraph kernel["Kernel (kernel/src/)"]
        maestro["main.rs — o maestro<br/>modos: abertura, detalhado,<br/>login, desktop, console"]
        anim["animacao.rs<br/>continua os 60 frames"]
        tempo["tempo.rs<br/>TSC + CPUID"]
        subgraph drivers["drivers/"]
            tela["tela.rs<br/>framebuffer + motor<br/>de desenho"]
            teclado["teclado.rs<br/>PS/2"]
            mouse["mouse.rs<br/>PS/2"]
            relogio["relogio.rs<br/>RTC"]
            serial["serial.rs<br/>COM1, diário de bordo"]
        end
        subgraph shell["shell/"]
            login["login.rs"]
            desktop["desktop.rs<br/>área de trabalho +<br/>janela do relógio"]
            console["console.rs<br/>Shell de texto"]
        end
    end

    gop --> boot
    sfs --> elf
    sti --> abertura1
    bs --> entrega
    rt --> entrega
    boot -->|"usa os tipos de"| comum
    kernel -->|"usa os tipos de"| comum
    entrega -->|"salta com o BootInfo"| maestro
    maestro --> anim
    maestro --> tempo
    maestro --> drivers
    maestro --> shell
    shell -->|"desenha via"| tela
    desktop -->|"pede a hora"| relogio
```

A regra de dependência é simples e vale o sistema inteiro: **só os
drivers falam com o hardware**; o ambiente gráfico (`shell/`) só fala com
os drivers; e o `main.rs` do kernel é o maestro que entrega teclas e
mouse para a tela certa. O bootloader é um programa separado, compilado
para outro alvo, e o único contrato entre ele e o kernel é o `BootInfo`
da crate `comum` — se um lado mudar o contrato, o outro para de compilar
em vez de quebrar em silêncio na hora do boot.

## O boot, quadro a quadro

### Quadro 0 — O firmware acorda

Você liga a máquina virtual. O firmware UEFI (OVMF) inicializa o hardware
emulado, procura um dispositivo bootável e, no CD da ISO, lê a entrada
El Torito: dentro dela há uma imagem FAT; dentro da imagem, em
`EFI/BOOT/BOOTX64.EFI`, está o nosso bootloader. O firmware carrega esse
arquivo para a memória e chama o ponto de entrada dele, `efi_main`,
entregando dois presentes: um *handle* (a identidade do nosso programa) e
a **tabela do sistema**, o índice de tudo o que o firmware oferece —
serviços de boot, serviços de runtime, teclado, tela.

Primeira providência do bootloader: **desligar o watchdog** do firmware
(`SetWatchdogTimer` com tempo zero). Sem isso, o firmware resetaria a
máquina em alguns minutos, achando que travamos na tela de abertura.

### Quadro 1 — A tela acende (GOP e framebuffer)

O bootloader pede ao firmware o protocolo **GOP** (*Graphics Output
Protocol*), a “tela oficial” do UEFI. O GOP entrega o **framebuffer**: o
endereço de um pedaço de memória onde cada posição é um pixel da tela, 4
bytes por pixel, mais a largura, a altura, quantos pixels há por linha na
memória (o *passo*, que pode ser maior que a largura visível) e a ordem
dos bytes de cor (RGB ou BGR). Escrever um número nesse endereço acende o
pixel correspondente — é assim que tudo é desenhado, do primeiro ao
último quadro, sem placa de vídeo acelerando nada: desenho por software,
pixel a pixel.

O bootloader não muda o modo de vídeo: usa a resolução que o firmware já
deixou ativa (1280×800 nas capturas do QEMU). Ele pinta o fundo de preto,
desenha o nome, o subtítulo e a dica a partir de máscaras de transparência
pré-renderizadas, e calcula onde a logo fica: centralizada, com tamanho
proporcional à altura da tela (cerca de 60% dela), topo a 8% da altura.
Essa geometria vira o `EstadoAnimacao` que depois viaja no BootInfo.

### Quadro 2 — O kernel é carregado (antes de animar)

Antes de tocar a animação, o bootloader carrega o kernel — se algo
falhar aqui, a tela nem piscou ainda. O caminho oficial do UEFI:

1. Do próprio handle, pega o protocolo **LoadedImage**, que diz de qual
   partição ele mesmo foi carregado.
2. Nessa partição, pega o **SimpleFileSystem** e abre o volume (a raiz
   da FAT).
3. Abre `EFI\BOOT\KERNEL.ELF` (caminhos UEFI usam barra invertida e texto
   UTF-16), descobre o tamanho e lê o arquivo inteiro para páginas de
   memória reservadas ao firmware.
4. Interpreta o **ELF**: confere a assinatura, lê a tabela de segmentos e,
   para cada segmento carregável (`PT_LOAD`), reserva as páginas no
   endereço físico que o segmento pede (o kernel foi ligado para morar a
   partir de 64 MiB), copia os bytes do arquivo e zera o resto — essa
   parte zerada é o **BSS**, onde moram as variáveis que nascem em zero
   (incluindo os quadros reserva de desenho). Segmentos vizinhos podem
   dividir a mesma página, e o carregador toma cuidado para não reservar
   duas vezes o que já é dele, porque o firmware recusa.

Se qualquer passo falhar, o bootloader registra o motivo na porta serial
e fica na tela de abertura animada para sempre — melhor uma tela bonita
parada do que uma máquina travada sem explicação. Com o kernel copiado, o
registro serial diz `[bootloader] kernel carregado`.

### Quadro 3 — A animação começa, com Esc vigiado

Agora o bootloader toca a animação real da logo: 60 frames, cada um
ficando na tela pela duração original do GIF (80 ou 90 ms, ciclo total de
5 segundos). Só a região da logo é redesenhada a cada frame; os textos
ficam parados. Durante a espera de cada frame, ele vigia o teclado pelo
**Simple Text Input** do firmware, em fatias de 5 ms: a animação nunca
para para esperar tecla, e o **Esc** (código de varredura `0x17` na
especificação UEFI) responde na hora, trocando para o modo detalhado do
bootloader. Ao trocar de vista, há uma espera de 300 ms drenando a fila
de teclas, para o mesmo aperto — ou a repetição ao segurar — não fechar a
tela imediatamente.

Depois de **24 frames desenhados**, no meio do ciclo, chega o momento da
entrega. (Se você apertou Esc no caminho, o ciclo recomeça do frame zero
ao voltar, mas a contagem de frames desenhados continua — a entrega
acontece quando a abertura volta e completa os 24.)

### Quadro 4 — A entrega: BootInfo, pilha e ExitBootServices

O bootloader prepara três coisas na memória reservada:

- uma página para o **BootInfo** (o envelope, detalhado na próxima
  seção);
- uma **pilha própria para o kernel** — 16 páginas, 64 KiB, crescendo
  para baixo a partir do topo alinhado. O kernel não pode usar a pilha do
  firmware, que some quando os serviços de boot encerram;
- a **hora do RTC** lida pelo serviço de runtime `GetTime`, antes de
  sair.

Então vem a sequência mais delicada do boot inteiro, a que a especificação
UEFI exige: **ler o mapa de memória e sair dos boot services com a chave
desse mapa**. O problema é um ovo-e-galinha: o mapa só é válido com a
chave da última leitura, mas qualquer alocação de memória muda o mapa e
envelhece a chave. A solução é um laço (até 8 tentativas):

1. `GetMemoryMap` lê o mapa cru do firmware para um buffer de 64 KiB e
   devolve a chave dele.
2. Cada descritor do firmware é **traduzido** para o vocabulário do 4UOS
   (`RegiaoMemoria`: início, páginas de 4 KiB, tipo) num vetor reservado
   de até 256 regiões.
3. `ExitBootServices(handle, chave)` tenta encerrar os serviços. Se a
   chave envelheceu — porque a própria tradução alocou algo —, volta ao
   passo 1 e lê de novo.

Quando o `ExitBootServices` aceita, acabou a ajuda: nada de espera do
firmware, teclado do UEFI ou GOP a partir daqui. Só restam a memória, a
tela acesa e o que foi deixado no BootInfo — que é escrito por completo
na página reservada **depois** da saída, já com o mapa traduzido.

Por fim, o salto: um trechinho de assembly troca a pilha (`mov rsp, …`),
coloca o endereço do BootInfo no registrador `rdi` (o primeiro argumento,
na convenção de chamada do Rust em x86-64) e chama o `_start` do kernel.
O kernel nunca retorna; se retornasse, o bootloader dormiria o processador
para sempre com `hlt`.

### Quadro 5 — O kernel assume, sem piscar

O `_start` do kernel recebe o ponteiro do BootInfo e a primeira coisa que
faz é conferir a **assinatura** (`"4UOS"` em ASCII) e a **versão** do
contrato. Se não baterem, para com segurança — melhor parar do que
interpretar lixo como tela e memória.

Com o contrato conferido, ele monta a tela a partir do framebuffer herdado
**sem apagar nada** — a abertura continua exatamente como o bootloader
deixou —, registra na serial `4UOS kernel: assumiu, ambiente grafico
v0.3.0`, acorda o mouse PS/2 (o *handshake* explicado adiante) e retoma
a animação: decodifica os frames em silêncio até o frame que está na tela
e desenha o seguinte. Para quem olha, é uma animação só: sem tela preta,
sem piscar, sem repetir nem pular frame — igual ao Windows.

Daí em diante, o kernel é um **laço principal** único, sem threads e sem
interrupções: a cada volta, ele sonda teclado e mouse, entrega os eventos
para o modo atual (abertura, detalhado, login, desktop ou console),
redesenha a cena se algo mudou e espera alguns milissegundos. É um
desenho simples de propósito — interrupções e processos são as próximas
lições, e cada um muda esse laço de um jeito que merece entrega própria.

### Quadro 6 — Fade para o login, desktop e Shell

A abertura continua por mais 2,6 segundos contados da entrega (o
bootloader já tinha tocado o começo do ciclo). Então o kernel compõe a
tela de login no quadro reserva e faz o **fade**: apresenta a mesma cena
com brilho crescente, do preto ao normal, em 450 ms. O login espera a
senha; senha certa, outro fade para a área de trabalho já com a janela do
relógio aberta; senha errada, o campo treme e a dica aparece. Na área de
trabalho, o laço redesenha quando o mouse se mexe, quando há clique,
quando o segundo do RTC vira e 4 vezes por segundo enquanto a janela do
relógio está visível (para o ponteiro de segundos andar suave sem castigar
a emulação). Ctrl+Alt+F2 troca o modo para o console de texto guardando
de onde veio; Ctrl+Alt+F1 restaura o fundo e o modo anteriores — a sessão
inteira (login digitado, janela, menu) é só estado em memória que ninguém
apagou, por isso volta exatamente como estava.

```mermaid
sequenceDiagram
    participant FW as Firmware UEFI
    participant BL as Bootloader
    participant KE as Kernel
    participant TE as Tela (framebuffer)

    FW->>BL: carrega BOOTX64.EFI, chama efi_main
    BL->>FW: desliga watchdog, pede o GOP
    BL->>FW: lê EFI/BOOT/KERNEL.ELF (SimpleFileSystem)
    BL->>BL: copia os segmentos do ELF p/ 64 MiB em diante
    BL->>TE: desenha a abertura, toca 24 frames (Esc vigiado)
    BL->>FW: GetMemoryMap + traduz o mapa
    BL->>FW: ExitBootServices (laço com a chave do mapa)
    Note over BL,KE: firmware sai de cena —<br/>só memória, tela acesa e BootInfo
    BL->>KE: troca a pilha, BootInfo em rdi, salta p/ _start
    KE->>KE: confere assinatura e versão do BootInfo
    KE->>TE: decodifica em silêncio até o frame da tela<br/>e desenha o frame seguinte (sem piscar)
    KE->>TE: fade para o login → área de trabalho
```

## O BootInfo, campo a campo

O `BootInfo` é definido em `comum/src/lib.rs`, uma crate separada que
bootloader e kernel compartilham. Todos os tipos são `repr(C)`: o layout
dos campos na memória é fixo e igual nos dois programas, byte a byte. Nada
de objetos Rust (texto dinâmico, vetores): só números e endereços físicos,
que continuam válidos depois que o firmware sai de cena.

| Campo | Tipo | O que é |
|---|---|---|
| `assinatura` | `u32` | Os bytes ASCII de `"4UOS"`. O kernel confere antes de confiar em qualquer outro campo |
| `versao` | `u32` | Versão do contrato (hoje 1). Sobe quando o layout mudar |
| `frame_buffer_base` | `u64` | Endereço físico do framebuffer GOP — a tela já acesa |
| `largura`, `altura` | `u32` | Tamanho visível da tela, em pixels |
| `passo` | `u32` | Pixels por linha **na memória** (pode ser maior que a largura; é o que importa ao escrever) |
| `formato_bgr` | `u32` | 0 = ordem RGB, 1 = ordem BGR dos bytes de cada pixel |
| `animacao` | `EstadoAnimacao` | Frame atual (0–59), centro horizontal, topo e tamanho da logo na tela — a continuidade sem piscar |
| `mapa_memoria` | `u64` | Endereço físico do vetor de `RegiaoMemoria` traduzido |
| `mapa_memoria_len` | `u32` | Quantas regiões o mapa tem (até 256) |
| `hora` | `HoraBoot` | Data/hora do RTC lidas pelo bootloader, com um flag `valida` (1 = leu, 0 = não conseguiu) |

E cada `RegiaoMemoria` do mapa tem `inicio` (endereço físico), `paginas`
(tamanho em páginas de 4 KiB, a unidade do UEFI) e `tipo`, já traduzido:
`MEMORIA_LIVRE` (7, RAM livre que o kernel pode usar — é o
`ConventionalMemory` do UEFI), `MEMORIA_PRESERVAR` (dados de runtime do
firmware e memória de dispositivos, que o kernel não deve tocar) e os
demais códigos mantidos como o UEFI os deu, para o kernel aprender a
distinguir depois.

## Mapa de memória: onde cada coisa mora

Não há paginação nem memória virtual ainda: endereço é endereço físico, e
o kernel enxerga a máquina como o firmware a deixou. O retrato típico na
máquina virtual:

| Região | Onde | O que é |
|---|---|---|
| Memória legada e áreas do firmware | abaixo de 1 MiB e trechos espalhados | Não tocar: é do hardware e do firmware |
| Kernel (código, dados, BSS) | a partir de **64 MiB** (`0x4000000`) | Segmentos do ELF, cada um começando numa página nova — preparo para proteger o código contra escrita quando a paginação chegar |
| Quadros reserva de desenho | dentro do BSS do kernel | Dois quadros de até 1920×1080 pixels (4 bytes cada, ~8 MiB cada): a cena em composição e o fundo pronto |
| Buffer do frame da animação | dentro do BSS (bootloader e kernel, cada um o seu) | 480×480 = 230.400 bytes de índices de paleta — grande demais para a pilha, por isso memória estática |
| Pilha do kernel | 64 KiB reservados pelo bootloader | Cresce para baixo a partir do topo alinhado |
| BootInfo + vetor do mapa | páginas reservadas pelo bootloader | 1 página para o BootInfo, 4 páginas para até 256 regiões |
| Framebuffer | endereço dado pelo GOP | A memória de vídeo: escrever aqui acende pixel |
| RAM livre | o resto, descrito no mapa | O kernel ainda só lê e conta (o modo detalhado mostra total e livre em MiB); alocador é entrega futura |

O modo detalhado soma o mapa assim: o **total** conta as regiões dos tipos
de carregador/serviços de boot e RAM livre abaixo de 4 GiB; o **livre**
conta só as regiões `MEMORIA_LIVRE`. Páginas de 4 KiB viram MiB dividindo
por 256.

## A tela: framebuffer, pixel e quadro reserva

Um pixel é um número de 32 bits: um byte para vermelho, um para verde, um
para azul (na ordem que o `formato_bgr` indicar) e um byte sem uso. O
endereço do pixel `(x, y)` é `base + y × passo + x` — repare que é o
**passo**, não a largura, porque a memória da tela pode ter folga no fim
de cada linha.

Desenhar direto no framebuffer piscaria: você veria a cena pela metade
enquanto ela é montada. Por isso o motor de desenho do kernel
(`drivers/tela.rs`) usa a técnica clássica de qualquer ambiente gráfico, o
**quadro reserva** (*backbuffer*):

1. A cena inteira é composta num quadro na memória do kernel
   (`escrever` e `misturar_pixel` só mexem nele).
2. `apresentar()` copia o quadro pronto para o framebuffer de uma vez,
   linha a linha respeitando o passo. A tela só vê quadros completos.
3. `apresentar_brilho(brilho)` faz o mesmo escurecendo cada cor por
   `brilho/255` — é o fade entre abertura, login e desktop.

Há ainda um segundo quadro, o **fundo pronto**: papel de parede (ou fundo
da abertura) composto uma vez e guardado. Cada cena nova começa copiando
o fundo (`restaurar_fundo`) em vez de recalcular gradiente e ondas a cada
movimento do mouse — em emulação, isso faz diferença. O quadro reserva
cobre até **1920×1080**; em telas maiores, a cena aparece no canto
superior esquerdo (limitação honesta desta entrega).

### Formas suaves, sombras e fontes

Nada de desenho quadrado: retângulos têm cantos arredondados, círculos,
anéis, linhas e arcos têm borda suave. A técnica é a **SDF** (*signed
distance function*, função de distância assinada): para cada pixel perto
da forma, calcula-se a distância até a borda; dentro é opaco, fora é
nada, e na faixa de 1 pixel da borda a cor é misturada proporcionalmente
à cobertura — é isso que tira o serrilhado. **Sombras** são camadas
arredondadas translúcidas deslocadas para baixo, cada vez maiores e mais
fracas (pulando a área embaixo da própria janela, para economizar mais de
um milhão de misturas por quadro em emulação). **Translucidez** em geral
é `misturar_pixel`: mistura a cor nova sobre o pixel atual conforme um
*alpha* de 0 (invisível) a 255 (opaco) — base do vidro fosco da barra, das
ondas do papel de parede e das bordas suaves.

**Fontes** não são desenhadas por código: são **atlas pré-renderizados**
pelo `scripts/gerar-assets.py` — para cada caractere, uma máscara de
transparência (quanto de tinta cada pixel tem) com anti-aliasing, mais a
largura de avanço de cada letra. São sete fontes proporcionais (pequena,
normal, leve, média, negrito, título e grande), e desenhar texto é
carimbar as máscaras uma ao lado da outra, misturando a cor escolhida.
Como o `no_std` não tem biblioteca matemática, o próprio `tela.rs` traz o
mínimo: valor absoluto, raiz quadrada pelo método de Newton (o alvo
bare-metal compila sem SSE), seno por série de Taylor e arco-tangente
aproximado — precisão de sobra para distância de pixel e ponteiro de
relógio.

O **papel de parede** é calculado: gradiente vertical azul-profundo →
roxo, brilho diagonal suave e três ondas senoidais translúcidas com véu
abaixo. Na versão do login (`desfocado`), um véu escuro por cima dá o ar
de vidro fosco atrás do cartão. O **avatar** é a arte real da logo
(320×320) recortada em círculo com borda suave e amostragem bilinear — a
mesma técnica de escala suave usada na logo da abertura: misturar as
**cores** dos 4 pixels vizinhos, nunca os índices de paleta, que são só
etiquetas sem significado numérico.

## A animação de 60 frames: paleta + delta + RLE

A animação oficial é um GIF de 1728×1728 com 60 frames e ciclo de 5
segundos. Guardá-la crua custaria dezenas de megabytes; decodificar GIF
no boot seria código pesado. O `gerar-assets.py` converte para um formato
próprio e compacto, `animacao.bin` (cerca de 4 MiB), embutido nos dois
binários:

```text
animacao.bin
├── paleta: 256 cores × 3 bytes (R, G, B)
└── por frame (60×):
    ├── tamanho comprimido (u32, little-endian)
    └── delta comprimido (RLE simples)
```

Cada frame vira uma grade de 480×480 **índices de paleta** (1 byte por
pixel apontando para uma das 256 cores — a arte é roxo sobre preto, 256
cores bastam, sem *dithering* para não criar ruído que pisca entre
frames). Em vez de guardar o frame inteiro, guarda-se o **delta**: o XOR
de cada byte contra o frame anterior. O que não mudou vira zero — e zero
comprime muito bem com o **RLE** (*run-length encoding*) simples do
formato:

- byte `0x00` + contagem `u16`: “repita zero N vezes” (pixels iguais ao
  frame anterior);
- byte `N` de 1 a 255: “seguem N bytes literais de delta”.

Decodificar é aplicar o XOR byte a byte sobre o buffer do frame atual: o
que tem delta zero continua igual. O primeiro frame é delta contra o
buffer zerado (tela preta), então recomeçar o ciclo é zerar o buffer e
voltar ao início do arquivo. O decodificador inteiro tem umas 30 linhas —
é o mesmo código, espelhado, no bootloader e no kernel.

A **continuidade sem piscar** nasce daí: como cada frame depende do
anterior, para o kernel desenhar o frame seguinte ao da entrega ele
precisa do buffer exatamente como o bootloader o deixou. A solução é
**decodificar em silêncio**: ao assumir, o kernel decodifica do frame zero
até o frame que está na tela, sem desenhar nenhum (a tela já mostra o
certo), e só então desenha o próximo. Leva microssegundos e a transição
fica invisível. Os assets são os **mesmos arquivos** nos dois binários —
o kernel inclui os do bootloader por referência, uma fonte só da arte, sem
cópia que possa dessincronizar. O preço é o tamanho: bootloader e kernel
carregam cada um a animação, e a ISO fica em ~13 MiB. Enxugar isso é
otimização futura, registrada como tal.

## Teclado e mouse PS/2 por sondagem

Depois do `ExitBootServices`, o teclado do firmware não existe mais: quem
quiser tecla fala com o hardware. O caminho clássico do PC é o controlador
**PS/2** (chip 8042), com duas portas de E/S: `0x64` (estado/comando) e
`0x60` (dados). Teclado e mouse dividem o mesmo controlador, então a
sondagem é uma só (`drivers/mod.rs`, a `Entrada` unificada):

1. Lê o estado na porta `0x64`. O bit 0 diz se há um byte esperando; se
   não há, volta na hora — **sondagem** (*polling*) é isso: perguntar sem
   travar, em vez de ser avisado por interrupção.
2. Lê o byte na porta `0x60`. O bit 5 do estado diz de quem ele é: do
   mouse (segunda porta) ou do teclado.
3. Byte do teclado vai para o tradutor de *scancodes*; byte do mouse vai
   para a montagem de pacotes. Um **clique completo** (apertou) fica
   guardado numa fila até o laço principal consumir — sem isso, um clique
   rápido durante um redesenho longo se perderia, porque apertar e soltar
   chegariam no mesmo lote e o estado final seria “solto”.

### Teclado: de scancode a tecla

Cada aperto e soltura vira um **código de varredura** (*scancode*,
conjunto 1) na porta de dados: o código da tecla, com o bit 7 ligado se
foi soltura, e prefixo `0xE0` para as teclas estendidas. O driver
(`drivers/teclado.rs`) mantém o estado das modificadoras (Shift dos dois
lados, Ctrl, Alt, Caps Lock alternando a cada aperto) e traduz o resto:
Esc (`0x01`), Backspace, Tab, Enter, F1–F12 e o mapa de caracteres no
padrão americano — letra maiúscula se Shift **XOR** Caps Lock, símbolo só
com Shift. Solturas e modificadoras só atualizam o estado; o que sobe para
o maestro é uma `Tecla` já traduzida, junto com Ctrl/Alt do instante —
é assim que **Ctrl+Alt+F1/F2** é reconhecido. Setas e demais estendidas
ainda são ignoradas (chegam numa próxima entrega), e acentos não são
digitáveis neste mapa.

### Mouse: acordar, pacotes e cursor

O mouse PS/2 precisa ser **acordado** na inicialização (`drivers/mouse.rs`),
numa sequência de comandos ao controlador e ao próprio mouse:

1. Desliga as duas portas (`0xAD` teclado, `0xA7` mouse) e esvazia a fila.
2. Lê a configuração do controlador (`0x20`), liga o relógio do mouse,
   mantém a tradução de scancodes do teclado e deixa as interrupções
   desligadas (lemos por sondagem), e grava de volta (`0x60`).
3. Liga as duas portas (`0xA8` mouse, `0xAE` teclado) e manda ao mouse,
   com o prefixo `0xD4` (“o próximo byte é para o mouse”), os comandos
   `0xF6` (padrões de fábrica) e `0xF4` (comece a enviar relatórios),
   esperando o OK (`0xFA`) de cada um. Se algo falhar, o sistema continua
   só com teclado.

Cada relatório do mouse são **3 bytes**: botões e sinais, deslocamento X
e deslocamento Y. Os deslocamentos têm 9 bits — o byte guarda a parte
baixa e os bits 4/5 do primeiro byte são os sinais — e o Y vem invertido
(no mouse, para cima é positivo; na tela, y cresce para baixo). O primeiro
byte sempre tem o bit 3 ligado; se não tiver, o driver está
dessincronizado e descarta bytes até realinhar. Estouro de movimento
(bits 6/7) descarta o deslocamento mas mantém os botões. A posição é
limitada às bordas da tela, o cursor começa no centro e só o botão
esquerdo faz ação nesta entrega (o direito é acompanhado, mas ainda sem
função). O desenho do cursor são duas máscaras geradas por script
(contorno escuro + preenchimento branco, 28×40), carimbadas por cima da
cena composta, antes de apresentar.

## Tempo: RTC para a hora do mundo, TSC para o ritmo

Dois relógios diferentes, para dois trabalhos diferentes:

- O **RTC** (*real-time clock*) é o relógio de hardware que anda mesmo
  com o computador desligado, alimentado pela bateria da placa-mãe. Fala
  pelas portas `0x70` (escolhe o registro) e `0x71` (lê o valor). É dele
  que vêm a data e a hora da barra de tarefas, da janela do relógio e do
  modo detalhado.
- O **TSC** (*time stamp counter*) é um contador dentro do processador
  que sobe a cada ciclo, lido com a instrução `rdtsc`. É ele que ritma os
  frames da animação, o fade, o cursor piscante e as esperas curtas —
  intervalos em que a hora do mundo não importa, só a duração.

### Ler o RTC sem rasgar

O RTC atualiza os próprios registros uma vez por segundo; ler no meio da
atualização pode misturar metade do valor velho com metade do novo — um
valor “rasgado”. O driver (`drivers/relogio.rs`) espera o bit de
atualização em andamento (bit 7 do registro `0x0A`) desligar antes de
ler, com limite de tentativas para nunca travar. Os valores vêm em **BCD**
(cada dígito decimal num nibble: `0x59` significa 59) na configuração
padrão, e o registro `0x0B` diz o formato — 24h ou 12h com PM, BCD ou
binário — então o driver converte conforme o que o chip declarar, em vez
de presumir. O ano é 2000 + o registro de dois dígitos. Dia da semana sai
da fórmula de Sakamoto (aritmética pura sobre a data) e os nomes de dia e
mês são tabelas em português.

### Descobrir a frequência do TSC

Para transformar ciclos em milissegundos, é preciso saber quantos ciclos
cabem num milissegundo. O módulo `tempo.rs` pergunta ao processador com a
instrução **CPUID**, do mais confiável ao chute educado:

1. Folha `0x15`: o processador diz a razão entre o TSC e o cristal e a
   frequência do cristal — frequência exata.
2. Folha `0x16`: frequência base do processador em MHz (o TSC moderno anda
   junto com ela).
3. Se ele não souber dizer: 2.000.000 de ciclos/ms (2 GHz), típico de
   máquina virtual — a animação fica no ritmo certo mesmo sem resposta.

O valor descoberto é guardado e reusado. `agora_ms()` é o relógio
monotônico (só sobe) usado para ritmos e prazos; `esperar(ms)` gira até o
alvo com a instrução `pause`, uma dica educada de espera para o
processador. O temporizador de verdade (PIT/APIC + interrupções) vem na
v0.4.0.

## Login, desktop, janelas e arrasto por dentro

O maestro (`kernel/src/main.rs`) guarda o **modo** atual — abertura,
detalhado (com a informação de para onde voltar), login, desktop ou
console (idem) — e uma bandeira de “cena suja” (*sujo*): redesenhar só
quando algo mudou. A cada volta do laço: sonda a entrada (até 24 teclas
por volta, cada uma com Ctrl/Alt do instante), consome clique e soltura
pendentes, trata as teclas conforme o modo, trata o mouse e desenha o
modo atual se estiver sujo. Nos modos parados, espera 8 ms por volta para
não fritar o processador emulado; no login e no console, o cursor
piscante (a cada 530 ms) e o tremor do campo pedem redesenho periódico.

**Login** (`shell/login.rs`): o estado é a senha digitada (até 32
caracteres, nunca exibida — só bolinhas), o prazo da mensagem de erro e o
início do tremor. Conferir é comparar com a senha de demonstração e limpar
o campo, certa ou errada. O desenho restaura o fundo desfocado guardado e
compõe avatar, nome, campo com sombra e borda de foco roxa, bolinhas,
cursor piscante, seta, links e ícones — geometria calculada a partir do
tamanho da tela, com o campo e o botão da seta expostos como retângulos
para o teste de clique usar a mesma conta do desenho. O tremor é um
deslocamento lateral curto do campo, em degraus, nos primeiros ~360 ms
após o erro; a mensagem de erro fica 3,2 segundos.

**Desktop** (`shell/desktop.rs`): o estado é a janela do relógio (aberta,
minimizada, maximizada, posição, tamanho e a geometria guardada antes de
maximizar), se o menu está aberto e o arrasto em andamento. O desenho
compõe, sobre o papel de parede guardado: ícone do programa, janela (se
visível), menu (se aberto) e barra de tarefas por cima de tudo. A janela
do relógio desenha o mostrador analógico com marcas das horas e três
ponteiros calculados da hora do RTC mais a fração do segundo vinda do TSC
— é a fração que faz o ponteiro de segundos andar suave entre um segundo
e outro —, a hora digital grande com os segundos ao lado e a data por
extenso.

**Cliques** são resolvidos por prioridade, de cima para baixo: menu
aberto primeiro (item do relógio abre a janela; clique fora fecha), depois
o lançador (alterna o menu), o ícone do programa e o ícone da área de
trabalho (abrem a janela), o botão da janela na barra (alterna
minimizar) e, por fim, a própria janela — botões fechar/minimizar/
maximizar e, se o clique foi na barra de título e a janela não está
maximizada, começa o **arrasto**: guarda-se a distância do cursor ao canto
da janela, e a cada movimento com o botão segurado a janela vai para
`cursor − distância`, limitada às bordas (sempre pelo menos um pedaço
visível, sem entrar atrás da barra). Soltar o botão encerra o arrasto.
Todo clique também é registrado na serial com as coordenadas — prova de
fora de onde ele caiu.

**Shell de texto** (`shell/console.rs`): uma maquininha de estados —
pedindo usuário → pedindo senha → logado. Usuário qualquer não-vazio,
senha de demonstração, asteriscos na tela, erro volta ao usuário. Como o
estado do console vive no maestro e ninguém o apaga ao trocar de modo,
sair com Ctrl+Alt+F1 e voltar com Ctrl+Alt+F2 encontra o Shell como
estava, inclusive já logado. O mesmo vale para o login gráfico e para a
janela: alternar de rosto não destrói estado nenhum — é por isso que a
sessão se preserva sem precisar “salvar a tela”.

## A serial: o diário de bordo invisível

A porta serial **COM1** (`0x3F8`) é configurada no padrão de diagnóstico
(115200 8N1: 115200 bits por segundo, 8 bits de dados, sem paridade, 1
bit de parada) e recebe linhas de log que **não aparecem na tela do
usuário**: vão para o log do QEMU/painel. É a prova de fora de em que etapa
o boot está, sem depender de captura de tela:

```text
[bootloader] carregando kernel
[bootloader] kernel carregado
[bootloader] saindo dos boot services
4UOS kernel: assumiu, ambiente grafico v0.3.0
4UOS kernel: login pronto
4UOS kernel: area de trabalho pronta
4UOS kernel: clique em 640,400
4UOS kernel: arrastando janela do relogio
4UOS kernel: shell de texto (Ctrl+Alt+F2)
```

Erros também vão para lá: falha ao ler o `KERNEL.ELF`, ELF inválido, falta
de memória para um segmento, código de erro do firmware ao reservar
páginas e, se o kernel entrar em pânico, `4UOS kernel: PANICO` antes de
dormir o processador. Para ver o log ao vivo no QEMU, acrescente
`-serial stdio` ao comando do capítulo
[03](03-como-criar-a-iso-e-testar.md). O bootloader escreve na serial do
jeito mais cru possível (um byte por vez, direto na porta), porque naquela
fase quase nada existe ainda; o kernel usa o driver `serial.rs`, que
espera o transmissor esvaziar antes de cada byte.

## Segurança e regras do código

- **`unsafe` mínimo, justificado e comentado.** Ele existe só onde o
  hardware exige: ler tabelas e chamar funções do firmware, escrever nos
  pixels do framebuffer, ler e escrever portas de E/S, instruções
  especiais (`hlt`, `pause`, `rdtsc`, CPUID) e os buffers estáticos
  grandes. Cada bloco explica por que é necessário e por que é seguro —
  quase sempre a justificativa é “uma única linha de execução, sem
  interrupções mexendo aqui”, verdadeira nesta entrega e revisitada
  quando as interrupções chegarem.
- **Assembly só dentro do Rust** (`core::arch::asm`), em trechos pequenos
  e documentados. Nenhum arquivo `.asm` solto.
- **Senha nunca em texto puro** é a regra do projeto — a senha de
  demonstração pública da v0.3.0 é a exceção declarada e temporária, até
  o hash da v0.5.0. Arte e ícones são próprios; familiaridade de layout
  não é cópia de material da Microsoft ou do KDE.
- **Falhar com segurança:** assinatura do BootInfo errada para a máquina;
  kernel que não carrega deixa a abertura animada em vez de travar; mouse
  que não acorda deixa o sistema só com teclado; pânico registra na serial
  e dorme o processador.

## Limites atuais e próximos passos

| Limite de hoje | Por quê | Próximo passo |
|---|---|---|
| Entrada por sondagem (o laço pergunta “chegou algo?”) | Interrupções exigem tabela de interrupções e controlador configurados — lição própria | **v0.4.0**: IRQ de teclado, mouse e temporizador |
| Senha de demonstração pública | O foco da v0.3.0 era o ambiente gráfico visível | **v0.5.0**: verificador com hash e sal, nunca texto puro (decisão D-02) |
| Relógio dentro do kernel | Sem processos nem chamadas de sistema ainda | **v0.7.0**: relógio como processo separado, pedindo a hora ao kernel |
| Kernel não gerencia memória | Ele lê o mapa e mostra os números; alocador e paginação são peças grandes | Entregas de memória: alocador de páginas a partir do mapa, depois paginação (os segmentos já nascem alinhados por página para isso) |
| Sem disco, rede ou USB | Fora da fronteira inicial do projeto; PS/2 + RTC primeiro | Sistema de arquivos e drivers novos em entregas futuras, máquina virtual primeiro |
| Quadro reserva até 1920×1080 | Dois quadros desse tamanho já ocupam ~16 MiB de BSS | Redimensionar conforme a tela quando houver alocador |
| Assets duplicados nos dois binários (ISO ~13 MiB) | Bootloader e kernel precisam da animação sem disco para ler | Enxugar: compartilhar ou comprimir melhor, como otimização registrada |
| Redesenho lento sem KVM | Desenho por software em emulação pura | Aceleração da VM ajuda hoje; interrupções e desenho mais econômico ajudam amanhã |

O fio condutor é o do planejamento: entregas pequenas e verificáveis,
cada peça documentada e testada no QEMU antes de avançar, `main` sempre
íntegra e rollback pela última tag boa. A v0.3.0 antecipou em
demonstração funcional o que estava previsto para v0.4.0–v0.7.0 — as
entregas seguintes trocam a demonstração pela peça de verdade, uma de cada
vez, sem fingir que já estava pronta.

---

*Anterior: [03 — Como criar a ISO e testar](03-como-criar-a-iso-e-testar.md)
· Próximo: [05 — Guia do código-fonte](05-guia-do-codigo-fonte.md) — onde
cada peça mora, em que ordem ler e os conjuntos de comandos que só fazem
sentido juntos.*
