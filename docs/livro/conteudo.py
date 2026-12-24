# -*- coding: utf-8 -*-
"""Texto integral e original da Bíblia do 4UOS.

Estrutura: PARTES = [(título da parte, introdução, [capítulos])]
Capítulo = (título, abertura, [(seção, [blocos])], [exercícios])
Bloco = ("p", texto) | ("lista", [itens]) | ("tabela", [linhas]) |
        ("codigo", texto) | ("figura", nome, legenda) |
        ("tela", arquivo, legenda) | ("nota", texto)
Todo o texto foi escrito para este livro, em palavras próprias.
"""

PARTES = []

# ============================ PARTE I ============================
PARTES.append(("Parte I — Fundamentos: a máquina antes do sistema",
 "Antes de escrever uma linha do sistema, precisamos entender o palco: o que um sistema operacional é, "
 "do que um computador é feito e quem acende a luz quando apertamos o botão. Esta parte constrói o "
 "vocabulário que o resto do livro usa sem pedir licença.",
[
("O que é um sistema operacional, afinal?",
 "Um sistema operacional é o programa que transforma um monte de peças eletrônicas em um computador usável. "
 "Sem ele, cada programa teria de saber falar com cada peça; com ele, os programas pedem e o sistema resolve.",
 [
  ("A pergunta que organiza tudo", [
    ("p", "Imagine uma cidade sem prefeitura, sem ruas nomeadas e sem relógio público. Cada morador teria de cavar o próprio poço, gerar a própria energia e negociar passagem com cada vizinho. É assim que um computador sem sistema operacional funciona: cada programa precisaria conhecer os detalhes de cada peça de hardware, e dois programas ao mesmo tempo brigariam pela mesma tela, pelo mesmo teclado e pela mesma memória."),
    ("p", "O sistema operacional é a prefeitura dessa cidade. Ele organiza o espaço (memória), o tempo (quem usa o processador e por quanto tempo), as entradas e saídas (teclado, mouse, tela, disco) e as regras de convivência (quem pode fazer o quê). Os programas moram na cidade; o sistema é quem mantém a cidade funcionando."),
    ("figura", "camadas", "As camadas de um sistema: cada andar só conversa com o vizinho, e ninguém precisa conhecer a casa inteira."),
  ]),
  ("As quatro promessas de um sistema", [
    ("p", "Todo sistema operacional, do menor ao maior, tenta cumprir quatro promessas. A primeira é abstrair: esconder detalhes feios atrás de ideias simples — um arquivo em vez de setores de disco, uma janela em vez de milhões de pixels. A segunda é compartilhar: vários programas dividem processador, memória e tela sem se atropelar. A terceira é proteger: um programa com defeito não deve derrubar os outros nem o próprio sistema. A quarta é servir: oferecer aos programas um cardápio de pedidos prontos, as chamadas de sistema."),
    ("p", "O 4UOS cumpre essas promessas na medida do seu tamanho atual: abstrai a tela em janelas, compartilha o tempo entre animação, login e relógio, protege o essencial separando bootloader, kernel e ambiente gráfico, e serve pedidos internos bem definidos. As promessas que ainda não cumpre por completo — processos isolados, por exemplo — estão declaradas com honestidade no capítulo de limitações."),
  ]),
  ("Por que construir um do zero?", [
    ("p", "Ler sobre sistemas é como ler sobre natação: ajuda, mas ninguém aprende a nadar no papel. Construir um sistema, mesmo pequeno, obriga a responder perguntas que os livros adiam: quem desenha o primeiro pixel? Quem sabe que horas são? O que acontece entre apertar o botão e aparecer o login? Cada resposta vira código, e cada código vira entendimento que não se esquece."),
    ("p", "Este livro acompanha um sistema real e pequeno o bastante para ser lido inteiro: o 4UOS. Ele acende a tela com uma animação, mostra um login, abre uma área de trabalho com barra de tarefas e um relógio em janela, aceita mouse e teclado e ainda oferece um console de texto. É pouco perto de um sistema comercial — e é exatamente esse o ponto: tudo o que ele faz, você consegue explicar."),
    ("nota", "Regra de ouro do livro: se uma frase não puder ser apontada no código ou numa tela, ela não entra. Teoria aqui sempre tem endereço."),
  ]),
 ],
 ["Explique com suas palavras as quatro promessas de um sistema operacional e dê um exemplo de cada uma no 4UOS.",
  "Desenhe as camadas do sistema e marque onde mora o programa relógio.",
  "Liste três coisas que um programa teria de fazer sozinho se não existisse sistema operacional."]),

("O hardware: as peças e suas conversas",
 "Hardware é o conjunto de peças físicas. Cada peça tem uma língua própria; o trabalho do sistema é ser o intérprete paciente de todas elas.",
 [
  ("O processador: um funcionário velocíssimo e literal", [
    ("p", "O processador (CPU) executa instruções simples em sequência: somar, comparar, copiar um número de um lugar para outro, pular para outro trecho de código. Ele não entende janelas nem senhas; entende números. Tudo o que o 4UOS faz — animar a logo, desenhar o login, mover a janela — no fundo é uma fila gigantesca dessas operações elementares, executadas bilhões de vezes por segundo."),
    ("p", "Duas ideias sobre o processador importam desde já. A primeira é o registrador: uma gavetinha interna onde ele guarda o número com que está trabalhando agora. A segunda é o contador de programa: o dedo que aponta qual é a próxima instrução. Quando dizemos que o bootloader entrega a máquina ao kernel, queremos dizer, literalmente, que esse dedo passa a apontar para o código do kernel."),
  ]),
  ("A memória: uma rua enorme de casas numeradas", [
    ("p", "A memória RAM é uma rua de casas numeradas chamada endereços. Cada casa guarda um byte, um número de 0 a 255. Código, textos, imagens e a própria tela moram nessa rua. Ler a memória é olhar dentro de uma casa; escrever é trocar o número que está lá. Quase tudo neste livro é, no fundo, decidir o que escrever em qual endereço e em que ordem."),
    ("figura", "memoria", "O mapa da memória separa o que pode ser usado do que pertence ao firmware ou aos dispositivos."),
    ("p", "Nem toda casa da rua está vaga. Algumas guardam o firmware, outras são janelas para dispositivos — escrever nelas não guarda número, e sim manda ordem para uma peça. Por isso o firmware entrega um mapa da memória, e respeitar esse mapa é a primeira lei do kernel."),
  ]),
  ("Vídeo, teclado, mouse e relógio", [
    ("p", "A tela, para o sistema, é uma região da memória chamada framebuffer: uma grade de pixels em que cada pixel é um número que mistura vermelho, verde e azul. Escrever o número certo no endereço certo acende o ponto certo da tela. Não há mágica nem biblioteca gráfica por baixo: há aritmética de endereços, como mostra a figura do capítulo de drivers."),
    ("p", "Teclado e mouse PS/2 conversam por bytes através de duas portas de entrada e saída, 0x60 e 0x64. Apertar uma tecla gera um código; soltar gera outro. O mouse envia pacotinhos de três bytes com botões e deslocamentos. O relógio de hardware, o RTC, guarda data e hora mesmo com a máquina desligada, alimentado por uma pilha. Cada uma dessas conversas ganha um capítulo próprio na Parte IV."),
    ("tabela", [["Peça", "O que ela oferece", "Como o 4UOS conversa com ela"],
                ["Processador x86-64", "executa instruções, conta ciclos", "código Rust compilado; TSC para medir tempo"],
                ["Memória RAM", "guarda código, dados e a tela", "endereços; mapa entregue pelo firmware"],
                ["Vídeo (GOP)", "framebuffer de pixels", "escrita direta nos endereços da tela"],
                ["Teclado PS/2", "códigos de tecla", "leitura das portas 0x60/0x64"],
                ["Mouse PS/2", "botões e deslocamentos", "pacotes de 3 bytes pelas mesmas portas"],
                ["RTC", "data e hora reais", "leitura dos registradores do relógio"]]),
  ]),
 ],
 ["Se a tela tem 1280 por 800 pixels e cada pixel ocupa 4 bytes, quantos bytes tem o framebuffer inteiro?",
  "Explique a diferença entre escrever na memória comum e escrever num endereço de dispositivo.",
  "Por que o kernel precisa do mapa da memória antes de usar a RAM?"]),

("Firmware e UEFI: quem acorda primeiro",
 "Antes do nosso código, outro programa já trabalhou: o firmware. Entender o que ele entrega — e o que ele cobra em troca — é entender onde o 4UOS começa.",
 [
  ("O primeiro programa da máquina", [
    ("p", "Ao ligar, o processador começa executando código gravado na placa-mãe: o firmware. Ele testa a memória, acende o vídeo, encontra discos e teclados e, por fim, procura um sistema para entregar a máquina. Nos computadores modernos esse firmware segue a especificação UEFI, um contrato público que diz como o firmware e o sistema devem conversar."),
    ("p", "Pense no firmware como o porteiro de um prédio recém-construído: ele conhece cada apartamento, tem as chaves mestras e pode emprestar ferramentas. O bootloader é o primeiro morador: recebe as chaves, confere o imóvel e prepara a mudança do kernel. Em algum momento o porteiro vai embora — esse momento tem nome e sobrenome neste livro: ExitBootServices."),
  ]),
  ("Serviços de boot: ferramentas emprestadas", [
    ("p", "Enquanto está presente, o firmware empresta serviços: desenhar na tela pelo protocolo gráfico GOP, ler arquivos do disco, ler o teclado, esperar alguns milissegundos, reservar memória. São ferramentas excelentes para o bootloader, mas têm prazo de validade: quando o kernel assume, os serviços de boot são encerrados e o sistema passa a falar direto com o hardware."),
    ("p", "Essa fronteira explica a arquitetura do 4UOS. Tudo o que depende do firmware mora no bootloader; tudo o que precisa continuar funcionando depois mora no kernel, com drivers próprios. A animação da abertura atravessa essa fronteira sem piscar porque o bootloader entrega ao kernel a tela já acesa e o ponto exato da animação — o assunto central da Parte II."),
    ("figura", "fluxo-boot", "Da energia à área de trabalho: cada etapa entrega a máquina pronta para a seguinte."),
  ]),
  ("A partição EFI e o arquivo de boot", [
    ("p", "O firmware procura o sistema numa partição especial formatada em FAT, a partição EFI. Dentro dela, o caminho EFI/BOOT/BOOTX64.EFI é o endereço padrão do programa de boot em máquinas x86-64. É exatamente aí que a imagem do 4UOS coloca o bootloader, acompanhado do arquivo do kernel. Quando você gera a ISO do projeto, está empacotando essa estrutura de um jeito que o firmware reconhece também a partir de um CD virtual."),
    ("nota", "Secure Boot é a fechadura extra do firmware: ele só executa programas assinados. Como o 4UOS é um projeto de aprendizagem sem assinatura comercial, os testes pedem Secure Boot desligado na máquina virtual — limitação declarada, não defeito escondido."),
  ]),
 ],
 ["Liste três serviços que o firmware empresta e diga por que o kernel não pode depender deles para sempre.",
  "O que acontece, em palavras simples, no ExitBootServices?",
  "Por que a imagem do 4UOS coloca o bootloader em EFI/BOOT/BOOTX64.EFI?"]),
]))

