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

//!
//! Quem chama: `inicializar` uma vez pelo `main.rs`; `processar` a
//! cada byte que a sondagem identifica como do mouse. Entrega:
//! posição do cursor limitada à tela e estado dos botões. NÃO faz
//! ainda: rodinha (scroll), botões extras, nem aceleração — o
//! deslocamento é aplicado como o mouse reporta, 1 para 1.
use super::teclado::{
    aguardar_dado, aguardar_escrita, escrever_porta, ler_porta, PORTA_DADOS, PORTA_ESTADO,
};

/// Envia um comando ao controlador (porta 0x64).
/// Envia um comando ao controlador (porta 0x64), esperando ele
/// aceitar escrita. Comandos ao controlador e dados têm portas
/// diferentes: trocar as duas faz o chip interpretar comando como
/// tecla digitada, ou dado como comando — daí funções separadas.
fn comando_controlador(comando: u8) {
    aguardar_escrita();
    // SAFETY: porta de comando documentada do controlador PS/2.
    unsafe { escrever_porta(PORTA_ESTADO, comando) }
}

/// Envia um byte de dados (porta 0x60).
/// Envia um byte de dados (porta 0x60): parâmetro de um comando
/// anterior, ou comando destinado ao teclado/mouse conforme o prefixo.
fn escrever_dado(valor: u8) {
    aguardar_escrita();
    // SAFETY: porta de dados documentada do controlador PS/2.
    unsafe { escrever_porta(PORTA_DADOS, valor) }
}

/// Envia um comando direto ao mouse (prefixo 0xD4) e espera o OK (0xFA).
/// Envia um comando direto ao mouse e espera o OK (ACK 0xFA).
///
/// Passo a passo: o prefixo 0xD4 ao controlador significa "o próximo
/// byte de dados é para o mouse, não para o teclado" — sem ele, o
/// comando iria para o teclado e o mouse nunca acordaria. Depois
/// esperamos o ACK para não atropelar o próximo comando; se ele não
/// vier (sem mouse), seguimos mesmo assim: sistema sem mouse ainda
/// deve abrir, só com teclado.
fn comando_mouse(comando: u8) {
    comando_controlador(0xD4);
    escrever_dado(comando);
    let _ = aguardar_dado(); // ACK; se não vier, seguimos mesmo assim
}

/// Acorda o mouse PS/2. Chamado uma vez, quando o ambiente gráfico
/// começa. Se algo falhar, o sistema continua só com teclado.
/// Acorda o mouse PS/2. Chamado uma vez, no começo do kernel.
///
/// Passo a passo da inicialização (a ordem é a do manual do chip):
/// 1. Desligar as duas portas (0xAD teclado, 0xA7 mouse) enquanto
///    configuramos: sem isso, um byte no meio da configuração seria
///    interpretado como resposta de comando e dessincronizaria tudo.
/// 2. Esvaziar a fila de bytes pendentes pelo mesmo motivo.
/// 3. Ler a configuração atual (comando 0x20), ajustar os bits e
///    devolver (comando 0x60): ligar o relógio do mouse (bit 5 = 0,
///    lógica invertida do chip), desligar interrupções (bits 0/1 = 0,
///    porque lemos por sondagem) e manter a tradução de scancodes do
///    teclado (bit 6 = 1, sem a qual o teclado falaria outro conjunto
///    de códigos e nossa tabela erraria todas as teclas).
/// 4. Ligar a porta do mouse (0xA8) e mandar os comandos dele:
///    0xF6 volta aos padrões de fábrica (resolução e ritmo conhecidos)
///    e 0xF4 manda começar a enviar relatórios de movimento/botões.
///    Sem o 0xF4 o mouse existe, mas fica mudo para sempre.
/// 5. Religar o teclado (0xAE) por último, já com tudo configurado.
/// Se qualquer passo falhar por falta de hardware, as esperas têm
/// limite e o sistema continua só com teclado.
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
/// Descarta um byte pendente, se houver, esperando pouco.
/// Devolve `true` se descartou algo (quem chama repete até esvaziar).
/// Espera curta porque aqui é só limpeza, não resposta esperada.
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
/// Estado do mouse: cursor, botões e o pacote em montagem.
/// `pacote`/`indice` guardam os bytes que já chegaram do relatório
/// atual: o mouse fala 3 bytes por vez, mas eles chegam um a um,
/// misturados na mesma fila dos bytes do teclado.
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
    /// Mouse novo com cursor no centro e limites da tela guardados.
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
    /// Processa um byte do mouse; `true` quando um relatório fechou.
    ///
    /// Passo a passo do pacote de 3 bytes:
    /// 1. Sincronização: o primeiro byte sempre tem o bit 3 ligado.
    ///    Se esperávamos o primeiro e ele veio sem o bit, estamos
    ///    dessincronizados (perdemos um byte): descartar até realinhar
    ///    é melhor do que montar posição a partir de pedaços trocados.
    /// 2. Guardar o byte e só agir quando os 3 chegarem; agir com
    ///    pacote parcial moveria o cursor com metade da informação.
    /// 3. Deslocamentos são números de 9 bits com sinal: o byte guarda
    ///    a parte baixa e os bits 4/5 do primeiro byte são o sinal.
    ///    Sinal ligado significa subtrair 256 — é assim que "andei
    ///    -3" cabe num byte que só guarda 0..255 (253 - 256 = -3).
    ///    Ignorar o sinal faria o cursor disparar para a direita ao
    ///    mover um pouquinho para a esquerda.
    /// 4. Bits 6/7 são estouro (movimento rápido demais para caber):
    ///    descartamos o movimento, mas mantemos os botões, para um
    ///    clique não se perder junto.
    /// 5. Na tela, y cresce para baixo; no mouse, para cima é
    ///    positivo. Por isso `y - dy`: sem inverter, o cursor andaria
    ///    ao contrário do movimento vertical da mão.
    /// 6. Limitar (`clamp`) às bordas: o cursor para na borda em vez
    ///    de sumir para fora da tela.
    /// 7. Botões vêm nos bits 0/1 do primeiro byte e são estado
    ///    contínuo ("segurado agora"); transformar em evento de
    ///    clique/soltou é papel de `drivers/mod.rs`.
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
