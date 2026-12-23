//! Bootloader UEFI do 4UOS — a primeira coisa que roda quando o
//! computador liga, antes de existir sistema operacional.
//!
//! O que é um bootloader? É o programa que o firmware (UEFI, o substituto
//! moderno da BIOS) carrega do disco e executa primeiro. O trabalho dele,
//! nas entregas futuras, é preparar a máquina e entregar o controle ao
//! kernel. Nesta entrega (v0.1.0 "Acorda" + visual), ele ainda não carrega
//! kernel: desenha a tela de abertura idêntica ao conceito aprovado e fica
//! nela, com um pulso suave de brilho na logo.
//!
//! Como ele funciona, passo a passo:
//! 1. O firmware UEFI carrega este programa e chama `efi_main`.
//! 2. Pedimos ao firmware o protocolo GOP (Graphics Output Protocol),
//!    que é a "tela" oficial do UEFI: um framebuffer (memória de pixels).
//! 3. Desenhamos a tela inicial idêntica ao conceito aprovado: fundo preto,
//!    a logo real do P33V3S grande no centro e o nome em fonte suave.
//!    Logo e textos são assets pré-renderizados (scripts/gerar-assets.py)
//!    embutidos no binário; aqui só misturamos os pixels na tela.
//! 4. Mantemos um pulso suave de brilho na logo, como uma respiração.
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
    /// Espera N microssegundos (usado no pulso suave do brilho).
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
// Assets embutidos (gerados por scripts/gerar-assets.py)
// ---------------------------------------------------------------------------

mod assets {
    include!("../assets/assets.rs");
}

/// Logo real do P33V3S em pixels RGB crus (fundo preto, cauda inteira).
/// `include_bytes!` cola o arquivo dentro do binário na compilação:
/// não precisamos de sistema de arquivos nem decodificador de PNG no boot.
const LOGO_RGB: &[u8] = include_bytes!("../assets/logo.rgb");
/// Máscaras de transparência dos textos (anti-aliasing da fonte TTF).
const TITULO_ALPHA: &[u8] = include_bytes!("../assets/titulo.alpha");
const SUBTITULO_ALPHA: &[u8] = include_bytes!("../assets/subtitulo.alpha");
const DICA_ALPHA: &[u8] = include_bytes!("../assets/dica.alpha");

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

    /// Desenha a logo (RGB cru) escalada para `destino` px, com amostragem
    /// bilinear (suave, sem serrilhado) e brilho multiplicado por
    /// `brilho`/256 — é o que faz o pulso de respiração da abertura.
    fn logo(&self, centro_x: i32, topo: i32, destino: u32, brilho: u32) {
        let (origem_l, origem_a) = assets::LOGO;
        let inicio_x = centro_x - destino as i32 / 2;
        for dy in 0..destino {
            // Coordenada na imagem original, em ponto fixo (x256).
            let oy = (dy * origem_a * 256 / destino).min((origem_a - 1) * 256);
            let (y0, fy) = ((oy / 256) as usize, (oy % 256) as u32);
            let y1 = (y0 + 1).min(origem_a as usize - 1);
            for dx in 0..destino {
                let ox = (dx * origem_l * 256 / destino).min((origem_l - 1) * 256);
                let (x0, fx) = ((ox / 256) as usize, (ox % 256) as u32);
                let x1 = (x0 + 1).min(origem_l as usize - 1);
                let mut canais = [0u32; 3];
                for (c, canal) in canais.iter_mut().enumerate() {
                    let p = |x: usize, y: usize| {
                        LOGO_RGB[(y * origem_l as usize + x) * 3 + c] as u32
                    };
                    let cima = p(x0, y0) * (256 - fx) + p(x1, y0) * fx;
                    let baixo = p(x0, y1) * (256 - fx) + p(x1, y1) * fx;
                    *canal = ((cima * (256 - fy) + baixo * fy) / 65536 * brilho / 256).min(255);
                }
                let x = inicio_x + dx as i32;
                let y = topo + dy as i32;
                if x >= 0 && y >= 0 {
                    self.escrever(
                        x as u32,
                        y as u32,
                        Cor {
                            r: canais[0] as u8,
                            g: canais[1] as u8,
                            b: canais[2] as u8,
                        },
                    );
                }
            }
        }
    }

    /// Desenha um texto a partir da máscara alpha pré-renderizada, com a
    /// cor misturada sobre o fundo preto — bordas suaves, nada quadrado.
    fn texto(&self, mascara: &[u8], dimensoes: (u32, u32), centro_x: i32, topo: i32, cor: Cor) {
        let (largura, altura) = dimensoes;
        let inicio_x = centro_x - largura as i32 / 2;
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

/// Monta a tela de abertura inteira, na ordem: fundo, logo, nome,
/// subtítulo e dica. Layout idêntico ao conceito aprovado: fundo preto, logo grande
/// centralizada, nome branco abaixo, subtítulo lilás e dica no rodapé.
/// Sem círculo girando. Devolve onde a logo ficou, para o pulso de brilho.
fn desenhar_tela_inicial(tela: &Tela) -> (i32, i32, u32) {
    let centro_x = tela.largura as i32 / 2;
    // Logo proporcional à altura da tela (no conceito, ~55% da altura).
    let logo_tamanho = (tela.altura * 55 / 100).min(tela.largura * 70 / 100);
    let logo_topo = tela.altura as i32 * 8 / 100;

    tela.preencher(PRETO);
    tela.logo(centro_x, logo_topo, logo_tamanho, 256);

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

    (centro_x, logo_topo, logo_tamanho)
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

    // Desenha a tela de abertura completa uma vez...
    let (centro_x, logo_topo, logo_tamanho) = desenhar_tela_inicial(&tela);

    // ...e depois fica só redesenhando a logo com o brilho oscilando:
    // pulso suave, a logo "respira" entre 88% e 100% do brilho, em passos
    // pequenos a cada 60 ms (ciclo completo de ~3,6 s). Sem círculo
    // girando, como o conceito. Nas próximas entregas, este loop dá lugar
    // ao carregamento do kernel.
    let mut passo: i32 = 0;
    loop {
        // Triângulo suave 0..=30..=0 mapeado para brilho 225..=256.
        let fase = if passo <= 30 { passo } else { 60 - passo };
        let brilho = 225 + (fase as u32 * 31 / 30);
        tela.logo(centro_x, logo_topo, logo_tamanho, brilho);
        // SAFETY: Stall é a espera oficial do firmware, em microssegundos.
        unsafe {
            (boot.stall)(60_000);
        }
        passo = (passo + 1) % 60;
    }
}

#[panic_handler]
fn panico(_info: &PanicInfo) -> ! {
    parar();
}