# ============================ PARTE II ============================
PARTES.append(("Parte II — O boot: do firmware ao kernel",
 "Esta parte segue o fio da meada desde o arquivo que o firmware executa até o instante em que o kernel "
 "respira sozinho. É a parte mais delicada do sistema: um erro aqui e a tela nem acende.",
[
("O bootloader: o primeiro código nosso",
 "O bootloader é um programa pequeno com uma missão grande: preparar a máquina e entregar o comando ao kernel sem apagar a luz no caminho.",
 [
  ("Pequeno por obrigação, claro por escolha", [
    ("p", "Um bootloader tem pouco tempo, pouca memória garantida e nenhuma biblioteca do sistema operacional — afinal, ele é quem vai trazer o sistema. Por isso o bootloader do 4UOS é enxuto: fala com o firmware, acende a tela, toca a animação, carrega o kernel e sai de cena. Cada tarefa a mais nele seria peso carregado no momento mais frágil do boot."),
    ("p", "Ele é escrito em Rust sem a biblioteca padrão, o chamado no_std. Isso significa que não existem arquivos, rede nem impressão pronta: só a linguagem e o que o firmware oferece. Em troca, ganhamos a segurança de tipos do Rust justamente onde um erro de memória custaria a tela preta."),
    ("tela", "01-abertura-animada.png", "A abertura do 4UOS: a logo animada que nasce no bootloader e continua no kernel."),
  ]),
  ("A sequência de trabalho", [
    ("p", "Ao ser executado pelo firmware, o bootloader segue uma ordem que não pode ser embaralhada. Primeiro, localiza o protocolo gráfico e aprende o endereço, o tamanho e o formato da tela. Depois, desenha a abertura e começa a animação. Em paralelo conceitual, abre o sistema de arquivos da partição EFI e lê o arquivo do kernel. Então interpreta esse arquivo, reserva memória, copia cada pedaço para o lugar certo e prepara a carta de entrega, o BootInfo. Só no fim encerra os serviços do firmware e salta para o kernel."),
    ("lista", ["1. Perguntar ao firmware onde está a tela (GOP).",
               "2. Desenhar a abertura e animar a logo.",
               "3. Ler o arquivo do kernel da partição EFI.",
               "4. Interpretar o ELF e montar o kernel na memória.",
               "5. Montar o BootInfo com tela, animação, memória e hora.",
               "6. Encerrar os serviços de boot e saltar para o kernel."]),
    ("p", "Repare que a animação começa antes de o kernel existir na memória. Isso é proposital e imita o comportamento dos sistemas comerciais: a pessoa vê vida na tela desde o primeiro instante, enquanto o trabalho pesado acontece nos bastidores."),
  ]),
 ],
 ["Por que o bootloader deve ser pequeno? Cite dois riscos de um bootloader grande.",
  "Reescreva a sequência de trabalho do bootloader com suas palavras, sem olhar a lista.",
  "O que significa programar em no_std e por que isso é necessário aqui?"]),

("GOP e o framebuffer: acendendo a tela",
 "O protocolo gráfico do UEFI entrega ao bootloader a coisa mais valiosa do boot: um endereço de memória que é a própria tela.",
 [
  ("Perguntando onde a tela mora", [
    ("p", "GOP é a sigla do protocolo de saída gráfica do UEFI. Por ele, o bootloader pergunta: qual é a resolução atual, onde começa o framebuffer, quantos pixels há por linha e em que ordem os canais de cor são guardados. Com essas quatro respostas, desenhar vira aritmética: o endereço de um pixel é a base mais linha vezes largura mais coluna, tudo multiplicado pelos bytes de cada pixel."),
    ("figura", "framebuffer", "A tela como grade de números: escrever no endereço certo acende o pixel certo."),
    ("p", "O 4UOS guarda essas informações e as repassa ao kernel dentro do BootInfo. É por isso que a tela não apaga na troca de comando: o kernel recebe o mesmo endereço e continua escrevendo nele, como quem recebe uma lousa já desenhada e segue o desenho."),
  ]),
  ("Cor, pixel e formato", [
    ("p", "Cada pixel ocupa quatro bytes: três para vermelho, verde e azul e um reservado. Misturar os três canais em intensidades de 0 a 255 produz qualquer cor da paleta do sistema — o roxo neon da identidade, o fundo escuro da abertura, o branco do campo de senha. Toda a arte do 4UOS, da logo às sombras das janelas, nasce dessa mistura elementar."),
    ("tabela", [["Informação do GOP", "Para que serve"],
                ["Endereço base", "onde começa a memória da tela"],
                ["Largura e altura", "quantos pixels cabem em cada direção"],
                ["Pixels por linha", "o passo real entre uma linha e outra"],
                ["Formato de cor", "a ordem dos canais dentro dos 4 bytes"]]),
    ("nota", "Pixels por linha nem sempre é igual à largura visível: pode haver folga escondida no fim de cada linha. Ignorar isso entorta a imagem inteira — um clássico erro de principiante que o código do 4UOS evita usando sempre o passo informado pelo firmware."),
  ]),
 ],
 ["Calcule o endereço relativo do pixel da coluna 100, linha 50, numa tela de 1280 pixels por linha.",
  "Por que guardar o formato de cor é tão importante quanto guardar o endereço?",
  "Explique como o kernel continua desenhando sem apagar a tela."]),

("Carregando o kernel: o formato ELF",
 "O kernel viaja como um arquivo ELF. O bootloader precisa entender esse formato, montar as peças na memória e preparar o palco para a estreia.",
 [
  ("Um arquivo com mapa de montagem", [
    ("p", "ELF é o formato de arquivo executável usado em grande parte do mundo Unix. Ele não é só código jogado num arquivo: traz um cabeçalho e uma tabela de segmentos dizendo quais pedaços devem ir para quais endereços da memória, com que tamanho e com que permissões. É um móvel desmontado com manual: o bootloader é quem monta."),
    ("p", "Os segmentos que importam são os marcados como carregáveis. Para cada um, o bootloader reserva páginas de memória no endereço indicado, copia os bytes do arquivo e zera o restante — essa parte zerada é onde moram as variáveis que nascem valendo zero. Pular a zeragem é plantar lixo aleatório dentro do kernel."),
    ("lista", ["Ler o cabeçalho e conferir a assinatura do formato.",
               "Percorrer a tabela de segmentos carregáveis.",
               "Reservar memória alinhada em páginas para cada segmento.",
               "Copiar os bytes e zerar a cauda que não vem do arquivo.",
               "Anotar o endereço de entrada: onde o kernel começa."]),
  ]),
  ("Pilha, alinhamento e o salto", [
    ("p", "Antes do salto, o bootloader prepara uma pilha própria para o kernel: uma região de memória onde funções guardam seus rascunhos ao chamar umas às outras. Sem pilha válida, a primeira chamada de função desaba. Também respeita o alinhamento que o processador espera, porque certas instruções exigem endereços redondos."),
    ("p", "O salto em si é um momento de cerimônia: o bootloader coloca o endereço do BootInfo onde o kernel espera encontrar, aponta o contador de programa para a entrada do kernel e nunca mais volta. Não há retorno, não há desfazer. Por isso tudo o que precisava ser perguntado ao firmware foi perguntado antes."),
    ("codigo", "ordem sagrada do fim do boot:\n  montar BootInfo -> encerrar serviços -> saltar\n  (depois do salto, o firmware não atende mais)"),
  ]),
 ],
 ["Para que serve zerar a cauda de um segmento carregado?",
  "O que é a pilha e o que acontece se o kernel começar sem uma pilha válida?",
  "Por que o salto para o kernel não tem volta?"]),

("ExitBootServices e o BootInfo: a entrega",
 "Encerrar os serviços do firmware é o ponto sem retorno do boot. O BootInfo é a carta que garante que nada importante se perca nessa travessia.",
 [
  ("O laço da especificação", [
    ("p", "Encerrar os serviços de boot exige um ritual descrito na especificação UEFI: pedir o mapa de memória atual, apresentar sua chave de conferência e só então encerrar. Se algo mudar entre o pedido e o encerramento, a chave não bate e é preciso repetir. O bootloader do 4UOS segue esse laço à risca, porque é exatamente o tipo de detalhe que funciona no emulador e quebra no hardware real quando é feito de qualquer jeito."),
    ("figura", "bootinfo", "O BootInfo carrega tela, animação, memória e hora através da fronteira do boot."),
  ]),
  ("O que a carta contém", [
    ("p", "O BootInfo é uma estrutura de dados definida num módulo compartilhado chamado comum, compilado tanto no bootloader quanto no kernel. Essa partilha é uma decisão de arquitetura: se cada lado inventasse seu formato, um campo fora de ordem viraria corrupção silenciosa. Com um contrato único, o compilador confere os dois lados."),
    ("tabela", [["Campo do BootInfo", "Por que o kernel precisa dele"],
                ["Framebuffer", "continuar desenhando na mesma tela acesa"],
                ["Estado da animação", "seguir do próximo quadro, sem piscar"],
                ["Mapa de memória", "saber onde pode pisar com segurança"],
                ["Hora do RTC", "nascer sabendo que horas são"]]),
    ("p", "A animação merece destaque: o bootloader toca os primeiros quadros e informa em qual parou. O kernel decodifica em silêncio até esse ponto e desenha o quadro seguinte. Para quem olha, nada aconteceu; por dentro, o comando trocou de mãos. É a mesma técnica dos sistemas comerciais, reproduzida em escala didática."),
    ("tela", "02-modo-detalhado-esc.png", "O modo detalhado (Esc) mostra as mensagens reais de cada etapa do boot."),
  ]),
 ],
 ["Por que o contrato BootInfo mora num módulo compartilhado?",
  "Explique o truque que faz a animação atravessar a fronteira sem piscar.",
  "O que a chave de conferência do mapa de memória protege?"]),
]))

