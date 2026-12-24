# 06 — Glossário em português claro

*Anterior: [05 — Guia do código-fonte](05-guia-do-codigo-fonte.md) · Próximo:
[07 — Problemas comuns](07-problemas-comuns.md)*

Todos os termos técnicos usados neste manual, explicados sem jargão. Se
uma palavra estranha aparecer em qualquer capítulo, ela está aqui — ou
deveria estar: o glossário cresce junto com o sistema.

**Alocador** — a peça que distribui pedaços de memória para quem pede e
recebe de volta quando não precisa mais, como um almoxarifado. O kernel
do 4UOS ainda não tem um: ele lê o mapa de memória, mas não distribui
nada. É entrega futura.

**Alpha (máscara de transparência)** — um número de 0 a 255 que diz quanto
um pixel é opaco: 0 é invisível, 255 é totalmente opaco, e os valores do
meio misturam com o que está embaixo. É com máscaras alpha pré-renderizadas
que os textos e o cursor têm bordas suaves, sem serrilhado.

**Anti-aliasing** — a técnica de suavizar bordas misturando cores nos
pixels da fronteira, para a diagonal não parecer uma escadinha. No 4UOS
vem das máscaras alpha das fontes e do cálculo de distância (SDF) das
formas.

**Asset** — um recurso visual pronto para embutir no programa: a animação
da logo, as máscaras dos textos, as fontes, o avatar, o cursor. São
gerados pelo `scripts/gerar-assets.py` a partir da arte real e colados
dentro dos binários na compilação.

**Backbuffer (quadro reserva)** — um quadro na memória onde a cena é
composta inteira antes de ir para a tela. A tela só recebe quadros
completos, de uma vez — é por isso que nada pisca ao arrastar a janela ou
mover o mouse.

**Bare-metal (“metal pelado”)** — rodar direto no hardware, sem sistema
operacional por baixo. O kernel é bare-metal: o alvo dele se chama
`x86_64-unknown-none`, e o `none` é exatamente isso — nenhum ambiente.

**BCD** (*binary-coded decimal*) — um jeito de guardar números decimais em
que cada dígito ocupa metade de um byte: o byte `0x59` significa 59, não
89. É assim que o relógio de hardware (RTC) entrega hora e data na
configuração padrão; o driver converte.

**BIOS** — o firmware antigo dos PCs, substituído pelo UEFI. O 4UOS só
dá boot em UEFI; se a máquina virtual estiver em modo BIOS legado, ele não
inicia.

**Boot** — o processo de ligar e inicializar o computador, do firmware
até a tela de login. “Dar boot” é iniciar por um dispositivo (CD, disco,
pendrive).

**Boot services (serviços de boot)** — a ajuda temporária que o firmware
UEFI oferece ao bootloader: reservar memória, ler arquivos, ler o teclado,
esperar. Acaba no `ExitBootServices`, quando o kernel assume sozinho.

**BootInfo** — o envelope de entrega do bootloader para o kernel: tela
acesa, estado da animação, mapa de memória e hora do relógio, com
assinatura e versão para conferência. Definido na crate `comum`.

**Bootloader** — o primeiro programa nosso que roda: acende a abertura
animada, carrega o kernel, entrega o BootInfo e sai de cena. No 4UOS é o
arquivo `EFI/BOOT/BOOTX64.EFI`.

**BSS** — a parte do programa com variáveis que nascem zeradas. Não ocupa
espaço no arquivo (só se anota o tamanho); quem carrega o programa zera
essa memória. Os quadros reserva de desenho moram no BSS do kernel.

**Cargo** — a ferramenta de build do Rust: compila o pacote, resolve as
dependências e organiza os artefatos. É o comando que você chama para
compilar (`cargo build`).

**Chamada de sistema** (*system call*) — o pedido oficial que um programa
faz ao kernel (“que horas são?”, “desenha na minha janela”). Ainda não
existe no 4UOS: chega com os processos separados, na v0.7.0.

**Cluster** — o menor pedaço que um sistema de arquivos FAT aloca de uma
vez. Na imagem do 4UOS, cluster de 1 setor (512 bytes), para o FAT16 caber
num volume de 12 MiB.

**CPUID** — a instrução com que um programa pergunta ao processador quem
ele é e o que sabe fazer. O kernel usa para descobrir a frequência do TSC
e, assim, medir milissegundos.

