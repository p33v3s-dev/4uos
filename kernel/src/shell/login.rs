//! Tela de login: idêntica à do Windows no layout, arte própria.
//!
//! Como no conceito aprovado: fundo roxo desfocado em tela cheia,
//! avatar circular central com a logo real, nome do usuário, campo de
//! senha central com seta de entrar, "Esqueci minha senha", "Opções de
//! entrada" e os ícones de acessibilidade/rede/energia no canto
//! inferior direito. Nenhuma arte, ícone ou marca da Microsoft: tudo
//! desenhado pelo motor do kernel com a identidade roxa do 4UOS.
//!
//! Senha desta entrega: demonstração pública ("4uos", mostrada na
//! tela). A validação de verdade, com hash, é a v0.5.0 (decisão D-02).

//!
//! Quem chama: o `main.rs` — digitar/apagar a cada tecla, conferir no
//! Enter ou no clique da seta, e `desenhar` quando a cena está suja.
//! Entrega: o estado do campo de senha e a cena completa do login
//! sobre o fundo desfocado já guardado. NÃO faz ainda: não valida
//! usuário de verdade nem guarda senha com hash (demonstração pública
//! nesta entrega), e os links/ícones do canto são desenho do conceito,
//! ainda sem ação ao clicar.
use super::{
    icone_acessibilidade, icone_energia, icone_rede, Retangulo, NOME_USUARIO,
    SENHA_DEMONSTRACAO,
};
use crate::drivers::tela::{
    Cor, Tela, BRANCO, CINZA_SUAVE, CINZA_TEXTO, FONTE_LEVE, FONTE_NORMAL, FONTE_PEQUENA,
    FONTE_TITULO, LILAS, ROXO,
};
use core::fmt::Write as _;

/// Estado da tela de login.
/// Estado da tela de login.
///
/// A senha digitada mora num buffer fixo e NUNCA é desenhada: a tela
/// mostra só bolinhas, uma por caractere. `erro_ate_ms` e
/// `tremor_inicio_ms` são instantes no relógio de ritmo (`agora_ms`):
/// guardar instantes, em vez de contadores, faz a animação durar o
/// mesmo tempo real mesmo se o redesenho atrasar.
pub struct Login {
    /// Senha digitada (só para conferir a demonstração; nunca exibida).
    senha: [u8; 32],
    pub tamanho: usize,
    /// Instante (ms) em que a mensagem de erro some.
    pub erro_ate_ms: u64,
    /// Início do tremor do campo após senha errada (ms), 0 = sem tremor.
    pub tremor_inicio_ms: u64,
}

impl Login {
    /// Login recém-criado: campo vazio, sem erro nem tremor.
    pub fn novo() -> Login {
        Login {
            senha: [0; 32],
            tamanho: 0,
            erro_ate_ms: 0,
            tremor_inicio_ms: 0,
        }
    }
    /// Acrescenta um caractere à senha, se couber.
    /// Só ASCII: a senha de demonstração é ASCII e o buffer é de
    /// bytes; caractere acentuado é ignorado em vez de quebrar a
    /// comparação depois. Campo cheio também ignora, sem pânico.
    pub fn digitar(&mut self, caractere: char) {
        if caractere.is_ascii() && self.tamanho < self.senha.len() {
            self.senha[self.tamanho] = caractere as u8;
            self.tamanho += 1;
        }
    }
    /// Apaga o último caractere (Backspace). `saturating_sub` faz
    /// apagar com campo vazio continuar em zero, sem virar número
    /// gigante (subtração sem sinal abaixo de zero quebraria).
    pub fn apagar(&mut self) {
        self.tamanho = self.tamanho.saturating_sub(1);
    }
    /// Confere a senha de demonstração e limpa o campo.
    /// Confere a senha de demonstração e limpa o campo.
    ///
    /// Limpar sempre — certa ou errada — é o comportamento esperado de
    /// uma tela de login: ninguém quer a senha errada esperando para
    /// ser corrigida caractere a caractere, nem a certa ficando no
    /// buffer depois de entrar. Saída: `true` se pode entrar; quem
    /// chama decide a transição (fade) ou o erro (treme + mensagem).
    pub fn tentar_entrar(&mut self) -> bool {
        let digitada = core::str::from_utf8(&self.senha[..self.tamanho]).unwrap_or("");
        let certa = digitada == SENHA_DEMONSTRACAO;
        self.tamanho = 0;
        certa
    }
}

