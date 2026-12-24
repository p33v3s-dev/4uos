//! Teclado PS/2 lido direto pelo kernel, sem firmware.
//!
//! Depois que os boot services encerram, o Simple Text Input do UEFI
//! não existe mais: quem quiser teclado fala com o hardware. O caminho
//! clássico do PC é o controlador PS/2 (chip 8042): portas 0x64
//! (estado/comando) e 0x60 (dados). Cada aperto/soltura de tecla vira um
//! "código de varredura" (scancode, conjunto 1) na porta de dados.
//!
//! Este driver traduz scancodes em teclas de verdade: letras com Shift
//! e Caps Lock, dígitos, pontuação, Enter, Backspace, Esc, F1/F2 e as
//! modificadoras Ctrl/Alt (para o Ctrl+Alt+F2 do Shell). Leitura por
//! sondagem (polling) nesta entrega; interrupções vêm depois.

/// Porta de estado/comando do controlador PS/2.
pub const PORTA_ESTADO: u16 = 0x64;
/// Porta de dados do controlador PS/2.
pub const PORTA_DADOS: u16 = 0x60;
/// Bit do estado: há um byte esperando na porta de dados.
pub const ESTADO_TEM_DADO: u8 = 0x01;
/// Bit do estado: o byte esperando veio do mouse (segunda porta).
pub const ESTADO_DO_MOUSE: u8 = 0x20;
/// Bit do estado: o controlador ainda não aceita escrita.
const ESTADO_OCUPADO_ESCRITA: u8 = 0x02;

/// Lê um byte de uma porta de E/S.
///
/// SAFETY (de quem chama): só lemos as portas documentadas do
/// controlador PS/2 (0x60/0x64) e do RTC/serial nos seus módulos.
pub unsafe fn ler_porta(porta: u16) -> u8 {
    let valor: u8;
    // SAFETY: `in` lê um byte da porta indicada.
    unsafe {
        core::arch::asm!(
            "in al, dx",
            in("dx") porta,
            out("al") valor,
            options(nomem, nostack, preserves_flags)
        );
    }
    valor
}

/// Escreve um byte numa porta de E/S (comandos ao controlador PS/2).
///
/// SAFETY (de quem chama): idem ler_porta — só portas documentadas.
pub unsafe fn escrever_porta(porta: u16, valor: u8) {
    // SAFETY: `out` escreve um byte na porta indicada.
    unsafe {
        core::arch::asm!(
            "out dx, al",
            in("dx") porta,
            in("al") valor,
            options(nomem, nostack, preserves_flags)
        );
    }
}

/// Espera o controlador aceitar escrita (com limite, para nunca travar).
pub fn aguardar_escrita() {
    for _ in 0..100_000 {
        // SAFETY: porta de estado do PS/2.
        if unsafe { ler_porta(PORTA_ESTADO) } & ESTADO_OCUPADO_ESCRITA == 0 {
            return;
        }
    }
}

/// Espera um byte de dados chegar (com limite) e o devolve.
pub fn aguardar_dado() -> Option<u8> {
    for _ in 0..100_000 {
        // SAFETY: portas do PS/2.
        let estado = unsafe { ler_porta(PORTA_ESTADO) };
        if estado & ESTADO_TEM_DADO != 0 {
            return Some(unsafe { ler_porta(PORTA_DADOS) });
        }
    }
    None
}

/// Uma tecla já traduzida, pronta para a interface usar.
#[derive(Clone, Copy, PartialEq)]
pub enum Tecla {
    Caractere(char),
    Enter,
    Backspace,
    Esc,
    Tab,
    Funcao(u8), // F1..F12
}

/// Estado do teclado: modificadoras seguradas e prefixo estendido.
pub struct Teclado {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    caps: bool,
    estendido: bool,
}

impl Teclado {
    pub fn novo() -> Teclado {
        Teclado {
            shift: false,
            ctrl: false,
            alt: false,
            caps: false,
            estendido: false,
        }
    }

    /// Processa um scancode; devolve a tecla quando é um aperto que
    /// interessa (solturas e modificadoras só atualizam o estado).
    pub fn processar(&mut self, scancode: u8) -> Option<Tecla> {
        if scancode == 0xE0 {
            self.estendido = true;
            return None;
        }
        let soltou = scancode & 0x80 != 0;
        let codigo = scancode & 0x7F;
        let estendido = self.estendido;
        self.estendido = false;

        // Modificadoras: valem apertadas ou soltas, dos dois lados.
        match (estendido, codigo) {
            (false, 0x2A) | (false, 0x36) => {
                self.shift = !soltou;
                return None;
            }
            (_, 0x1D) => {
                self.ctrl = !soltou;
                return None;
            }
            (_, 0x38) => {
                self.alt = !soltou;
                return None;
            }
            (false, 0x3A) if !soltou => {
                self.caps = !self.caps;
                return None;
            }
            _ => {}
        }
        if soltou {
            return None;
        }
        match codigo {
            0x01 => return Some(Tecla::Esc),
            0x0E => return Some(Tecla::Backspace),
            0x0F => return Some(Tecla::Tab),
            0x1C => return Some(Tecla::Enter),
            0x3B..=0x44 => return Some(Tecla::Funcao(codigo - 0x3A)), // F1..F10
            0x57 => return Some(Tecla::Funcao(11)),
            0x58 => return Some(Tecla::Funcao(12)),
            _ => {}
        }
        if estendido {
            return None; // setas etc. chegam numa próxima entrega
        }
        let (normal, com_shift) = match codigo {
            0x02 => ('1', '!'), 0x03 => ('2', '@'), 0x04 => ('3', '#'),
            0x05 => ('4', '$'), 0x06 => ('5', '%'), 0x07 => ('6', '^'),
            0x08 => ('7', '&'), 0x09 => ('8', '*'), 0x0A => ('9', '('),
            0x0B => ('0', ')'), 0x0C => ('-', '_'), 0x0D => ('=', '+'),
            0x10 => ('q', 'Q'), 0x11 => ('w', 'W'), 0x12 => ('e', 'E'),
            0x13 => ('r', 'R'), 0x14 => ('t', 'T'), 0x15 => ('y', 'Y'),
            0x16 => ('u', 'U'), 0x17 => ('i', 'I'), 0x18 => ('o', 'O'),
            0x19 => ('p', 'P'), 0x1A => ('[', '{'), 0x1B => (']', '}'),
            0x1E => ('a', 'A'), 0x1F => ('s', 'S'), 0x20 => ('d', 'D'),
            0x21 => ('f', 'F'), 0x22 => ('g', 'G'), 0x23 => ('h', 'H'),
            0x24 => ('j', 'J'), 0x25 => ('k', 'K'), 0x26 => ('l', 'L'),
            0x27 => (';', ':'), 0x28 => ('\'', '"'), 0x29 => ('`', '~'),
            0x2B => ('\\', '|'),
            0x2C => ('z', 'Z'), 0x2D => ('x', 'X'), 0x2E => ('c', 'C'),
            0x2F => ('v', 'V'), 0x30 => ('b', 'B'), 0x31 => ('n', 'N'),
            0x32 => ('m', 'M'), 0x33 => (',', '<'), 0x34 => ('.', '>'),
            0x35 => ('/', '?'),
            0x39 => (' ', ' '),
            _ => return None,
        };
        // Letra: maiúscula se Shift XOR Caps Lock. Símbolo: só Shift.
        let maiuscula = if normal.is_ascii_alphabetic() {
            self.shift ^ self.caps
        } else {
            self.shift
        };
        Some(Tecla::Caractere(if maiuscula { com_shift } else { normal }))
    }
}