**Crate** — um pacote de código Rust: uma biblioteca ou um programa com
seu `Cargo.toml`. O 4UOS tem três: `comum` (o contrato), `bootloader` e
`kernel`.

**Delta** — a diferença entre um frame da animação e o anterior, guardada
em vez do frame inteiro. No formato do 4UOS, delta é XOR byte a byte: o
que não mudou vira zero, e zero comprime muito bem.

**Driver** — o tradutor de um aparelho: fala a língua do hardware
(portas, registros, códigos) e entrega informação mastigada ao resto do
sistema. Tela, teclado, mouse, relógio e serial são os drivers atuais.

**EFI** — o formato de programa do UEFI (executável PE32+ com extensão
`.efi`) e também o nome da pasta onde o firmware procura o bootloader:
`EFI/BOOT/BOOTX64.EFI` é o caminho padrão para x86-64.

**ELF** — o formato de executável do mundo Unix. Um cabeçalho e uma tabela
de segmentos dizem quais bytes copiar para quais endereços da memória. O
kernel do 4UOS é um ELF, carregado pelo nosso bootloader.

**El Torito** — o padrão que permite a um CD/DVD dar boot. Na versão UEFI,
a ISO carrega uma imagem FAT de boot (`efiboot.img`) que o firmware monta
para achar o bootloader.

**ExitBootServices** — a chamada do UEFI que encerra a ajuda do firmware
e entrega a máquina ao sistema operacional. Exige a chave do mapa de
memória recém-lido; por isso é feita num laço de ler-traduzir-tentar.

**Fade** — a transição suave de escurecer e clarear entre telas. No 4UOS,
a cena nova é apresentada com brilho crescente, do preto ao normal, em
450 ms.

**FAT** — o sistema de arquivos clássico e simples que o UEFI sabe ler
para achar o bootloader. A imagem do 4UOS é FAT16 de 12 MiB.

**Firmware** — o programa gravado na placa-mãe que acorda primeiro ao
ligar: testa o hardware, acende a tela e carrega o bootloader. Nos PCs
atuais é o UEFI; no QEMU, o OVMF.

**Frame** — um quadro de uma animação. A logo do 4UOS tem 60 frames em
ciclo de 5 segundos, cada um exibido por 80 ou 90 ms, no ritmo original.

**Framebuffer** — a memória da tela: um pedaço de memória onde cada
posição é um pixel. Escrever um número lá acende o pixel. O bootloader
recebe o endereço dele do GOP e o entrega ao kernel no BootInfo.

**GOP** (*Graphics Output Protocol*) — o protocolo gráfico do UEFI: é por
ele que o firmware entrega a tela (framebuffer, resolução, formato de cor)
ao bootloader. Continua válido depois do `ExitBootServices`.

**Hash** — uma impressão digital calculada a partir de um dado: qualquer
mudança no dado muda o hash inteiro, e não dá para voltar do hash ao dado
original. Senhas devem ser guardadas como hash (com sal), nunca em texto
puro — no 4UOS, a partir da v0.5.0. O SHA256 da ISO é um hash.

**ISO** — a imagem de um CD/DVD num único arquivo, que a máquina virtual
enxerga como disco óptico inserido. Toda release do 4UOS tem uma ISO
bootável UEFI anexada, sem compactar.

**Kernel** — o coração do sistema operacional: o programa que manda na
máquina o tempo todo e fala direto com o hardware (pelos drivers). No
4UOS, continua a abertura, mostra login e desktop e lê teclado, mouse e
relógio sem firmware.

**KVM** — a aceleração de virtualização do Linux: a máquina virtual roda
quase na velocidade do processador real. Sem KVM, o QEMU emula tudo por
software e o desenho fica mais lento.

**Linker (ligador)** — a ferramenta que junta os pedaços compilados num
executável final, decidindo onde cada pedaço mora. O `kernel/linker.ld`
é o roteiro que mandamos o ligador seguir (kernel a partir de 64 MiB,
segmentos alinhados por página).

**Mapa de memória** — a lista que o firmware entrega descrevendo cada
região da RAM: onde começa, quantas páginas tem e de que tipo é (livre,
ocupada pelo firmware, dispositivo…). O bootloader traduz e entrega no
BootInfo; o gerenciador de memória futuro nasce dessa lista.