# ============================ PARTE III ============================
PARTES.append(("Parte III — O kernel: o coração que assume",
 "Com o firmware fora de cena, o kernel é o único adulto na sala. Esta parte mostra como ele se orienta, "
 "mede o tempo, recebe entrada e mantém a casa em ordem.",
[
("Os primeiros instantes do kernel",
 "O kernel acorda num quarto escuro com uma carta na mão. Seus primeiros passos são ler a carta, conferir a tela e retomar a animação.",
 [
  ("Acordar sem tropeçar", [
    ("p", "A entrada do kernel recebe o endereço do BootInfo e faz três conferências antes de qualquer ousadia: o framebuffer existe, as dimensões fazem sentido e o estado da animação é válido. Só então ele assume o desenho. Essa prudência não é timidez: sem firmware para socorrer, um erro aqui é uma tela congelada sem mensagem alguma."),
    ("p", "Em seguida, o kernel registra suas descobertas no modo detalhado: resolução herdada, regiões de memória, quantidade livre, hora recebida. Apertar Esc durante a abertura mostra esse diário de bordo — a melhor ferramenta de estudo do sistema inteiro, porque cada linha corresponde a um fato conferido no código."),
  ]),
  ("Um laço principal que nunca dorme", [
    ("p", "Depois de acordar, o kernel entra no seu laço principal: observar entradas, atualizar o estado, desenhar o quadro e repetir. Animação, login, área de trabalho e shell são estados desse laço, não programas separados disputando a máquina. Essa simplicidade é uma escolha didática: um único fio de execução que qualquer aluno consegue seguir do começo ao fim."),
    ("lista", ["Observar: teclado e mouse têm novidade?",
               "Atualizar: o que muda no estado atual?",
               "Desenhar: compor o quadro completo escondido.",
               "Mostrar: copiar o quadro para a tela de uma vez."]),
    ("p", "Quando surgirem processos de verdade, esse laço ganhará um escalonador. Até lá, ele ensina a lição essencial: um sistema operacional é, em grande parte, um laço bem organizado reagindo a eventos sem perder prazos."),
  ]),
 ],
 ["Por que as primeiras conferências do kernel importam tanto?",
  "Descreva o laço principal e relacione cada passo com algo visível na tela.",
  "O que muda quando o sistema ganhar processos de verdade?"]),

("Memória: o mapa e as regras da rua",
 "Quem não conhece o mapa da memória pisa onde não deve. O kernel lê o mapa entregue pelo firmware e trata cada região conforme sua natureza.",
 [
  ("Lendo o mapa", [
    ("p", "O mapa de memória é uma lista de regiões, cada uma com início, tamanho e tipo: livre, reservada pelo firmware, código do carregador, dispositivos e assim por diante. O kernel soma o que está livre, exibe o retrato no modo detalhado e guarda o mapa como referência permanente. Nas versões atuais ele ainda não distribui memória dinamicamente para programas; lê, confere e respeita — o primeiro degrau de um gerenciador de memória de verdade."),
    ("figura", "memoria", "Regiões da memória: livre não é sinônimo de tudo que existe."),
  ]),
  ("Páginas e alinhamento", [
    ("p", "O hardware organiza a memória em páginas de 4 KiB, e quase tudo que envolve proteção e reserva trabalha nessa granularidade. Endereços de segmentos, pilhas e buffers são alinhados a páginas por isso. Entender página é entender por que o kernel pensa em blocos, não em bytes soltos, sempre que decide onde algo pode morar."),
    ("nota", "Erro clássico: tratar memória de dispositivo como memória comum. Escrever num endereço de vídeo não guarda dado; acende pixel ou manda ordem. O mapa existe para separar esses mundos."),
  ]),
 ],
 ["Cite quatro tipos de região que um mapa de memória pode conter.",
  "Por que o kernel pensa em páginas de 4 KiB?",
  "Qual é o próximo degrau depois de apenas ler o mapa?"]),

("Tempo: o relógio de parede e o cronômetro",
 "Um sistema precisa saber que horas são e quanto tempo passou. São perguntas diferentes, respondidas por peças diferentes.",
 [
  ("RTC: a hora que sobrevive ao desligamento", [
    ("p", "O RTC é um relógio de hardware com pilha própria que guarda data e hora mesmo sem energia. O bootloader lê essa hora e a entrega no BootInfo; o kernel a usa para nascer orientado e para alimentar o relógio da barra de tarefas e da janela. Ler o RTC exige cuidado: os valores podem mudar no meio da leitura, e o driver confere a estabilidade antes de acreditar neles."),
    ("figura", "tempo", "RTC responde que horas são; TSC responde quanto tempo passou."),
  ]),
  ("TSC: contando os batimentos do processador", [
    ("p", "O TSC é um contador interno que avança a cada ciclo do processador. Comparando duas leituras, o kernel mede durações com precisão altíssima: quanto tempo cada quadro da animação deve durar, quando o segundo do relógio vira, quanto esperar entre sondagens do teclado. Para transformar ciclos em tempo, o kernel calibra a frequência do contador logo no início."),
    ("tabela", [["Pergunta", "Peça", "Uso no 4UOS"],
                ["Que horas são?", "RTC", "barra de tarefas, janela do relógio, data"],
                ["Quanto tempo passou?", "TSC", "ritmo da animação, prazos, espera ativa"]]),
  ]),
 ],
 ["Por que um único relógio não basta para as duas perguntas?",
  "O que pode dar errado ao ler o RTC sem conferir estabilidade?",
  "Dê dois prazos que o kernel mede com o TSC."]),

("Entrada por sondagem e o caminho das interrupções",
 "Teclas e cliques precisam chegar ao kernel. Hoje ele pergunta sem parar; amanhã, o hardware é quem vai avisar.",
 [
  ("Perguntar sem parar: a sondagem", [
    ("p", "Na sondagem, o kernel consulta o controlador PS/2 em intervalos curtíssimos: chegou byte novo? E agora? É simples, previsível e perfeito para aprender, porque o fluxo inteiro está visível no código. O preço é gastar processador perguntando à toa e depender de um laço bem ritmado para não perder bytes nem travar o desenho."),
    ("figura", "ps2", "O canal PS/2: bytes do hardware traduzidos pelos drivers."),
  ]),
  ("Interrupções: o hardware bate à porta", [
    ("p", "A evolução natural é a interrupção: o dispositivo avisa o processador, que pausa o que fazia, atende o aviso e volta. Isso economiza energia e reage mais rápido, mas exige tabelas de vetores, controladores de interrupção e muito cuidado com o que pode ser feito no meio do atendimento. O roteiro do 4UOS reserva essa etapa para depois do ambiente gráfico estável — primeiro entender o fluxo, depois otimizá-lo."),
    ("nota", "Sondagem não é erro de principiante; é uma etapa legítima de aprendizagem. Sistemas reais também sondam em situações específicas, quando simplicidade vale mais que economia."),
  ]),
 ],
 ["Compare sondagem e interrupção em custo, complexidade e reação.",
  "Por que perder um byte do teclado é pior do que atrasar um quadro?",
  "O que o kernel precisa construir antes de aceitar interrupções?"]),
]))

