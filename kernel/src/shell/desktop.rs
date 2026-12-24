//! Área de trabalho estilo KDE + programa relógio em janela.
//!
//! Como no conceito aprovado: papel de parede roxo com ondas, barra de
//! tarefas inferior escura translúcida com lançador (logo), ícones de
//! programas, botão da janela aberta e relógio/data à direita. A janela
//! do relógio é clara, arredondada, com sombra, barra de título com
//! minimizar/maximizar/fechar, relógio analógico e digital atualizando
//! a cada segundo — arrastável pela barra de título.
//!
//! Nesta entrega o "programa" relógio ainda roda dentro do kernel (o
//! processo separado via chamadas de sistema é a v0.7.0); a janela, a
//! barra e a interação já são as de verdade.

use super::{icone_grade, icone_relogio, Linha, Retangulo};
use crate::drivers::relogio::{nome_dia_semana, nome_mes, DataHora};
use crate::drivers::tela::{
    cosseno, seno, Cor, Tela, BRANCO, CINZA_SUAVE, CINZA_TEXTO, FONTE_GRANDE, FONTE_MEDIA,
    FONTE_NEGRITO, FONTE_NORMAL, FONTE_PEQUENA, JANELA_FUNDO, LILAS, PRETO, ROXO, ROXO_CLARO,
    VERMELHO_FECHAR,
};
use core::fmt::Write as _;

/// Altura da barra de tarefas.
pub const BARRA_ALTURA: i32 = 58;

/// Estado da janela do relógio.
pub struct JanelaRelogio {
    pub aberta: bool,
    pub minimizada: bool,
    pub maximizada: bool,
    pub x: i32,
    pub y: i32,
    pub largura: i32,
    pub altura: i32,
    /// Posição guardada antes de maximizar, para restaurar.
    guardada: (i32, i32, i32, i32),
}

impl JanelaRelogio {
    fn nova(tela: &Tela) -> JanelaRelogio {
        let largura = 540.min(tela.canvas_largura as i32 - 60);
        let altura = 460.min(tela.canvas_altura as i32 - BARRA_ALTURA - 60);
        JanelaRelogio {
            aberta: false,
            minimizada: false,
            maximizada: false,
            x: (tela.canvas_largura as i32 - largura) / 2 + 90,
            y: (tela.canvas_altura as i32 - BARRA_ALTURA - altura) / 2,
            largura,
            altura,
            guardada: (0, 0, 0, 0),
        }
    }
    pub fn abrir(&mut self) {
        self.aberta = true;
        self.minimizada = false;
    }
    pub fn alternar_maximizar(&mut self, tela: &Tela) {
        if self.maximizada {
            let (x, y, l, a) = self.guardada;
            self.x = x;
            self.y = y;
            self.largura = l;
            self.altura = a;
            self.maximizada = false;
        } else {
            self.guardada = (self.x, self.y, self.largura, self.altura);
            self.x = 14;
            self.y = 14;
            self.largura = tela.canvas_largura as i32 - 28;
            self.altura = tela.canvas_altura as i32 - BARRA_ALTURA - 28;
            self.maximizada = true;
        }
    }
    pub fn barra_titulo(&self) -> Retangulo {
        Retangulo {
            x: self.x,
            y: self.y,
            largura: self.largura,
            altura: 48,
        }
    }
    /// Botões da barra de título: (minimizar, maximizar, fechar).
    pub fn botoes(&self) -> (Retangulo, Retangulo, Retangulo) {
        let y = self.y + 8;
        let fechar = Retangulo {
            x: self.x + self.largura - 52,
            y,
            largura: 44,
            altura: 32,
        };
        let maximizar = Retangulo {
            x: fechar.x - 48,
            y,
            largura: 44,
            altura: 32,
        };
        let minimizar = Retangulo {
            x: maximizar.x - 48,
            y,
            largura: 44,
            altura: 32,
        };
        (minimizar, maximizar, fechar)
    }
}

/// Estado da área de trabalho.
pub struct Desktop {
    pub relogio: JanelaRelogio,
    pub menu_aberto: bool,
    /// Arrasto em andamento: distância do cursor ao canto da janela.
    pub arrasto: Option<(i32, i32)>,
}