**Máquina virtual (VM)** — um computador de mentira dentro do seu,
emulado por um programa como QEMU, VirtualBox ou VMware. É onde o 4UOS
roda nesta fase: nada é instalado no computador de verdade.

**Modo detalhado** — a vista de mensagens reais do boot, alternada com
**Esc** na abertura e no login, como no Linux. Mostra resolução, frame da
entrega, memória e hora medidos naquela ligação.

**no_std** — “sem biblioteca padrão”: o código usa só o núcleo mínimo do
Rust (`core`), porque não há sistema operacional por baixo para oferecer
arquivos, memória dinâmica e afins. Bootloader e kernel são `no_std`.

**OVMF** — o firmware UEFI aberto usado pelo QEMU para o PC emulado dar
boot em modo UEFI. Vem no pacote `ovmf` e mora em `/usr/share/OVMF/`.

**Página** — o bloco básico de memória, de 4 KiB. O firmware reserva
memória em páginas, o mapa de memória conta páginas e os segmentos do
kernel começam alinhados em páginas.

**Paleta** — a tabela de 256 cores da animação. Cada pixel do frame é um
número de 1 byte apontando para uma cor da paleta, em vez de guardar a cor
inteira — bem menor, e a arte roxo-sobre-preto cabe folgada em 256 cores.

**Panico (*panic*)** — o erro fatal do Rust: algo impossível aconteceu e o
programa para em vez de continuar errado. No kernel, o pânico registra na
serial e dorme o processador; no bootloader, só dorme.

**Passo (*scanline pitch*)** — quantos pixels há por linha do framebuffer
**na memória**, que pode ser mais que a largura visível. É o passo, e não
a largura, que entra na conta do endereço de cada pixel.

**Pilha (*stack*)** — a memória de trabalho das chamadas de função: cada
chamada empilha seus dados locais e desempilha ao voltar. O kernel recebe
uma pilha própria de 64 KiB, reservada pelo bootloader, porque a do
firmware some no `ExitBootServices`.

**Pixel** — o menor ponto da tela, com uma cor. No framebuffer do 4UOS,
cada pixel são 4 bytes: vermelho, verde, azul e um sem uso.

**Polling (sondagem)** — perguntar repetidamente “chegou algo?” em vez de
ser avisado. É como teclado e mouse são lidos hoje; interrupções (o aviso
do hardware) chegam na v0.4.0.

**Porta de E/S** — um endereço numerado por onde o processador conversa
com os aparelhos clássicos do PC, com as instruções `in` (ler) e `out`
(escrever). PS/2 usa `0x60`/`0x64`, o RTC usa `0x70`/`0x71` e a serial
COM1 começa em `0x3F8`.

**Processo** — um programa rodando, isolado dos outros, pedindo serviços
ao kernel por chamadas de sistema. Ainda não existe no 4UOS: o relógio
roda dentro do kernel até a v0.7.0.

**PS/2** — o padrão clássico de teclado e mouse do PC, pelo controlador
8042 (portas `0x60` e `0x64`). Simples, bem documentado e presente nos
emuladores — por isso vem antes do USB.

**QEMU** — o emulador de PC completo usado como bancada de testes do
projeto, com firmware OVMF para boot UEFI. Também serve para usar o
sistema interativamente, com janela, teclado e mouse.

**Release** — uma versão publicada do projeto, com tag, notas e artefatos.
No 4UOS, toda release tem a ISO bootável e o SHA256 anexados.

**repr(C)** — a anotação do Rust que fixa o layout de uma estrutura na
memória igual ao da linguagem C: mesmos campos, mesma ordem, mesmos bytes
nos dois programas. É o que torna o BootInfo um contrato confiável entre
bootloader e kernel.

**RLE** (*run-length encoding*) — compressão por repetições: em vez de
guardar “zero, zero, zero…” mil vezes, guarda “zero × 1000”. No formato
da animação, o token `0x00` com uma contagem faz exatamente isso com os
pixels que não mudaram.

**RTC** (*real-time clock*) — o relógio de hardware que anda mesmo com o
computador desligado, alimentado pela bateria da placa-mãe. Dá a data e a
hora da barra de tarefas, da janela do relógio e do modo detalhado.

**Rust** — a linguagem de todo o 4UOS, escolhida pela segurança: o
compilador barra uma família inteira de erros de memória antes de o
programa rodar. Os trechos que falam direto com o hardware são marcados
`unsafe`, mínimos e comentados.

