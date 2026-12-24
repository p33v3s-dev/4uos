# 01 — Como usar o 4UOS

*Anterior: [00 — Visão geral](00-visao-geral.md) · Próximo:
[02 — Como compilar](02-como-compilar.md)*

Este capítulo é o passeio completo pelo sistema: ligar, ver a abertura,
espiar os detalhes com Esc, entrar com a senha, usar a área de trabalho e
a janela do relógio, abrir o Shell de texto e desligar. Todas as telas
são capturas reais da v0.3.0 rodando no QEMU com firmware UEFI.

> **Antes de começar:** o 4UOS roda dentro de uma **máquina virtual**
> (um computador de mentira dentro do seu), a partir da ISO da release.
> Se você ainda não tem a máquina virtual criada, siga primeiro o
> [como testar](../como-testar.md) — baixar a ISO, conferir o SHA256 e
> criar a VM **UEFI** no VirtualBox, VMware ou QEMU leva poucos minutos.
> Nada é instalado no seu computador de verdade.

## 1. Ligar: a tela de abertura

Ligue a máquina virtual. Em poucos instantes aparece a tela de abertura:
fundo preto, a logo do P33V3S grande no centro com a luz do raio passando
pelo rabo orbital, o nome **4UOS**, o subtítulo “Iniciando o sistema” e,
no rodapé, a dica “Pressione Esc para ver os detalhes”. Não há círculo de
carregamento girando — a própria logo animada é o sinal de que o sistema
está acordando, como no conceito aprovado.

![Tela de abertura do 4UOS com a logo animada](../entregas/v0.3.0/abertura.png)

*A abertura animada já sob o comando do kernel: a animação começou no
bootloader e continuou sem piscar na passagem para o kernel.*

O que está acontecendo por trás, sem você precisar fazer nada:

1. O firmware UEFI da máquina virtual carrega o bootloader do 4UOS.
2. O bootloader acende esta tela e toca os primeiros frames da animação.
3. O kernel assume no meio do ciclo e continua a mesma animação, do
   frame seguinte, sem tela preta e sem piscar.
4. Depois de alguns segundos, a abertura faz um **fade** suave (escurece
   e clareia) para a tela de login.

Se a tela ficar preta ou aparecer “No bootable device”, quase sempre a
máquina virtual está em modo BIOS legado em vez de UEFI — veja
[problemas comuns](07-problemas-comuns.md).

## 2. Esc: o modo detalhado (e por que não Ctrl+Alt+Del)

Durante a abertura — e também na tela de login — apertar **Esc** alterna
para o **modo detalhado**: em vez da logo animada, você vê as mensagens
reais do boot, alinhadas à esquerda com `[ OK ]` verde, como no Linux.
Apertar **Esc** de novo volta para a tela anterior, sem perder nada (nem
a senha que você já tinha digitado no login).

![Modo detalhado do kernel, com dados reais da máquina](../entregas/v0.2.0/detalhado-kernel.png)

*O modo detalhado do kernel: resolução herdada, frame da entrega do
bootloader, regiões e MiB de memória, hora do relógio de hardware e o
que o sistema está usando para teclado, mouse e tempo.*

As mensagens são de verdade, medidas naquela ligação: a resolução que o
firmware entregou, em que frame da animação o kernel assumiu, quantas
regiões tem o mapa de memória e quantos MiB estão livres, a data e hora
do relógio de hardware (RTC) e os recursos ativos. É a janela para ver o
sistema acordando por dentro — feita para aprender.

Nos primeiros instantes, quem responde ao Esc ainda é o bootloader, com
as mensagens dele:

![Modo detalhado do bootloader, nos primeiros instantes do boot](../entregas/v0.1.2/modo-detalhado.png)

*O modo detalhado do bootloader (v0.1.2): firmware carregou o bootloader,
tela GOP aberta, animação carregada, teclado lido e kernel pronto para
assumir. Depois da entrega, o Esc mostra a tela do kernel, acima.*