impl Desktop {
    pub fn novo(tela: &Tela) -> Desktop {
        Desktop {
            relogio: JanelaRelogio::nova(tela),
            menu_aberto: false,
            arrasto: None,
        }
    }
}

// -- Geometria da barra de tarefas ------------------------------------------

pub fn botao_lancador(tela: &Tela) -> Retangulo {
    Retangulo {
        x: 10,
        y: tela.canvas_altura as i32 - BARRA_ALTURA + 7,
        largura: 52,
        altura: 44,
    }
}
pub fn botao_programa_relogio(tela: &Tela) -> Retangulo {
    Retangulo {
        x: 72,
        y: tela.canvas_altura as i32 - BARRA_ALTURA + 7,
        largura: 52,
        altura: 44,
    }
}
pub fn botao_janela_relogio(tela: &Tela) -> Retangulo {
    Retangulo {
        x: 192,
        y: tela.canvas_altura as i32 - BARRA_ALTURA + 7,
        largura: 176,
        altura: 44,
    }
}
/// Ícone do relógio na área de trabalho (canto superior esquerdo).
pub fn icone_desktop_relogio() -> Retangulo {
    Retangulo {
        x: 26,
        y: 26,
        largura: 92,
        altura: 104,
    }
}
/// Menu do lançador (acima da barra, à esquerda).
pub fn menu_lancador(tela: &Tela) -> Retangulo {
    Retangulo {
        x: 12,
        y: tela.canvas_altura as i32 - BARRA_ALTURA - 196,
        largura: 332,
        altura: 184,
    }
}
pub fn item_menu_relogio(tela: &Tela) -> Retangulo {
    let menu = menu_lancador(tela);
    Retangulo {
        x: menu.x + 12,
        y: menu.y + 74,
        largura: menu.largura - 24,
        altura: 52,
    }
}

/// Desenha a área de trabalho completa sobre o papel de parede guardado.
pub fn desenhar(tela: &Tela, desktop: &Desktop, agora: DataHora, fracao_ms: u32) {
    tela.restaurar_fundo();
    let (l, a) = (tela.canvas_largura as i32, tela.canvas_altura as i32);

    // Ícone do programa relógio na área de trabalho.
    let icone = icone_desktop_relogio();
    tela.retangulo_arredondado(icone.x + 14, icone.y, 64, 64, 16, BRANCO, 36);
    icone_relogio(tela, icone.x + 46, icone.y + 32, 22, BRANCO);
    FONTE_PEQUENA.desenhar_centralizado(
        tela,
        "Relógio",
        icone.x + 46,
        icone.y + 72,
        BRANCO,
        255,
    );

    // Janela do relógio (se aberta e não minimizada).
    if desktop.relogio.aberta && !desktop.relogio.minimizada {
        desenhar_janela_relogio(tela, &desktop.relogio, agora, fracao_ms);
    }

    // Menu do lançador, por cima de tudo (menos a barra).
    if desktop.menu_aberto {
        desenhar_menu(tela);
    }

    // Barra de tarefas: vidro escuro translúcido com fio de luz no topo.
    let barra_y = a - BARRA_ALTURA;
    tela.retangulo(0, barra_y, l, BARRA_ALTURA, Cor::rgb(0x10, 0x08, 0x24), 232);
    tela.retangulo(0, barra_y, l, 1, ROXO_CLARO, 110);

    // Lançador: avatar/logo num botão arredondado.
    let lancador = botao_lancador(tela);
    tela.retangulo_arredondado(
        lancador.x,
        lancador.y,
        lancador.largura,
        lancador.altura,
        12,
        BRANCO,
        if desktop.menu_aberto { 64 } else { 28 },
    );
    tela.avatar(lancador.x + 26, lancador.y + 22, 17);

    // Ícone do programa relógio + grade de programas.
    let programa = botao_programa_relogio(tela);
    tela.retangulo_arredondado(programa.x, programa.y, programa.largura, programa.altura, 12, BRANCO, 28);
    icone_relogio(tela, programa.x + 26, programa.y + 22, 15, BRANCO);
    icone_grade(tela, programa.x + 78, programa.y + 22, LILAS);

    // Botão da janela aberta, com destaque quando visível.
    if desktop.relogio.aberta {
        let botao = botao_janela_relogio(tela);
        let destaque = if desktop.relogio.minimizada { 30 } else { 72 };
        tela.retangulo_arredondado(botao.x, botao.y, botao.largura, botao.altura, 12, BRANCO, destaque);
        icone_relogio(tela, botao.x + 26, botao.y + 22, 12, BRANCO);
        FONTE_NEGRITO.desenhar(
            tela,
            "Relógio",
            botao.x + 48,
            botao.y + (botao.altura - FONTE_NEGRITO.altura as i32) / 2,
            BRANCO,
            255,
        );
        // Indicador de janela aberta sob o botão.
        tela.retangulo_arredondado(botao.x + 60, a - 5, 56, 3, 2, ROXO_CLARO, 255);
    }

    // Relógio e data à direita, atualizando a cada segundo.
    let mut hora = Linha::nova();
    let _ = write!(hora, "{:02}:{:02}", agora.hora, agora.minuto);
    FONTE_NEGRITO.desenhar_direita(tela, hora.texto(), l - 22, barra_y + 6, BRANCO, 255);
    let mut data = Linha::nova();
    let _ = write!(data, "{:02}/{:02}/{}", agora.dia, agora.mes, agora.ano);
    FONTE_PEQUENA.desenhar_direita(tela, data.texto(), l - 22, barra_y + 34, LILAS, 255);
}

