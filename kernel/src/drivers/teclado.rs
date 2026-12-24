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

//!
//! Quem chama: `drivers/mod.rs` (sondagem) e, pelas funções de porta,
//! os drivers de mouse, relógio e serial — este módulo é também a
//! "caixa de ferramentas" de portas de E/S do kernel. Entrega: teclas
//! traduzidas (caractere, Enter, Esc, F1..F12...) com Shift/Caps/Ctrl/
//! Alt acompanhados. NÃO faz ainda: setas e teclas estendidas além das
//! modificadoras, acentos por tecla morta, nem interrupções (IRQ) —
//! quem pergunta é o laço principal, por sondagem.
/// Porta de estado/comando do controlador PS/2.
// As constantes abaixo são o mapa do hardware: endereços e bits do
// controlador PS/2 conforme a documentação do PC. Nomear cada bit é
// o que torna o restante legível: `estado & ESTADO_TEM_DADO` diz a
// intenção; `estado & 0x01` obrigaria decorar a tabela.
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
/// Lê um byte de uma porta de E/S (instrução `in`).
///
/// Entrada: número da porta. Saída: o byte que o hardware respondeu.
/// Por que `unsafe`: porta de E/S não é memória comum — ler a porta
/// errada pode ter efeito colateral no hardware, e o compilador não
/// tem como saber quais portas são seguras. A promessa é de quem
/// chama: só portas documentadas (PS/2 0x60/0x64, RTC 0x70/0x71,
/// serial COM1). `nomem/nostack/preserves_flags` declaram ao
/// compilador que a instrução não toca memória, pilha nem flags.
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
/// Escreve um byte numa porta de E/S (instrução `out`).
/// Mesma justificativa do `unsafe` de `ler_porta`: escrever é dar um
/// comando ao hardware; só portas documentadas, com valores da
/// documentação de cada chip.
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
/// Espera o controlador aceitar escrita, com limite de tentativas.
///
/// O chip PS/2 é lento perto da CPU: escrever dois comandos seguidos
/// sem esperar pode perder o segundo. O limite de 100 mil giros é a
/// válvula de segurança: se o hardware não responder (máquina sem
/// PS/2), desistimos em vez de travar o boot para sempre.
pub fn aguardar_escrita() {
    for _ in 0..100_000 {
        // SAFETY: porta de estado do PS/2.
        if unsafe { ler_porta(PORTA_ESTADO) } & ESTADO_OCUPADO_ESCRITA == 0 {
            return;
        }
    }
}

/// Espera um byte de dados chegar (com limite) e o devolve.
/// Espera um byte chegar (com limite) e o devolve, ou `None`.
/// Usado na inicialização do mouse, onde esperamos respostas (ACK);
/// no uso normal quem lê é a sondagem sem espera de `drivers/mod.rs`.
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
/// Uma tecla já traduzida, pronta para a interface usar.
/// A interface nunca vê scancodes: ela recebe significado ("Enter",
/// "caractere 'a'", "F2"). Trocar o teclado de amanhã não muda a tela.
pub enum Tecla {
    Caractere(char),
    Enter,
    Backspace,
    Esc,
    Tab,
    Funcao(u8), // F1..F12
}

/// Estado do teclado: modificadoras seguradas e prefixo estendido.
/// Estado do teclado entre um byte e outro.
///
/// Por que guardar estado: um scancode sozinho não diz tudo. Shift,
/// Ctrl e Alt valem enquanto segurados (chegam como aperto e, depois,
/// soltura separados); Caps Lock alterna a cada aperto; e o prefixo
/// 0xE0 avisa que o próximo byte é de tecla estendida. Sem esta
/// memória, "A" maiúsculo e Ctrl+Alt+F2 seriam impossíveis de montar.
pub struct Teclado {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    caps: bool,
    estendido: bool,
}

impl Teclado {
    /// Teclado recém-criado: nenhuma modificadora segurada.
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
    /// Traduz um scancode; devolve a tecla, ou `None` se o byte era
    /// só estado (soltura, modificadora, prefixo).
    ///
    /// Passo a passo da tradução (conjunto de scancodes 1):
    /// 1. Byte 0xE0 é prefixo: não é tecla, é aviso de que o PRÓXIMO
    ///    byte é estendido (Ctrl/Alt da direita, setas...). Guardamos
    ///    a marca e esperamos; tratar 0xE0 como tecla inventaria uma.
    /// 2. Bit 7 ligado = soltou a tecla; os 7 bits restantes são o
    ///    código da tecla. Separar os dois é o que permite saber
    ///    "apertou" versus "soltou" com um byte só.
    /// 3. Modificadoras primeiro: Shift/Ctrl/Alt atualizam o estado
    ///    tanto no aperto quanto na soltura, e não viram tecla. Se
    ///    virassem, digitar "A" inseriria um caractere fantasma antes.
    ///    Caps Lock é diferente: alterna só no aperto (segurar não
    ///    pode ficar ligando e desligando).
    /// 4. Soltura de tecla comum: ignorar. A interface age no aperto;
    ///    agir nos dois duplicaria cada letra digitada.
    /// 5. Teclas de comando (Esc, Enter, Backspace, Tab, F1..F12) têm
    ///    códigos próprios e voltam como variantes nomeadas.
    /// 6. Tecla estendida que não conhecemos (setas): ignorar por ora,
    ///    em vez de traduzir errado como caractere.
    /// 7. Restou caractere: a tabela dá o par (normal, com Shift).
    ///    Letra fica maiúscula com Shift XOR Caps (os dois juntos se
    ///    cancelam, como num teclado de verdade); símbolo, só Shift.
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