# ============================ PARTE IV ============================
PARTES.append(("Parte IV — Drivers: intérpretes do hardware",
 "Driver é o tradutor oficial de uma peça de hardware. Esta parte visita os quatro tradutores do 4UOS: "
 "tela, teclado, mouse e relógio.",
[
("Driver de tela: pixels sob comando",
 "Tudo o que se vê no 4UOS passou por este driver: ele transforma intenções de desenho em números escritos no framebuffer.",
 [
  ("Do retângulo ao pixel", [
    ("p", "O driver de tela oferece operações simples e rápidas: preencher retângulos, copiar imagens, misturar cores com transparência e desenhar formas com bordas suaves. Por baixo, cada operação é um laço escrevendo pixels no endereço certo, respeitando largura, passo de linha e limites da tela. Recortar o que sai da borda não é detalhe: uma janela arrastada para fora não pode escrever fora do framebuffer."),
    ("figura", "framebuffer", "Cada operação de desenho termina em escrita de pixels calculada por endereço."),
  ]),
  ("Suavidade sem biblioteca gráfica", [
    ("p", "Bordas serrilhadas denunciam desenho pobre. O 4UOS suaviza formas calculando, para cada pixel da borda, quanto dele está dentro da forma — a técnica das funções de distância com sinal. Cantos arredondados, círculos do relógio analógico e sombras nascem dessa conta. É matemática simples aplicada com disciplina, e o resultado é uma interface que não parece desenho de código."),
    ("lista", ["Formas com distância assinada: dentro, fora e a faixa da borda.",
               "Transparência: misturar a cor nova com a que já estava lá.",
               "Sombras: retângulos escuros e suaves deslocados da janela.",
               "Texto: atlas de glifos pré-desenhados com suavização."]),
  ]),
 ],
 ["Por que recortar desenhos nas bordas da tela é questão de segurança?",
  "Explique a suavização de bordas com suas palavras.",
  "Como uma sombra pode ser desenhada só com retângulos e transparência?"]),

("Driver de teclado: do código à letra",
 "Entre o dedo na tecla e a letra no campo de senha existe uma tradução paciente: códigos, modificadoras e estado.",
 [
  ("Apertou, soltou, repetiu", [
    ("p", "O teclado PS/2 avisa cada aperto e cada soltura com códigos distintos. O driver mantém o estado das teclas modificadoras — Shift, Ctrl, Alt — porque o significado de uma tecla depende da companhia: a mesma tecla é letra, maiúscula ou comando. Combinações como Ctrl+Alt+F2, que abre o shell, só existem porque o driver lembra quem está apertado junto."),
    ("p", "A tradução de código para caractere segue o mapa do teclado, e teclas especiais como Esc, Enter e Backspace viram eventos próprios. É esse fluxo de eventos, e não os bytes crus, que o login e o shell consomem: eles pensam em letras e comandos, não em portas de hardware."),
    ("tabela", [["Evento do driver", "Quem consome", "Efeito visível"],
                ["Letra digitada", "login / shell", "bolinha no campo / caractere no console"],
                ["Backspace", "login / shell", "apaga o último caractere"],
                ["Enter", "login / shell", "tenta entrar / confirma a linha"],
                ["Esc", "kernel", "alterna o modo detalhado"],
                ["Ctrl+Alt+F2 / F1", "kernel", "abre o shell / volta ao gráfico"]]),
  ]),
 ],
 ["Por que o driver precisa lembrar o estado de Shift, Ctrl e Alt?",
  "Descreva o caminho de um aperto de tecla até virar bolinha no login.",
  "O que diferencia um evento de tecla de um byte cru?"]),

("Driver de mouse: pacotes que viram cursor",
 "O mouse fala em pacotinhos de três bytes. O driver monta esses pacotes, move o cursor e transforma cliques em intenções.",
 [
  ("Três bytes de cada vez", [
    ("p", "Cada pacote do mouse PS/2 traz o estado dos botões e os deslocamentos horizontal e vertical desde o último pacote, com sinais codificados em bits do primeiro byte. O driver acumula esses deslocamentos na posição do cursor, prende o cursor dentro da tela e detecta transições de botão: apertou agora, soltou agora, continua apertado arrastando."),
    ("p", "Detalhe que separa brinquedo de sistema: cliques rápidos não podem se perder durante um redesenho demorado. O 4UOS enfileira eventos de clique para processá-los na ordem, mesmo que o quadro seguinte demore. Quem usa nem percebe; quem estuda aprende que entrada e desenho têm ritmos próprios e precisam de uma fila entre eles."),
    ("tela", "07-menu-lancador.png", "O cursor sobre o lançador: posição, clique e menu nascem do driver de mouse."),
  ]),
 ],
 ["O que cada um dos três bytes do pacote do mouse carrega?",
  "Por que enfileirar cliques em vez de tratá-los na hora?",
  "Como o driver sabe que um arrasto começou?"]),

("Driver de relógio e a serial de diagnóstico",
 "Dois serviços discretos sustentam a experiência: saber as horas e poder contar, por fora da tela, o que está acontecendo.",
 [
  ("Hora certa na barra e na janela", [
    ("p", "O driver de relógio lê o RTC com conferência de estabilidade, converte os valores para data e hora legíveis e entrega o resultado ao ambiente gráfico. A barra de tarefas mostra hora e data; a janela do relógio mostra também os segundos e a data por extenso em português. Atualizar uma vez por segundo, sem redesenhar o mundo inteiro, é o tipo de economia que mantém a interface leve."),
  ]),
  ("A serial: o diário que não aparece na tela", [
    ("p", "Durante o desenvolvimento, o kernel escreve mensagens numa porta serial virtual que o emulador registra em arquivo: kernel carregado, serviços encerrados, login pronto, área de trabalho pronta. Esse diário invisível para o usuário é ouro para quem desenvolve e para quem estuda: ele prova a ordem dos acontecimentos mesmo quando a tela ainda não pode falar."),
    ("nota", "Todo sistema sério tem um canal de diagnóstico fora da tela. Quando a tela é o problema, é esse canal que conta a história."),
  ]),
 ],
 ["Por que conferir a estabilidade ao ler o RTC?",
  "Para que serve um canal de diagnóstico fora da tela?",
  "Como atualizar o relógio a cada segundo sem redesenhar tudo?"]),
]))