/// Menu do lançador: cartão escuro translúcido com o programa relógio.
fn desenhar_menu(tela: &Tela) {
    let menu = menu_lancador(tela);
    tela.sombra(menu.x, menu.y, menu.largura, menu.altura, 18);
    tela.retangulo_arredondado(menu.x, menu.y, menu.largura, menu.altura, 18, Cor::rgb(0x1b, 0x10, 0x38), 242);
    tela.avatar(menu.x + 40, menu.y + 38, 24);
    FONTE_NEGRITO.desenhar(tela, "Usuário", menu.x + 78, menu.y + 18, BRANCO, 255);
    FONTE_PEQUENA.desenhar(tela, "4UOS v0.3.0 · ambiente gráfico", menu.x + 78, menu.y + 44, LILAS, 255);
    let item = item_menu_relogio(tela);
    tela.retangulo_arredondado(item.x, item.y, item.largura, item.altura, 12, BRANCO, 34);
    icone_relogio(tela, item.x + 30, item.y + 26, 16, BRANCO);
    FONTE_NORMAL.desenhar(tela, "Relógio", item.x + 60, item.y + 8, BRANCO, 255);
    FONTE_PEQUENA.desenhar(tela, "Hora e data do sistema", item.x + 60, item.y + 30, LILAS, 255);
    FONTE_PEQUENA.desenhar(
        tela,
        "Ctrl+Alt+F2 abre o Shell de texto",
        menu.x + 16,
        menu.y + menu.altura - 30,
        LILAS,
        220,
    );
}

