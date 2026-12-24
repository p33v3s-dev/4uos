//! Shell de texto (Ctrl+Alt+F2): inicialmente só com login — RF-11.
//!
//! Decisão do criador: o Shell, no começo, não faz nada além de logar
//! com usuário e senha. Ctrl+Alt+F1 volta à tela gráfica exatamente
//! como estava (sessão e janelas preservadas). Comandos são entregas
//! futuras; aqui provamos a alternância e o login em texto.

//!
//! Quem chama: o `main.rs`, enquanto o modo é Console (Ctrl+Alt+F2).
//! Entrega: o estado do login em texto e seu desenho em tela cheia.
//! NÃO faz ainda: nenhum comando — decisão do criador de começar o
//! Shell só com login (RF-11); comandos são entrega futura. Voltar
//! com Ctrl+Alt+F1 preserva a sessão gráfica exatamente como estava,
//! porque este estado e o gráfico vivem separados no laço principal.
use super::{Linha, SENHA_DEMONSTRACAO};
use crate::drivers::tela::{Cor, Tela, BRANCO, FONTE_NORMAL, LILAS, PRETO, ROXO_CLARO, VERDE_OK};
use core::fmt::Write as _;

/// Etapa do login no console.
#[derive(Clone, Copy, PartialEq)]
/// Etapa do login no console: pedindo usuário, pedindo senha, logado.
/// A etapa decide para qual buffer a digitação vai e o que é desenhado.
pub enum Etapa {
    Usuario,
    Senha,
    Logado,
}

/// Estado do console de texto.
/// Estado do console: etapa, usuário e senha digitados, erro.
/// Buffers fixos de 32 bytes, como no login gráfico: sem alocador,
/// tamanho conhecido em tempo de compilação, excesso ignorado.
pub struct Console {
    pub etapa: Etapa,
    usuario: [u8; 32],
    usuario_tamanho: usize,
    senha: [u8; 32],
    senha_tamanho: usize,
    pub mensagem_erro: bool,
}

impl Console {
    /// Console recém-criado, pedindo o usuário.
    pub fn novo() -> Console {
        Console {
            etapa: Etapa::Usuario,
            usuario: [0; 32],
            usuario_tamanho: 0,
            senha: [0; 32],
            senha_tamanho: 0,
            mensagem_erro: false,
        }
    }
    /// Acrescenta o caractere ao campo da etapa atual.
    /// Depois de logado, digitar não faz nada (ainda não há comandos
    /// para receber texto) — ignorar é melhor que guardar lixo.
    pub fn digitar(&mut self, caractere: char) {
        if !caractere.is_ascii() {
            return;
        }
        match self.etapa {
            Etapa::Usuario if self.usuario_tamanho < 32 => {
                self.usuario[self.usuario_tamanho] = caractere as u8;
                self.usuario_tamanho += 1;
            }
            Etapa::Senha if self.senha_tamanho < 32 => {
                self.senha[self.senha_tamanho] = caractere as u8;
                self.senha_tamanho += 1;
            }
            _ => {}
        }
    }
    /// Apaga o último caractere do campo atual (Backspace),
    /// sem passar de zero. Logado: nada a apagar.
    pub fn apagar(&mut self) {
        match self.etapa {
            Etapa::Usuario => self.usuario_tamanho = self.usuario_tamanho.saturating_sub(1),
            Etapa::Senha => self.senha_tamanho = self.senha_tamanho.saturating_sub(1),
            Etapa::Logado => {}
        }
    }
    /// Enter: avança usuário → senha → confere o login de demonstração.
    /// Enter: avança a etapa do login.
    ///
    /// Passo a passo: na etapa do usuário, Enter só avança para a
    /// senha (qualquer nome serve na demonstração) e limpa o erro
    /// anterior; na etapa da senha, confere a senha de demonstração
    /// exigindo usuário não vazio — certa entra, errada volta para a
    /// etapa do usuário com mensagem de erro e campos limpos, como
    /// um login de verdade que não diz qual dos dois estava errado.
    /// A senha digitada é limpa nos dois casos, nunca fica guardada.
    pub fn confirmar(&mut self) {
        match self.etapa {
            Etapa::Usuario => {
                self.etapa = Etapa::Senha;
                self.mensagem_erro = false;
            }
            Etapa::Senha => {
                let senha = core::str::from_utf8(&self.senha[..self.senha_tamanho]).unwrap_or("");
                if senha == SENHA_DEMONSTRACAO && self.usuario_tamanho > 0 {
                    self.etapa = Etapa::Logado;
                    self.mensagem_erro = false;
                } else {
                    self.etapa = Etapa::Usuario;
                    self.usuario_tamanho = 0;
                    self.mensagem_erro = true;
                }
                self.senha_tamanho = 0;
            }
            Etapa::Logado => {}
        }
    }
    /// O nome digitado, como texto, para desenhar prompt e boas-vindas.
    fn usuario_texto(&self) -> &str {
        core::str::from_utf8(&self.usuario[..self.usuario_tamanho]).unwrap_or("")
    }
}

