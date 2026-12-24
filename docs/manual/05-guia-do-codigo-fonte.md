# 05 — Guia do código-fonte

*Anterior: [04 — Arquitetura a fundo](04-arquitetura-a-fundo.md) · Próximo:
[06 — Glossário](06-glossario.md)*

O código do 4UOS foi escrito para ser lido: comentários didáticos em
português no próprio código-fonte, explicando o que está sendo feito e por
quê. Este capítulo é o mapa para essa leitura — onde cada peça mora, em
que ordem ler sendo leigo, o que cada módulo e função importante faz, e os
**conjuntos de comandos que só fazem sentido juntos** (sequências em que a
ordem e a companhia importam tanto quanto cada comando sozinho).

## Mapa de pastas e arquivos

O inventário completo — **cada pasta e cada arquivo do projeto, sem
exceção**, com tipo, origem e se pode editar à mão — está no
[capítulo 09 — Mapa do projeto](09-mapa-do-projeto.md). Cada pasta
principal também tem um `README.md` próprio explicando a pasta e
listando seus arquivos. Aqui embaixo fica o mapa resumido, focado no
código, para orientar a leitura.

```text
4uos/
├── README.md                  apresentação e estado do projeto
├── LICENSE                    BSD 2-Clause
├── CHANGELOG.md               o que mudou em cada versão
├── rust-toolchain.toml        versão do Rust e alvos, fixados
├── comum/                     o contrato entre bootloader e kernel
│   ├── Cargo.toml
│   └── src/lib.rs             BootInfo, EstadoAnimacao, RegiaoMemoria, HoraBoot
├── bootloader/                o primeiro código nosso que roda (UEFI)
│   ├── Cargo.toml             sem dependências além da crate comum
│   ├── src/main.rs            tudo do bootloader, num arquivo só
│   └── assets/                animação, textos e dimensões (gerados por script)
├── kernel/                    o coração do sistema (bare-metal)
│   ├── Cargo.toml
│   ├── linker.ld              onde cada pedaço do kernel mora na memória
│   ├── .cargo/config.toml     manda usar o linker.ld ao compilar
│   ├── assets/                fontes, avatar e cursor (gerados por script)
│   └── src/
│       ├── main.rs            o maestro: modos, laço principal, modo detalhado
│       ├── animacao.rs        continua os 60 frames sem piscar
│       ├── tempo.rs           TSC + CPUID: ritmo sem firmware
│       ├── drivers/
│       │   ├── mod.rs         Entrada unificada (teclado + mouse, uma sondagem)
│       │   ├── tela.rs        framebuffer + motor de desenho + fontes
│       │   ├── teclado.rs     PS/2: scancodes viram teclas
│       │   ├── mouse.rs       PS/2: acordar o mouse, pacotes, cursor
│       │   ├── relogio.rs     RTC: data/hora do chip, BCD, dia da semana
│       │   └── serial.rs      COM1: diário de bordo invisível
│       └── shell/
│           ├── mod.rs         senha de demonstração, Linha, Retangulo, ícones
│           ├── login.rs       tela de login e conferência da senha
│           ├── desktop.rs     área de trabalho, barra, menu, janela do relógio
│           └── console.rs     Shell de texto (Ctrl+Alt+F2), só login
├── scripts/
│   ├── gerar-assets.py        arte e fontes viram pixels crus embutíveis
│   ├── build-image.sh         compila tudo e gera build/4uos.img (FAT/EFI)
│   ├── gerar-iso.sh           gera a ISO da release + SHA256
│   └── run-qemu.sh            roda no QEMU sem janela e captura a tela
├── docs/
│   ├── como-testar.md         baixar a ISO e rodar numa VM, passo a passo
│   ├── manual/                este manual
│   ├── etapas/                ideia, pesquisa, requisitos, projetos, planejamento
│   ├── conceito/              a imagem conceitual aprovada das quatro telas
│   └── entregas/              o que cada versão entregou, com telas reais
├── assets/  drivers/  shell/  userland/  tests/
│                              pastas reservadas (só .gitkeep por enquanto):
│                              os drivers e o shell de verdade vivem hoje
│                              dentro de kernel/src/; userland e tests
│                              nascem nas entregas de processos e testes
└── build/                     artefatos gerados (imagem, ISOs) — não versionado
```