# ============================ PARTE V ============================
PARTES.append(("Parte V — O ambiente gráfico: onde o sistema ganha rosto",
 "Login, área de trabalho, janelas e relógio: esta parte mostra como desenho, entrada e estado se "
 "combinam para produzir a experiência que a pessoa vê e toca.",
[
("Desenhar sem piscar: backbuffer e composição",
 "Interface bonita não é sorte: é compor o quadro inteiro escondido e só então mostrar. Este capítulo explica a técnica e seus custos.",
 [
  ("O quadro nasce nos bastidores", [
    ("p", "Se o sistema desenhasse direto na tela, a pessoa veria cada etapa: fundo, depois janela, depois texto, com cintilação a cada quadro. Em vez disso, o 4UOS desenha tudo num quadro escondido na memória, o backbuffer, e copia o resultado pronto para o framebuffer de uma vez. O olho só enxerga quadros completos; por isso a interface parece sólida."),
    ("figura", "desenho", "Backbuffer: compor escondido, mostrar de uma vez."),
    ("p", "O preço é memória e cópia: um quadro de 1920 por 1080 ocupa cerca de oito megabytes, e copiá-lo a cada atualização consome tempo de processador. Em emulação sem aceleração, esse custo aparece como redesenho mais lento. Conhecer o preço é o que permite decidir onde economizar: redesenhar só o que mudou é a otimização clássica seguinte."),
  ]),
  ("A ordem de pintar é a ordem de existir", [
    ("p", "Compor um quadro é pintar em camadas: primeiro o papel de parede, depois os ícones, as janelas de trás para frente, a barra de tarefas e, por último, o cursor. Quem pinta depois fica por cima. Essa regra simples, chamada de ordem do pintor, resolve sobreposições sem nenhuma estrutura complicada — e explica por que a janela focada é sempre desenhada por último entre as janelas."),
  ]),
 ],
 ["Por que desenhar direto na tela cintila?",
  "Quanto ocupa um backbuffer de 1280 por 800? E um de 1920 por 1080?",
  "Explique a ordem do pintor com um exemplo de janela sobre a barra."]),

("A tela de login: familiaridade com arte própria",
 "O login do 4UOS tem o arranjo que qualquer pessoa reconhece, desenhado com identidade própria: fundo desfocado, avatar circular e campo de senha central.",
 [
  ("Anatomia da tela", [
    ("p", "Depois da abertura animada, um desvanecimento suave entrega a tela de login: fundo roxo desfocado com ondas, avatar circular com a logo, nome do usuário, campo de senha arredondado com seta, ligações de ajuda e ícones de acessibilidade, rede e energia no canto. Cada elemento é desenhado pelo motor do sistema a partir de arte e fontes próprias, sem copiar imagens de terceiros."),
    ("tela", "03-login.png", "A tela de login do 4UOS, com a senha de demonstração indicada para quem testa."),
    ("p", "A senha atual é de demonstração pública, mostrada na própria tela, porque o objetivo desta etapa é estudar o fluxo, não proteger segredo. Digitar mostra bolinhas, errar treme o campo e oferece dica, acertar abre a área de trabalho. A proteção de verdade, com resumo criptográfico e sal, é etapa planejada e declarada nas limitações."),
    ("tela", "04-login-senha.png", "Digitando a senha: bolinhas protegem o que foi escrito de olhares curiosos."),
  ]),
  ("Estados e transições", [
    ("p", "Por dentro, o login é uma máquina de estados: aguardando digitação, conferindo, erro, sucesso. Cada tecla e cada clique movem essa máquina, e o desenho apenas reflete o estado atual. Separar estado de desenho é a lição que atravessa todo o ambiente gráfico: primeiro decidir o que é verdade, depois pintar a verdade."),
  ]),
 ],
 ["Liste os elementos da tela de login e a função de cada um.",
  "Por que a senha de demonstração é mostrada na tela nesta etapa?",
  "Desenhe a máquina de estados do login."]),

("Área de trabalho e barra de tarefas",
 "Entrar no sistema é cair numa mesa organizada: papel de parede, ícones, barra inferior com lançador, programas e relógio.",
 [
  ("A mesa e sua borda", [
    ("p", "A área de trabalho combina papel de parede roxo com ondas, ícone do relógio e uma barra de tarefas translúcida no rodapé. Na barra moram o lançador com seu menu, o ícone do programa, o botão da janela aberta e o relógio com a data à direita. É o arranjo consagrado pelos ambientes de desktop, redesenhado com a identidade do projeto."),
    ("tela", "05-area-de-trabalho.png", "A área de trabalho com a janela do relógio aberta e a barra de tarefas."),
    ("p", "Translucidez, sombras e cantos arredondados não são enfeite gratuito: eles comunicam hierarquia. A barra flutua sobre o papel de parede, a janela flutua sobre a mesa, o menu flutua sobre tudo. Quem aprende a ler essas camadas entende a interface antes de ler qualquer manual."),
  ]),
 ],
 ["Quais informações a barra de tarefas mostra e por quê?",
  "Como sombra e translucidez comunicam hierarquia visual?",
  "O que acontece ao clicar no botão da janela aberta na barra?"]),

("Janelas: mover, focar, minimizar, fechar",
 "Uma janela é um retângulo com memória: posição, tamanho, estado e conteúdo. Gerenciar janelas é gerenciar esses retângulos com justiça.",
 [
  ("Anatomia e gestos", [
    ("p", "A janela do relógio tem barra de título que arrasta, botões de minimizar, maximizar e fechar, e conteúdo próprio. Arrastar é seguir o mouse guardando a distância entre o clique e o canto da janela; soltar fixa a nova posição. Minimizar esconde sem destruir; fechar destrói e pode reabrir pelo ícone, pela barra ou pelo menu do lançador."),
    ("figura", "janelas", "Anatomia de uma janela: título, botões e conteúdo."),
    ("tela", "06-janela-do-relogio.png", "O relógio analógico e digital, com data por extenso em português."),
  ]),
  ("Foco: quem recebe o teclado", [
    ("p", "Com várias janelas, só uma recebe as teclas: a focada. Clicar numa janela a traz para frente e lhe entrega o foco; a barra de tarefas reflete essa escolha. Hoje o 4UOS tem um programa, mas a estrutura já nasce pronta para vários: lista de janelas, ordem de desenho e foco são conceitos que não mudam quando o segundo programa chegar."),
  ]),
 ],
 ["Explique o arrasto de janela guardando a distância do clique.",
  "Qual é a diferença entre minimizar e fechar?",
  "Por que só uma janela recebe o teclado de cada vez?"]),

("O programa relógio e o shell de texto",
 "O relógio prova o ambiente gráfico; o shell prova que, por baixo da pintura, continua existindo uma máquina de texto esperando comandos futuros.",
 [
  ("Relógio: analógico, digital e data", [
    ("p", "A janela do relógio mostra ponteiros com movimento suave dos segundos, hora digital com segundos e data por extenso. Ela lê o RTC pelo driver, converte para texto em português e se redesenha no ritmo certo. É um programa pequeno com todas as obrigações de um grande: nascer, desenhar, reagir, atualizar e morrer sem deixar sujeira."),
  ]),
  ("Shell: Ctrl+Alt+F2 e o retorno", [
    ("p", "De qualquer tela gráfica, Ctrl+Alt+F2 abre o console de texto, que nesta etapa só pede usuário e senha; Ctrl+Alt+F1 volta ao gráfico exatamente como estava, com sessão e janelas preservadas. Essa alternância ensina uma ideia profunda: a tela é um recurso que o kernel empresta a quem está em primeiro plano, e trocar o dono não precisa destruir o trabalho de ninguém."),
    ("tela", "08-shell-texto.png", "O console de texto aberto com Ctrl+Alt+F2."),
    ("tela", "09-shell-logado.png", "Shell após o login de demonstração, aguardando as próximas etapas."),
  ]),
 ],
 ["Quais obrigações de um programa grande o relógio já cumpre?",
  "O que precisa ser preservado ao alternar entre gráfico e shell?",
  "Por que começar o shell só com login é uma boa etapa?"]),
]))

