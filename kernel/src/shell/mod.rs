//! A interface gráfica do 4UOS (o "shell" do projeto lógico).
//!
//! Conforme a etapa 5: `login` (tela de entrada idêntica ao Windows no
//! layout, arte própria), `desktop` (área de trabalho estilo KDE com
//! barra de tarefas e a janela do programa relógio) e `console` (Shell
//! de texto do Ctrl+Alt+F2, inicialmente só com login — RF-11).
//!
//! Nesta entrega tudo roda dentro do kernel (ainda não há processos
//! separados: isso é a v0.7.0). O estado de cada tela mora aqui, o
//! desenho usa o motor de `drivers::tela` e o laço principal em
//! `main.rs` entrega teclas e mouse.

pub mod console;
pub mod desktop;
pub mod login;

use crate::drivers::tela::{Cor, Tela};

/// Senha de demonstração desta entrega. A validação de verdade (hash,
/// D-02) é a v0.5.0 do planejamento; aqui o objetivo é ver o ambiente
/// gráfico funcionando, então a senha é pública e mostrada na tela.
pub const SENHA_DEMONSTRACAO: &str = "4uos";
/// Nome mostrado no login, como no conceito aprovado.
pub const NOME_USUARIO: &str = "Usuário";

/// Texto pequeno montado na pilha, sem alocador (o kernel ainda não tem
/// gerenciador de memória para pedir String).
pub struct Linha {
    buffer: [u8; 160],
    tamanho: usize,
}

impl Linha {
    pub fn nova() -> Linha {
        Linha {
            buffer: [0; 160],
            tamanho: 0,
        }
    }
    pub fn texto(&self) -> &str {
        core::str::from_utf8(&self.buffer[..self.tamanho]).unwrap_or("")
    }
}

impl core::fmt::Write for Linha {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let bytes = s.as_bytes();
        let cabe = bytes.len().min(self.buffer.len() - self.tamanho);
        self.buffer[self.tamanho..self.tamanho + cabe].copy_from_slice(&bytes[..cabe]);
        self.tamanho += cabe;
        Ok(())
    }
}

/// Um retângulo da interface, para desenho e teste de clique.
#[derive(Clone, Copy)]
pub struct Retangulo {
    pub x: i32,
    pub y: i32,
    pub largura: i32,
    pub altura: i32,
}

impl Retangulo {
    pub fn contem(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.largura && y >= self.y && y < self.y + self.altura
    }
}

// -- Ícones desenhados com formas suaves (arte própria) --------------------

/// Ícone de relógio: círculo + ponteiros.
pub fn icone_relogio(tela: &Tela, cx: i32, cy: i32, raio: i32, cor: Cor) {
    tela.anel(cx, cy, raio, 2.4, cor, 255);
    tela.linha(cx, cy, cx, cy - raio * 2 / 3, 2.4, cor, 255);
    tela.linha(cx, cy, cx + raio / 2, cy + raio / 4, 2.4, cor, 255);
    tela.circulo(cx, cy, 2, cor, 255);
}

/// Ícone de rede sem fio: arcos concêntricos + ponto.
pub fn icone_rede(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    for raio in [7, 12, 17] {
        tela.arco(cx, cy + 8, raio, 2.6, 215.0, 325.0, cor, 255);
    }
    tela.circulo(cx, cy + 8, 3, cor, 255);
}

/// Ícone de energia: anel aberto em cima + traço vertical.
pub fn icone_energia(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    // Anel com vão no topo (270°): dois arcos, um de cada lado do vão.
    tela.arco(cx, cy + 2, 13, 2.8, 300.0, 360.0, cor, 255);
    tela.arco(cx, cy + 2, 13, 2.8, 0.0, 240.0, cor, 255);
    tela.linha(cx, cy - 16, cx, cy - 2, 3.0, cor, 255);
}

/// Ícone de acessibilidade: pessoa estilizada (cabeça, tronco, braços).
pub fn icone_acessibilidade(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    tela.circulo(cx, cy - 13, 4, cor, 255);
    tela.linha(cx, cy - 8, cx, cy + 6, 3.2, cor, 255);
    tela.linha(cx - 11, cy - 4, cx + 11, cy - 4, 3.2, cor, 255);
    tela.linha(cx, cy + 6, cx - 8, cy + 17, 3.2, cor, 255);
    tela.linha(cx, cy + 6, cx + 8, cy + 17, 3.2, cor, 255);
}

/// Ícone de grade de programas (lançador estilo KDE).
pub fn icone_grade(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    for linha in 0..3 {
        for coluna in 0..3 {
            tela.circulo(cx - 10 + coluna * 10, cy - 10 + linha * 10, 3, cor, 255);
        }
    }
}
