//! Bootloader UEFI do 4UOS — a primeira coisa que roda quando o
//! computador liga, antes de existir sistema operacional.
//!
//! O que é um bootloader? É o programa que o firmware (UEFI, o substituto
//! moderno da BIOS) carrega do disco e executa primeiro. O trabalho dele,
//! nas entregas futuras, é preparar a máquina e entregar o controle ao
//! kernel. Nesta entrega (v0.2.0 "Kernel assume"), ele acende a tela de
//! abertura idêntica ao conceito aprovado, com a animação REAL da logo,
//! carrega o kernel da partição EFI, entrega o `BootInfo`, sai dos boot
//! services do firmware e salta para o kernel — que continua a mesma
//! animação sem piscar.
//!
//! Como ele funciona, passo a passo:
//! 1. O firmware UEFI carrega este programa e chama `efi_main`.
//! 2. Pedimos ao firmware o protocolo GOP (Graphics Output Protocol),
//!    que é a "tela" oficial do UEFI: um framebuffer (memória de pixels).
//! 3. Desenhamos a tela inicial idêntica ao conceito aprovado: fundo preto,
//!    a logo real do P33V3S grande no centro e o nome em fonte suave.
//!    Animação e textos são assets pré-renderizados
//!    (scripts/gerar-assets.py) embutidos no binário; aqui só decodificamos
//!    e misturamos os pixels na tela.
//! 4. Tocamos os primeiros frames da animação real do raio, no ritmo
//!    original, redesenhando só a região da logo. Sem círculo girando,
//!    como o conceito. No meio do primeiro ciclo, entregamos o
//!    controle ao kernel, que continua do frame seguinte.
//! 5. Enquanto anima, lemos o teclado pelo Simple Text Input do UEFI:
//!    apertar **Esc** alterna para o modo detalhado (mensagens reais do
//!    boot, como no Linux) e Esc de novo volta para a abertura. Esc foi
//!    escolhido pelo criador porque Ctrl+Alt+Del reinicia a máquina ou
//!    entra na BIOS — não serve para só olhar os detalhes.
//!
//! Igual ao Windows: lá, o bootloader acende a tela de abertura e o
//! kernel MANTÉM a mesma animação rodando enquanto inicializa, sem
//! piscar, até o login. Aqui é o mesmo: entregamos ao kernel o
//! `BootInfo` (crate `comum`: framebuffer aceso, estado da animação,
//! mapa de memória e hora do RTC), saímos dos boot services e o kernel
//! continua do frame seguinte, na mesma posição — uma animação só, do
//! ligar até entrar.
//!
//! Regra do projeto: `unsafe` mínimo, justificado e comentado. Aqui ele
//! existe só onde o UEFI exige: ler as tabelas do firmware, chamar as
//! funções dele e escrever nos pixels do framebuffer. Todo o desenho
//! acima disso é Rust seguro, e cada bloco `unsafe` explica o porquê.
//!
//! Padrão do projeto: o código se documenta. Cada função diz o que faz e
//! por quê, para o criador aprender lendo o próprio código-fonte.
//!
//! ---------------------------------------------------------------------
//! MAPA DESTE ARQUIVO (para ler de cima a baixo sem se perder)
//! ---------------------------------------------------------------------
//! 1. Tipos mínimos do UEFI: as "fichas" que descrevem, campo a campo,
//!    as tabelas e protocolos do firmware. Não executam nada; só dizem
//!    ao compilador onde cada coisa mora na memória.
//! 2. Assets embutidos: arte e textos pré-renderizados, colados dentro
//!    do binário na compilação (include_bytes!).
//! 3. Carregar o kernel: abrir a partição FAT pelo firmware, ler o
//!    arquivo KERNEL.ELF e interpretar o formato ELF dele.
//! 4. Entrega: montar o BootInfo (crate `comum`), ler a hora do RTC,
//!    traduzir o mapa de memória e sair dos boot services.
//! 5. Tela: desenho seguro por cima do framebuffer (pixel, frame da
//!    logo, textos, modo detalhado do Esc).
//! 6. Teclado e tempo: ler o Esc sem travar a animação; decodificar os
//!    frames (delta XOR + RLE).
//! 7. `efi_main`: a função que o firmware chama; ela costura tudo na
//!    ordem certa e, no fim, salta para o kernel e nunca volta.
//!
//! GLOSSÁRIO RÁPIDO (termos que aparecem o tempo todo abaixo)
//! - Firmware UEFI: o programa gravado na placa-mãe que liga a máquina,
//!   testa o hardware e carrega o bootloader. É o substituto da BIOS.
//! - Boot services: os serviços que o firmware empresta DURANTE o boot
//!   (alocar memória, ler arquivo, esperar, pedir a tela...). Depois de
//!   ExitBootServices eles somem para sempre: o kernel vira o dono.
//! - Runtime services: serviços que continuam vivos depois do boot
//!   (ex.: relógio). Usamos só a leitura da hora, antes de sair.
//! - Protocolo: um "contrato" do UEFI — um conjunto de funções e dados
//!   com nome e número de identificação próprios. GOP = tela,
//!   SimpleTextInput = teclado, SimpleFileSystem = arquivos da partição.
//! - GUID: o número de identificação de 128 bits de cada protocolo.
//!   É pedindo pelo GUID que o firmware sabe o que queremos.
//! - Handle: um identificador opaco ("crachá") de algo do firmware:
//!   nossa própria imagem carregada, um disco, uma partição...
//! - Framebuffer: o pedaço de memória onde cada número é um pixel da
//!   tela. Escrever nele é, literalmente, pintar na tela.
//! - Página: bloco de 4 KiB, a unidade em que o firmware aloca memória.
//! - ELF: formato de executável do mundo Unix (o KERNEL.ELF).
//! - BSS: parte do programa que nasce zerada e por isso não ocupa bytes
//!   no arquivo; quem carrega precisa zerar essa memória.
//! - RTC: o relógio de tempo real da placa-mãe (data/hora de parede).
#![no_std]
#![no_main]

use comum::{BootInfo, EstadoAnimacao, HoraBoot, RegiaoMemoria, MEMORIA_LIVRE, MEMORIA_PRESERVAR};
use core::ffi::c_void;
use core::panic::PanicInfo;

// ---------------------------------------------------------------------------
// Tipos mínimos do UEFI (só o que esta entrega usa)
// ---------------------------------------------------------------------------
//
// Por que declarar estes tipos à mão, em vez de usar uma crate pronta?
// Porque o intuito do projeto é APRENDER como o firmware funciona: cada
// estrutura abaixo é a tradução fiel, campo a campo, do que a
// especificação UEFI diz que existe na memória. Quem lê aprende o
// protocolo de verdade, sem caixa-preta.
//
// Como ler este conjunto (vale para TODAS as estruturas daqui):
// - `#[repr(C)]` manda o compilador montar os campos na memória NA ORDEM
//   escrita, sem reorganizar. Sem isso, o Rust poderia embaralhar os
//   campos para economizar espaço e todos os deslocamentos quebrariam:
//   leríamos lixo do firmware. É o que torna a estrutura idêntica à do
//   firmware, byte a byte.
// - Campos começando com `_` são funções/campos que EXISTEM na estrutura
//   do firmware, mas que não usamos. Eles precisam estar declarados,
//   ocupando o espaço certo, para os campos seguintes caírem no
//   deslocamento (offset) correto. Apagar um `_` deslocaria tudo que vem
//   depois e chamaríamos a função errada do firmware. Pense numa fila de
//   cadeiras numeradas: mesmo sem sentar numa, ela precisa existir para
//   os números das seguintes baterem.
// - Funções do firmware são ponteiros de função `extern "efiapi"`: essa
//   é a convenção de chamada do UEFI (a mesma do Windows x64 — argumentos
//   em registradores específicos). Se chamássemos com a convenção comum
//   do Rust, o firmware leria os argumentos dos lugares errados.
// - Quase toda função do firmware devolve um `Status`: 0 = sucesso,
//   qualquer outro valor = erro (código definido pela especificação).
//   Por isso o padrão que se repete no arquivo inteiro é: chamar,
//   conferir se voltou 0, e só então confiar no resultado.
// - Ponteiros crus (`*mut`, `*const`) aparecem porque o firmware entrega
//   endereços de memória, não objetos Rust. Ler/escrever neles exige
//   `unsafe`, e cada uso abaixo justifica por que é seguro naquele ponto.

type Status = usize;
type Handle = *mut c_void;
const STATUS_SUCCESS: Status = 0;

// `Status` é o código de retorno de toda chamada ao firmware.
// `Handle` é um ponteiro opaco: não sabemos (nem precisamos saber) o que
// há dentro; só devolvemos o mesmo valor ao firmware quando ele pede.
// `c_void` é o "tipo de nada" usado para ponteiro genérico, como o
// `void*` do C.

/// Um GUID é o "CPF" de um protocolo: 128 bits que identificam sem
/// ambiguidade o que estamos pedindo ao firmware. Os quatro campos
/// (u32 + u16 + u16 + 8 bytes) são o formato exato da especificação —
/// os três primeiros são gravados em little-endian, por isso o número
/// "parece invertido" quando comparado com o texto da especificação.
/// Se um único byte estiver errado, o firmware responde "não achei" e
/// ficamos sem tela/teclado/arquivo. Por isso cada GUID abaixo foi
/// copiado da especificação, nunca inventado.
/// GUID do protocolo GOP, definido pela especificação UEFI.
#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const GOP_GUID: Guid = Guid {
    data1: 0x9042_a9de,
    data2: 0x23dc,
    data3: 0x4a38,
    data4: [0x96, 0xfb, 0x7a, 0xde, 0xd0, 0x80, 0x51, 0x6a],
};

/// A tabela de boot services é o "cardápio" do firmware durante o boot:
/// uma estrutura gigante de ponteiros de função, sempre na mesma ordem.
/// Declaramos só até `locate_protocol`, o último que usamos — o que vem
/// depois na tabela real não nos interessa e nem precisa existir aqui.
/// O `_cabecalho` de 24 bytes é a assinatura/revisão/tamanho que toda
/// tabela do UEFI tem no início; pulamos por cima dele.
/// Tabela de serviços de boot: só declaramos os ponteiros até os que usamos.
/// Os campos `_` existem para os deslocamentos (offsets) baterem com a
/// especificação UEFI; não os chamamos nesta entrega.
#[repr(C)]
struct BootServices {
    _cabecalho: [u8; 24],
    _raise_tpl: usize,
    _restore_tpl: usize,
    /// Reserva páginas de memória física (kernel, pilha, BootInfo...).
    allocate_pages: unsafe extern "efiapi" fn(u32, u32, usize, *mut u64) -> Status,
    _free_pages: usize,
    /// Lê o mapa de memória do firmware (o que é RAM livre etc.).
    get_memory_map: unsafe extern "efiapi" fn(
        *mut usize,
        *mut u8,
        *mut usize,
        *mut usize,
        *mut u32,
    ) -> Status,
    /// Reserva um bloco de memória do tamanho pedido.
    allocate_pool: unsafe extern "efiapi" fn(u32, usize, *mut *mut c_void) -> Status,
    _free_pool: usize,
    _create_event: usize,
    _set_timer: usize,
    _wait_for_event: usize,
    _signal_event: usize,
    _close_event: usize,
    _check_event: usize,
    _install_protocol_interface: usize,
    _reinstall_protocol_interface: usize,
    _uninstall_protocol_interface: usize,
    /// Pega um protocolo de um handle específico (ex.: o disco de boot).
    handle_protocol: unsafe extern "efiapi" fn(Handle, *const Guid, *mut *mut c_void) -> Status,
    _reservado: usize,
    _register_protocol_notify: usize,
    _locate_handle: usize,
    _locate_device_path: usize,
    _install_configuration_table: usize,
    _load_image: usize,
    _start_image: usize,
    _exit: usize,
    _unload_image: usize,
    /// Encerra os boot services: o firmware sai de cena e o kernel é o
    /// dono da máquina. Depois disto, quase nada do UEFI pode ser chamado.
    exit_boot_services: unsafe extern "efiapi" fn(Handle, usize) -> Status,
    _get_next_monotonic_count: usize,
    /// Espera N microssegundos (usado no ritmo dos frames da animação).
    stall: unsafe extern "efiapi" fn(usize) -> Status,
    /// Desliga o watchdog para a tela inicial não ser resetada pelo firmware.
    set_watchdog_timer: unsafe extern "efiapi" fn(u64, u64, usize, *const u16) -> Status,
    _connect_controller: usize,
    _disconnect_controller: usize,
    _open_protocol: usize,
    _close_protocol: usize,
    _open_protocol_information: usize,
    _protocols_per_handle: usize,
    _locate_handle_buffer: usize,
    /// Encontra um protocolo pelo GUID. É assim que pedimos a tela (GOP).
    locate_protocol: unsafe extern "efiapi" fn(*const Guid, *mut c_void, *mut *mut c_void) -> Status,
}