# ============================ PARTE VI ============================
PARTES.append(("Parte VI — Construir, replicar e testar",
 "Teoria sem bancada vira literatura. Esta parte transforma o leitor em construtor: compilar, gerar a ISO, "
 "testar e conhecer cada pasta e arquivo do projeto.",
[
("Compilando do zero, comando a comando",
 "Compilar é traduzir o código Rust para instruções que o processador entende, nos dois alvos que o projeto usa: UEFI para o bootloader e metal nu para o kernel.",
 [
  ("As ferramentas e seus papéis", [
    ("tabela", [["Ferramenta", "Papel na construção"],
                ["rustup / cargo", "instala o compilador Rust e constrói os módulos"],
                ["alvo x86_64-unknown-uefi", "gera o bootloader que o firmware executa"],
                ["alvo x86_64-unknown-none", "gera o kernel sem sistema por baixo"],
                ["mtools / dosfstools", "montam a imagem FAT da partição EFI"],
                ["xorriso", "empacota a ISO inicializável"],
                ["QEMU + OVMF", "emulam a máquina e o firmware para testar"]]),
    ("p", "Cada comando da construção tem um porquê, e o manual do projeto os explica um a um. A regra de estudo é simples: nunca rode um comando que você não saiba explicar em voz alta. Se um comando parecer mágica, pare e leia o capítulo correspondente — a mágica sempre se dissolve em etapas pequenas."),
    ("codigo", "fluxo de construção:\n  código Rust -> bootloader EFI + kernel ELF\n  -> imagem FAT da partição EFI -> ISO inicializável\n  -> QEMU/OVMF ou máquina virtual para testar"),
  ]),
  ("Erros de compilação são aulas", [
    ("p", "O compilador Rust é um professor severo e justo: ele aponta o arquivo, a linha e a regra quebrada. Em código de sistema, onde um ponteiro errado congela a máquina, essa severidade é proteção. Aprenda a ler a primeira mensagem de erro com calma; as seguintes costumam ser consequência dela."),
  ]),
 ],
 ["Qual é a diferença entre os dois alvos de compilação do projeto?",
  "Explique o fluxo de construção sem olhar o diagrama.",
  "Por que ler só o primeiro erro do compilador costuma bastar?"]),

("A ISO e os testes: provar antes de publicar",
 "Uma ISO inicializável é o sistema empacotado para nascer em qualquer máquina virtual. Testar é provar, com capturas e registros, que ele nasce mesmo.",
 [
  ("Do arquivo à máquina virtual", [
    ("p", "A ISO do 4UOS carrega a estrutura que o firmware reconhece para iniciar a partir de CD: a imagem da partição EFI embutida e o caminho padrão do bootloader. Anexada como CD numa máquina virtual UEFI, com Secure Boot desligado, ela acende a abertura, o login e a área de trabalho. O arquivo de soma SHA256 acompanha cada versão para conferir se o download chegou inteiro."),
    ("lista", ["Gerar a ISO com o script do projeto.",
               "Conferir a soma SHA256 do arquivo gerado.",
               "Criar máquina virtual UEFI e anexar a ISO como CD.",
               "Desligar o Secure Boot e iniciar.",
               "Entrar com a senha de demonstração e explorar."]),
  ]),
  ("Prova, não promessa", [
    ("p", "Cada versão do 4UOS nasce acompanhada de capturas reais e do registro serial do boot. Esse hábito — mostrar funcionando, não apenas afirmar — é parte do método do projeto e deste livro. Quem replica o sistema deve adotar o mesmo ritual: compilou, bootou, capturou, registrou. Só então publica."),
    ("nota", "Emulador não é hardware real: tempos, resoluções e comportamentos podem variar. Declarar onde foi testado é honestidade técnica, e o livro inteiro segue essa regra."),
  ]),
 ],
 ["Para que serve o arquivo SHA256 ao lado da ISO?",
  "Liste a sequência de teste de uma versão nova.",
  "Por que declarar o ambiente de teste importa?"]),

("Mapa do projeto: cada pasta, cada arquivo",
 "Conhecer o mapa é nunca se perder. Esta é a visão resumida; o inventário completo, arquivo a arquivo, vive no manual do projeto.",
 [
  ("As pastas e suas missões", [
    ("figura", "mapa", "Onde mora cada responsabilidade dentro do repositório."),
    ("tabela", [["Pasta", "Missão"],
                ["bootloader/", "acende a máquina e entrega ao kernel"],
                ["comum/", "o contrato BootInfo compartilhado"],
                ["kernel/", "o sistema: drivers, ambiente gráfico, shell"],
                ["scripts/", "compila, gera assets e a ISO, roda o emulador"],
                ["docs/", "manual, telas, etapas, entregas e este livro"],
                ["drivers/, shell/, userland/, tests/, assets/", "reservadas para as próximas etapas"]]),
    ("p", "Dentro do kernel, os drivers moram em kernel/src/drivers e o ambiente em kernel/src/shell, espelhando as camadas do capítulo inicial. Arquivos gerados — imagens cruas, máscaras de texto, atlas de fontes — são produzidos por script a partir da arte e das fontes, e o mapa completo diz, de cada arquivo, se ele pode ser editado à mão ou deve ser regenerado."),
  ]),
 ],
 ["Onde você mexeria para mudar a cor da barra de tarefas? E o ritmo da animação?",
  "Por que arquivos gerados não devem ser editados à mão?",
  "O que as pastas reservadas dizem sobre o futuro do projeto?"]),
]))