**Por que Esc, e não Ctrl+Alt+Del?** Porque Ctrl+Alt+Del, nessa fase,
reinicia a máquina ou entra na configuração do firmware (a “BIOS”) — ele
não serve para só olhar os detalhes, derruba tudo. Esc é a tecla que
sistemas de verdade usam para revelar as mensagens de boot, e foi a
escolha do criador para o 4UOS. Guarde a regra: **Esc mostra e esconde os
detalhes; Ctrl+Alt+Del não faz nada aqui** (na verdade, pode reiniciar a
máquina virtual — evite).

Detalhe prático: se você segurar o Esc, a tela não fica piscando entre os
dois modos. O sistema drena a fila de teclas ao trocar de vista, então um
aperto vale uma troca só. E enquanto o modo detalhado está aberto na
abertura, a contagem para o login fica pausada — você pode ler com calma
e voltar com Esc quando quiser.

## 3. Login: a senha de demonstração é `4uos`

Passada a abertura, aparece a tela de login: fundo roxo desfocado com
ondas, avatar circular com a logo real (cauda inteira, sem corte), o nome
“Usuário”, o campo de senha branco arredondado com uma seta à direita,
“Esqueci minha senha” e “Opções de entrada” abaixo, e os ícones de
acessibilidade, rede e energia no canto inferior direito. O layout é
idêntico ao do Windows; a arte e as cores são próprias do 4UOS.

![Tela de login do 4UOS](../entregas/v0.3.0/login.png)

*O login da v0.3.0. No canto inferior esquerdo, o aviso honesto:
“4UOS v0.3.0 · demonstração — senha: 4uos”.*

A senha desta versão é de **demonstração pública: `4uos`** — minúsculas,
sem espaço. Ela está escrita na própria tela de propósito: o objetivo
desta entrega é mostrar o ambiente gráfico funcionando, e a validação de
verdade (com hash, sem senha em texto puro) chega na v0.5.0. Não use
essa senha em nenhum outro lugar, obviamente.

Para entrar:

1. **Digite `4uos`**. Cada caractere vira uma bolinha no campo, sem
   revelar o que foi digitado. **Backspace** apaga o último caractere.
2. Aperte **Enter** — ou clique com o mouse na **seta** dentro do campo,
   à direita.
3. A tela faz fade para a área de trabalho.

![Senha digitada, mostrada como bolinhas](../entregas/v0.3.0/login-senha.png)

*Digitando a senha: bolinhas no campo e cursor piscante. O cursor do
mouse já funciona nesta tela.*

### Se a senha estiver errada

O campo **treme** de um lado para o outro, a senha digitada é limpa e
aparece a mensagem “Senha incorreta. Demonstração: 4uos” por alguns
segundos. Você continua no login e pode tentar de novo, quantas vezes
quiser — não há bloqueio nesta versão. Causas comuns de erro: **Caps
Lock ligado** (a senha é toda minúscula) e teclado da máquina virtual sem
foco (clique dentro da janela da VM antes de digitar).

“Esqueci minha senha”, “Opções de entrada” e os três ícones do canto são
**visuais nesta versão** — fazem parte do layout aprovado, mas ainda não
executam ação. O que funciona no login é: digitar, apagar, Enter, clique
na seta, Esc para o modo detalhado e Ctrl+Alt+F2 para o Shell de texto.

## 4. Área de trabalho

Entrando, você cai na área de trabalho estilo KDE: papel de parede roxo
com ondas de luz, o ícone do **Relógio** no canto superior esquerdo, a
janela do relógio já aberta e, embaixo, a **barra de tarefas**
translúcida de vidro escuro.

![Área de trabalho com a janela do relógio aberta](../entregas/v0.3.0/area-de-trabalho.png)

*A área de trabalho da v0.3.0: papel de parede, ícone do relógio, janela
aberta e barra de tarefas com lançador, programas, botão da janela e
relógio/data à direita.*

A barra de tarefas, da esquerda para a direita:

- **Lançador** (o botão com a logo): abre e fecha o **menu** do sistema.
- **Ícone do programa relógio**: abre (ou traz de volta) a janela do
  relógio. Ao lado, a grade de pontinhos é visual nesta versão.