/// A tabela do sistema é a "porta de entrada" de tudo: o firmware a
/// entrega ao `efi_main` e dela saem o teclado (`con_in`), os boot
/// services e os runtime services. Os `_pad` são preenchimentos de
/// alinhamento: a especificação deixa buracos para os ponteiros caírem
/// em endereços múltiplos de 8, e precisamos reproduzir esses buracos.
/// Tabela do sistema: o firmware entrega isto para o nosso programa.
#[repr(C)]
struct SystemTable {
    _cabecalho: [u8; 24],
    _firmware_vendor: *const u16,
    _firmware_revision: u32,
    _pad: u32,
    _console_in_handle: Handle,
    /// Teclado do firmware (Simple Text Input): é daqui que lemos o Esc.
    con_in: *const SimpleTextInput,
    _console_out_handle: Handle,
    _con_out: *mut c_void,
    _standard_error_handle: Handle,
    _std_err: *mut c_void,
    /// Serviços que continuam vivos depois do boot (relógio RTC etc.).
    runtime_services: *const RuntimeServices,
    boot_services: *const BootServices,
}

/// Descreve a tela atual: resolução, formato do pixel e o "passo"
/// (pixels_per_scan_line). Atenção ao passo: ele pode ser MAIOR que a
/// largura visível (a memória de vídeo pode ter folga no fim de cada
/// linha). Quem desenha usando a largura como passo entorta a imagem
/// inteira, como uma foto com as linhas deslocadas. Por isso guardamos
/// o passo separado e ele viaja no BootInfo para o kernel.
/// Informações do modo de vídeo atual do GOP.
#[repr(C)]
struct GopModeInfo {
    _version: u32,
    horizontal: u32,
    vertical: u32,
    /// 0 = RGB, 1 = BGR (ordem dos bytes de cada pixel).
    pixel_format: u32,
    _pixel_information: [u32; 4],
    pixels_per_scan_line: u32,
}

/// O modo atual junta as informações acima com o endereço físico onde
/// começa o framebuffer. É esse endereço que, no fim, vira o `base` da
/// nossa `Tela` — e que o kernel recebe para continuar desenhando na
/// mesma tela, sem o firmware no meio.
/// Modo atual do GOP: onde fica o framebuffer e qual o tamanho dele.
#[repr(C)]
struct GopMode {
    _max_mode: u32,
    _mode: u32,
    info: *const GopModeInfo,
    _size_of_info: usize,
    frame_buffer_base: u64,
    _frame_buffer_size: usize,
}

/// Uma tecla lida do firmware: código de varredura + caractere.
/// Teclas especiais (Esc, setas, F1...) vêm no `scan_code`; letras e
/// números vêm no `unicode_char`.
#[repr(C)]
#[derive(Default)]
struct InputKey {
    scan_code: u16,
    unicode_char: u16,
}

/// Código de varredura do Esc na especificação UEFI (SCAN_ESC).
const SCAN_ESC: u16 = 0x17;

/// Protocolo Simple Text Input: o teclado oficial do UEFI.
/// Só declaramos as funções que usamos; os deslocamentos seguem a
/// especificação (Reset, ReadKeyStroke, WaitForKey).
#[repr(C)]
struct SimpleTextInput {
    _reset: usize,
    /// Lê uma tecla se houver; devolve erro "não pronto" se não houver.
    read_key_stroke: unsafe extern "efiapi" fn(*const SimpleTextInput, *mut InputKey) -> Status,
    _wait_for_key: usize,
}

/// Não chamamos nenhuma função do GOP (query/set mode, blt): aceitamos
/// o modo de vídeo que o firmware já deixou aceso e desenhamos direto
/// no framebuffer. Trocar o modo apagaria a tela e poderia piscar —
/// justamente o que o conceito aprovado não quer. Só precisamos do
/// campo `mode`, e os três `_` existem para ele cair no lugar certo.
/// O protocolo GOP em si: três funções e o modo atual.
#[repr(C)]
struct GraphicsOutput {
    _query_mode: usize,
    _set_mode: usize,
    _blt: usize,
    mode: *const GopMode,
}

// ---------------------------------------------------------------------------
// Assets embutidos (gerados por scripts/gerar-assets.py)
// ---------------------------------------------------------------------------

mod assets {
    include!("../assets/assets.rs");
}

// Como ler este bloco de assets (conjunto que só faz sentido junto):
// - `include!` cola o CONTEÚDO de assets.rs aqui dentro, na compilação:
//   são as dimensões (largura, altura) de cada imagem/texto. Sem essas
//   dimensões, os bytes crus abaixo seriam só um monte de números sem
//   saber onde uma linha da imagem termina e a próxima começa.
// - `include_bytes!` cola os BYTES de um arquivo dentro do binário, como
//   uma constante. Resultado: o bootloader carrega a arte consigo, sem
//   precisar abrir arquivo nenhum para desenhar a abertura — importante,
//   porque a tela acende antes de qualquer sistema de arquivos nosso.
// - Os arquivos `.alpha` são máscaras de transparência: 1 byte por pixel
//   dizendo "quanta tinta" aquele pixel tem (0 = nada, 255 = cheio).
//   A COR do texto não está no arquivo; ela é escolhida aqui no código
//   (BRANCO, LILAS...) e misturada conforme a máscara. É isso que dá a
//   borda suave de fonte de verdade, em vez de letra quadrada.
// - `animacao.bin` é a animação inteira num formato próprio compacto:
//   paleta de 256 cores + um delta comprimido por frame (o decodificador
//   está em `decodificar_proximo_frame`, mais abaixo).
// - Quem gera todos esses arquivos é scripts/gerar-assets.py, no
//   computador de desenvolvimento. Se a arte mudar, roda-se o script e
//   recompila; nunca se edita asset à mão.

/// Animação real da logo (60 frames do raio) em formato compacto próprio:
/// paleta de 256 cores + delta XOR entre frames + RLE simples, gerado por
/// scripts/gerar-assets.py. `include_bytes!` cola o arquivo dentro do
/// binário na compilação: sem sistema de arquivos nem decodificador de
/// GIF/PNG no boot — só o decodificador pequeno mais abaixo.
/// Máscaras de transparência dos textos (anti-aliasing da fonte TTF).
const TITULO_ALPHA: &[u8] = include_bytes!("../assets/titulo.alpha");
const SUBTITULO_ALPHA: &[u8] = include_bytes!("../assets/subtitulo.alpha");
const DICA_ALPHA: &[u8] = include_bytes!("../assets/dica.alpha");
/// Máscaras das linhas do modo detalhado (Esc), na ordem em que aparecem.
const DETALHE_TITULO_ALPHA: &[u8] = include_bytes!("../assets/detalhe-titulo.alpha");
const DETALHE_LINHAS: [(&[u8], (u32, u32)); 7] = [
    (include_bytes!("../assets/detalhe-1.alpha"), assets::DETALHE_1),
    (include_bytes!("../assets/detalhe-2.alpha"), assets::DETALHE_2),
    (include_bytes!("../assets/detalhe-3.alpha"), assets::DETALHE_3),
    (include_bytes!("../assets/detalhe-4.alpha"), assets::DETALHE_4),
    (include_bytes!("../assets/detalhe-5.alpha"), assets::DETALHE_5),
    (include_bytes!("../assets/detalhe-6.alpha"), assets::DETALHE_6),
    (include_bytes!("../assets/detalhe-7.alpha"), assets::DETALHE_7),
];
const ANIMACAO_BIN: &[u8] = include_bytes!("../assets/animacao.bin");

// DETALHE_LINHAS junta, para cada linha do modo detalhado, o par
// (máscara, dimensões) na ordem em que as linhas aparecem na tela.
// Guardar os dois juntos evita o erro clássico de desenhar a máscara de
// uma linha com as dimensões de outra, o que deformaria o texto.

// ---------------------------------------------------------------------------
// Continuidade bootloader -> kernel (igual ao Windows)
// ---------------------------------------------------------------------------


// ---------------------------------------------------------------------------
// Carregar o kernel da partição EFI
// ---------------------------------------------------------------------------
//
// O kernel mora como arquivo comum na mesma partição FAT do bootloader:
// EFI/BOOT/KERNEL.ELF. Para lê-lo, o caminho oficial do UEFI é:
// 1. Do nosso próprio handle, pegar o protocolo LoadedImage, que diz de
//    qual disco/partição fomos carregados (device_handle).
// 2. Nesse handle, pegar o SimpleFileSystem e abrir o volume (a raiz).
// 3. Abrir o arquivo pelo caminho, ler o tamanho e o conteúdo.
// Depois interpretamos o ELF (formato do executável do kernel) e
// copiamos cada pedaço carregável para a memória física que ele pede.
//
// Por que esse caminho indireto (LoadedImage -> device_handle ->
// SimpleFileSystem), em vez de simplesmente "abrir o arquivo"?
// Porque no UEFI não existe caminho absoluto nem "disco C:": cada
// partição é um handle, e o único jeito de saber em QUAL partição
// estamos é perguntar ao firmware de onde ele nos carregou. Se
// pulássemos essa pergunta e procurássemos em qualquer partição,
// poderíamos ler o KERNEL.ELF de outro disco (ex.: um pendrive
// espetado) — ou de nenhum. A sequência garante: o kernel vem da
// MESMA partição de onde o bootloader veio, como o build-image.sh
// montou (BOOTX64.EFI e KERNEL.ELF lado a lado em EFI/BOOT).
//
// As três estruturas abaixo (LoadedImage, SimpleFileSystem, File) são
// os protocolos dessa conversa. Repare no padrão: cada protocolo é uma
// estrutura de ponteiros de função, e toda função recebe o próprio
// protocolo como primeiro argumento — é o "self" do firmware, o
// equivalente ao `this` de uma classe. Esquecer esse primeiro argumento
// (ou passar outro) faz o firmware operar no objeto errado.