/// Geometria do campo de senha (para desenho e clique na seta).
/// Geometria do campo de senha, calculada da tela atual.
/// Uma função só para desenho e clique: a seta clicável deriva daqui,
/// então o botão desenhado e a área clicável são o mesmo lugar por
/// construção. A largura tem teto e respiro lateral para telas estreitas.
pub fn campo_senha(tela: &Tela) -> Retangulo {
    let largura = 360.min(tela.canvas_largura as i32 - 80);
    Retangulo {
        x: tela.canvas_largura as i32 / 2 - largura / 2,
        y: tela.canvas_altura as i32 * 57 / 100,
        largura,
        altura: 48,
    }
}

/// Botão de seta dentro do campo, à direita.
/// Botão de seta dentro do campo, à direita: área clicável do Enter.
pub fn botao_entrar(tela: &Tela) -> Retangulo {
    let campo = campo_senha(tela);
    Retangulo {
        x: campo.x + campo.largura - 52,
        y: campo.y + 4,
        largura: 48,
        altura: campo.altura - 8,
    }
}

/// Desenha a tela de login sobre o fundo desfocado já guardado.
/// `agora_ms` anima o cursor piscante e o tremor de senha errada.
/// Desenha a cena completa do login no quadro reserva.
///
/// Entradas: tela, estado e o instante atual (anima cursor e tremor).
/// Efeito: só o quadro reserva muda; apresentar e desenhar o cursor
/// do mouse são do chamador, nessa ordem (cursor por cima de tudo).
///
/// Passo a passo da composição (a ordem é a profundidade):
/// 1. Restaurar o fundo desfocado guardado: apaga a cena anterior
///    inteira de uma vez, sem deixar restos do cursor ou do tremor.
/// 2. Avatar circular com a arte real e nome do usuário, centrados
///    por proporção da altura — o layout acompanha a resolução.
/// 3. Campo de senha: sombra primeiro (atrás), borda de foco roxa,
///    miolo branco por cima deixando 2 px de borda aparecer. Se a
///    senha errou há menos de 360 ms, o campo inteiro é deslocado
///    lateralmente por uma tabelinha de fases — o tremor de "não".
///    Deslocar o retângulo antes de desenhar faz sombra, campo e
///    bolinhas tremerem juntos, como um objeto só.
/// 4. Conteúdo do campo: vazio mostra o rótulo "Senha"; com texto,
///    uma bolinha por caractere, nunca os caracteres. O cursor de
///    texto pisca a cada 530 ms (metade do tempo visível) na posição
///    seguinte ao último caractere.
/// 5. Seta de entrar desenhada com três linhas suaves, dentro da
///    área clicável de `botao_entrar`.
/// 6. Mensagem de erro (se dentro do prazo) empurra os links para
///    baixo em vez de sobrepor: o layout se reorganiza, como numa
///    interface de verdade.
/// 7. Links, ícones do canto e o aviso honesto da demonstração.
pub fn desenhar(tela: &Tela, login: &Login, agora_ms: u64) {
    tela.restaurar_fundo();
    let (l, a) = (tela.canvas_largura as i32, tela.canvas_altura as i32);
    let centro = l / 2;

    // Avatar circular com a logo real e nome do usuário.
    let raio_avatar = (a * 11 / 100).clamp(64, 110);
    tela.avatar(centro, a * 30 / 100, raio_avatar);
    FONTE_TITULO.desenhar_centralizado(
        tela,
        NOME_USUARIO,
        centro,
        a * 30 / 100 + raio_avatar + 22,
        BRANCO,
        255,
    );

    // Campo de senha: cartão branco arredondado com sombra, como no
    // conceito. Tremor lateral curto quando a senha está errada.
    let mut campo = campo_senha(tela);
    if login.tremor_inicio_ms > 0 && agora_ms.saturating_sub(login.tremor_inicio_ms) < 360 {
        let fase = (agora_ms - login.tremor_inicio_ms) as i32;
        campo.x += [0, -9, 9, -7, 7, -4, 4, 0][(fase / 45).min(7) as usize];
    }
    tela.sombra(campo.x, campo.y, campo.largura, campo.altura, 10);
    // Borda de foco roxa por baixo, miolo branco por cima (inset 2px).
    tela.retangulo_arredondado(campo.x, campo.y, campo.largura, campo.altura, 10, ROXO, 200);
    tela.retangulo_arredondado(
        campo.x + 2,
        campo.y + 2,
        campo.largura - 4,
        campo.altura - 4,
        8,
        BRANCO,
        255,
    );

    let texto_y = campo.y + (campo.altura - FONTE_NORMAL.altura as i32) / 2;
    if login.tamanho == 0 {
        FONTE_NORMAL.desenhar(tela, "Senha", campo.x + 24, texto_y, CINZA_SUAVE, 255);
    } else {
        // Bolinhas da senha, uma por caractere, sem revelar o conteúdo.
        for i in 0..login.tamanho {
            tela.circulo(campo.x + 26 + i as i32 * 18, campo.y + campo.altura / 2, 5, CINZA_TEXTO, 255);
        }
    }
    // Cursor piscante no fim do texto.
    if (agora_ms / 530) % 2 == 0 {
        let cursor_x = if login.tamanho == 0 {
            campo.x + 16
        } else {
            campo.x + 26 + login.tamanho as i32 * 18
        };
        tela.retangulo(cursor_x, campo.y + 11, 2, campo.altura - 22, CINZA_TEXTO, 200);
    }

    // Seta de entrar (botão clicável, também é o Enter).
    let botao = botao_entrar(tela);
    let seta_y = campo.y + campo.altura / 2;
    tela.linha(botao.x + 14, seta_y, botao.x + 32, seta_y, 3.0, CINZA_TEXTO, 255);
    tela.linha(botao.x + 24, seta_y - 8, botao.x + 33, seta_y, 3.0, CINZA_TEXTO, 255);
    tela.linha(botao.x + 24, seta_y + 8, botao.x + 33, seta_y, 3.0, CINZA_TEXTO, 255);

    // Links abaixo do campo, como no conceito.
    let mut y = campo.y + campo.altura + 26;
    if agora_ms < login.erro_ate_ms {
        let mut mensagem = super::Linha::nova();
        let _ = write!(
            mensagem,
            "Senha incorreta. Demonstração: {}",
            SENHA_DEMONSTRACAO
        );
        FONTE_NORMAL.desenhar_centralizado(
            tela,
            mensagem.texto(),
            centro,
            y,
            Cor::rgb(0xff, 0xb4, 0xc8),
            255,
        );
        y += 34;
    }
    FONTE_LEVE.desenhar_centralizado(tela, "Esqueci minha senha", centro, y, BRANCO, 235);
    FONTE_LEVE.desenhar_centralizado(tela, "Opções de entrada", centro, y + 36, BRANCO, 235);

    // Ícones do canto inferior direito: acessibilidade, rede, energia.
    let icone_y = a - 42;
    icone_acessibilidade(tela, l - 150, icone_y, BRANCO);
    icone_rede(tela, l - 98, icone_y - 6, BRANCO);
    icone_energia(tela, l - 46, icone_y, BRANCO);

    // Aviso honesto da demonstração, canto inferior esquerdo.
    let mut aviso = super::Linha::nova();
    let _ = write!(
        aviso,
        "4UOS v0.3.0 · demonstração — senha: {}",
        SENHA_DEMONSTRACAO
    );
    FONTE_PEQUENA.desenhar(tela, aviso.texto(), 22, a - 36, LILAS, 220);
}