- **Botão da janela aberta** (“Relógio”, com um fio de luz embaixo):
  aparece enquanto a janela existe; clicar **minimiza ou restaura** a
  janela. Quando minimizada, o botão fica mais apagado.
- **Relógio e data** no canto direito: hora:minuto em cima, data embaixo,
  atualizando a cada segundo a partir do relógio de hardware da máquina
  virtual. Se a hora estiver diferente da do seu computador, é o relógio
  da VM (muitas vezes em UTC) — o 4UOS só mostra o que o hardware diz.

### O menu do lançador

Clique no botão da logo, no canto inferior esquerdo, e o menu abre acima
da barra: avatar e nome do usuário, a versão do sistema, o item
**Relógio** (“Hora e data do sistema”) e o lembrete de que Ctrl+Alt+F2
abre o Shell de texto.

![Menu do lançador aberto](../entregas/v0.3.0/menu-lancador.png)

*O menu do lançador: clicar em “Relógio” abre a janela; clicar fora do
menu, no lançador de novo ou apertar Esc fecha.*

## 5. A janela do relógio

O primeiro programa do 4UOS mostra a hora de dois jeitos: **relógio
analógico** com ponteiros de hora, minuto e segundo (o de segundos anda
suave) e, abaixo, a **hora digital** grande com os segundos ao lado e a
**data por extenso em português** (“quinta-feira, 24 de dezembro de
2026”, por exemplo). A hora vem do relógio de hardware (RTC) lido direto
do chip, uma vez por segundo.

O que dá para fazer com a janela — tudo com o mouse, botão esquerdo:

- **Arrastar:** segure a **barra de título** (a faixa de cima, com o nome
  “Relógio”) e mova. A janela acompanha o cursor e não some da tela: ela
  para nas bordas, sempre deixando um pedaço visível e sem entrar atrás
  da barra de tarefas.
- **Minimizar:** botão **–** na barra de título. A janela some, mas o
  botão dela continua na barra de tarefas; clique nele (ou no ícone do
  programa, ou no item do menu) para trazer de volta.
- **Maximizar / restaurar:** botão do meio (o quadradinho). A janela
  ocupa quase a tela inteira, respeitando a barra de tarefas; clicar de
  novo volta ao tamanho e à posição de antes. Maximizada, ela não
  arrasta.
- **Fechar:** botão **X** vermelho. A janela e o botão dela na barra
  somem. Para **reabrir**, clique no ícone “Relógio” da área de trabalho,
  no ícone do programa na barra ou no item do menu do lançador — um
  clique só, sem duplo clique.

![Janela do relógio depois de arrastada pelo mouse](../entregas/v0.3.0/janela-movida.png)

*A janela arrastada para outra posição: a cena inteira é redesenhada a
cada movimento, sem piscar, porque o desenho é composto num quadro
reserva e apresentado de uma vez.*

Hoje o relógio ainda roda dentro do kernel (processo separado é a
v0.7.0), mas a janela, o arrasto e os botões já são os de verdade — é o
mesmo comportamento que o programa separado vai usar.

## 6. Mouse e teclado: o que esperar

- O **cursor** começa no centro da tela e aparece no login e na área de
  trabalho. Só o **botão esquerdo** faz ação (clicar e arrastar); o
  direito ainda não tem função. Clique rápido não se perde, mesmo durante
  um redesenho: o driver guarda o clique numa fila até o sistema
  consumir.
- O **teclado** usa o mapa clássico americano (letras, números e
  pontuação nas posições do teclado US); acentos ainda não são digitáveis
  — para a senha `4uos` e para o Shell, não faz falta. Shift e Caps Lock
  funcionam como esperado. Setas ainda não têm função.
- Se o mouse ou o teclado não responderem, clique dentro da janela da
  máquina virtual para dar foco a ela. No VirtualBox/VMware, confira se a
  VM está com dispositivos **PS/2** (o padrão) — USB ainda não é
  suportado pelo 4UOS. Veja [problemas comuns](07-problemas-comuns.md).

