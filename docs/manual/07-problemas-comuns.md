# 07 — Problemas comuns

*Anterior: [06 — Glossário](06-glossario.md) · Voltar ao
[índice do manual](README.md)*

O pronto-socorro do 4UOS: sintoma, causa provável e conserto, do mais
comum ao mais raro. A maioria dos problemas de primeira vez é configuração
da máquina virtual — o sistema em si é pequeno e previsível. Se nada aqui
resolver, o log da serial (último item) diz em que etapa o boot parou.

## Ao ligar a máquina virtual

### Tela preta ou “No bootable device”

**Causa quase certa:** a máquina virtual está em modo **BIOS legado**, e o
4UOS só dá boot em **UEFI**. O firmware legado não sabe ler a entrada de
boot UEFI da ISO, então não encontra nada para iniciar.

**Conserto:** desligue a VM e ative o firmware UEFI antes de ligar de
novo — no VirtualBox, *Configurações → Sistema → Placa-mãe → Ativar EFI
(só SOs especiais)*; no VMware, *Settings → Options → Advanced → Firmware
type: UEFI*; no QEMU, confira se o comando tem
`-bios /usr/share/OVMF/OVMF_CODE_4M.fd` (capítulo
[03](03-como-criar-a-iso-e-testar.md)). O passo a passo com cliques está em
[como testar](../como-testar.md).

### A VM dá boot no disco (ou pede para instalar algo) em vez do CD

**Causa:** a ordem de boot coloca o disco rígido virtual antes do CD/DVD,
ou a ISO não foi anexada ao drive óptico.

**Conserto:** coloque o CD/DVD como primeiro na ordem de boot da VM, ou
remova o disco rígido virtual nesta fase (o 4UOS roda direto do CD, sem
instalar nada). No QEMU, o `-boot d` do comando manda dar boot pelo CD —
confira se ele está lá.

### Erro de Secure Boot / a VM recusa o bootloader

**Causa:** o **Secure Boot** está ligado e o bootloader do 4UOS não é
assinado com chave confiável — é um projeto de aprendizagem, sem
assinatura da Microsoft.

**Conserto:** desligue o Secure Boot na VM. No VirtualBox ele já vem
desligado por padrão; no VMware, ao escolher o firmware UEFI, deixe
*Enable Secure Boot* desmarcado. No QEMU com o OVMF comum
(`OVMF_CODE_4M.fd`), o Secure Boot não bloqueia; evite as variantes
`secboot` do arquivo se não quiser lidar com chaves.

### A abertura aparece, mas nunca sai dela (não chega ao login)

**Causas possíveis:** você apertou **Esc** e está no modo detalhado — a
contagem para o login fica pausada enquanto ele está aberto, de propósito,
para dar tempo de ler. Aperte **Esc** de novo para voltar à abertura e o
sistema segue para o login. Se a animação estiver andando muito devagar,
pode ser emulação sem aceleração (veja “lentidão sem KVM”, abaixo): a
abertura leva alguns segundos a mais, mas chega.

Se a animação anda e **nunca** entrega para o kernel, o bootloader não
conseguiu carregar o `KERNEL.ELF` e ficou na abertura por segurança, em
vez de travar a máquina. Isso acontece com imagem gerada pela metade ou
ISO corrompida: confira o SHA256, regenere a ISO com
`scripts/gerar-iso.sh v0.3.0` e tente de novo. O log da serial diz o
motivo exato (`[bootloader] FALHA ao carregar kernel` e a linha anterior).

## Download e ISO

### O SHA256 não bate

**Causa:** o download veio corrompido ou incompleto — ou você comparou com
o `.sha256` de outra versão.

**Conserto:** apague a ISO e baixe de novo, junto com o `.sha256` da mesma
release. Confira com `sha256sum -c 4uos-v0.3.0.iso.sha256` (Linux) ou
`Get-FileHash` (PowerShell), como no capítulo
[03](03-como-criar-a-iso-e-testar.md). Não tente usar ISO com SHA errado:
um byte trocado pode ser justamente o do bootloader.

### A ISO que eu gerei tem nome de versão errada

**Causa:** `scripts/gerar-iso.sh` sem argumento usa o padrão antigo
`v0.1.1` no nome do arquivo, mesmo com o código atual dentro.

**Conserto:** passe a versão explicitamente:
`scripts/gerar-iso.sh v0.3.0`. O conteúdo é o do código atual de qualquer
jeito; só o nome muda.

### A ISO não boota, mas o SHA está certo

Confira, nesta ordem: a VM está em **UEFI** (não BIOS legado)? O Secure
Boot está **desligado**? A ISO está anexada como **CD/DVD** e o CD é o
primeiro na ordem de boot? A VM é **64 bits** (Other/Unknown 64-bit)? Se
tudo isso estiver certo e ainda assim não bootar, teste a mesma ISO no
QEMU com o comando do capítulo [03](03-como-criar-a-iso-e-testar.md): se
bootar lá, o problema é configuração da VM; se não bootar, regenere a ISO
e confira o log da serial.

