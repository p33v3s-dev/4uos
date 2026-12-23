//! Bootloader UEFI mínimo do 4UOS — entrega v0.1.0 "Acorda".
//!
//! O que ele faz, em português claro:
//! 1. O firmware UEFI carrega este programa e chama `efi_main`.
//! 2. Pedimos ao firmware o protocolo GOP (Graphics Output Protocol),
//!    que é a "tela" oficial do UEFI: um framebuffer (memória de pixels).
//! 3. Desenhamos a tela inicial do 4UOS escrevendo pixels nessa memória,
//!    com uma fonte bitmap 5x7 própria, desenhada por software.
//! 4. Paramos com segurança num loop de `hlt` (o processador dorme).
//!
//! Regra do projeto: `unsafe` mínimo, justificado e comentado. Aqui ele
//! existe só onde o UEFI exige: ler as tabelas do firmware e escrever
//! nos pixels do framebuffer. Todo o desenho acima disso é Rust seguro.
#![no_std]
#![no_main]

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
    _allocate_pages: usize,
    _free_pages: usize,
    _get_memory_map: usize,
    _allocate_pool: usize,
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
    _handle_protocol: usize,
    _reservado: usize,
    _register_protocol_notify: usize,
    _locate_handle: usize,
    _locate_device_path: usize,
    _install_configuration_table: usize,
    _load_image: usize,
    _start_image: usize,
    _exit: usize,
    _unload_image: usize,
    _exit_boot_services: usize,
    _get_next_monotonic_count: usize,
    _stall: usize,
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
    _con_in: *mut c_void,
    _console_out_handle: Handle,
    _con_out: *mut c_void,
    _standard_error_handle: Handle,
    _std_err: *mut c_void,
    _runtime_services: *mut c_void,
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

/// O protocolo GOP em si: três funções e o modo atual.
#[repr(C)]
struct GraphicsOutput {
    _query_mode: usize,
    _set_mode: usize,
    _blt: usize,
    mode: *const GopMode,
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

const FUNDO: Cor = Cor { r: 0x0d, g: 0x00, b: 0x1f }; // roxo quase preto
const ROXO_NEON: Cor = Cor { r: 0xb4, g: 0x4d, b: 0xff };
const BRANCO: Cor = Cor { r: 0xf5, g: 0xf0, b: 0xff };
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
    fn pixel(&self, cor: Cor) -> u32 {
        let (r, g, b) = (cor.r as u32, cor.g as u32, cor.b as u32);
        if self.formato_bgr {
            b | (g << 8) | (r << 16)
        } else {
            r | (g << 8) | (b << 16)
        }
    }

    /// Escreve um retângulo cheio. Recorta nas bordas: nunca escreve fora.
    fn retangulo(&self, x: i32, y: i32, largura: i32, altura: i32, cor: Cor) {
        let valor = self.pixel(cor);
        for linha in y..y + altura {
            if linha < 0 || linha >= self.altura as i32 {
                continue;
            }
            for coluna in x..x + largura {
                if coluna < 0 || coluna >= self.largura as i32 {
                    continue;
                }
                let indice = (linha as u32 * self.passo + coluna as u32) as usize;
                // SAFETY: o índice foi recortado para dentro da área visível
                // do framebuffer que o firmware nos entregou via GOP, e cada
                // pixel tem 4 bytes nos formatos RGB/BGR que tratamos aqui.
                unsafe {
                    core::ptr::write_volatile(self.base.add(indice), valor);
                }
            }
        }
    }

    fn preencher(&self, cor: Cor) {
        self.retangulo(0, 0, self.largura as i32, self.altura as i32, cor);
    }

    /// Anel (círculo vazado) desenhado por blocos: a esfera da identidade.
    fn anel(&self, centro_x: i32, centro_y: i32, raio: i32, espessura: i32, cor: Cor) {
        let bloco = 4;
        let mut y = centro_y - raio;
        while y < centro_y + raio {
            let mut x = centro_x - raio;
            while x < centro_x + raio {
                let dx = x + bloco / 2 - centro_x;
                let dy = y + bloco / 2 - centro_y;
                let dist2 = dx * dx + dy * dy;
                let interno = raio - espessura;
                if dist2 <= raio * raio && dist2 >= interno * interno {
                    self.retangulo(x, y, bloco, bloco, cor);
                }
                x += bloco;
            }
            y += bloco;
        }
    }

    /// Olho inclinado: barra curta que sobe conforme anda, em blocos.
    fn olho(&self, x: i32, y: i32, cor: Cor) {
        for i in 0..7 {
            self.retangulo(x + i * 6, y - i * 3, 8, 10, cor);
        }
    }

    /// Texto com a fonte bitmap 5x7 própria, ampliado por `escala`.
    fn texto(&self, texto: &str, centro_x: i32, y: i32, escala: i32, cor: Cor) {
        let largura_char = 6 * escala;
        let largura_total = texto.len() as i32 * largura_char - escala;
        let mut x = centro_x - largura_total / 2;
        for caractere in texto.chars() {
            let desenho = glifo(caractere);
            for (linha, bits) in desenho.iter().enumerate() {
                for coluna in 0..5 {
                    if bits & (0b1_0000 >> coluna) != 0 {
                        self.retangulo(
                            x + coluna * escala,
                            y + linha as i32 * escala,
                            escala,
                            escala,
                            cor,
                        );
                    }
                }
            }
            x += largura_char;
        }
    }
}

/// Fonte bitmap 5x7 própria: cada número é uma linha de 5 pixels.
/// Só os caracteres que a tela inicial usa; o resto vira espaço.
fn glifo(c: char) -> [u8; 7] {
    match c {
        '0' => [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e],
        '1' => [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e],
        '4' => [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02],
        'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
        'D' => [0x1e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1e],
        'F' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10],
        'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        'S' => [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0a, 0x04],
        'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        '-' => [0x00, 0x00, 0x00, 0x1f, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0c, 0x0c],
        _ => [0; 7],
    }
}

fn desenhar_tela_inicial(tela: &Tela) {
    let centro_x = tela.largura as i32 / 2;
    let centro_y = tela.altura as i32 / 2;

    tela.preencher(FUNDO);

    // Esfera com olhos roxo neon: identidade própria, desenhada por código.
    let raio = 84;
    let esfera_y = centro_y - 150;
    tela.anel(centro_x, esfera_y, raio, 10, ROXO_NEON);
    tela.olho(centro_x - 52, esfera_y + 6, ROXO_NEON);
    tela.olho(centro_x + 14, esfera_y + 6, ROXO_NEON);

    // Nome grande, subtítulo e versão.
    tela.texto("4UOS", centro_x, centro_y + 10, 18, BRANCO);
    tela.texto("FOR-YOU-OS", centro_x, centro_y + 165, 5, ROXO_NEON);
    tela.texto("V0.1.0 - ACORDA", centro_x, centro_y + 225, 3, ROXO_SUAVE);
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
extern "efiapi" fn efi_main(_imagem: Handle, sistema: *const SystemTable) -> Status {
    // SAFETY: o firmware garante que `sistema` aponta para a tabela do
    // sistema UEFI válida durante toda a execução do nosso programa.
    let boot = unsafe { &*(*sistema).boot_services };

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

    desenhar_tela_inicial(&tela);
    parar();
}

#[panic_handler]
fn panico(_info: &PanicInfo) -> ! {
    parar();
}