# ============================ PARTE VII ============================
PARTES.append(("Parte VII — Evoluir: limites honestos e o seu próprio sistema",
 "Um livro de aprendizagem termina onde começa a autonomia do aluno: conhecendo os limites do que estudou "
 "e o caminho para construir o seu.",
[
("Limitações, escopo e requisitos",
 "Dizer o que o sistema não faz é tão importante quanto mostrar o que faz. Este capítulo é o contrato de honestidade do 4UOS.",
 [
  ("O que ele faz hoje", [
    ("lista", ["Inicia por UEFI com bootloader próprio e animação sem piscar.",
               "Mostra login com senha de demonstração e área de trabalho estilo desktop.",
               "Abre o relógio em janela arrastável, com mouse e teclado PS/2.",
               "Alterna entre gráfico e shell de texto preservando a sessão.",
               "Expõe modo detalhado com mensagens reais do boot e do kernel."]),
  ]),
  ("O que ele não foi projetado para fazer", [
    ("p", "O 4UOS não é um sistema para uso diário, não roda programas de outros sistemas, não acessa rede nem disco além da imagem de boot, não protege segredos com a senha de demonstração e não promete funcionar em qualquer hardware real. Esses não-objetivos — os requisitos inversos — protegem o projeto de virar uma promessa vazia e protegem o aluno de esperar o que nunca foi prometido."),
    ("tabela", [["Tipo de requisito", "Exemplo no 4UOS"],
                ["Funcional", "Esc alterna o modo detalhado durante a abertura"],
                ["Não funcional", "tudo em Rust no_std, com unsafe mínimo e justificado"],
                ["Inverso (não-objetivo)", "não executar programas de outros sistemas"],
                ["De negócio/aprendizagem", "aprender construindo, sem vender produto"]]),
  ]),
 ],
 ["Escreva três requisitos inversos para um sistema que você inventar.",
  "Por que declarar limitações aumenta, e não diminui, a confiança no projeto?",
  "Classifique: “o login deve responder em menos de um segundo” é que tipo de requisito?"]),

("Os próximos degraus",
 "Do ambiente gráfico aos processos isolados, o caminho de evolução é conhecido e pode ser percorrido um degrau de cada vez.",
 [
  ("A escada", [
    ("lista", ["Interrupções: o hardware avisa, o kernel para de perguntar sem parar.",
               "Gerenciador de memória: distribuir páginas com dono e proteção.",
               "Processos: programas isolados, com chamadas de sistema formais.",
               "Senha de verdade: resumo com sal e verificação segura.",
               "Armazenamento: ler e gravar arquivos além da imagem de boot.",
               "Mais programas: editor, arquivos, configurações."]),
    ("p", "Cada degrau reaproveita o anterior e pode ser estudado como um capítulo novo desta bíblia. A ordem importa: interrupções antes de processos, memória antes de isolamento, isolamento antes de abrir a porta para programas de terceiros. Pular degraus em sistemas operacionais cobra juros em depuração."),
  ]),
 ],
 ["Por que interrupções vêm antes de processos na escada?",
  "Qual degrau você atacaria primeiro e por quê?",
  "O que muda no relógio quando ele virar um processo separado?"]),

("Criando o seu próprio sistema",
 "Você chegou até aqui: conhece o boot, o kernel, os drivers e o rosto gráfico. Agora o projeto é seu.",
 [
  ("Um roteiro de partida", [
    ("lista", ["1. Faça o 4UOS bootar e explore cada tela com o modo detalhado aberto.",
               "2. Leia o código na ordem do guia: comum, bootloader, kernel, drivers, shell.",
               "3. Mude uma coisa pequena e visível: uma cor, um texto, um ritmo.",
               "4. Quebre de propósito e conserte usando a serial e o modo detalhado.",
               "5. Escolha um degrau da escada e implemente a menor versão dele.",
               "6. Documente como este livro: telas, limites e o porquê de cada decisão."]),
    ("p", "Sistemas operacionais não nascem grandes; nascem honestos e crescem por degraus provados. Se este livro cumpriu seu papel, você não apenas sabe como o 4UOS funciona: sabe fazer perguntas melhores sobre qualquer sistema, e tem nas mãos o mapa para construir o seu. Conhecimento em ação — agora, nas suas mãos."),
  ]),
 ],
 ["Qual será a sua primeira mudança pequena e visível?",
  "Escreva o plano do seu primeiro degrau em cinco linhas.",
  "O que você documentaria primeiro no seu sistema?"]),
]))