/// Desenha o console: fundo preto, texto verde/lilás, cursor piscante.
/// Desenha o console em tela cheia no quadro reserva.
///
/// Passo a passo: fundo preto preenchido (sem papel de parede: é a
/// cara de terminal), título e dicas honestas da demonstração, prompt
/// do usuário com o que já foi digitado e cursor em bloco piscando
/// só na etapa ativa, prompt da senha com um asterisco por caractere
/// (nunca a senha), mensagem de erro ou boas-vindas conforme o
/// estado, e no rodapé o atalho para voltar à tela gráfica. O cursor
/// pisca pelo mesmo relógio de ritmo do login (530 ms), então os dois
/// piscam no mesmo compasso do sistema.
pub fn desenhar(tela: &Tela, console: &Console, agora_ms: u64) {
    tela.preencher(PRETO);
    let margem = 64;
    let mut y = 72;
    let linha = |tela: &Tela, texto: &str, y: i32, cor: Cor| {
        FONTE_NORMAL.desenhar(tela, texto, margem, y, cor, 255);
    };
    linha(tela, "4UOS · Shell de texto", y, BRANCO);
    y += 44;
    linha(tela, "Login de demonstração (comandos chegam em entrega futura).", y, LILAS);
    y += 30;
    let mut dica = Linha::nova();
    let _ = write!(dica, "Usuário: qualquer nome · Senha: {}", SENHA_DEMONSTRACAO);
    linha(tela, dica.texto(), y, LILAS);
    y += 52;

    // Prompt do usuário (já digitado ou em digitação).
    let mut prompt_usuario = Linha::nova();
    let _ = write!(prompt_usuario, "usuário: {}", console.usuario_texto());
    linha(tela, prompt_usuario.texto(), y, VERDE_OK);
    if console.etapa == Etapa::Usuario && (agora_ms / 530) % 2 == 0 {
        let x = margem + FONTE_NORMAL.largura(prompt_usuario.texto()) + 4;
        tela.retangulo(x, y + 4, 9, 20, VERDE_OK, 255);
    }
    y += 38;

    if console.etapa != Etapa::Usuario {
        let mut prompt_senha = Linha::nova();
        let _ = write!(prompt_senha, "senha: ");
        for _ in 0..console.senha_tamanho {
            let _ = write!(prompt_senha, "*");
        }
        linha(tela, prompt_senha.texto(), y, VERDE_OK);
        if console.etapa == Etapa::Senha && (agora_ms / 530) % 2 == 0 {
            let x = margem + FONTE_NORMAL.largura(prompt_senha.texto()) + 4;
            tela.retangulo(x, y + 4, 9, 20, VERDE_OK, 255);
        }
        y += 52;
    }

    if console.mensagem_erro {
        linha(tela, "Login incorreto. Tente de novo.", y, Cor::rgb(0xff, 0x8f, 0xa8));
        y += 38;
    }
    if console.etapa == Etapa::Logado {
        let mut boas_vindas = Linha::nova();
        let _ = write!(boas_vindas, "Bem-vindo, {}! Login aceito.", console.usuario_texto());
        linha(tela, boas_vindas.texto(), y, BRANCO);
        y += 38;
        linha(tela, "O Shell ainda só faz login; comandos vêm depois.", y, LILAS);
    }
    linha(
        tela,
        "Ctrl+Alt+F1 volta à tela gráfica",
        tela.canvas_altura as i32 - 64,
        ROXO_CLARO,
    );
}