## 7. Shell de texto: Ctrl+Alt+F2 e Ctrl+Alt+F1

Na tela de login ou na área de trabalho, **Ctrl+Alt+F2** troca a tela
gráfica pelo **Shell de texto**: fundo preto, texto verde e lilás, como
os consoles virtuais do Linux. É o segundo rosto do sistema — gráfico
para usar, texto para comandar e aprender.

![Shell de texto pedindo usuário e senha](../entregas/v0.3.0/shell-texto.png)

*O Shell de texto: “Usuário: qualquer nome · Senha: 4uos”. Embaixo, o
lembrete de como voltar: Ctrl+Alt+F1.*

Nesta versão o Shell **só faz login**, por decisão do projeto — comandos
são entregas futuras. O passo a passo:

1. Digite **qualquer nome de usuário** (não pode ficar vazio) e aperte
   **Enter**.
2. Digite a senha **`4uos`** — ela aparece como asteriscos — e aperte
   **Enter**.
3. Se estiver certa: “Bem-vindo, *seu nome*! Login aceito.” Se estiver
   errada: “Login incorreto. Tente de novo.” e volta a pedir o usuário.

![Shell de texto após login aceito](../entregas/v0.3.0/shell-logado.png)

*Login aceito no Shell. Ele ainda não executa comandos; a prova desta
entrega é a alternância e o login em texto.*

**Ctrl+Alt+F1** volta à tela gráfica **exatamente como estava**: se você
saiu da área de trabalho, a janela do relógio continua onde você a
deixou, aberta ou minimizada; se saiu do login, a senha digitada continua
lá. E se voltar ao Shell com Ctrl+Alt+F2, ele lembra se você já tinha
logado. Nada se perde na troca — é a mesma sessão, só muda o rosto.

![De volta à tela gráfica, com a janela preservada](../entregas/v0.3.0/volta-grafico.png)

*Ctrl+Alt+F1 de volta: área de trabalho e janela do relógio preservadas,
como estavam antes do Shell.*

Atalhos que **não** funcionam aqui, para não confundir: Ctrl+Alt+F2
durante a abertura ou no modo detalhado não abre o Shell (só no login e
na área de trabalho), e Esc dentro do Shell não faz nada — a volta é
sempre Ctrl+Alt+F1.

## 8. Desligar

Ainda não há botão de desligar funcionando (o ícone de energia do login é
visual nesta versão) — e não há nada para salvar: o sistema não grava em
disco, então desligar não perde trabalho nenhum. Para encerrar:

- **VirtualBox/VMware:** feche a janela da máquina virtual (ou use
  “Desligar”/“Power Off” no menu da VM).
- **QEMU com janela:** feche a janela. **QEMU no terminal:** Ctrl+C no
  terminal onde ele está rodando.

Na próxima ligação, o sistema acorda do zero, igualzinho: abertura,
login, área de trabalho. É um sistema de aprendizagem em máquina virtual
— ligar e desligar à vontade é parte do experimento.

## Resumo dos comandos

| Tecla / ação | Onde | O que faz |
|---|---|---|
| **Esc** | Abertura e login | Alterna o modo detalhado (mensagens reais do boot) |
| **Esc** | Menu do lançador aberto | Fecha o menu |
| Digitar + **Enter** (ou clique na seta) | Login | Entra com a senha `4uos` |
| **Backspace** | Login e Shell | Apaga o último caractere |
| **Ctrl+Alt+F2** | Login e área de trabalho | Abre o Shell de texto |
| **Ctrl+Alt+F1** | Shell de texto | Volta à tela gráfica como estava |
| Arrastar a barra de título | Janela do relógio | Move a janela |
| **– / □ / X** | Janela do relógio | Minimizar / maximizar-restaurar / fechar |
| Clique no lançador (logo) | Barra de tarefas | Abre e fecha o menu |

---

*Anterior: [00 — Visão geral](00-visao-geral.md) · Próximo:
[02 — Como compilar](02-como-compilar.md) — instalar as ferramentas e
compilar o sistema do zero, comando por comando.*