Dois avisos de leitura: as pastas `drivers/`, `shell/`, `userland/`,
`tests/` e `assets/` da raiz estão **vazias de propósito** — são o lugar
reservado no projeto físico para quando essas peças virarem pacotes
próprios; hoje drivers e shell são módulos dentro do kernel. E os arquivos
de `bootloader/assets/` e `kernel/assets/` são **gerados** pelo
`scripts/gerar-assets.py` — não se editam à mão; os `.rs` de lá dizem isso
na primeira linha.

## Ordem de leitura recomendada para leigo

Não comece pelo maior arquivo. Esta ordem vai do contrato para as pontas,
sempre com o capítulo [04](04-arquitetura-a-fundo.md) do lado:

1. **`comum/src/lib.rs`** (curto) — o contrato BootInfo. Entender o
   envelope antes de ver quem o monta e quem o abre.
2. **`bootloader/src/main.rs`, só o comentário do topo e o `efi_main` no
   fim** — o passo a passo do boot em português, depois a sequência real:
   watchdog, GOP, carregar o kernel, animar, entregar. As estruturas de
   tipos do UEFI no começo podem ser lidas por cima na primeira passada.
3. **`kernel/src/main.rs`** — o maestro: os modos, o laço principal e
   como teclas, mouse e desenho se encontram. É o índice vivo do kernel.
4. **`kernel/src/animacao.rs`** — curto e satisfatório: decodificar em
   silêncio e continuar sem piscar.
5. **`kernel/src/drivers/teclado.rs` e `mouse.rs`** — hardware de verdade
   com portas e códigos, bem comentado.
6. **`kernel/src/drivers/relogio.rs` e `tempo.rs`** — os dois relógios.
7. **`kernel/src/shell/login.rs`, `console.rs` e `desktop.rs`** — as
   telas que você usa, do estado ao desenho.
8. **`kernel/src/drivers/tela.rs`** — o maior módulo: motor de desenho,
   SDF, fontes e matemática mínima. Leia por seções (quadro reserva,
   formas, papel de parede, fontes), sem pressa.
9. **`scripts/`** — os quatro scripts, na ordem do capítulo
   [03](03-como-criar-a-iso-e-testar.md): assets, imagem, ISO, QEMU.
10. **`kernel/linker.ld` e os `Cargo.toml`** — os arquivos de configuração
    que amarram tudo: endereços, alvos, perfis.

Dica: cada arquivo começa com um comentário `//!` que explica o módulo
inteiro em português claro. Lendo só esses cabeçalhos, na ordem acima,
você já tem o sistema inteiro na cabeça; o resto é detalhe que se consulta
quando a curiosidade apertar.

## O que cada módulo e função importante faz

### `comum/src/lib.rs` — o contrato

Define `BootInfo`, `EstadoAnimacao`, `RegiaoMemoria` e `HoraBoot`, todos
`repr(C)`, mais as constantes `ASSINATURA`, `VERSAO`, `MEMORIA_LIVRE` e
`MEMORIA_PRESERVAR`. Não tem função nenhuma: é só o acordo escrito. Existe
como crate separada porque bootloader e kernel são compilados separados,
para alvos diferentes — o acordo mora num lugar só, e quem mudar um lado
sem o outro é barrado pelo compilador.

### `bootloader/src/main.rs` — o mensageiro

Um arquivo só, em camadas comentadas:

- **Tipos mínimos do UEFI** (`SystemTable`, `BootServices`, `GraphicsOutput`,
  `SimpleTextInput`, `LoadedImage`, `SimpleFileSystem`, `RuntimeServices`):
  só os campos que usamos, com os deslocamentos da especificação. Sem a
  crate `uefi`, de propósito: falar direto com o firmware ensina o que ele
  entrega.
- `log_serial` — escreve na COM1 do jeito mais cru, para diagnóstico desde
  o primeiro instante.
- `reservar_paginas` — pede páginas de memória ao firmware, em qualquer
  endereço ou num endereço exato, registrando o erro na serial se falhar.
- `ler_arquivo_kernel` — o caminho LoadedImage → SimpleFileSystem → abrir
  `EFI\BOOT\KERNEL.ELF` → tamanho → ler inteiro.
- `carregar_kernel_elf` — interpreta o ELF e copia cada segmento `PT_LOAD`
  para o endereço físico pedido, zerando o BSS. Devolve o endereço de
  entrada.
