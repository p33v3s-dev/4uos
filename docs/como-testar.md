# Como testar o 4UOS em casa

**Regra do projeto:** toda release do 4UOS tem uma ISO anexada à própria
release (nunca no repositório, para economizar espaço), sem compactar,
para o criador baixar e testar em casa. Este documento explica como.

A ISO é a imagem de um CD/DVD bootável UEFI. Você não instala nada no seu
computador: cria uma máquina virtual (um "computador de mentira" dentro do
seu), anexa a ISO como se fosse um CD inserido e liga. O 4UOS roda só
dentro da máquina virtual, sem tocar no seu sistema.

## 1. Baixar a ISO da release

1. Abra a página de releases do projeto:
   https://github.com/p33v3s-dev/4uos/releases
2. Na release desejada (a mais recente fica marcada como *Latest*), baixe
   o arquivo `4uos-<versão>.iso` anexado à release — por exemplo,
   `4uos-v0.2.0.iso`. A ISO fica só na release, sem compactar e fora do
   repositório, para economizar espaço: é baixar e usar direto.
3. Baixe também o arquivo `4uos-<versão>.iso.sha256` anexado à release.

## 2. Conferir o SHA256 (recomendado)

O SHA256 é a "impressão digital" do arquivo: se um único byte mudar no
download, o código muda inteiro. Conferir garante que a ISO chegou íntegra.

- **Windows (PowerShell):**
  `Get-FileHash .\4uos-v0.2.0.iso -Algorithm SHA256`
- **Linux/macOS:**
  `sha256sum 4uos-v0.2.0.iso`

Compare o código mostrado com o do arquivo `.sha256` da release. Se forem
iguais, a ISO está perfeita. Se forem diferentes, baixe de novo.

## 3. Criar a máquina virtual UEFI

O ponto mais importante: a VM precisa ser **UEFI**, não BIOS legado. O
4UOS só dá boot em UEFI.

### VirtualBox

1. **Novo** → nome `4UOS`, tipo *Other*, versão *Other/Unknown (64-bit)*.
2. Memória: 512 MB bastam nesta fase. Disco rígido: pode criar um pequeno
   ou nenhum — a ISO roda direto do CD virtual.
3. Antes de ligar, abra **Configurações → Sistema → Placa-mãe** e marque
   **Ativar EFI (só SOs especiais)**. Sem isso, não dá boot.
4. **Configurações → Armazenamento**: selecione o drive óptico vazio,
   clique no ícone de CD e escolha **Selecionar um arquivo de disco**,
   apontando para a ISO baixada.
5. Ligue a máquina (**Iniciar**).

### VMware (Workstation/Player)

1. **Create a New Virtual Machine** → *I will install the operating system
   later* → *Other / Other 64-bit*.
2. Memória: 512 MB bastam nesta fase.
3. **Edit virtual machine settings → Options → Advanced → Firmware type:**
   marque **UEFI**.
4. Em **CD/DVD (SATA)**, escolha **Use ISO image file** e aponte para a
   ISO baixada; marque *Connect at power on*.
5. Ligue a máquina (**Power On**).

### QEMU (Linux)

```bash
qemu-system-x86_64 -machine q35 -m 512M \
  -bios /usr/share/OVMF/OVMF_CODE_4M.fd \
  -cdrom 4uos-v0.2.0.iso -boot d
```

O `-bios` com o OVMF é o firmware UEFI; o `-cdrom` anexa a ISO como CD e
o `-boot d` manda dar boot pelo CD.

## 4. O que esperar nesta versão (v0.2.0)

Ao ligar, aparece a tela de abertura do 4UOS: fundo preto, a logo animada
do P33V3S em loop (a luz passando pela cauda), o nome **4UOS**,
"Iniciando o sistema" e a dica "Pressione Esc para ver os detalhes".
Nos primeiros segundos quem desenha é o bootloader; em seguida o
**kernel assume** sem a tela piscar — a animação continua do mesmo
frame. Apertar **Esc** alterna para o modo detalhado: no começo, as
mensagens do bootloader; depois da entrega, as do kernel, com memória
e hora reais. Esc de novo volta à abertura. (Ctrl+Alt+Del não é
usado: reinicia a máquina ou entra na BIOS.) Login e área de trabalho
vêm nas próximas versões. Para desligar, feche a janela da máquina
virtual.

## Problemas comuns

- **Tela preta ou "No bootable device":** quase sempre é a VM em modo
  BIOS legado. Confira a opção EFI/UEFI do passo 3 e ligue de novo.
- **A VM dá boot no disco em vez do CD:** coloque o CD/DVD como primeiro
  na ordem de boot, ou remova o disco rígido virtual nesta fase.
- **SHA256 diferente:** o download veio corrompido; baixe a ISO de novo.
