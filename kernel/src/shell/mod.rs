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

//!
//! Quem chama: o `main.rs`, que guarda o estado de cada tela e entrega
//! teclas/cliques conforme o modo ativo. Entrega: o estado e o desenho
//! de login, desktop e console, mais peças compartilhadas (texto sem
//! alocador, retângulos clicáveis, ícones). NÃO faz ainda: não há
//! processos separados nem janelas de aplicativos de verdade — tudo
//! roda dentro do kernel, e o único "programa" é o relógio.
pub mod console;
pub mod desktop;
pub mod login;

use crate::drivers::tela::{Cor, Tela};

/// Senha de demonstração desta entrega. A validação de verdade (hash,
/// D-02) é a v0.5.0 do planejamento; aqui o objetivo é ver o ambiente
/// gráfico funcionando, então a senha é pública e mostrada na tela.
/// A senha de demonstração, pública de propósito nesta entrega.
/// Ela aparece na própria tela de login: o objetivo aqui é ver o
/// ambiente gráfico funcionando, não proteger nada. A validação com
/// hash (nunca guardar a senha em si) é entrega futura planejada.
pub const SENHA_DEMONSTRACAO: &str = "4uos";
/// Nome mostrado no login, como no conceito aprovado.
pub const NOME_USUARIO: &str = "Usuário";

/// Texto pequeno montado na pilha, sem alocador (o kernel ainda não tem
/// gerenciador de memória para pedir String).
/// Texto pequeno montado na pilha, sem alocador.
///
/// Por que existe: montar textos com números ("clique em 512,300")
/// normalmente pede `String`, que pede um alocador de memória — e o
/// kernel ainda não tem um. `Linha` é um buffer fixo de 160 bytes com
/// o tamanho usado; implementar `core::fmt::Write` faz o `write!`
/// funcionar nela igualzinho a uma `String`, sem heap nenhum.
pub struct Linha {
    buffer: [u8; 160],
    tamanho: usize,
}

impl Linha {
    /// Linha vazia, pronta para receber `write!`.
    pub fn nova() -> Linha {
        Linha {
            buffer: [0; 160],
            tamanho: 0,
        }
    }
    /// O texto montado até aqui, como fatia legível.
    /// Se os bytes não formarem UTF-8 válido (não deve acontecer com
    /// o que escrevemos), devolve vazio em vez de quebrar.
    pub fn texto(&self) -> &str {
        core::str::from_utf8(&self.buffer[..self.tamanho]).unwrap_or("")
    }
}

impl core::fmt::Write for Linha {
    /// Acrescenta texto ao buffer, truncando no que couber.
    /// Truncar em silêncio é a escolha certa para diagnóstico e
    /// rótulos: melhor uma linha cortada do que estourar o buffer
    /// (que em Rust seguro seria pânico, e pânico aqui para o sistema).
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
/// Um retângulo da interface, para desenho e teste de clique.
/// A mesma geometria serve aos dois: quem desenha um botão e quem
/// testa o clique usam o mesmo retângulo, então nunca discordam
/// sobre onde o botão está.
pub struct Retangulo {
    pub x: i32,
    pub y: i32,
    pub largura: i32,
    pub altura: i32,
}

impl Retangulo {
    /// O ponto está dentro? Bordas esquerda/topo contam, direita/
/// baixo não — convenção que evita dois botões vizinhos reivindicarem
/// o mesmo pixel de fronteira.
    pub fn contem(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.x + self.largura && y >= self.y && y < self.y + self.altura
    }
}

// -- Ícones desenhados com formas suaves (arte própria) --------------------

/// Ícone de relógio: círculo + ponteiros.
/// Ícone de relógio desenhado com formas suaves (arte própria):
/// anel do mostrador, dois ponteiros e o pino central. Desenhar por
/// fórmula mantém o ícone nítido em qualquer tamanho, sem imagem.
pub fn icone_relogio(tela: &Tela, cx: i32, cy: i32, raio: i32, cor: Cor) {
    tela.anel(cx, cy, raio, 2.4, cor, 255);
    tela.linha(cx, cy, cx, cy - raio * 2 / 3, 2.4, cor, 255);
    tela.linha(cx, cy, cx + raio / 2, cy + raio / 4, 2.4, cor, 255);
    tela.circulo(cx, cy, 2, cor, 255);
}

/// Ícone de rede sem fio: arcos concêntricos + ponto.
/// Ícone de rede sem fio: três arcos concêntricos abertos para cima
/// mais o ponto da base — a leitura universal de "Wi-Fi".
pub fn icone_rede(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    for raio in [7, 12, 17] {
        tela.arco(cx, cy + 8, raio, 2.6, 215.0, 325.0, cor, 255);
    }
    tela.circulo(cx, cy + 8, 3, cor, 255);
}

/// Ícone de energia: anel aberto em cima + traço vertical.
/// Ícone de energia: anel com vão no topo (dois arcos) e o traço
/// vertical atravessando o vão, como no símbolo universal de liga/desliga.
pub fn icone_energia(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    // Anel com vão no topo (270°): dois arcos, um de cada lado do vão.
    tela.arco(cx, cy + 2, 13, 2.8, 300.0, 360.0, cor, 255);
    tela.arco(cx, cy + 2, 13, 2.8, 0.0, 240.0, cor, 255);
    tela.linha(cx, cy - 16, cx, cy - 2, 3.0, cor, 255);
}

/// Ícone de acessibilidade: pessoa estilizada (cabeça, tronco, braços).
/// Ícone de acessibilidade: pessoa estilizada com cabeça, tronco,
/// braços abertos e pernas, só com círculos e linhas suaves.
pub fn icone_acessibilidade(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    tela.circulo(cx, cy - 13, 4, cor, 255);
    tela.linha(cx, cy - 8, cx, cy + 6, 3.2, cor, 255);
    tela.linha(cx - 11, cy - 4, cx + 11, cy - 4, 3.2, cor, 255);
    tela.linha(cx, cy + 6, cx - 8, cy + 17, 3.2, cor, 255);
    tela.linha(cx, cy + 6, cx + 8, cy + 17, 3.2, cor, 255);
}

/// Ícone de grade de programas (lançador estilo KDE).
/// Ícone de grade de programas do lançador: 3×3 pontos.
pub fn icone_grade(tela: &Tela, cx: i32, cy: i32, cor: Cor) {
    for linha in 0..3 {
        for coluna in 0..3 {
            tela.circulo(cx - 10 + coluna * 10, cy - 10 + linha * 10, 3, cor, 255);
        }
    }
}