- `ler_hora` — a hora do RTC pelo serviço de runtime, para o BootInfo.
- `mapa_e_sair_dos_boot_services` — o laço GetMemoryMap → traduzir →
  ExitBootServices com a chave, até 8 tentativas.
- `Tela` do bootloader (`escrever`, `preencher`, `frame_da_logo`,
  `texto`/`texto_em`) — desenho seguro por cima do framebuffer: o único
  `unsafe` é a escrita do pixel; o resto é conta. `frame_da_logo` escala
  com amostragem bilinear misturando cores da paleta.
- `desenhar_tela_inicial` e `desenhar_detalhado` — compõem a abertura e a
  vista do Esc, idênticas ao conceito.
- `esc_pressionado`, `esperar_com_esc`, `aguardar_esc_para_voltar` — vigiar
  o Esc em fatias de 5 ms sem parar a animação, com drenagem de 300 ms ao
  trocar de vista.
- `decodificar_proximo_frame` — o decodificador delta+RLE da animação.
- `efi_main` — a sequência completa do boot, do watchdog ao salto para o
  kernel com pilha nova e BootInfo em `rdi`.
- `panico` — se algo der muito errado, dorme o processador com `hlt` em
  vez de voltar ao firmware sem querer.

### `kernel/src/main.rs` — o maestro

- `_start` — confere assinatura e versão do BootInfo, monta a tela sem
  apagar nada, acorda o mouse, retoma a animação, guarda o fundo da
  abertura e entra no laço principal.
- **Laço principal** — sonda a entrada, trata Ctrl+Alt+F1/F2 antes de
  qualquer modo, entrega as demais teclas ao modo atual, trata clique e
  arrasto, e desenha conforme o modo (animação com ritmo e contagem para
  o login; login com cursor piscante e tremor; desktop com segundo do RTC
  e redesenho 4×/s da janela; console com cursor piscante), esperando 8 ms
  por volta nos modos parados.
- `tentar_login` — senha certa: prepara o fundo do desktop, abre a janela
  do relógio, fade e registro na serial; errada: agenda tremor e mensagem.
- `clicar_desktop` — a prioridade dos cliques (menu, lançador, programas,
  botão da janela, janela) e o início do arrasto pela barra de título,
  com registro das coordenadas na serial.
- `preparar_fundo_login` / `preparar_fundo_desktop` — compõem e guardam o
  papel de parede desfocado ou nítido.
- `fade` — apresenta a cena composta com brilho crescente em 450 ms.
- `desenhar_fundo_abertura` — fundo preto e textos do conceito, na
  geometria herdada do BootInfo.
- `memoria_mib` e `desenhar_detalhado` — somam o mapa de memória e compõem
  o modo detalhado do kernel com dados reais.
- `parar` e `panico` — `hlt` para sempre; o pânico registra na serial
  antes.

### `kernel/src/animacao.rs` — a continuidade

- `Animacao::retomar` — decodifica em silêncio até o frame da entrega.
- `decodificar` — o mesmo delta+RLE do bootloader, espelhado.
- `desenhar_proximo` — avança, decodifica, desenha no quadro reserva e
  devolve a duração original do frame.
- `reiniciar_ciclo` / `avancar` — zerar o buffer e voltar ao frame zero no
  fim dos 60, porque o primeiro frame é delta contra tela preta.

### `kernel/src/tempo.rs` — ritmo sem firmware

- `ler_tsc` — a instrução `rdtsc`, montando o contador de 64 bits.
- `cpuid` — pergunta folhas ao processador, guardando e restaurando o
  registrador `rbx` que o Rust reserva.
- `ciclos_por_ms` — descobre a frequência (CPUID `0x15`, depois `0x16`,
  depois o chute de 2 GHz) uma vez e guarda.
- `agora_ms` e `esperar` — relógio monotônico e espera com `pause`.

### `kernel/src/drivers/` — os tradutores

- **`mod.rs` — `Entrada`**: `sondar` esvazia a fila do controlador PS/2
  uma vez, separando bytes de teclado e mouse pelo bit 5 do estado e
  entregando teclas traduzidas por *callback*; `consumir_clique` e
  `consumir_soltou` entregam o clique e a soltura guardados, uma vez cada
  — o que salva o clique rápido durante redesenho longo.