GLOSSARIO = [
 ("Backbuffer", "Quadro desenhado escondido na memória antes de aparecer na tela."),
 ("BootInfo", "Estrutura com tela, animação, memória e hora entregue do bootloader ao kernel."),
 ("Bootloader", "Primeiro programa do sistema; prepara a máquina e carrega o kernel."),
 ("Driver", "Tradutor oficial entre o kernel e uma peça de hardware."),
 ("ELF", "Formato de arquivo executável com mapa de segmentos para montar na memória."),
 ("ExitBootServices", "Encerramento dos serviços do firmware; ponto sem retorno do boot."),
 ("Firmware", "Programa gravado na placa que acorda a máquina e entrega ao sistema."),
 ("Framebuffer", "Região de memória cujos números são os pixels da tela."),
 ("GOP", "Protocolo gráfico do UEFI que revela endereço e formato da tela."),
 ("Kernel", "Núcleo do sistema; dono da memória, do tempo e da entrada."),
 ("no_std", "Rust sem biblioteca padrão, para ambientes sem sistema por baixo."),
 ("Página", "Bloco de 4 KiB, unidade básica de organização da memória."),
 ("PS/2", "Canal clássico de teclado e mouse, por portas 0x60 e 0x64."),
 ("RTC", "Relógio de hardware com pilha que guarda data e hora."),
 ("Shell", "Console de texto para conversar com o sistema por comandos."),
 ("TSC", "Contador de ciclos do processador, usado para medir durações."),
 ("UEFI", "Especificação do contrato entre firmware e sistema operacional."),
 ("unsafe", "Trecho de Rust em que o programador assume garantias que o compilador não confere."),
]

COMANDOS = [
 ["Objetivo", "Caminho no projeto"],
 ["Compilar e gerar a ISO", "scripts/gerar-iso.sh (explicado no manual, capítulo 03)"],
 ["Rodar no emulador", "scripts/run-qemu.sh"],
 ["Regenerar imagens e fontes", "scripts/gerar-assets.py"],
 ["Montar a imagem da partição EFI", "scripts/build-image.sh"],
 ["Ler o manual completo", "docs/manual/README.md"],
 ["Ver todas as telas", "docs/telas/README.md"],
 ["Inventário de pastas e arquivos", "docs/manual/09-mapa-do-projeto.md"],
]

REFERENCIAS = [
 "Especificação UEFI — documento público que define o contrato entre firmware e sistema (uefi.org).",
 "Documentação oficial da linguagem Rust e dos alvos x86_64-unknown-uefi e x86_64-unknown-none (doc.rust-lang.org).",
 "Documentação do QEMU e do firmware aberto OVMF/TianoCore, usados na bancada de testes.",
 "Código-fonte e manual do próprio 4UOS, publicados sob licença BSD de duas cláusulas.",
 "Nomes de terceiros aparecem apenas de forma nominativa, para identificar tecnologias; nenhum logotipo, arte ou texto de terceiros é reproduzido neste livro.",
]