## Compilando

### `cargo: comando não encontrado`

**Causa:** o Rust foi instalado pelo rustup, mas o terminal atual ainda
não sabe onde ele mora (`~/.cargo/bin` fora do `PATH`).

**Conserto:** rode `source "$HOME/.cargo/env"` neste terminal, ou abra um
terminal novo (o instalador configura os próximos). Os scripts do projeto
ajustam o `PATH` sozinhos, mas os comandos manuais do capítulo
[02](02-como-compilar.md) precisam disso.

### Erro de alvo faltando (“can't find crate for `core`” e parecidos)

**Causa:** o alvo de compilação (`x86_64-unknown-uefi` ou
`x86_64-unknown-none`) não está instalado para a toolchain em uso — comum
quando o Rust já existia antes de clonar o projeto.

**Conserto:** de dentro da pasta do projeto (para valer a toolchain
fixada), rode:

```bash
rustup target add x86_64-unknown-uefi x86_64-unknown-none
```

### O kernel compila, mas não liga direito / erro de linker

**Causa provável:** o kernel foi compilado de fora da pasta `kernel/`, e o
Cargo não achou `kernel/.cargo/config.toml`, que manda usar o
`kernel/linker.ld`. Sem o script de ligação, o kernel não mora nos
endereços físicos que o bootloader espera.

**Conserto:** compile de dentro da pasta, como no capítulo
[02](02-como-compilar.md) — ou use `scripts/build-image.sh`, que já faz
isso. O mesmo vale para o bootloader: compile de dentro de `bootloader/`.

### `mkfs.fat: comando não encontrado` (ou `mcopy`, `mmd`, `xorriso`)

**Causa:** falta uma ferramenta do sistema. `mkfs.fat` vem do pacote
`dosfstools` (e mora em `/usr/sbin`, que às vezes não está no `PATH` do
usuário comum); `mmd`/`mcopy`/`mdir` vêm do `mtools`; `xorriso` é o pacote
de mesmo nome.

**Conserto:** instale o conjunto do capítulo
[02](02-como-compilar.md):

```bash
sudo apt install -y mtools dosfstools xorriso
```

Se o `mkfs.fat` continuar “não encontrado” com o pacote instalado, é o
`PATH`: confira com `ls /usr/sbin/mkfs.fat` e rode o script num terminal
com `/usr/sbin` no caminho (`export PATH="/usr/sbin:$PATH"`).

### `qemu-system-x86_64: comando não encontrado` ou OVMF não encontrado

**Causa:** faltam os pacotes `qemu-system-x86` e/ou `ovmf`, ou a sua
distribuição guarda o OVMF com outro nome/caminho.

**Conserto:** `sudo apt install -y qemu-system-x86 ovmf` e confira os
arquivos com `ls /usr/share/OVMF/`. O `scripts/run-qemu.sh` tenta
`OVMF_CODE_4M.fd` e, se não existir, `OVMF_CODE.fd` (idem para as
variáveis); no comando manual do QEMU, aponte o `-bios` para o arquivo que
existir na sua máquina.

### O script de assets reclama da logo, da animação ou da fonte

**Causa:** `scripts/gerar-assets.py` procura por padrão os arquivos
oficiais da arte nos caminhos do projeto e as fontes Noto do sistema.
Num clone comum, a arte oficial não está nesses caminhos — e tudo bem:
**você não precisa rodar esse script para compilar**, porque os assets
gerados já estão versionados no repositório.

**Conserto:** só rode o script se for trocar a arte, passando os caminhos:
`scripts/gerar-assets.py caminho-da-logo.png caminho-da-animacao.gif`, com
`python3-pil` e `fonts-noto-core` instalados. Lembre que arte nova entra
como arquivo novo, nunca substituindo a existente.

## Usando o sistema

### A senha `4uos` não entra

Confira, nesta ordem:

1. **Caps Lock** ligado? A senha é toda minúscula. O campo treme e mostra
   “Senha incorreta. Demonstração: 4uos” quando erra — se a mensagem
   aparece, o teclado está chegando e é só a senha mesmo.
2. A janela da VM está com **foco**? Clique dentro dela antes de digitar.
   Se nada aparece no campo ao digitar, o teclado não está indo para a VM.
3. Você digitou algo antes e o campo já tinha conteúdo? A tentativa errada
   limpa o campo sozinha; digite `4uos` do zero e aperte Enter (ou clique
   na seta).
4. No Shell de texto, o **usuário não pode ficar vazio** — qualquer nome
   serve, mas precisa ter pelo menos um caractere, e a senha é a mesma
   `4uos`.

### O mouse não se mexe ou o teclado não responde