- **`tela.rs` — `Tela` e `Cor`**: `do_boot_info` monta a tela herdada sem
  apagar nada; `escrever`/`misturar_pixel` mexem só no quadro reserva;
  `preencher`, `salvar_fundo`, `restaurar_fundo`, `apresentar` e
  `apresentar_brilho` são o ciclo compor→apresentar; `retangulo`,
  `retangulo_arredondado`, `sombra`, `circulo`, `anel`, `linha` e `arco`
  são as formas suaves por SDF; `papel_de_parede` calcula gradiente,
  brilho e ondas (com véu no modo desfocado); `frame_da_logo`,
  `texto_mascara`, `avatar` e `cursor` desenham os assets embutidos.
  Abaixo, as sete `Fonte` proporcionais (`largura`, `desenhar`,
  `desenhar_centralizado`, `desenhar_direita`), o atalho
  `escrever_texto`/`largura_texto` do modo detalhado e a matemática
  mínima (`absoluto`, `limitar01`, `raiz_quadrada`, `seno`, `cosseno`,
  `atan2_graus`).
- **`teclado.rs`**: `ler_porta`/`escrever_porta` são as instruções `in`/`out`
  de porta de E/S, usadas por todos os drivers; `aguardar_escrita` e
  `aguardar_dado` esperam o controlador com limite, para nunca travar;
  `Teclado::processar` traduz scancode em `Tecla`, mantendo Shift, Ctrl,
  Alt, Caps e o prefixo estendido.
- **`mouse.rs`**: `inicializar` é a sequência de acordar o mouse;
  `comando_controlador`, `escrever_dado` e `comando_mouse` são os três
  jeitos de falar com o controlador e com o mouse; `Mouse::processar`
  monta os pacotes de 3 bytes, realinha se dessincronizar, aplica os
  deslocamentos de 9 bits com o Y invertido e limita às bordas.
- **`relogio.rs`**: `ler_registro` e `bcd` são o acesso cru ao RTC;
  `agora` espera a atualização interna terminar e converte conforme o
  formato declarado no registro B; `dia_da_semana` (Sakamoto),
  `nome_dia_semana` e `nome_mes` dão a data por extenso.
- **`serial.rs`**: `inicializar` configura a COM1 uma vez (115200 8N1) e
  `registrar` escreve uma linha esperando o transmissor esvaziar a cada
  byte.

### `kernel/src/shell/` — os dois rostos

- **`mod.rs`**: `SENHA_DEMONSTRACAO` e `NOME_USUARIO`; `Linha`, o texto
  pequeno montado na pilha sem alocador (o kernel ainda não tem
  gerenciador de memória para pedir `String`); `Retangulo` com `contem`,
  para desenho e teste de clique usarem a mesma geometria; e os ícones
  desenhados com formas suaves (`icone_relogio`, `icone_rede`,
  `icone_energia`, `icone_acessibilidade`, `icone_grade`) — arte própria,
  sem copiar ícone de ninguém.
- **`login.rs`**: `Login` guarda a senha digitada e os prazos de erro e
  tremor; `digitar`, `apagar` e `tentar_entrar` (compara e limpa sempre);
  `campo_senha` e `botao_entrar` expõem a geometria; `desenhar` compõe a
  tela inteira sobre o fundo desfocado guardado.
- **`desktop.rs`**: `JanelaRelogio` (abrir, alternar maximizar guardando a
  geometria, barra de título e botões como retângulos) e `Desktop` (janela,
  menu, arrasto); as funções de geometria da barra (`botao_lancador`,
  `botao_programa_relogio`, `botao_janela_relogio`,
  `icone_desktop_relogio`, `menu_lancador`, `item_menu_relogio`);
  `desenhar` compõe ícone, janela, menu e barra; `desenhar_menu` e
  `desenhar_janela_relogio` compõem o menu e a janela com os ponteiros
  calculados da hora mais a fração do segundo.
- **`console.rs`**: `Console` é a máquina de estados usuário → senha →
  logado (`digitar`, `apagar`, `confirmar`); `desenhar` compõe o Shell de
  texto com cursor piscante e asteriscos na senha.

### Configuração e scripts

- **`kernel/linker.ld`** — coloca o kernel a partir de 64 MiB, com
  `.text` (código), `.rodata` (leitura: textos e assets), `.data`
  (mutáveis com valor inicial) e `.bss` (mutáveis zerados), cada um numa
  página nova; declara `_start` como entrada. Os segmentos `PT_LOAD` que
  o bootloader copia nascem daqui.
