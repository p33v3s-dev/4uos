//! Mouse PS/2: a segunda porta do controlador 8042.
//!
//! O mouse clássico do PC fala pelo mesmo controlador do teclado, mas
//! precisa ser acordado: habilitar a porta auxiliar, pedir os padrões
//! e mandar ele começar a enviar relatórios. Cada relatório são 3
//! bytes: botões + sinais, deslocamento X e deslocamento Y (para cima
//! é positivo no mouse; na tela, y cresce para baixo — invertemos).
//!
//! Leitura por sondagem, junto com o teclado: o bit 5 do estado diz se
//! o byte esperando é do mouse ou do teclado.

use super::teclado::{
    aguardar_dado, aguardar_escrita, escrever_porta, ler_porta, PORTA_DADOS, PORTA_ESTADO,
};

/// Envia um comando ao controlador (porta 0x64).
fn comando_controlador(comando: u8) {
    aguardar_escrita();
    // SAFETY: porta de comando documentada do controlador PS/2.
    unsafe { escrever_porta(PORTA_ESTADO, comando) }
}

/// Envia um byte de dados (porta 0x60).
fn escrever_dado(valor: u8) {
    aguardar_escrita();
    // SAFETY: porta de dados documentada do controlador PS/2.
    unsafe { escrever_porta(PORTA_DADOS, valor) }
}

/// Envia um comando direto ao mouse (prefixo 0xD4) e espera o OK (0xFA).
fn comando_mouse(comando: u8) {
    comando_controlador(0xD4);
    escrever_dado(comando);
    let _ = aguardar_dado(); // ACK; se não vier, seguimos mesmo assim
}

/// Acorda o mouse PS/2. Chamado uma vez, quando o ambiente gráfico
/// começa. Se algo falhar, o sistema continua só com teclado.
pub fn inicializar() {
    // Desliga as duas portas enquanto configuramos, e esvazia a fila.
    comando_controlador(0xAD); // desliga teclado
    comando_controlador(0xA7); // desliga mouse
    while aguardar_dado_curto() {}
    // Lê a configuração, liga o relógio do mouse (bit 5 = 0) e mantém
    // a tradução de scancodes do teclado (bit 6 = 1). Sem interrupções:
    // lemos por sondagem, então os bits de IRQ ficam desligados.
    comando_controlador(0x20);
    let mut config = aguardar_dado().unwrap_or(0x47);
    config &= !0x20; // relógio do mouse ligado
    config &= !0x03; // sem IRQ de teclado/mouse (sondagem)
    config |= 0x40; // tradução de scancodes ligada
    comando_controlador(0x60);
    escrever_dado(config);
    // Liga as duas portas e acorda o mouse.
    comando_controlador(0xA8); // liga mouse
    comando_mouse(0xF6); // padrões de fábrica
    comando_mouse(0xF4); // começa a enviar relatórios
    comando_controlador(0xAE); // liga teclado
}

/// Esvazia um byte pendente, se houver, sem esperar muito.
fn aguardar_dado_curto() -> bool {
    for _ in 0..1000 {
        // SAFETY: portas do PS/2.
        let estado = unsafe { ler_porta(PORTA_ESTADO) };
        if estado & 0x01 != 0 {
            let _ = unsafe { ler_porta(PORTA_DADOS) };
            return true;
        }
    }
    false
}

/// Estado do mouse: posição do cursor, botões e pacote em montagem.
pub struct Mouse {
    pub x: i32,
    pub y: i32,
    /// Botão esquerdo segurado agora.
    pub esquerdo: bool,
    /// Botão direito segurado agora.
    pub direito: bool,
    pacote: [u8; 3],
    indice: usize,
    limite_x: i32,
    limite_y: i32,
}

impl Mouse {
    pub fn novo(largura_tela: i32, altura_tela: i32) -> Mouse {
        Mouse {
            x: largura_tela / 2,
            y: altura_tela / 2,
            esquerdo: false,
            direito: false,
            pacote: [0; 3],
            indice: 0,
            limite_x: largura_tela - 1,
            limite_y: altura_tela - 1,
        }
    }

    /// Processa um byte do mouse. Devolve `true` quando um relatório
    /// completo chegou e a posição/botões mudaram (redesenhar a cena).
    pub fn processar(&mut self, byte: u8) -> bool {
        // O primeiro byte do pacote sempre tem o bit 3 ligado; se não
        // tiver, estamos dessincronizados e descartamos até realinhar.
        if self.indice == 0 && byte & 0x08 == 0 {
            return false;
        }
        self.pacote[self.indice] = byte;
        self.indice += 1;
        if self.indice < 3 {
            return false;
        }
        self.indice = 0;
        let [botoes, dx_bruto, dy_bruto] = self.pacote;
        // Deslocamentos de 9 bits: o byte guarda a parte baixa e os
        // bits 4/5 do primeiro byte são os sinais.
        let dx = dx_bruto as i32 - if botoes & 0x10 != 0 { 256 } else { 0 };
        let dy = dy_bruto as i32 - if botoes & 0x20 != 0 { 256 } else { 0 };
        // Estouro (bits 6/7): descarta o movimento, mantém os botões.
        if botoes & 0xC0 == 0 {
            self.x = (self.x + dx).clamp(0, self.limite_x);
            self.y = (self.y - dy).clamp(0, self.limite_y);
        }
        self.esquerdo = botoes & 0x01 != 0;
        self.direito = botoes & 0x02 != 0;
        true
    }
}
