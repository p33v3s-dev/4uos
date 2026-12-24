# Telas do 4UOS

Capturas reais do 4UOS rodando no QEMU+OVMF (a máquina virtual de
teste do projeto), na ordem em que aparecem quando você liga o
sistema. Nenhuma é desenho ou montagem: é o sistema de verdade,
fotografado durante os testes de cada entrega.

## 1. Abertura animada

Ao ligar, o bootloader acende a tela e toca a animação real da logo
(60 quadros, no ritmo original), sem círculo de carregamento. No
meio da animação o kernel assume e continua do quadro seguinte, sem
a tela piscar — igual ao Windows. No rodapé, a dica da tecla Esc.

![Abertura animada do 4UOS](01-abertura-animada.png)

## 2. Modo detalhado (Esc)

Apertando **Esc** durante a abertura (ou no login), o sistema mostra
o que está acontecendo por dentro: mensagens reais do boot e do
kernel, com resolução, memória e hora. Esc de novo volta para a tela
animada. Ctrl+Alt+Del não é usado porque o firmware intercepta essa
combinação e reinicia a máquina ou entra na BIOS.

![Modo detalhado do kernel](02-modo-detalhado-esc.png)

## 3. Tela de login

Depois da abertura, um desvanecimento suave leva à tela de login,
idêntica à do Windows no layout, com arte e cores próprias: fundo
roxo desfocado, avatar circular com a logo, nome do usuário, campo
de senha com seta, links e ícones no canto inferior direito.

![Tela de login do 4UOS](03-login.png)

## 4. Digitando a senha

A senha desta fase é de demonstração pública — **`4uos`** — e fica
mostrada na própria tela. Cada tecla vira uma bolinha; Enter ou o
clique na seta entra. Senha errada faz o campo tremer e mostra a
dica. (Senha de verdade, guardada como hash, é uma entrega futura.)

![Digitando a senha no login](04-login-senha.png)

## 5. Área de trabalho

Entrando, você cai na área de trabalho estilo KDE: papel de parede
roxo, ícone do programa, barra de tarefas translúcida com lançador,
botão da janela aberta e relógio/data à direita. A janela do
**relógio** já abre sozinha, com mostrador analógico, hora digital
com segundos e a data por extenso em português.

![Área de trabalho do 4UOS](05-area-de-trabalho.png)

## 6. Janela do relógio

A janela se comporta como num sistema de verdade: arraste pela barra
de título para mover, minimize, maximize e feche nos botões do canto;
reabra pelo ícone da área de trabalho, pelo botão na barra de
tarefas ou pelo menu do lançador.

![Janela do relógio movida](06-janela-do-relogio.png)

## 7. Menu do lançador

O lançador (a logo no canto inferior esquerdo da barra) abre o menu
de programas. Nesta fase o programa é o relógio; a estrutura já está
pronta para os próximos.

![Menu do lançador](07-menu-lancador.png)

## 8. Shell de texto (Ctrl+Alt+F2)

De qualquer tela gráfica — login ou área de trabalho —,
**Ctrl+Alt+F2** abre o console de texto, como no Linux. Nesta fase
ele só faz login: pede usuário e senha (qualquer usuário, senha
`4uos`). Comandos são entregas futuras.

![Shell de texto pedindo login](08-shell-texto.png)

## 9. Shell após o login

Depois de logar no console, o sistema confirma e espera. Apertando
**Ctrl+Alt+F1**, você volta à tela gráfica exatamente como estava —
mesma sessão, mesmas janelas, nada se perde na ida e volta.

![Shell de texto após o login](09-shell-logado.png)

---

Quer entender cada tela por dentro? Comece pelo
[manual completo](../manual/README.md): visão geral, como usar,
como compilar, como criar a ISO e a arquitetura explicada para
qualquer pessoa.