/// A janela do programa relógio: analógico + digital + data por extenso.
fn desenhar_janela_relogio(tela: &Tela, janela: &JanelaRelogio, agora: DataHora, fracao_ms: u32) {
    let (x, y, l, a) = (janela.x, janela.y, janela.largura, janela.altura);
    tela.sombra(x, y, l, a, 16);
    tela.retangulo_arredondado(x, y, l, a, 16, JANELA_FUNDO, 255);
    // Barra de título levemente destacada.
    tela.retangulo_arredondado(x, y, l, 48, 16, BRANCO, 160);
    tela.retangulo(x, y + 32, l, 16, BRANCO, 120);
    icone_relogio(tela, x + 30, y + 24, 13, ROXO);
    FONTE_NEGRITO.desenhar(tela, "Relógio", x + 54, y + 10, CINZA_TEXTO, 255);

    // Botões minimizar / maximizar / fechar (fechar avermelha no conceito
    // familiar; aqui mantemos o padrão Windows de destacar o X).
    let (minimizar, maximizar, fechar) = janela.botoes();
    for botao in [minimizar, maximizar] {
        tela.retangulo_arredondado(botao.x, botao.y, botao.largura, botao.altura, 8, CINZA_TEXTO, 22);
    }
    tela.retangulo_arredondado(fechar.x, fechar.y, fechar.largura, fechar.altura, 8, VERMELHO_FECHAR, 235);
    let cy = y + 24;
    tela.linha(minimizar.x + 15, cy + 5, minimizar.x + 29, cy + 5, 2.4, CINZA_TEXTO, 255);
    tela.retangulo_arredondado(maximizar.x + 14, cy - 7, 16, 14, 3, CINZA_TEXTO, 200);
    tela.retangulo_arredondado(maximizar.x + 17, cy - 4, 10, 8, 2, BRANCO, 255);
    tela.linha(fechar.x + 16, cy - 6, fechar.x + 28, cy + 6, 2.6, BRANCO, 255);
    tela.linha(fechar.x + 28, cy - 6, fechar.x + 16, cy + 6, 2.6, BRANCO, 255);

    // Relógio analógico: mostrador branco, marcas das horas, ponteiros.
    let centro_x = x + l / 2;
    let raio = (a * 24 / 100).clamp(70, 112);
    let centro_y = y + 64 + raio;
    tela.circulo(centro_x, centro_y + 3, raio, PRETO, 36);
    tela.circulo(centro_x, centro_y, raio, BRANCO, 255);
    tela.anel(centro_x, centro_y, raio, 2.0, LILAS, 255);
    for marca in 0..12 {
        let angulo = marca as f32 * 6.2831855 / 12.0;
        let (seno_a, cosseno_a) = (seno(angulo), cosseno(angulo));
        let interno = raio as f32 - if marca % 3 == 0 { 16.0 } else { 10.0 };
        tela.linha(
            centro_x + (seno_a * interno) as i32,
            centro_y - (cosseno_a * interno) as i32,
            centro_x + (seno_a * (raio as f32 - 6.0)) as i32,
            centro_y - (cosseno_a * (raio as f32 - 6.0)) as i32,
            if marca % 3 == 0 { 3.4 } else { 2.0 },
            CINZA_SUAVE,
            255,
        );
    }
    let segundos = agora.segundo as f32 + fracao_ms as f32 / 1000.0;
    let minutos = agora.minuto as f32 + segundos / 60.0;
    let horas = (agora.hora % 12) as f32 + minutos / 60.0;
    let ponteiro = |fracao: f32, comprimento: f32, espessura: f32, cor: Cor| {
        let angulo = fracao * 6.2831855;
        tela.linha(
            centro_x,
            centro_y,
            centro_x + (seno(angulo) * comprimento) as i32,
            centro_y - (cosseno(angulo) * comprimento) as i32,
            espessura,
            cor,
            255,
        );
    };
    ponteiro(horas / 12.0, raio as f32 * 0.52, 7.0, CINZA_TEXTO);
    ponteiro(minutos / 60.0, raio as f32 * 0.76, 5.0, CINZA_TEXTO);
    ponteiro(segundos / 60.0, raio as f32 * 0.84, 2.6, ROXO);
    tela.circulo(centro_x, centro_y, 6, ROXO, 255);
    tela.circulo(centro_x, centro_y, 2, BRANCO, 255);

    // Hora digital grande e data por extenso, como no conceito.
    let mut hora = Linha::nova();
    let _ = write!(hora, "{:02}:{:02}", agora.hora, agora.minuto);
    let hora_y = centro_y + raio + 18;
    FONTE_GRANDE.desenhar_centralizado(tela, hora.texto(), centro_x, hora_y, CINZA_TEXTO, 255);
    let mut data = Linha::nova();
    let _ = write!(
        data,
        "{}, {} de {} de {}",
        nome_dia_semana(agora.ano, agora.mes, agora.dia),
        agora.dia,
        nome_mes(agora.mes),
        agora.ano
    );
    FONTE_MEDIA.desenhar_centralizado(
        tela,
        data.texto(),
        centro_x,
        hora_y + FONTE_GRANDE.altura as i32 + 4,
        CINZA_SUAVE,
        255,
    );
    // Segundos ao lado da hora digital, sem sobrepor a data.
    let mut segundos_texto = Linha::nova();
    let _ = write!(segundos_texto, ":{:02}", agora.segundo);
    FONTE_MEDIA.desenhar(
        tela,
        segundos_texto.texto(),
        centro_x + FONTE_GRANDE.largura(hora.texto()) / 2 + 6,
        hora_y + FONTE_GRANDE.altura as i32 - FONTE_MEDIA.altura as i32 - 14,
        ROXO,
        255,
    );
}