**Causas:** a janela da VM sem foco (clique dentro dela); a VM configurada
com mouse/teclado **USB** em vez de **PS/2** — o 4UOS só fala PS/2 nesta
fase, que é o padrão do VirtualBox, do VMware e do QEMU; ou, no QEMU,
alguma opção de dispositivo que trocou o padrão. Volte aos dispositivos
padrão da VM e tente de novo. Se o teclado funciona e o mouse não, o
sistema continua usável pelo teclado (login com Enter, Shell com
Ctrl+Alt+F2/F1) — o driver foi feito para degradar assim, sem travar.

### A janela do relógio sumiu

Provavelmente ela está **minimizada** ou **fechada**. Se o botão
“Relógio” continua na barra de tarefas, clique nele para restaurar. Se o
botão sumiu, a janela foi fechada no X: reabra pelo ícone “Relógio” da
área de trabalho, pelo ícone do programa na barra ou pelo menu do
lançador — um clique só. E se ela estiver maximizada ocupando a tela, o
botão do meio da barra de título restaura o tamanho anterior.

### A hora está errada

O 4UOS mostra a hora do **relógio de hardware da máquina virtual**, sem
ajuste de fuso. Muitas VMs entregam o RTC em UTC, então a hora pode estar
algumas horas diferente da do seu relógio de parede. Não é defeito do
sistema: é o que o hardware emulado diz. Ajuste o relógio da VM, se o seu
emulador permitir, ou aceite a diferença nesta fase.

### A tela não preenche o monitor / a cena fica no canto

O quadro reserva de desenho cobre até **1920×1080**. Se a VM estiver com
resolução maior que isso, a cena aparece no canto superior esquerdo.
Reduza a resolução da VM para 1920×1080 ou menos (1280×800 é a das
capturas deste manual) e a tela volta a ser preenchida por inteiro.

### Lentidão, animação arrastada, ponteiro de segundos aos pulos

**Causa:** emulação por software, **sem KVM**. Desenhar cada quadro pixel
a pixel num processador emulado demora; o ponteiro de segundos redesenha
4 vezes por segundo justamente para não castigar a emulação, e o ciclo da
animação pode passar dos 5 segundos originais.

**Conserto:** no QEMU em Linux com `/dev/kvm` acessível, acrescente
`-enable-kvm -cpu host` ao comando. No VirtualBox/VMware, confirme que a
virtualização por hardware está ativa nas configurações da VM (e na BIOS
do computador, se necessário). Em hardware real ou com aceleração, o ritmo
é o do GIF original.

### Apertei Ctrl+Alt+Del e a máquina reiniciou

É o comportamento do firmware/hardware, não do 4UOS — foi exatamente por
isso que o modo detalhado usa **Esc**. Ctrl+Alt+Del não tem função no
sistema; evite. Para os detalhes, Esc; para o Shell, Ctrl+Alt+F2; para
voltar, Ctrl+Alt+F1.

### “Esqueci minha senha” e os ícones do login não fazem nada

Não é defeito: nesta versão eles são **visuais**, parte do layout
aprovado, sem ação ligada — assim como a grade de programas da barra de
tarefas. O que funciona está listado no capítulo
[01 — Como usar](01-como-usar.md), e o que falta tem entrega nomeada no
planejamento.

## Quando nada disso resolve: o log da serial

O sistema registra cada etapa do boot na porta serial COM1, invisível na
tela mas visível de fora. Rode no QEMU com `-serial stdio` acrescentado ao
comando do capítulo [03](03-como-criar-a-iso-e-testar.md) e leia até onde
ele chegou:

| Última linha vista | O que significa |
|---|---|
| (nada) | Nem o bootloader rodou: VM em BIOS legado, Secure Boot ligado ou ISO não anexada/bootável |
| `[bootloader] carregando kernel` e uma falha em seguida | O bootloader rodou, mas não leu ou não carregou o `KERNEL.ELF`: imagem/ISO gerada pela metade ou corrompida — confira o SHA e regenere |
| `[bootloader] kernel carregado` sem a linha seguinte | Travou antes de sair dos boot services — anote a tela e o log para relatar |
| `[bootloader] saindo dos boot services` sem o kernel assumir | A entrega falhou: kernel incompatível com o BootInfo ou imagem misturada de versões — regenere tudo do mesmo código |
| `4UOS kernel: assumiu…` sem `login pronto` | O kernel assumiu e está na abertura: Esc no modo detalhado pausa a contagem; emulação lenta demora mais |
| `login pronto` / `area de trabalho pronta` | O sistema está de pé: o problema é de uso (foco da VM, senha, dispositivos PS/2) |
| `4UOS kernel: PANICO` | Erro fatal do kernel: anote a tela, o log inteiro e o que você estava fazendo para relatar |

Com a última linha do log e a descrição do que aparece na tela, qualquer
problema fica fácil de localizar — é para isso que o diário de bordo
existe.

---

*Anterior: [06 — Glossário](06-glossario.md) · Voltar ao
[índice do manual](README.md). Bons estudos — e lembre: cada limitação
deste sistema tem nome, motivo e entrega futura. É assim que ele ensina.*