- **`kernel/.cargo/config.toml`** — manda o Cargo ligar com o `linker.ld`
  e sem relocação (`relocation-model=static`): o bootloader copia e salta,
  sem interpretador dinâmico. É por isso que o kernel se compila de dentro
  da pasta `kernel/`.
- **`Cargo.toml` de cada pacote** — nome, versão, edição do Rust, licença
  e o perfil de release (`panic = "abort"`, otimização para tamanho). O
  bootloader declara não ter dependências além da `comum`, de propósito.
- **`scripts/`** — explicados um a um no capítulo
  [03](03-como-criar-a-iso-e-testar.md).

## Conjuntos de comandos que só fazem sentido juntos

Algumas sequências do sistema são como frases: cada comando sozinho é
quase nada, e trocar a ordem quebra o sentido. Estas são as principais —
vale lê-las no código, nesta companhia:

### 1. Sair dos boot services (bootloader, `mapa_e_sair_dos_boot_services`)

```text
GetMemoryMap → traduzir descritores → ExitBootServices(chave)
      ↑________________ se a chave envelheceu ________________|
```

Ler o mapa sem sair com a chave dele não adianta; sair sem ler o mapa é
proibido pela especificação; e traduzir no meio pode alocar memória e
envelhecer a chave — por isso o laço repete a frase inteira até o firmware
aceitar. Depois que aceita, **nenhuma** função de boot service pode ser
chamada: é por isso que o BootInfo é escrito depois da saída e o salto
para o kernel é a última coisa do bootloader.

### 2. Carregar o kernel da partição (bootloader, `ler_arquivo_kernel` + `carregar_kernel_elf`)

```text
LoadedImage → device_handle → SimpleFileSystem → OpenVolume
→ Open(EFI\BOOT\KERNEL.ELF) → GetInfo (tamanho) → reservar páginas → Read
→ conferir assinatura ELF → para cada PT_LOAD: reservar no endereço
  pedido → copiar bytes → zerar o resto (BSS)
```

Cada passo depende do anterior: sem o LoadedImage não se sabe a partição;
sem o tamanho não se reserva a memória da leitura; sem reservar as páginas
do segmento no endereço exato, copiar por cima poderia atropelar o
firmware. A ordem também importa no `efi_main`: carregar o kernel **antes**
de acender a abertura, para uma falha aqui não piscar a tela.

### 3. A entrega sem piscar (bootloader `efi_main` + kernel `Animacao::retomar`)

```text
bootloader: desenha 24 frames → monta BootInfo com frame_atual e geometria
→ ExitBootServices → troca a pilha → BootInfo em rdi → call _start
kernel: confere assinatura/versão → monta a tela sem apagar
→ decodifica em silêncio até frame_atual → desenha o frame seguinte
```

Nenhuma peça sozinha evita o piscar: é o frame_atual viajando no contrato,
a tela herdada sem ser apagada, a decodificação silenciosa reconstruindo o
buffer do delta e o mesmo algoritmo de escala nos dois lados que, juntos,
fazem a animação parecer uma só.

### 4. Acordar o mouse PS/2 (kernel, `drivers/mouse.rs::inicializar`)

```text
0xAD (desliga teclado) → 0xA7 (desliga mouse) → esvaziar a fila
→ 0x20 (ler config) → ajustar bits → 0x60 (gravar config)
→ 0xA8 (liga mouse) → 0xD4+0xF6 (padrões) → 0xD4+0xF4 (enviar relatórios)
→ 0xAE (liga teclado)
```

Configurar com as portas ligadas faria bytes de movimento se misturarem
aos comandos; mandar comando ao mouse sem o prefixo `0xD4` falaria com o
teclado; e cada comando ao mouse espera o OK (`0xFA`) antes do próximo.
Antes de cada escrita, `aguardar_escrita` espera o controlador aceitar —
escrever com ele ocupado perde o byte.

### 5. Sondar a entrada sem perder clique (kernel, `drivers/mod.rs::sondar`)

```text
ler estado (0x64) → tem dado? → ler byte (0x60)
→ bit 5 decide: mouse processa pacote / teclado traduz tecla
→ apertou? guarda clique pendente · soltou? guarda soltura pendente
laço principal: consumir_clique() / consumir_soltou() uma vez cada
```

