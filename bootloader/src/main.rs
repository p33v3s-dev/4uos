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
#![no_std]
#![no_main]

use comum::{BootInfo, EstadoAnimacao, HoraBoot, RegiaoMemoria, MEMORIA_LIVRE, MEMORIA_PRESERVAR};
use core::ffi::c_void;
use core::panic::PanicInfo;

// ---------------------------------------------------------------------------
// Tipos mínimos do UEFI (só o que esta entrega usa)
// ---------------------------------------------------------------------------

type Status = usize;
type Handle = *mut c_void;
const STATUS_SUCCESS: Status = 0;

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

/// Tipos de memória do UEFI que usamos ao reservar páginas.
const MEMORIA_CODIGO_CARREGADOR: u32 = 1; // EfiLoaderCode
const MEMORIA_DADOS_CARREGADOR: u32 = 2; // EfiLoaderData
/// AllocatePages: alocar em qualquer endereço livre.
const ALOCAR_QUALQUER: u32 = 0;
/// AllocatePages: alocar num endereço exato.
const ALOCAR_ENDERECO: u32 = 2;

/// Reserva `paginas` páginas de 4 KiB e devolve o endereço físico.
/// `endereco` = 0 pede qualquer lugar; senão, exige aquele endereço.
fn reservar_paginas(
    boot: &BootServices,
    tipo: u32,
    paginas: usize,
    endereco: u64,
) -> Option<u64> {
    let mut resultado = endereco;
    let modo = if endereco == 0 {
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

/// Lê o arquivo do kernel (EFI/BOOT/KERNEL.ELF) da partição de boot
/// para a memória e devolve (endereço, tamanho). `None` se algo falhar
/// — nesse caso o bootloader fica na abertura, sem kernel, em vez de
/// travar a máquina do criador.
/// Escreve um texto na porta serial (COM1): log de diagnóstico do boot,
/// visível no QEMU com -serial. Não aparece na tela do criador.
fn log_serial(texto: &str) {
    for byte in texto.bytes() {
        // SAFETY: porta serial COM1 (0x3F8), escrita de diagnóstico.
        unsafe {
            core::arch::asm!("out dx, al", in("dx") 0x3f8u16, in("al") byte,
                options(nomem, nostack, preserves_flags));
        }
    }
}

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
fn carregar_kernel_elf(boot: &BootServices, arquivo: u64, tamanho: usize) -> Option<u64> {
    // SAFETY: o arquivo foi lido inteiro para memória reservada acima;
    // lemos só dentro dos `tamanho` bytes conferidos a cada acesso.
    let dados = unsafe { core::slice::from_raw_parts(arquivo as *const u8, tamanho) };
    // Assinatura ELF e classe 64 bits, little-endian.
    if dados.len() < 64 || &dados[0..4] != b"\x7fELF" || dados[4] != 2 || dados[5] != 1 {
        log_serial("[bootloader] ELF invalido\n");
        return None;
    }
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
#[no_mangle]
extern "efiapi" fn efi_main(imagem: Handle, sistema: *const SystemTable) -> Status {
    // SAFETY: o firmware garante que `sistema` aponta para a tabela do
    // sistema UEFI válida durante toda a execução do nosso programa.
    let boot = unsafe { &*(*sistema).boot_services };
    // SAFETY: idem — o teclado do firmware fica na tabela do sistema.
    let con_in = unsafe { (*sistema).con_in };

    // Desliga o watchdog: sem isso, o firmware resetaria a máquina em
    // alguns minutos achando que travamos.
    // SAFETY: função do firmware com os argumentos da especificação;
    // tempo zero desliga o watchdog.
    unsafe {
        (boot.set_watchdog_timer)(0, 0, 0, core::ptr::null());
    }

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
    const FRAMES_ATE_ENTREGA: usize = 24;
    let paleta = &ANIMACAO_BIN[..256 * 3];
    // SAFETY: uma única linha de execução no boot (ver FRAME_ATUAL).
    let frame = unsafe { &mut *core::ptr::addr_of_mut!(FRAME_ATUAL) };
    let mut desenhados = 0usize;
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

    // Monta o BootInfo numa página reservada: tela acesa, estado da
    // animação no frame que está na tela, hora do RTC. O mapa de
    // memória entra no passo seguinte, junto com a saída dos boot
    // services (a chave do mapa só vale na hora de sair).
    let boot_info_endereco = match reservar_paginas(boot, MEMORIA_DADOS_CARREGADOR, 1, 0) {
        Some(endereco) => endereco,
        None => parar(),
    };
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

    // Mapa de memória + saída dos boot services. Depois daqui, o
    // firmware não ajuda mais: nada de Stall, teclado do UEFI ou GOP —
    // só a memória, a tela acesa e o kernel.
    log_serial("[bootloader] saindo dos boot services\n");
    let Some((mapa, mapa_len)) = mapa_e_sair_dos_boot_services(boot, imagem) else {
        parar();
    };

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

#[panic_handler]
fn panico(_info: &PanicInfo) -> ! {
    parar();
}