/// GUID do protocolo LoadedImage (quem sou eu e de onde vim).
const LOADED_IMAGE_GUID: Guid = Guid {
    data1: 0x5b1b_31a1,
    data2: 0x9562,
    data3: 0x11d2,
    data4: [0x8e, 0x3f, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

/// GUID do protocolo SimpleFileSystem (ler arquivos da partição FAT).
const SIMPLE_FS_GUID: Guid = Guid {
    data1: 0x964e_5b22,
    data2: 0x6459,
    data3: 0x11d2,
    data4: [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

/// GUID das informações de um arquivo (tamanho etc.).
const FILE_INFO_GUID: Guid = Guid {
    data1: 0x0957_6e92,
    data2: 0x6d3f,
    data3: 0x11d2,
    data4: [0x8e, 0x39, 0x00, 0xa0, 0xc9, 0x69, 0x72, 0x3b],
};

/// Protocolo LoadedImage: só declaramos até o campo que usamos.
/// Os deslocamentos seguem a especificação UEFI.
#[repr(C)]
struct LoadedImage {
    _revisao: u32,
    _pad: u32,
    _handle_pai: Handle,
    _tabela_sistema: *const SystemTable,
    /// Disco/partição de onde o bootloader foi carregado.
    device_handle: Handle,
}

/// Protocolo SimpleFileSystem: abrir o volume (raiz da partição).
#[repr(C)]
struct SimpleFileSystem {
    _revisao: u64,
    open_volume: unsafe extern "efiapi" fn(*const SimpleFileSystem, *mut *mut File) -> Status,
}

/// No UEFI, pasta e arquivo são o mesmo tipo de objeto: abrir a raiz do
/// volume devolve um `File` que representa a pasta, e chamar `open`
/// nele abre o arquivo dentro dela. Os modos de abertura são números da
/// especificação: 1 = somente leitura, que é tudo de que precisamos —
/// nunca escrevemos na partição de boot.
/// Um arquivo (ou pasta) aberto no UEFI.
#[repr(C)]
struct File {
    _revisao: u64,
    open: unsafe extern "efiapi" fn(
        *const File,
        *mut *mut File,
        *const u16,
        u64,
        u64,
    ) -> Status,
    _close: usize,
    _delete: usize,
    read: unsafe extern "efiapi" fn(*const File, *mut usize, *mut c_void) -> Status,
    _write: usize,
    _get_position: usize,
    _set_position: usize,
    get_info:
        unsafe extern "efiapi" fn(*const File, *const Guid, *mut usize, *mut c_void) -> Status,
}

/// Só declaramos a PRIMEIRA função da tabela (GetTime fica logo depois
/// do cabeçalho de 24 bytes). Declarar o resto seria ruído: o que não
/// chamamos, não precisamos nem nomear — mas tudo ANTES do que chamamos
/// precisa existir para o deslocamento bater.
/// Serviços de runtime: continuam vivos depois da saída dos boot
/// services. Só declaramos o relógio (GetTime), que lemos antes de sair.
#[repr(C)]
struct RuntimeServices {
    _cabecalho: [u8; 24],
    get_time: unsafe extern "efiapi" fn(*mut EfiTime, *mut c_void) -> Status,
}

/// Data/hora do firmware (RTC), no formato da especificação UEFI.
#[repr(C)]
#[derive(Default)]
struct EfiTime {
    ano: u16,
    mes: u8,
    dia: u8,
    hora: u8,
    minuto: u8,
    segundo: u8,
    _pad1: u8,
    _nanosegundo: u32,
    _fuso: i16,
    _horario_verao: u8,
    _pad2: u8,
}

/// Ao reservar memória, dizemos ao firmware PARA QUE ela serve, e esse
/// tipo fica registrado no mapa de memória que o kernel recebe depois.
/// - EfiLoaderCode (1): código do carregador (o próprio bootloader).
/// - EfiLoaderData (2): dados do carregador — é o que usamos para o
///   arquivo do kernel, os segmentos dele, o BootInfo, a pilha e o mapa.
///   Importante: no mapa traduzido, o tipo 2 NÃO vira "memória livre",
///   então o kernel sabe que ali mora coisa viva e não pisa em cima.
/// Os modos de alocação: ALOCAR_QUALQUER deixa o firmware escolher o
/// endereço; ALOCAR_ENDERECO exige um endereço exato (necessário para os
/// segmentos do kernel, que foram ligados para endereços fixos).
/// Tipos de memória do UEFI que usamos ao reservar páginas.
const MEMORIA_CODIGO_CARREGADOR: u32 = 1; // EfiLoaderCode
const MEMORIA_DADOS_CARREGADOR: u32 = 2; // EfiLoaderData
/// AllocatePages: alocar em qualquer endereço livre.
const ALOCAR_QUALQUER: u32 = 0;
/// AllocatePages: alocar num endereço exato.
const ALOCAR_ENDERECO: u32 = 2;

/// Reserva `paginas` páginas de 4 KiB e devolve o endereço físico.
/// `endereco` = 0 pede qualquer lugar; senão, exige aquele endereço.
///
/// Intuito: é a ÚNICA porta de alocação de páginas do bootloader — todo
/// mundo que precisa de memória física (arquivo do kernel, segmentos,
/// BootInfo, pilha, mapa) passa por aqui, para a chamada ao firmware e
/// o tratamento de erro existirem num lugar só.
/// Entradas: a tabela de boot services, o tipo de memória, quantas
/// páginas de 4 KiB e o endereço exigido (0 = qualquer um).
/// Saída: `Some(endereço)` se reservou; `None` se o firmware recusou
/// (sem memória livre, ou o endereço exigido já estava ocupado).
/// Efeito colateral: em caso de erro, escreve o código no log serial.
/// Quem chama decide o que fazer com o `None` — aqui não travamos nada.
fn reservar_paginas(
    boot: &BootServices,
    tipo: u32,
    paginas: usize,
    endereco: u64,
) -> Option<u64> {
    let mut resultado = endereco;
    let modo = if endereco == 0 {
    // Passo a passo da chamada ao firmware:
    // 1. `resultado` começa valendo o endereço desejado porque a função
    //    do firmware usa o MESMO lugar para entrada e saída: lê dele o
    //    endereço exigido (no modo ALOCAR_ENDERECO) e escreve nele o
    //    endereço que de fato reservou. Passar uma variável separada
    //    para a saída sem inicializar quebraria o modo "endereço exato".
    // 2. O modo é derivado do endereço: 0 significa "qualquer lugar"
    //    (nenhum segmento mora no endereço 0, então 0 é um sinal seguro).
    // 3. Só confiamos em `resultado` se o status voltar sucesso.
        ALOCAR_QUALQUER
    } else {
        ALOCAR_ENDERECO
    };
    // SAFETY: função do firmware com os argumentos da especificação;
    // `resultado` é um buffer válido para receber o endereço alocado.
    let status = unsafe { (boot.allocate_pages)(modo, tipo, paginas, &mut resultado) };
    if status == STATUS_SUCCESS {
        Some(resultado)
    } else {
        // Log do código de erro do firmware (diagnóstico no serial).
        // Montar o texto do erro à mão, dígito a dígito, parece exagero,
        // mas tem motivo: aqui não há biblioteca padrão nem alocador para
        // o `format!` do Rust comum, e este é justamente o caminho de
        // "deu erro alocando memória" — não podemos depender de alocar
        // memória para avisar que faltou memória. Então pegamos um molde
        // de texto fixo e trocamos os zeros pelos dígitos hexadecimais do
        // código de erro e do endereço pedido, de trás para frente
        // (deslocando 4 bits por dígito). O log vai para a serial, que
        // aparece no QEMU/painel de teste, não na tela do criador.
        let mut texto = *b"[bootloader] AllocatePages erro 0x0000000000000000 end 0x0000000000000000\n";
        let digitos = b"0123456789abcdef";
        for i in 0..16 {
            texto[34 + i] = digitos[((status >> (60 - i * 4)) & 0xf) as usize];
            texto[57 + i] = digitos[((endereco >> (60 - i * 4)) & 0xf) as usize];
        }
        if let Ok(texto) = core::str::from_utf8(&texto) {
            log_serial(texto);
        }
        None
    }
}

/// Escreve um texto na porta serial (COM1): log de diagnóstico do boot,
/// visível no QEMU com -serial. Não aparece na tela do criador.
///
/// Intuito: deixar um rastro de diagnóstico do boot sem sujar a tela de
/// abertura. Entrada: o texto. Saída: nenhuma. Efeito: escreve byte a
/// byte na porta serial COM1 (endereço de E/S 0x3F8, o padrão histórico
/// do PC). A instrução `out dx, al` é a forma de falar com hardware
/// antigo por "porta de E/S": dx diz QUAL porta, al leva o byte.
/// Limite honesto: não esperamos a porta ficar pronta entre bytes, então
/// em hardware real algum caractere pode se perder; no QEMU funciona e,
/// como é só diagnóstico, perder um caractere não quebra o boot.
/// `nomem, nostack, preserves_flags` promete ao compilador que a
/// instrução não mexe na memória, na pilha nem nas flags — sem essa
/// promessa ele teria que salvar/restaurar coisas à toa ao redor dela.
fn log_serial(texto: &str) {
    for byte in texto.bytes() {
        // SAFETY: porta serial COM1 (0x3F8), escrita de diagnóstico.
        unsafe {
            core::arch::asm!("out dx, al", in("dx") 0x3f8u16, in("al") byte,
                options(nomem, nostack, preserves_flags));
        }
    }
}

/// Lê o arquivo do kernel (EFI/BOOT/KERNEL.ELF) da partição de boot
/// para a memória e devolve (endereço, tamanho). `None` se algo falhar
/// — nesse caso o bootloader fica na abertura, sem kernel, em vez de
/// travar a máquina do criador.
///
/// Intuito: trazer os bytes crus do KERNEL.ELF para a RAM. Repare que
/// esta função NÃO interpreta o ELF; ela só lê o arquivo. Interpretar é
/// trabalho de `carregar_kernel_elf`, logo abaixo. Separar "ler" de
/// "interpretar" deixa cada função com um assunto só — e, se algo
/// falhar, o log serial diz em qual dos dois passos foi.
/// Entradas: boot services e o handle da nossa própria imagem.
/// Saída: (endereço físico do arquivo na RAM, tamanho em bytes).
/// Efeitos: reserva páginas para o arquivo; escreve no log serial.
/// Cada passo confere o status antes de seguir: qualquer falha devolve
/// `None` na hora (retorno antecipado), sem tentar continuar com um
/// ponteiro inválido — continuar seria o caminho para travar a máquina.
fn ler_arquivo_kernel(boot: &BootServices, imagem: Handle) -> Option<(u64, usize)> {
    // 1. Quem sou eu e de qual partição vim?
    let mut bruto: *mut c_void = core::ptr::null_mut();
    // SAFETY: GUID oficial do LoadedImage e ponteiro válido de saída.
    let status =
        unsafe { (boot.handle_protocol)(imagem, &LOADED_IMAGE_GUID, &mut bruto) };
    if status != STATUS_SUCCESS || bruto.is_null() {
        log_serial("[bootloader] sem LoadedImage\n");
        return None;
    }
    // SAFETY: o firmware entregou um LoadedImage válido do nosso handle.
    let device_handle = unsafe { (*(bruto as *const LoadedImage)).device_handle };

    // 2. Sistema de arquivos dessa partição e abertura do volume.
    let mut bruto_fs: *mut c_void = core::ptr::null_mut();
    // SAFETY: GUID oficial do SimpleFileSystem e ponteiro válido.
    let status =
        unsafe { (boot.handle_protocol)(device_handle, &SIMPLE_FS_GUID, &mut bruto_fs) };
    if status != STATUS_SUCCESS || bruto_fs.is_null() {
        log_serial("[bootloader] sem SimpleFileSystem\n");
        return None;
    }
    let fs = bruto_fs as *const SimpleFileSystem;
    let mut raiz: *mut File = core::ptr::null_mut();
    // SAFETY: fs válido do firmware; raiz recebe a pasta raiz do volume.
    let status = unsafe { ((*fs).open_volume)(fs, &mut raiz) };
    if status != STATUS_SUCCESS || raiz.is_null() {
        log_serial("[bootloader] nao abriu volume\n");
        return None;
    }

    // 3. Abre EFI\BOOT\KERNEL.ELF (caminhos UEFI usam barra invertida
    //    e texto UTF-16).
    // O caminho é montado letra a letra porque o UEFI usa texto UTF-16
    // (2 bytes por caractere, terminado em zero) e barra invertida como
    // separador — herança do mundo Windows/DOS. Escrever a string comum
    // do Rust aqui não funcionaria: o firmware leria os bytes errados e
    // procuraria um arquivo com nome sem sentido. O nome KERNEL.ELF é
    // um contrato com scripts/build-image.sh, que copia o kernel para
    // exatamente esse caminho dentro da imagem FAT; mudar um lado sem o
    // outro faz o boot cair no modo "sem kernel".
    let caminho: [u16; 20] = [
        b'E' as u16, b'F' as u16, b'I' as u16, b'\\' as u16, b'B' as u16, b'O' as u16,
        b'O' as u16, b'T' as u16, b'\\' as u16, b'K' as u16, b'E' as u16, b'R' as u16,
        b'N' as u16, b'E' as u16, b'L' as u16, b'.' as u16, b'E' as u16, b'L' as u16,
        b'F' as u16, 0,
    ];
    let mut arquivo: *mut File = core::ptr::null_mut();
    // SAFETY: raiz válida; modo 1 = somente leitura (EFI_FILE_MODE_READ).
    let status = unsafe { ((*raiz).open)(raiz, &mut arquivo, caminho.as_ptr(), 1, 0) };
    if status != STATUS_SUCCESS || arquivo.is_null() {
        log_serial("[bootloader] nao abriu KERNEL.ELF\n");
        return None;
    }

    // 4. Tamanho do arquivo: GetInfo com buffer folgado; o tamanho fica
    //    no deslocamento 8 da estrutura EFI_FILE_INFO.
    // Por que perguntar o tamanho ANTES de ler? Porque precisamos
    // reservar memória do tamanho certo antes da leitura: o firmware
    // escreve os bytes onde mandarmos, sem conferir se cabe. Ler para
    // um buffer pequeno demais corromperia a memória vizinha.
    // O GetInfo devolve uma estrutura EFI_FILE_INFO; declaramos só um
    // buffer de bytes folgado (256) e lemos o campo do tamanho no
    // deslocamento 8, onde a especificação diz que ele fica (depois do
    // campo de 8 bytes do tamanho da própria estrutura). Os 8 bytes são
    // remontados com from_le_bytes porque o UEFI grava números em
    // little-endian (byte menos significativo primeiro), igual ao x86.
    let mut info = [0u8; 256];
    let mut info_tamanho = info.len();
    // SAFETY: arquivo válido; buffer e tamanho passados por referência.
    let status = unsafe {
        ((*arquivo).get_info)(
            arquivo,
            &FILE_INFO_GUID,
            &mut info_tamanho,
            info.as_mut_ptr() as *mut c_void,
        )
    };
    if status != STATUS_SUCCESS {
        log_serial("[bootloader] GetInfo falhou\n");
        return None;
    }
    let tamanho = u64::from_le_bytes(info[8..16].try_into().ok()?) as usize;
    if tamanho == 0 {
        return None;
    }

    // 5. Reserva páginas para o arquivo inteiro e lê tudo de uma vez.
    // `div_ceil(4096)` arredonda o tamanho para cima em páginas: um
    // arquivo de 4097 bytes precisa de 2 páginas, não 1 — arredondar
    // para baixo deixaria o último byte fora da memória reservada.
    // Na leitura, `lidos` entra valendo "quero até `tamanho` bytes" e
    // sai valendo quantos bytes vieram de verdade; conferir os dois
    // iguais pega leitura curta (arquivo truncado, erro de disco...).
    // O `?` depois de reservar_paginas significa: se veio None, devolve
    // None desta função também, sem escrever o if na mão.
    let paginas = tamanho.div_ceil(4096);
    let endereco = reservar_paginas(boot, MEMORIA_DADOS_CARREGADOR, paginas, 0)?;
    let mut lidos = tamanho;
    // SAFETY: arquivo válido; buffer é a memória recém-reservada, com
    // tamanho suficiente para o arquivo inteiro.
    let status =
        unsafe { ((*arquivo).read)(arquivo, &mut lidos, endereco as *mut c_void) };
    if status != STATUS_SUCCESS || lidos != tamanho {
        log_serial("[bootloader] leitura do kernel falhou\n");
        return None;
    }
    Some((endereco, tamanho))
}

/// Interpreta o ELF do kernel e copia cada segmento carregável (PT_LOAD)
/// para o endereço físico que ele pede, zerando o resto (BSS).
/// Devolve o endereço de entrada (`_start` do kernel).
///
/// O que é um ELF? É o formato de executável do mundo Unix: um cabeçalho
/// diz onde fica a tabela de segmentos, e cada segmento diz "copie estes
/// bytes do arquivo para este endereço da memória". O kernel foi ligado
/// (linker) para endereços físicos baixos, então copiar e saltar basta —
/// paginação e memória virtual são lições das próximas entregas.
///
/// Intuito: transformar o arquivo em programa pronto para executar:
/// cada segmento carregável vai para o endereço físico que o linker
/// (kernel/linker.ld) escolheu para ele, e o BSS nasce zerado.
/// Entradas: boot services, endereço e tamanho do arquivo já na RAM.
/// Saída: o endereço de entrada (`_start` do kernel) ou `None`.
/// Efeitos: reserva páginas nos endereços dos segmentos e escreve
/// nelas. Se qualquer conferência falhar, devolve `None` e o
/// bootloader fica na abertura — nunca saltamos para um kernel pela
/// metade, porque isso travaria a máquina sem explicação na tela.
///
/// Passo a passo do formato ELF (os números são deslocamentos fixos
/// definidos pelo formato; é assim que qualquer carregador lê um ELF):
/// - Bytes 0..4: assinatura mágica 0x7F 'E' 'L' 'F'. Sem ela, não é ELF.
/// - Byte 4: classe (2 = 64 bits). Byte 5: ordem dos bytes (1 =
///   little-endian). Conferir os dois evita interpretar um executável
///   de outra arquitetura como se fosse o nosso kernel.
/// - Deslocamento 24 (u64): e_entry, o endereço da primeira instrução
///   a executar — o `_start` do kernel. É o que devolvemos no fim.
/// - Deslocamento 32 (u64): onde começa, dentro do arquivo, a tabela
///   de segmentos (program headers).
/// - Deslocamento 54 (u16): tamanho de cada entrada dessa tabela.
/// - Deslocamento 56 (u16): quantos segmentos a tabela tem.
/// Cada entrada da tabela descreve um segmento:
/// - +0  (u32): tipo. Só o tipo 1 (PT_LOAD) é para carregar na memória;
///   os outros são metadados (notas, pilha executável etc.) e pulamos.
/// - +8  (u64): deslocamento dos bytes dentro do arquivo.
/// - +16 (u64): endereço virtual (p_vaddr) — não usamos, porque ainda
///   não há paginação: virtual e físico são a mesma coisa por enquanto.
/// - +24 (u64): endereço físico (p_paddr) — é para cá que copiamos.
/// - +32 (u64): quantos bytes o arquivo traz (p_filesz).
/// - +40 (u64): quantos bytes o segmento ocupa na memória (p_memsz).
///   Se p_memsz > p_filesz, a diferença é o BSS: variáveis que nascem
///   zeradas. O arquivo economiza espaço não gravando zeros, e quem
///   carrega (nós) tem a obrigação de zerar essa parte. Se esquecêssemos,
///   o kernel acordaria com lixo de memória nas variáveis "zeradas" —
///   um dos bugs mais difíceis de caçar, porque muda a cada boot.
fn carregar_kernel_elf(boot: &BootServices, arquivo: u64, tamanho: usize) -> Option<u64> {
    // SAFETY: o arquivo foi lido inteiro para memória reservada acima;
    // lemos só dentro dos `tamanho` bytes conferidos a cada acesso.
    let dados = unsafe { core::slice::from_raw_parts(arquivo as *const u8, tamanho) };
    // Assinatura ELF e classe 64 bits, little-endian.
    if dados.len() < 64 || &dados[0..4] != b"\x7fELF" || dados[4] != 2 || dados[5] != 1 {
        log_serial("[bootloader] ELF invalido\n");
        return None;
    }
    // Atalhos de leitura: montam um número a partir dos bytes crus do
    // arquivo, sempre little-endian. São closures (funções curtinhas
    // definidas aqui dentro) porque só fazem sentido neste contexto,
    // lendo deste arquivo. O `unwrap` é seguro porque conferimos os
    // limites antes de cada leitura (tamanho mínimo do cabeçalho e
    // `pos + 56` dentro do arquivo, no laço abaixo).
    let ler_u16 = |pos: usize| u16::from_le_bytes(dados[pos..pos + 2].try_into().unwrap());
    let ler_u32 = |pos: usize| u32::from_le_bytes(dados[pos..pos + 4].try_into().unwrap());
    let ler_u64 = |pos: usize| u64::from_le_bytes(dados[pos..pos + 8].try_into().unwrap());
    let entrada = ler_u64(24);
    let tabela = ler_u64(32) as usize;
    let tamanho_entrada = ler_u16(54) as usize;
    let total_segmentos = ler_u16(56) as usize;

    // Até onde já reservamos páginas: segmentos vizinhos podem dividir
    // a mesma página, e o firmware recusa reservar o que já é nosso.
    let mut fim_reservado = 0u64;
    for i in 0..total_segmentos {
        let pos = tabela + i * tamanho_entrada;
        if pos + 56 > dados.len() {
            return None;
        }
        let tipo = ler_u32(pos);
        if tipo != 1 {
            continue; // só PT_LOAD interessa; o resto é metadado
        }
        let deslocamento = ler_u64(pos + 8) as usize;
        let destino = ler_u64(pos + 24); // p_paddr: endereço físico
        let bytes_arquivo = ler_u64(pos + 32) as usize;
        let bytes_memoria = ler_u64(pos + 40) as usize;
        if deslocamento + bytes_arquivo > dados.len() || bytes_memoria < bytes_arquivo {
            return None;
        }
        // Por que tanto cuidado com alinhamento e com `fim_reservado`?
        // O firmware só reserva PÁGINAS INTEIRAS (múltiplos de 4 KiB),
        // mas um segmento pode começar no meio de uma página. Então:
        // 1. `destino & !0xfff` apaga os 12 bits baixos do endereço,
        //    arredondando para o começo da página que contém o segmento.
        // 2. A conta de páginas soma o pedaço antes do segmento (do
        //    começo da página até `destino`) com o tamanho dele, e
        //    arredonda para cima: a reserva cobre o segmento inteiro.
        // 3. Segmentos vizinhos podem dividir a mesma página (o fim de
        //    um e o começo do outro). Pedir ao firmware uma página que
        //    já reservamos devolve erro — por isso `fim_reservado`
        //    lembra até onde já reservamos e só pedimos as páginas
        //    NOVAS, a partir do maior entre o começo deste segmento e
        //    o fim do que já é nosso. Isto pressupõe segmentos em ordem
        //    crescente de endereço, que é como o linker os emite a
        //    partir do kernel/linker.ld (.text, .rodata, .data, .bss).
        // Reserva as páginas do segmento no endereço que ele pede,
        // alinhando para baixo: o firmware só reserva páginas inteiras,
        // e nem todo segmento começa numa fronteira de página.
        let destino_pagina = destino & !0xfff;
        let paginas = (destino - destino_pagina) as usize;
        let paginas = (paginas + bytes_memoria).div_ceil(4096);
        let fim_segmento = destino_pagina + paginas as u64 * 4096;
        if fim_segmento > fim_reservado {
            let inicio_reserva = destino_pagina.max(fim_reservado);
            let paginas_novas = ((fim_segmento - inicio_reserva) / 4096) as usize;
            if reservar_paginas(boot, MEMORIA_DADOS_CARREGADOR, paginas_novas, inicio_reserva)
                .is_none()
            {
                log_serial("[bootloader] sem memoria p/ segmento do kernel\n");
                return None;
            }
            fim_reservado = fim_segmento;
        }
        // A cópia em si, em duas metades que precisam andar juntas:
        // primeiro os bytes que o arquivo traz, depois zeros no resto
        // (BSS). `copy_nonoverlapping` é o memcpy do Rust: rápido e sem
        // conferir nada — por isso só é chamado depois de todas as
        // conferências de limite acima. Trocar a ordem (zerar depois de
        // copiar por cima) apagaria o começo do segmento.
        // SAFETY: destino é a memória recém-reservada para este segmento
        // e a origem está dentro do arquivo conferido acima.
        unsafe {
            core::ptr::copy_nonoverlapping(
                dados.as_ptr().add(deslocamento),
                destino as *mut u8,
                bytes_arquivo,
            );
            // O que o arquivo não traz (BSS: variáveis zeradas) nasce zero.
            core::ptr::write_bytes(
                (destino as *mut u8).add(bytes_arquivo),
                0,
                bytes_memoria - bytes_arquivo,
            );
        }
    }
    Some(entrada)
}

/// Lê a hora do relógio do firmware (RTC) para o BootInfo.
/// Se falhar, devolve `valida = 0` e o kernel mostra que não leu.
///
/// Intuito: fotografar a data/hora no instante do boot e entregar ao
/// kernel, que ainda não tem driver de RTC próprio.
/// Entrada: a tabela do sistema (de onde sai o runtime services).
/// Saída: `HoraBoot` preenchida, ou zerada com `valida = 0`.
/// Por que ler ANTES de sair dos boot services, se o GetTime é um
/// runtime service (continuaria vivo depois)? Porque antes da saída
/// tudo é mais simples e seguro: depois, chamar o firmware exige
/// cuidados extras (mapeamento de memória virtual etc.) que são lição
/// de outra entrega. E por que a bandeira `valida` em vez de inventar
/// uma hora qualquer em caso de erro? Porque hora errada com cara de
/// certa engana; `valida = 0` deixa o kernel mostrar honestamente que
/// não conseguiu ler. O segundo argumento nulo é o "fuso horário" que
/// a especificação permite não pedir.
fn ler_hora(sistema: &SystemTable) -> HoraBoot {
    let mut tempo = EfiTime::default();
    // SAFETY: runtime_services veio da tabela do sistema; tempo é um
    // buffer válido para o firmware escrever a data/hora.
    let status = unsafe {
        ((*sistema.runtime_services).get_time)(&mut tempo, core::ptr::null_mut())
    };
    if status != STATUS_SUCCESS {
        return HoraBoot::default();
    }
    HoraBoot {
        ano: tempo.ano,
        mes: tempo.mes,
        dia: tempo.dia,
        hora: tempo.hora,
        minuto: tempo.minuto,
        segundo: tempo.segundo,
        valida: 1,
    }
}

/// Monta o mapa de memória traduzido para o kernel e sai dos boot
/// services, no laço que a especificação exige: ler o mapa, tentar
/// sair com a chave dele e, se a chave envelheceu (alguém alocou
/// memória no meio), ler de novo. Devolve (endereço do vetor de
/// regiões, quantidade) já com os boot services encerrados — depois
/// desta função, nada do firmware pode ser chamado.
///
/// Intuito: fazer a ÚLTIMA conversa com o firmware e sair dela com o
/// mapa de memória já traduzido para o vocabulário do 4UOS.
/// Entradas: boot services e o handle da nossa imagem.
/// Saída: (endereço do vetor de RegiaoMemoria, quantidade de regiões),
/// já com os boot services ENCERRADOS; ou `None` se não conseguiu.
/// Efeito colateral enorme e irreversível: depois do sucesso, o
/// firmware não ajuda mais — nada de Stall, teclado do UEFI, arquivos
/// ou alocação. É por isso que esta função é chamada só no fim do
/// `efi_main`, com tudo já pronto (kernel carregado, pilha reservada,
/// hora lida). Chamar cedo demais quebraria tudo que vem depois.
///
/// Por que um LAÇO, e não uma chamada só? A especificação exige que o
/// ExitBootServices receba a "chave" (map key) da leitura mais recente
/// do mapa de memória. A chave é como um número de versão: QUALQUER
/// alocação/liberação de memória muda o mapa e invalida a chave
/// anterior. Se tentarmos sair com chave velha, o firmware recusa —
/// e com razão: sairíamos com um mapa que não corresponde à realidade,
/// e o kernel poderia pisar em memória ocupada. O laço é o protocolo
/// oficial: ler o mapa, traduzir, tentar sair com aquela chave; se
/// recusar, o mapa mudou no meio do caminho, então lê de novo e repete.
/// O limite de 8 tentativas evita laço infinito numa máquina estranha;
/// na prática, a primeira ou a segunda tentativa já sai.
///
/// Detalhe de ordem que faz o laço funcionar: os dois buffers (o do
/// mapa cru, 64 KiB, e o vetor traduzido, 4 páginas) são reservados
/// ANTES do laço. Se alocássemos dentro do laço, depois de ler o mapa,
/// a nossa própria alocação invalidaria a chave que acabamos de ler —
/// e nunca sairíamos. Dentro do laço só escrevemos em memória que já
/// é nossa, sem alocar nada.
fn mapa_e_sair_dos_boot_services(
    boot: &BootServices,
    imagem: Handle,
) -> Option<(u64, u32)> {
    // Buffer folgado para o mapa cru do firmware.
    let mut buffer: *mut c_void = core::ptr::null_mut();
    // SAFETY: AllocatePool do firmware, buffer de saída válido.
    let status = unsafe { (boot.allocate_pool)(MEMORIA_DADOS_CARREGADOR, 64 * 1024, &mut buffer) };
    if status != STATUS_SUCCESS || buffer.is_null() {
        return None;
    }
    // Vetor traduzido que o kernel vai ler (páginas reservadas).
    let vetor = reservar_paginas(boot, MEMORIA_DADOS_CARREGADOR, 4, 0)?;

    for _tentativa in 0..8 {
        let mut tamanho = 64 * 1024usize;
        let mut chave = 0usize;
        let mut tamanho_descritor = 0usize;
        let mut versao_descritor = 0u32;
        // SAFETY: buffer de 64 KiB reservado acima; os demais são
        // ponteiros válidos para o firmware escrever os resultados.
        let status = unsafe {
            (boot.get_memory_map)(
                &mut tamanho,
                buffer as *mut u8,
                &mut chave,
                &mut tamanho_descritor,
                &mut versao_descritor,
            )
        };
        if status != STATUS_SUCCESS || tamanho_descritor == 0 {
            return None;
        }
        // Como ler o mapa cru: ele é uma sequência de descritores de
        // tamanho variável (`tamanho_descritor` diz o passo entre um e
        // outro — NÃO assuma um tamanho fixo, o firmware pode usar
        // descritores maiores que o mínimo da especificação). Em cada
        // descritor lemos três campos nos deslocamentos da spec:
        // tipo (u32 em 0), endereço inicial (u64 em 8) e quantidade de
        // páginas (u64 em 24). A tradução de tipos é propositalmente
        // simples nesta entrega:
        // - 7 (ConventionalMemory, RAM livre de verdade) vira
        //   MEMORIA_LIVRE: é onde o kernel poderá alocar no futuro.
        // - 5/6 (código/dados de runtime do firmware) e 11/12 (memória
        //   mapeada de dispositivos) viram MEMORIA_PRESERVAR: mexer ali
        //   quebra o firmware ou fala com hardware sem querer.
        // - Todo o resto (reservado, bootloader, boot services, ACPI...)
        //   mantém o código original do UEFI, para o kernel aprender a
        //   distinguir depois, sem perder informação na tradução.
        // O teto de 256 regiões é folgado para máquinas reais e cabe com
        // sobra nas 4 páginas do vetor; ele existe para nunca escrevermos
        // além do buffer reservado, mesmo num firmware esquisito.
        // Traduz cada descritor do firmware para RegiaoMemoria:
        // tipo 7 (ConventionalMemory) vira MEMORIA_LIVRE; runtime e
        // dispositivos viram MEMORIA_PRESERVAR; o resto mantém o código
        // do UEFI para o kernel aprender a distinguir depois.
        let total = tamanho / tamanho_descritor;
        let mut escritas = 0u32;
        for i in 0..total.min(256) {
            let base = buffer as usize + i * tamanho_descritor;
            // SAFETY: descritores dentro do mapa que o firmware acabou
            // de escrever no buffer; campos nos deslocamentos da spec
            // (tipo u32 em 0, início u64 em 8, páginas u64 em 24).
            let (tipo, inicio, paginas) = unsafe {
                (
                    *(base as *const u32),
                    *((base + 8) as *const u64),
                    *((base + 24) as *const u64),
                )
            };
            let tipo_traduzido = match tipo {
                7 => MEMORIA_LIVRE,
                5 | 6 | 11 | 12 => MEMORIA_PRESERVAR,
                outro => outro,
            };
            // SAFETY: vetor reservado com 4 páginas (256 regiões cabem).
            unsafe {
                *((vetor as *mut RegiaoMemoria).add(escritas as usize)) = RegiaoMemoria {
                    inicio,
                    paginas,
                    tipo: tipo_traduzido,
                    _reservado: 0,
                };
            }
            escritas += 1;
        }
        // Tenta sair com a chave deste mapa. Se falhar, o mapa mudou
        // (nossa própria tradução alocou algo): lê de novo e repete.
        // SAFETY: ExitBootServices com nosso handle e a chave do mapa.
        let status = unsafe { (boot.exit_boot_services)(imagem, chave) };
        if status == STATUS_SUCCESS {
            return Some((vetor, escritas));
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Tela: desenho seguro por cima do framebuffer
// ---------------------------------------------------------------------------
//
// A ideia desta seção é confinar o `unsafe` num único lugar: só
// `Tela::escrever` toca a memória de vídeo de verdade. Todo o resto
// (preencher fundo, escalar a logo, misturar texto) é Rust seguro que
// pede pixels a essa única porta. Se um dia o desenho quebrar, o
// suspeito número um é um só — e o kernel repete o mesmo desenho de
// responsabilidades do lado dele, com o framebuffer recebido no
// BootInfo.

/// Uma cor como a gente pensa nela: vermelho, verde e azul, 0..255
/// cada. Guardamos assim, e não já no formato da tela, porque a ordem
/// dos bytes na memória de vídeo varia (RGB ou BGR, conforme o GOP) —
/// a conversão acontece num lugar só, em `Tela::escrever`. O
/// `Clone, Copy` deixa a cor ser passada por valor, como um número,
/// sem empréstimo nem cópia manual.
#[derive(Clone, Copy)]
struct Cor {
    r: u8,
    g: u8,
    b: u8,
}

const PRETO: Cor = Cor { r: 0, g: 0, b: 0 };
const BRANCO: Cor = Cor { r: 0xf7, g: 0xf4, b: 0xff };
const LILAS: Cor = Cor { r: 0xc9, g: 0xb8, b: 0xe8 };
const ROXO_SUAVE: Cor = Cor { r: 0x9d, g: 0x8c, b: 0xc7 };

/// Tudo que precisamos saber da tela para desenhar nela.
/// - `base`: endereço físico do primeiro pixel (framebuffer do GOP).
///   É ponteiro cru porque é memória de hardware, não memória comum:
///   escrever ali acende pixel, não guarda variável.
/// - `largura`/`altura`: resolução visível, em pixels.
/// - `passo`: quantos pixels uma linha ocupa NA MEMÓRIA (pode passar
///   da largura visível — ver GopModeInfo). O endereço do pixel (x, y)
///   é `base[y * passo + x]`; usar a largura no lugar do passo é o
///   erro que entorta a imagem inteira.
/// - `formato_bgr`: a ordem dos canais dentro de cada pixel de 4 bytes.
/// Estes cinco dados são exatamente os que viajam no BootInfo: o kernel
/// reconstrói a "mesma" Tela do outro lado e continua desenhando.
struct Tela {
    base: *mut u32,
    largura: u32,
    altura: u32,
    /// Pixels por linha na memória (pode ser maior que a largura visível).
    passo: u32,
    formato_bgr: bool,
}

impl Tela {
    /// Escreve um único pixel na tela, na posição (x, y).
    /// É a única porta de saída gráfica do bootloader: tudo que aparece
    /// na tela passa por aqui, pixel a pixel, direto na memória de vídeo.
    ///
    /// Intuito: pintar um pixel, com segurança. Entradas: posição e cor.
    /// Saída: nenhuma. Efeito: um pixel muda na tela (ou nada, se a
    /// posição estiver fora da área visível).
    /// Passo a passo:
    /// 1. Recorte: x/y fora da tela são ignorados em silêncio. Isso
    ///    permite a quem desenha (logo centralizada, texto) não se
    ///    preocupar com bordas em telas menores — o excesso some em vez
    ///    de escrever fora do framebuffer e corromper memória alheia.
    /// 2. Empacotamento: os três canais viram um número de 32 bits, na
    ///    ordem que o GOP anunciou. Em BGR, o byte menos significativo é
    ///    o azul; em RGB, é o vermelho. Trocar essa ordem não quebra o
    ///    boot, mas troca vermelho por azul na tela inteira (a logo roxa
    ///    ficaria azulada) — por isso a conversão mora só aqui.
    /// 3. A escrita é `write_volatile`: avisa o compilador que aquele
    ///    endereço é hardware, não memória comum. Sem o volatile, o
    ///    compilador poderia achar a escrita inútil (ninguém lê de volta)
    ///    e removê-la, ou juntar escritas — e a tela ficaria preta com o
    ///    código "certo". Volatile garante: cada escrita acontece, na
    ///    ordem escrita, direto no framebuffer.
    fn escrever(&self, x: u32, y: u32, cor: Cor) {
        if x >= self.largura || y >= self.altura {
            return;
        }
        let (r, g, b) = (cor.r as u32, cor.g as u32, cor.b as u32);
        let valor = if self.formato_bgr {
            b | (g << 8) | (r << 16)
        } else {
            r | (g << 8) | (b << 16)
        };
        let indice = (y * self.passo + x) as usize;
        // SAFETY: x/y foram recortados para dentro da área visível do
        // framebuffer que o firmware entregou via GOP, 4 bytes por pixel.
        unsafe {
            core::ptr::write_volatile(self.base.add(indice), valor);
        }
    }

    /// Pinta a tela inteira de uma cor só (o fundo preto do conceito).
    ///
    /// Intuito: apagar a tela para um fundo limpo antes de desenhar uma
    /// vista nova (abertura ou modo detalhado). Sem apagar, os pixels da
    /// vista anterior ficariam aparecendo nos vãos da nova. É um laço
    /// simples sobre todos os pixels; em tela grande são milhões de
    /// escritas, mas acontece só na troca de vista, não por frame.
    fn preencher(&self, cor: Cor) {
        for y in 0..self.altura {
            for x in 0..self.largura {
                self.escrever(x, y, cor);
            }
        }
    }

    /// Desenha um frame da animação da logo, escalado para `destino` px,
    /// com amostragem bilinear (suave, sem serrilhado).
    ///
    /// `indices` é o frame já decodificado: 1 byte por pixel, apontando
    /// para uma cor da `paleta` (256 cores RGB). Bilinear mistura as
    /// CORES dos 4 pixels vizinhos — nunca os índices, que são só
    /// etiquetas sem significado numérico.
    ///
    /// Intuito: desenhar um frame da animação no tamanho que a tela pede
    /// (a arte guardada tem 480x480; na tela ela pode ocupar mais ou
    /// menos), sem serrilhado e sem cortar a cauda orbital.
    /// Entradas: paleta, frame decodificado (índices), centro x, topo e
    /// lado do quadrado de destino. Saída: nenhuma; efeito: a região da
    /// logo é repintada. O resto da tela (textos) não é tocado — é por
    /// isso que só a logo se mexe e os textos ficam parados.
    ///
    /// Como o conjunto funciona, passo a passo:
    /// 1. Para cada pixel de DESTINO (na tela), calculamos onde ele cai
    ///    na imagem ORIGINAL. A conta é em ponto fixo multiplicado por
    ///    256: a parte inteira diz o pixel original, e o resto (0..255)
    ///    diz "quão perto" estamos do pixel vizinho. Ponto fixo evita
    ///    número de ponto flutuante, que no boot exigiria habilitar a
    ///    unidade de float do processador — trabalho e risco à toa aqui.
    /// 2. Pegamos as cores dos 4 pixels originais ao redor desse ponto
    ///    (via paleta: índice -> RGB) e misturamos com pesos: quem está
    ///    mais perto pesa mais. É a interpolação bilinear. Misturar os
    ///    ÍNDICES seria um erro grave: índice 10 e índice 200 não têm
    ///    relação de cor; a média deles apontaria para uma cor qualquer
    ///    da paleta. Só cor se mistura com cor.
    /// 3. Os pesos somam sempre 256 em cada eixo (256-fx e fx), e a
    ///    divisão final por 65536 (256*256) traz o resultado de volta
    ///    para a faixa 0..255 de cada canal.
    /// 4. Os `.min(...)` nas bordas prendem a leitura dentro da imagem:
    ///    no último pixel, o "vizinho da direita" é ele mesmo. Sem isso,
    ///    leríamos fora do frame e pintaríamos lixo na borda da logo.
    /// A closure `cor` existe para não repetir a consulta à paleta quatro
    /// vezes por pixel; ela captura `indices` e `paleta` do ambiente.
    fn frame_da_logo(
        &self,
        paleta: &[u8],
        indices: &[u8],
        centro_x: i32,
        topo: i32,
        destino: u32,
    ) {
        let (origem_l, origem_a) = assets::ANIMACAO;
        let inicio_x = centro_x - destino as i32 / 2;
        // Cor RGB de um pixel do frame, via paleta.
        let cor = |x: usize, y: usize| -> [u32; 3] {
            let indice = indices[y * origem_l as usize + x] as usize;
            [
                paleta[indice * 3] as u32,
                paleta[indice * 3 + 1] as u32,
                paleta[indice * 3 + 2] as u32,
            ]
        };
        for dy in 0..destino {
            // Coordenada na imagem original, em ponto fixo (x256).
            let oy = (dy * origem_a * 256 / destino).min((origem_a - 1) * 256);
            let (y0, fy) = ((oy / 256) as usize, (oy % 256) as u32);
            let y1 = (y0 + 1).min(origem_a as usize - 1);
            for dx in 0..destino {
                let ox = (dx * origem_l * 256 / destino).min((origem_l - 1) * 256);
                let (x0, fx) = ((ox / 256) as usize, (ox % 256) as u32);
                let x1 = (x0 + 1).min(origem_l as usize - 1);
                let (c00, c10, c01, c11) = (cor(x0, y0), cor(x1, y0), cor(x0, y1), cor(x1, y1));
                let mut canais = [0u8; 3];
                for c in 0..3 {
                    let cima = c00[c] * (256 - fx) + c10[c] * fx;
                    let baixo = c01[c] * (256 - fx) + c11[c] * fx;
                    canais[c] = ((cima * (256 - fy) + baixo * fy) / 65536).min(255) as u8;
                }
                let x = inicio_x + dx as i32;
                let y = topo + dy as i32;
                if x >= 0 && y >= 0 {
                    self.escrever(
                        x as u32,
                        y as u32,
                        Cor {
                            r: canais[0],
                            g: canais[1],
                            b: canais[2],
                        },
                    );
                }
            }
        }
    }

    /// Desenha um texto a partir da máscara alpha pré-renderizada, com a
    /// cor misturada sobre o fundo preto — bordas suaves, nada quadrado.
    ///
    /// Intuito: carimbar um texto já renderizado (máscara alpha) na cor
    /// pedida, centralizado em `centro_x`. `texto_em` faz o mesmo com o
    /// canto esquerdo fixo, para o modo detalhado alinhar à esquerda.
    /// A mistura é `canal * alpha / 255`: alpha 255 pinta a cor cheia,
    /// alpha 0 não pinta nada (e pulamos o pixel), e os valores do meio
    /// — as bordas das letras, onde a fonte suavizou — pintam a cor
    /// proporcionalmente escurecida. Limite honesto: a conta pressupõe
    /// fundo PRETO, porque escurecer a cor só equivale a misturar com o
    /// fundo se o fundo for preto. No conceito aprovado o fundo é preto,
    /// então funciona; desenhar texto sobre foto exigiria ler o pixel de
    /// baixo e misturar de verdade.
    fn texto(&self, mascara: &[u8], dimensoes: (u32, u32), centro_x: i32, topo: i32, cor: Cor) {
        let inicio_x = centro_x - dimensoes.0 as i32 / 2;
        self.texto_em(mascara, dimensoes, inicio_x, topo, cor);
    }

    /// Mesmo desenho de texto, mas com o canto esquerdo em `inicio_x`
    /// (o modo detalhado alinha as mensagens à esquerda, como um log).
    fn texto_em(&self, mascara: &[u8], dimensoes: (u32, u32), inicio_x: i32, topo: i32, cor: Cor) {
        let (largura, altura) = dimensoes;
        for y in 0..altura {
            for x in 0..largura {
                let alpha = mascara[(y * largura + x) as usize] as u32;
                if alpha == 0 {
                    continue;
                }
                let misturar = |canal: u8| (canal as u32 * alpha / 255) as u8;
                let px = inicio_x + x as i32;
                let py = topo + y as i32;
                if px >= 0 && py >= 0 {
                    self.escrever(
                        px as u32,
                        py as u32,
                        Cor {
                            r: misturar(cor.r),
                            g: misturar(cor.g),
                            b: misturar(cor.b),
                        },
                    );
                }
            }
        }
    }
}

/// Monta a parte FIXA da tela de abertura: fundo, nome, subtítulo e dica.
/// Layout idêntico ao conceito aprovado: fundo preto, logo grande
/// centralizada (desenhada frame a frame pelo loop da animação), nome
/// branco abaixo, subtítulo lilás e dica no rodapé. Sem círculo girando.
/// Devolve o estado inicial da animação (onde a logo fica na tela).
///
/// Intuito: montar a vista da abertura e dizer onde a logo mora nela.
/// Entrada: a tela. Saída: o `EstadoAnimacao` inicial (frame 0 e a
/// geometria da logo), que depois viaja no BootInfo para o kernel
/// continuar a animação no mesmo lugar. Efeito: fundo e textos pintados.
/// As medidas são proporcionais à tela (logo com ~60% da altura, topo a
/// 8% etc.), nunca pixels fixos: o mesmo código serve para 800x600 do
/// QEMU e para um monitor Full HD, mantendo o layout do conceito. O
/// `.min` no tamanho da logo impede que, numa tela larga e baixa (ou o
/// contrário), ela estoure a largura e corte a cauda orbital.
fn desenhar_tela_inicial(tela: &Tela) -> EstadoAnimacao {
    let centro_x = tela.largura as i32 / 2;
    // Logo proporcional à altura da tela (no conceito, ~60% da altura).
    let logo_tamanho = (tela.altura * 60 / 100).min(tela.largura * 75 / 100);
    let logo_topo = tela.altura as i32 * 8 / 100;

    tela.preencher(PRETO);

    let nome_topo = logo_topo + logo_tamanho as i32 + tela.altura as i32 * 3 / 100;
    tela.texto(TITULO_ALPHA, assets::TITULO, centro_x, nome_topo, BRANCO);
    tela.texto(
        SUBTITULO_ALPHA,
        assets::SUBTITULO,
        centro_x,
        nome_topo + assets::TITULO.1 as i32 + 18,
        LILAS,
    );
    tela.texto(
        DICA_ALPHA,
        assets::DICA,
        centro_x,
        tela.altura as i32 - assets::DICA.1 as i32 - 36,
        ROXO_SUAVE,
    );

    EstadoAnimacao {
        frame_atual: 0,
        centro_x,
        topo: logo_topo,
        tamanho: logo_tamanho,
    }
}

/// Desenha o modo detalhado: fundo preto, título e as mensagens reais
/// do boot alinhadas à esquerda, como o log do Linux. É a vista que o
/// Esc revela durante a abertura (RF-03); Esc de novo volta.
///
/// Intuito: trocar a vista inteira pelas mensagens do boot. Como os
/// textos são máscaras pré-renderizadas, as mensagens são fixas (as
/// mesmas que gerar-assets.py renderizou); mensagens com números reais
/// (memória, hora) são trabalho do kernel, que tem fonte por caractere.
/// A última linha é a dica de voltar: ganha cor lilás e um respiro
/// maior para se separar das mensagens, como um rodapé.
fn desenhar_detalhado(tela: &Tela) {
    tela.preencher(PRETO);
    let margem_x = tela.largura as i32 * 8 / 100;
    let mut y = tela.altura as i32 * 10 / 100;
    tela.texto_em(DETALHE_TITULO_ALPHA, assets::DETALHE_TITULO, margem_x, y, BRANCO);
    y += assets::DETALHE_TITULO.1 as i32 + 36;
    for (i, (mascara, dimensoes)) in DETALHE_LINHAS.iter().enumerate() {
        // Última linha é a dica de voltar: lilás, separada das mensagens.
        let (cor, espaco) = if i == DETALHE_LINHAS.len() - 1 {
            y += 18;
            (LILAS, 0)
        } else {
            (BRANCO, 14)
        };
        tela.texto_em(mascara, *dimensoes, margem_x, y, cor);
        y += dimensoes.1 as i32 + espaco;
    }
}

/// Pergunta ao firmware se o Esc foi apertado desde a última leitura.
///
/// Lê teclas até a fila esvaziar (descartando as outras: nesta entrega
/// só o Esc importa) e devolve `true` se algum Esc apareceu. Sem tecla,
/// o firmware responde "não pronto" e devolvemos `false` na hora —
/// nunca travamos esperando, porque a animação precisa continuar.
///
/// Intuito: perguntar "o Esc foi apertado?" sem parar o mundo.
/// Entrada: o teclado do firmware. Saída: true se algum Esc estava na
/// fila. Efeito: consome as teclas da fila (as outras são descartadas —
/// nesta fase só o Esc importa; guardar as outras exigiria uma fila
/// nossa sem uso).
/// Como funciona: `read_key_stroke` NÃO espera tecla: se a fila estiver
/// vazia, ele devolve erro ("não pronto") na hora. Então lemos em laço
/// até dar erro — drenamos a fila inteira de uma vez, porque se a
/// pessoa apertou várias teclas, o Esc pode estar no meio delas, e
/// deixar teclas velhas na fila faria o próximo Esc "fantasma" fechar
/// a vista sozinho. Teclas especiais vêm em `scan_code` (Esc = 0x17 na
/// especificação); letras e números viriam em `unicode_char`.
fn esc_pressionado(con_in: *const SimpleTextInput) -> bool {
    if con_in.is_null() {
        return false;
    }
    let mut achou_esc = false;
    loop {
        let mut tecla = InputKey::default();
        // SAFETY: con_in veio da tabela do sistema do firmware e
        // `tecla` é um buffer válido para ele escrever a tecla lida.
        let status = unsafe { ((*con_in).read_key_stroke)(con_in, &mut tecla) };
        if status != STATUS_SUCCESS {
            break; // fila vazia (ou erro): nada mais para ler agora
        }
        if tecla.scan_code == SCAN_ESC {
            achou_esc = true;
        }
    }
    achou_esc
}

/// Espera `ms` milissegundos vigiando o teclado em fatias de 5 ms.
/// Devolve `true` se o Esc foi apertado durante a espera — é assim que
/// a abertura responde ao Esc sem parar a animação para esperar tecla.
///
/// Intuito: esperar a duração de um frame da animação, mas de olho no
/// teclado. Entradas: boot services, teclado e quantos milissegundos.
/// Saída: true se o Esc apareceu durante a espera.
/// O truque do conjunto: em vez de dormir os ~80 ms do frame de uma vez
/// (e só perceber o Esc no frame seguinte, com atraso visível), dormimos
/// em fatias de 5 ms com o `Stall` do firmware e, entre uma fatia e
/// outra, perguntamos pelo Esc. Resultado: a animação mantém o ritmo
/// original do GIF e o Esc responde em no máximo ~5 ms. O custo é
/// acordar algumas vezes por frame para perguntar — barato no boot.
/// `Stall` conta em MICROSSEGUNDOS, por isso o `* 1000`: trocar a
/// unidade faria a animação rodar mil vezes mais rápido ou mais devagar.
fn esperar_com_esc(boot: &BootServices, con_in: *const SimpleTextInput, ms: u32) -> bool {
    let mut restante = ms;
    while restante > 0 {
        if esc_pressionado(con_in) {
            return true;
        }
        let fatia = restante.min(5);
        // SAFETY: Stall é a espera oficial do firmware (microssegundos).
        unsafe {
            (boot.stall)(fatia as usize * 1000);
        }
        restante -= fatia;
    }
    esc_pressionado(con_in)
}

/// Fica no modo detalhado até o Esc ser apertado de novo.
/// Antes, espera 300 ms drenando a fila: sem isso, o mesmo aperto que
/// abriu o modo detalhado (ou a repetição ao segurar a tecla) fecharia
/// a tela na mesma hora.
///
/// Intuito: segurar o modo detalhado na tela até o próximo Esc, sem
/// piscar de volta sozinho. O conjunto é: esperar 300 ms drenando a
/// fila (o aperto que ABRIU a vista, e a repetição automática ao segurar
/// a tecla, são descartados aqui), depois perguntar a cada 50 ms até vir
/// um Esc novo, e por fim drenar mais 300 ms para esse Esc de saída não
/// reabrir a vista ao voltar para a abertura. Sem essas drenagens, um
/// único aperto atravessaria as duas vistas e a pessoa nunca veria o
/// modo detalhado — o clássico problema de "a tecla valeu duas vezes".
fn aguardar_esc_para_voltar(boot: &BootServices, con_in: *const SimpleTextInput) {
    let _ = esperar_com_esc(boot, con_in, 300);
    while !esperar_com_esc(boot, con_in, 50) {}
    let _ = esperar_com_esc(boot, con_in, 300);
}

/// Buffer do frame atual já decodificado (índices de paleta, 1 byte por
/// pixel). Fica em memória estática porque 480x480 = 230.400 bytes é
/// grande demais para a pilha do bootloader com segurança.
///
/// SAFETY do `static mut`: no boot só existe UMA linha de execução (sem
/// threads, sem interrupções nossas mexendo aqui), então ninguém acessa
/// este buffer ao mesmo tempo que o loop da animação.
static mut FRAME_ATUAL: [u8; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize] =
    [0; (assets::ANIMACAO.0 * assets::ANIMACAO.1) as usize];

/// Decodifica o próximo frame da animação por cima do frame anterior.
///
/// O formato (scripts/gerar-assets.py) guarda cada frame como DELTA
/// (XOR) contra o anterior, comprimido com um RLE simples:
///   - byte 0x00 + contagem u16: N pixels iguais ao frame anterior;
///   - byte N (1..255): seguem N bytes literais de delta.
/// Aplicar o delta é XOR byte a byte no buffer do frame atual — o que
/// não mudou tem delta zero e continua igual. Devolve a posição no
/// arquivo logo depois deste frame, para o próximo ser lido em sequência.
/// O primeiro frame é delta contra o buffer zerado (tela preta).
///
/// Intuito: avançar a animação um frame, gastando pouca memória e
/// pouco código. Entradas: os bytes de animacao.bin, a posição onde o
/// próximo frame começa e o buffer do frame atual. Saída: a posição
/// logo depois deste frame (para a próxima chamada continuar dali).
/// Efeito: o buffer passa a conter o frame novo, pronto para desenhar.
///
/// Por que delta XOR + RLE, e não guardar os 60 frames inteiros?
/// 60 frames de 480x480 dariam ~13,8 milhões de bytes crus. Mas entre
/// um frame e o seguinte quase nada muda (só a luz andando no rabo):
/// o XOR entre o frame novo e o anterior é zero onde nada mudou, e
/// sequências longas de zero comprimem a quase nada com o RLE. O XOR
/// tem uma propriedade perfeita para isso: aplicar o mesmo delta de
/// novo desfaz a operação (a ^ b ^ b = a), então decodificar é repetir
/// a mesma conta da codificação, sem tabela nem estado extra.
/// O formato, byte a byte (quem grava é scripts/gerar-assets.py):
/// - Cada frame começa com o tamanho comprimido dele (u32 little-endian):
///   é assim que sabemos onde ele termina e o próximo começa, sem
///   precisar de índice separado.
/// - Token 0x00 + contagem u16: "os próximos N pixels são iguais ao
///   frame anterior" — só avançamos o cursor, sem tocar no buffer.
/// - Token N (1..255): seguem N bytes literais de delta, e cada um é
///   aplicado com XOR no pixel correspondente.
/// Repare que o buffer NUNCA é apagado entre frames do mesmo ciclo: é
/// justamente o frame anterior que serve de base para o delta. Zerar no
/// meio do ciclo destruiria a imagem. A zeragem só acontece ao
/// RECOMEÇAR o ciclo, porque o primeiro frame foi codificado contra
/// uma tela toda zero (índice 0 da paleta, o preto do fundo).
fn decodificar_proximo_frame(dados: &[u8], mut posicao: usize, frame: &mut [u8]) -> usize {
    // Cada frame no arquivo começa com o tamanho comprimido (u32).
    let tamanho = u32::from_le_bytes([
        dados[posicao],
        dados[posicao + 1],
        dados[posicao + 2],
        dados[posicao + 3],
    ]) as usize;
    posicao += 4;
    let fim = posicao + tamanho;
    let mut pixel = 0usize;
    while posicao < fim {
        let token = dados[posicao];
        posicao += 1;
        if token == 0 {
            // Sequência de zeros: pixels repetidos do frame anterior.
            let contagem =
                u16::from_le_bytes([dados[posicao], dados[posicao + 1]]) as usize;
            posicao += 2;
            pixel += contagem;
        } else {
            // Literais: aplica o XOR de cada byte no pixel correspondente.
            for _ in 0..token {
                frame[pixel] ^= dados[posicao];
                pixel += 1;
                posicao += 1;
            }
        }
    }
    fim
}

/// Dorme o processador para sempre, sem gastar energia nem travar o firmware.
///
/// Intuito: parar com segurança quando não há mais nada a fazer (sem
/// tela, sem memória, pânico). Devolver o controle ao firmware depois
/// de um erro poderia fazê-lo tentar outra opção de boot ou mostrar uma
/// tela confusa; ficar em laço de `hlt` mantém a última imagem na tela
/// e o processador dormindo (o `hlt` pausa até a próxima interrupção,
/// gastando quase nada, diferente de um laço vazio que fritaria a CPU).
/// O tipo de retorno `-> !` diz ao compilador "esta função nunca
/// retorna", o que permite usá-la onde um valor seria exigido.
fn parar() -> ! {
    loop {
        // SAFETY: `hlt` só pausa o processador até a próxima interrupção;
        // o loop garante que nunca retornamos ao firmware sem querer.
        unsafe {
            core::arch::asm!("hlt", options(nomem, nostack));
        }
    }
}

/// Ponto de entrada que o firmware UEFI chama.
/// Ponto de entrada que o firmware UEFI chama.
///
/// Intuito: costurar o boot inteiro na ordem certa. Quem chama é o
/// firmware, entregando duas coisas: o handle da nossa imagem (quem
/// somos e de qual partição viemos) e a tabela do sistema (a porta
/// para todos os serviços). Saída: nunca retorna de verdade — ou
/// salta para o kernel, ou fica na abertura, ou dorme em `parar()`.
/// O `#[no_mangle]` impede o compilador de renomear a função com os
/// enfeites internos do Rust: o nome precisa continuar sendo
/// exatamente `efi_main`, e a convenção `efiapi` é a que o firmware
/// usa para nos chamar (argumentos nos registradores certos).
///
/// A ORDEM dos passos abaixo é o coração desta função; trocar a ordem
/// quebra coisas concretas, indicadas em cada passo:
/// 1. Desligar o watchdog (senão o firmware reseta a máquina achando
///    que travamos, bem no meio da abertura).
/// 2. Pedir a tela (GOP) e montar a nossa `Tela`.
/// 3. Carregar o kernel da partição EFI — ANTES de acender a abertura,
///    para uma falha aqui não deixar a tela piscando à toa.
/// 4. Desenhar a abertura e tocar o começo da animação, vigiando o Esc.
/// 5. Reservar BootInfo e pilha do kernel; ler a hora do RTC.
/// 6. Traduzir o mapa de memória e sair dos boot services (ponto sem
///    volta: depois daqui o firmware não ajuda mais).
/// 7. Escrever o BootInfo completo e saltar para o `_start` do kernel.
#[no_mangle]
extern "efiapi" fn efi_main(imagem: Handle, sistema: *const SystemTable) -> Status {
    // SAFETY: o firmware garante que `sistema` aponta para a tabela do
    // sistema UEFI válida durante toda a execução do nosso programa.
    let boot = unsafe { &*(*sistema).boot_services };
    // SAFETY: idem — o teclado do firmware fica na tabela do sistema.
    let con_in = unsafe { (*sistema).con_in };

    // Passo 1 — watchdog. O firmware arma um temporizador de segurança
    // ao carregar o bootloader: se ninguém disser nada em alguns minutos,
    // ele assume travamento e reseta. Como a nossa abertura pode ficar
    // na tela (modo detalhado, ou o caminho sem kernel), desligamos o
    // temporizador passando tempo zero. É a primeira coisa a fazer para
    // não correr risco de reset no meio de qualquer passo seguinte.
    // Desliga o watchdog: sem isso, o firmware resetaria a máquina em
    // alguns minutos achando que travamos.
    // SAFETY: função do firmware com os argumentos da especificação;
    // tempo zero desliga o watchdog.
    unsafe {
        (boot.set_watchdog_timer)(0, 0, 0, core::ptr::null());
    }

    // Passo 2 — a tela. `locate_protocol` procura pelo GUID do GOP e
    // devolve o protocolo em `gop_bruto` (ponteiro genérico, que
    // convertemos para o tipo certo logo abaixo). O segundo argumento
    // nulo é um registro de notificação que não usamos. Se não houver
    // GOP (máquina sem saída gráfica), não há onde desenhar nem como
    // avisar: dormimos em parar() em vez de seguir com ponteiro inválido.
    // Pede ao firmware o protocolo da tela (GOP).
    let mut gop_bruto: *mut c_void = core::ptr::null_mut();
    // SAFETY: passamos o GUID oficial do GOP e um ponteiro válido para
    // receber o protocolo; o firmware escreve nele se encontrar a tela.
    let status = unsafe {
        (boot.locate_protocol)(&GOP_GUID, core::ptr::null_mut(), &mut gop_bruto)
    };
    if status != STATUS_SUCCESS || gop_bruto.is_null() {
        parar();
    }

    // Daqui sai a nossa `Tela`: só copiamos os cinco dados de que o
    // desenho precisa (endereço, resolução, passo, formato). Não
    // trocamos o modo de vídeo: o que o firmware deixou aceso é o que
    // usamos, sem apagar a tela. Estes mesmos valores viajam depois no
    // BootInfo, para o kernel desenhar na MESMA tela sem piscar.
    // SAFETY: o firmware entregou um GOP válido; lemos o modo atual e as
    // informações de vídeo que ele mantém enquanto estamos no boot.
    let tela = unsafe {
        let gop = &*(gop_bruto as *const GraphicsOutput);
        let modo = &*gop.mode;
        let info = &*modo.info;
        Tela {
            base: modo.frame_buffer_base as *mut u32,
            largura: info.horizontal,
            altura: info.vertical,
            passo: info.pixels_per_scan_line,
            formato_bgr: info.pixel_format == 1,
        }
    };

    // Passo 3 — o kernel, ainda com a tela do firmware. A cadeia
    // `ler_arquivo_kernel(...).and_then(...)` significa: leia o arquivo;
    // SE leu, interprete o ELF; se qualquer um dos dois falhar, o
    // resultado é None e seguimos para a abertura sem kernel (passo 4
    // roda igual). Carregar antes de desenhar tem duas vantagens: uma
    // falha não deixa a abertura piscando, e o tempo de leitura do disco
    // não acontece no meio da animação, onde viraria um engasgo visível.
    // Carrega o kernel da partição EFI ANTES de acender a abertura:
    // se algo falhar aqui, ainda estamos com o firmware e a tela nem
    // piscou. O kernel fica copiado na memória, esperando a entrega.
    log_serial("[bootloader] carregando kernel\n");
    let kernel_entrada = ler_arquivo_kernel(boot, imagem)
        .and_then(|(arquivo, tamanho)| carregar_kernel_elf(boot, arquivo, tamanho));
    log_serial(if kernel_entrada.is_some() {
        "[bootloader] kernel carregado\n"
    } else {
        "[bootloader] FALHA ao carregar kernel\n"
    });

    // Passo 4 — a abertura. Primeiro a parte fixa (fundo e textos, uma
    // vez só), depois o laço da animação redesenhando só a região da
    // logo a cada frame. Redesenhar a tela inteira por frame gastaria
    // tempo e poderia fazer os textos tremerem; assim, o que não muda
    // nem é tocado.
    // Desenha a parte fixa da tela de abertura uma vez (fundo e textos);
    // a logo é desenhada frame a frame, logo abaixo.
    let mut estado = desenhar_tela_inicial(&tela);

    // Toca o começo da animação real da logo, no ritmo original do GIF
    // (80/90 ms por frame). Só a região da logo é redesenhada; os
    // textos ficam parados. A luz passa contínua por todo o rabo,
    // incluindo a ponta, sem círculo girando.
    //
    // Depois de FRAMES_ATE_ENTREGA frames desenhados, entregamos o
    // controle ao kernel no meio do ciclo: ele continua do frame
    // seguinte, sem piscar, igual ao Windows. Esc durante a abertura
    // alterna o modo detalhado do bootloader (RF-03) sem perder a
    // contagem — a entrega acontece quando a abertura volta.
    // Por que entregar no frame 24, no meio do ciclo de 60? Para provar
    // (e o criador VER) que a animação é uma só: se entregássemos no fim
    // do ciclo, o kernel recomeçaria do frame 0 e um piscar passaria
    // despercebido. Entregando no meio, qualquer reinício ou salto de
    // frame apareceria na hora. O estado entregue diz qual foi o último
    // frame desenhado, e o kernel continua do seguinte.
    // A paleta são os primeiros 768 bytes de animacao.bin (256 cores x
    // 3 bytes); os frames começam logo depois, na posição 256*3.
    const FRAMES_ATE_ENTREGA: usize = 24;
    let paleta = &ANIMACAO_BIN[..256 * 3];
    // SAFETY: uma única linha de execução no boot (ver FRAME_ATUAL).
    let frame = unsafe { &mut *core::ptr::addr_of_mut!(FRAME_ATUAL) };
    let mut desenhados = 0usize;
    // O laço tem rótulo ('abertura) porque há dois laços aninhados: o
    // de fora repete o ciclo da animação e o de dentro anda frame a
    // frame. O rótulo permite ao Esc dizer "recomece o ciclo de fora"
    // (continue 'abertura) e à entrega dizer "saia dos dois"
    // (break 'abertura), sem bandeiras de controle espalhadas.
    // Repare: ao voltar do modo detalhado, o ciclo recomeça do frame 0
    // (a vista foi redesenhada do zero), mas o contador `desenhados`
    // NÃO zera — a entrega continua marcada para o total de 24 frames
    // de abertura, sem prender a pessoa no bootloader para sempre.
    'abertura: loop {
        // Recomeço do ciclo: o primeiro frame é delta contra tela preta,
        // então zeramos o buffer antes de decodificá-lo de novo.
        frame.fill(0);
        let mut posicao = 256 * 3;
        for indice in 0..assets::ANIMACAO_FRAMES {
            estado.frame_atual = indice as u32;
            posicao = decodificar_proximo_frame(ANIMACAO_BIN, posicao, frame);
            tela.frame_da_logo(paleta, frame, estado.centro_x, estado.topo, estado.tamanho);
            desenhados += 1;
            // Espera a duração original deste frame vigiando o Esc.
            if esperar_com_esc(boot, con_in, assets::ANIMACAO_DURACOES_MS[indice] as u32) {
                desenhar_detalhado(&tela);
                aguardar_esc_para_voltar(boot, con_in);
                estado = desenhar_tela_inicial(&tela);
                continue 'abertura;
            }
            if desenhados >= FRAMES_ATE_ENTREGA {
                break 'abertura;
            }
        }
    }

    // Caminho sem kernel: se o passo 3 falhou, a abertura vira a tela
    // final — animação em ciclo e Esc funcionando, para sempre. É uma
    // degradação graciosa: a máquina mostra algo bonito e responde ao
    // teclado, em vez de travar preta. O `let ... else` significa:
    // se houver entrada do kernel, guarde em `entrada` e siga; senão,
    // execute este bloco que nunca retorna.
    // Sem kernel carregado, ficamos na abertura para sempre (o
    // comportamento das versões anteriores): melhor uma tela bonita
    // parada do que uma máquina travada sem explicação.
    let Some(entrada) = kernel_entrada else {
        loop {
            frame.fill(0);
            let mut posicao = 256 * 3;
            for indice in 0..assets::ANIMACAO_FRAMES {
                estado.frame_atual = indice as u32;
                posicao = decodificar_proximo_frame(ANIMACAO_BIN, posicao, frame);
                tela.frame_da_logo(paleta, frame, estado.centro_x, estado.topo, estado.tamanho);
                if esperar_com_esc(boot, con_in, assets::ANIMACAO_DURACOES_MS[indice] as u32) {
                    desenhar_detalhado(&tela);
                    aguardar_esc_para_voltar(boot, con_in);
                    estado = desenhar_tela_inicial(&tela);
                    break;
                }
            }
        }
    };

    // Passo 5 — preparar a entrega, ainda com o firmware ajudando.
    // Tudo que o kernel precisa nasce AQUI, em páginas reservadas pelo
    // firmware, porque depois da saída dos boot services não há mais
    // como pedir memória a ninguém. Se alguma reserva falhar, paramos:
    // entregar um kernel sem BootInfo ou sem pilha seria travamento
    // certo, sem mensagem nenhuma.
    // Monta o BootInfo numa página reservada: tela acesa, estado da
    // animação no frame que está na tela, hora do RTC. O mapa de
    // memória entra no passo seguinte, junto com a saída dos boot
    // services (a chave do mapa só vale na hora de sair).
    let boot_info_endereco = match reservar_paginas(boot, MEMORIA_DADOS_CARREGADOR, 1, 0) {
        Some(endereco) => endereco,
        None => parar(),
    };
    // A pilha é a memória de trabalho das chamadas de função (variáveis
    // locais, endereços de retorno). Ela cresce PARA BAIXO no x86_64:
    // começa no topo do bloco reservado e cada chamada empurra o
    // ponteiro (rsp) para endereços menores. Por isso entregamos o
    // TOPO (base + 64 KiB), não a base — entregar a base faria a
    // primeira chamada escrever fora do bloco. O `& !0xf` alinha o topo
    // em 16 bytes, como a convenção de chamada do x86_64 exige; pilha
    // desalinhada quebra instruções que assumem o alinhamento.
    // O kernel não pode herdar a pilha atual: ela pertence ao firmware
    // e some (ou é reutilizada) quando os boot services encerram.
    // Pilha própria do kernel: 16 páginas (64 KiB), crescendo para baixo
    // a partir do topo. O kernel não pode usar a pilha do firmware,
    // que some quando os boot services encerram.
    let pilha_base = match reservar_paginas(boot, MEMORIA_DADOS_CARREGADOR, 16, 0) {
        Some(endereco) => endereco,
        None => parar(),
    };
    let pilha_topo = (pilha_base + 16 * 4096) & !0xf;

    // SAFETY: sistema é a tabela válida do firmware (ver início).
    let hora = ler_hora(unsafe { &*sistema });

    // Passo 6 — o ponto sem volta. A ordem dentro deste passo importa:
    // a hora do RTC já foi lida acima, o BootInfo e a pilha já estão
    // reservados, e só então pedimos o mapa e saímos. Depois do sucesso
    // de mapa_e_sair_dos_boot_services, NENHUMA chamada ao firmware é
    // permitida — nem Stall, nem teclado, nem log pelo firmware. O que
    // resta é memória, a tela acesa e código nosso.
    // Mapa de memória + saída dos boot services. Depois daqui, o
    // firmware não ajuda mais: nada de Stall, teclado do UEFI ou GOP —
    // só a memória, a tela acesa e o kernel.
    log_serial("[bootloader] saindo dos boot services\n");
    let Some((mapa, mapa_len)) = mapa_e_sair_dos_boot_services(boot, imagem) else {
        parar();
    };

    // O BootInfo só é escrito por completo AGORA, depois da saída,
    // porque dois campos dele (o mapa e a quantidade de regiões) só
    // existem depois do passo 6. Escrever a estrutura inteira de uma vez
    // garante que o kernel nunca veja um BootInfo pela metade. Repare
    // que escrever em memória comum continua permitido depois da saída:
    // o que acabou foi a ajuda do firmware, não a nossa própria memória.
    // Escreve o BootInfo completo na página reservada.
    // SAFETY: página reservada acima, do tamanho de sobra para a
    // estrutura, e ninguém mais escreve nela.
    unsafe {
        *(boot_info_endereco as *mut BootInfo) = BootInfo {
            assinatura: comum::ASSINATURA,
            versao: comum::VERSAO,
            frame_buffer_base: tela.base as u64,
            largura: tela.largura,
            altura: tela.altura,
            passo: tela.passo,
            formato_bgr: tela.formato_bgr as u32,
            animacao: estado,
            mapa_memoria: mapa,
            mapa_memoria_len: mapa_len,
            _reservado: 0,
            hora,
        };
    }

    // Passo 7 — o salto. Três coisas precisam acontecer juntas, e é por
    // isso que este trecho é assembly embutido, e não uma chamada comum:
    // 1. `mov rsp, pilha`: troca a pilha atual (do firmware) pela pilha
    //    reservada do kernel. A partir daqui, qualquer chamada usa a
    //    pilha nova — inclusive a chamada seguinte.
    // 2. O endereço do BootInfo vai no registrador rdi, que é onde a
    //    convenção de chamada do Rust em x86_64 (System V) espera o
    //    primeiro argumento. O `_start` do kernel declara esse
    //    parâmetro e o compilador o lê de rdi. Passar em outro
    //    registrador entregaria lixo como "endereço do BootInfo".
    // 3. `call entrada`: salta para o `_start` guardando o endereço de
    //    retorno na pilha nova. O kernel nunca retorna; se um dia
    //    retornasse, cairia logo depois daqui — e o `noreturn` avisa o
    //    compilador para não gerar código esperando essa volta.
    // Fazer isso em Rust comum não daria: uma chamada normal usaria a
    // pilha velha e a convenção do firmware (efiapi), não a do kernel.
    // Salta para o kernel: troca a pilha, passa o BootInfo no primeiro
    // argumento (rdi, convenção do Rust em x86_64) e chama a entrada.
    // O kernel nunca retorna; se retornar, dormimos para sempre.
    // SAFETY: entrada é o `_start` do kernel carregado e conferido no
    // ELF, pilha_topo é o topo da pilha reservada e alinhada, e
    // boot_info_endereco aponta para o BootInfo completo acima.
    unsafe {
        core::arch::asm!(
            "mov rsp, {pilha}",
            "call {entrada}",
            pilha = in(reg) pilha_topo,
            entrada = in(reg) entrada,
            in("rdi") boot_info_endereco,
            options(noreturn)
        );
    }
}

/// O que fazer se o código entrar em pânico (um `unwrap` que falhou, um
/// índice fora do limite...). Sem biblioteca padrão não há quem imprima
/// a mensagem nem desenrole a pilha: o `#[panic_handler]` é obrigatório
/// em `no_std` justamente para decidirmos o destino. Aqui, dormimos em
/// `parar()` mantendo a última imagem na tela. É um limite honesto
/// desta entrega: pânico no bootloader não mostra o motivo na tela (o
/// log serial dos passos anteriores é a pista de onde parou).
#[panic_handler]
fn panico(_info: &PanicInfo) -> ! {
    parar();
}