Ler o byte sem olhar o estado pegaria lixo; não separar pelo bit 5
misturaria mouse e teclado; e sem guardar o clique pendente, apertar e
soltar durante um redesenho longo chegariam juntos e o clique sumiria. O
conjunto é: estado, byte, dono, fila.

### 6. Ler o RTC sem rasgar (kernel, `drivers/relogio.rs::agora`)

```text
esperar bit 7 do registro 0x0A desligar (atualização interna)
→ ler segundo, minuto, hora, dia, mês, ano (registros 0x00–0x09)
→ ler registro 0x0B (formato: 24h/12h, BCD/binário)
→ converter BCD e ajustar PM conforme o formato declarado
```

Ler os registros sem esperar a atualização mistura valor velho e novo;
converter sem ler o registro B presume um formato que o chip pode não
estar usando. Esperar, ler, conferir o formato e só então converter é a
frase completa.

### 7. Decodificar um frame delta (bootloader e kernel, `decodificar`)

```text
ler tamanho comprimido (u32) → repetir até o fim do frame:
  token 0x00 + contagem u16 → pular N pixels (iguais ao anterior)
  token N (1–255) → XOR dos próximos N bytes no buffer
```

O token só tem sentido com o que vem depois dele, e o XOR só tem sentido
sobre o buffer do frame anterior — por isso recomeçar o ciclo exige zerar
o buffer antes do primeiro frame, e retomar no meio exige decodificar
todos os anteriores em silêncio (conjunto 3).

### 8. Compor e apresentar uma cena (kernel, `drivers/tela.rs` + `main.rs`)

```text
restaurar_fundo() → desenhar a cena no quadro reserva
→ cursor(x, y) por cima → apresentar() copia tudo ao framebuffer
(fade: apresentar_brilho(brilho crescente) até apresentar())
```

Desenhar direto no framebuffer mostraria a cena pela metade; apresentar
antes do cursor deixaria o cursor um quadro atrasado; e o fade só é suave
porque a cena já está composta e só o brilho muda a cada apresentação. O
fundo guardado (`salvar_fundo` ao trocar de tela) é a outra metade do
conjunto: sem ele, cada movimento do mouse recalcularia o papel de parede
inteiro.

### 9. Arrastar a janela (kernel, `main.rs` + `shell/desktop.rs`)

```text
clique na barra de título (e não maximizada)
→ guardar distância cursor↔canto da janela (arrasto = Some)
→ a cada volta do laço, botão segurado: janela = cursor − distância,
  limitada às bordas → soltou: arrasto = None
```

Sem guardar a distância, a janela pularia para o cursor no primeiro
movimento; sem limitar às bordas, ela sumiria da tela ou entraria atrás da
barra; sem encerrar na soltura (que chega pela fila do conjunto 5), ela
continuaria grudada no mouse. Clique, distância, movimento limitado,
soltura: a frase do arrasto.

### 10. Alternar para o Shell e voltar (kernel, `main.rs`)

```text
Ctrl+Alt+F2 (só no login/desktop) → guardar de onde veio (Volta)
→ modo = Console(volta)
Ctrl+Alt+F1 → preparar o fundo da tela de origem → modo = origem
```

Guardar a origem é o que permite voltar para a tela certa; preparar o
fundo antes de voltar é o que faz a primeira cena redesenhada sair sobre o
papel de parede certo; e nada do estado (senha digitada, janela, login do
Shell) é apagado no caminho — a preservação da sessão é a ausência de
limpeza, de propósito.

### 11. Descobrir o ritmo do TSC (kernel, `tempo.rs::ciclos_por_ms`)

```text
CPUID folha máxima → se ≥ 0x15: razão + cristal → frequência exata
→ senão, se ≥ 0x16: MHz base → ciclos/ms → senão: 2 GHz típico de VM
→ guardar o valor para nunca perguntar de novo
```

Perguntar uma folha que o processador não tem devolve lixo, por isso a
folha máxima vem primeiro; e guardar o resultado importa porque
`agora_ms()` é chamado o tempo todo pelo laço principal.

---

*Anterior: [04 — Arquitetura a fundo](04-arquitetura-a-fundo.md) · Próximo:
[06 — Glossário](06-glossario.md) — todos os termos técnicos em português
claro.*