**rustup** — o instalador e gerenciador oficial do Rust: instala
compilador, Cargo e alvos na pasta do usuário e respeita a toolchain
fixada do projeto (`rust-toolchain.toml`).

**Sal** — um valor aleatório misturado à senha antes do hash, para duas
senhas iguais não gerarem o mesmo verificador. Faz parte do plano da
v0.5.0.

**Scancode (código de varredura)** — o número que o teclado PS/2 manda a
cada aperto e soltura de tecla, identificando a posição física da tecla.
O driver traduz scancode em caractere, levando Shift e Caps Lock em conta.
Não confundir com o código de varredura do UEFI, que é outra tabela (o Esc
é `0x17` lá e `0x01` no PS/2).

**SDF** (*signed distance function*) — função de distância assinada: para
cada pixel, a distância até a borda da forma (negativa dentro, positiva
fora). É com ela que cantos arredondados, círculos e linhas ganham borda
suave sem serrilhado.

**Secure Boot** — o recurso do UEFI que só executa bootloaders assinados
com chaves confiáveis. O bootloader do 4UOS não é assinado, então o Secure
Boot precisa ficar desligado na máquina virtual.

**Segmento** — um pedaço carregável do executável ELF, com a instrução
“copie estes bytes para este endereço”. O bootloader copia cada segmento
`PT_LOAD` do kernel e zera o resto (BSS).

**Serial (COM1)** — a porta de comunicação clássica do PC, usada pelo
4UOS como diário de bordo invisível: o log do boot vai para ela e aparece
no QEMU com `-serial stdio`, sem poluir a tela do sistema.

**SHA256** — o algoritmo de hash usado como impressão digital da ISO: 64
dígitos hexadecimais calculados de todos os bytes. Conferir o SHA256
garante que o download chegou íntegro e é o arquivo publicado.

**Shell** — a interface de comandos do sistema. No 4UOS, o Shell de texto
(Ctrl+Alt+F2) é a tela preta de login e, no futuro, de comandos; o
ambiente gráfico é o outro rosto, para usar com mouse e janelas.

**Simple Text Input** — o teclado oficial do firmware UEFI, disponível
antes de existir driver nosso. É por ele que o bootloader lê o Esc na
abertura; depois do `ExitBootServices`, quem lê é o driver PS/2 do kernel.

**SimpleFileSystem** — o protocolo do UEFI para ler arquivos da partição
FAT de boot. É por ele que o bootloader lê o `KERNEL.ELF`.

**Sondagem** — ver *polling*.

**Stall** — o serviço de espera do firmware (“durma N microssegundos”),
usado pelo bootloader para ritmar os frames em fatias de 5 ms enquanto
vigia o Esc. No kernel, quem espera é o TSC.

**TSC** (*time stamp counter*) — o contador de ciclos dentro do
processador, lido com `rdtsc`. Convertido em milissegundos (a frequência
vem do CPUID), ritma animação, fade, cursor piscante e esperas curtas.

**Toolchain** — o conjunto de ferramentas de compilação de uma linguagem
(compilador, Cargo, alvos). A do 4UOS é fixada em `rust-toolchain.toml`
para o build ser reproduzível: todo mundo compila com a mesma versão.

**UEFI** — o firmware moderno dos PCs, substituto da BIOS: acorda a
máquina, entrega tela (GOP), mapa de memória e serviços temporários, e
carrega o bootloader de `EFI/BOOT/BOOTX64.EFI`. O 4UOS só dá boot em UEFI
x86-64.

**unsafe** — a marca do Rust para trechos em que o programador assume a
responsabilidade que o compilador normalmente garante (falar com hardware,
escrever em endereço cru). Regra do projeto: mínimo, justificado e
comentado um a um.

**Watchdog** — o temporizador do firmware que reseta a máquina se o
bootloader demorar demais, achando que travou. O bootloader do 4UOS o
desliga logo na entrada.

**XOR** — a operação “ou exclusivo” bit a bit: aplicada duas vezes com o
mesmo valor, desfaz a si mesma. É a base do delta da animação: frame novo
XOR frame velho guarda só o que mudou, e aplicar o delta de novo
reconstrói o frame.

---

*Anterior: [05 — Guia do código-fonte](05-guia-do-codigo-fonte.md) · Próximo:
[07 — Problemas comuns](07-problemas-comuns.md) — o pronto-socorro quando
algo não funciona.*
