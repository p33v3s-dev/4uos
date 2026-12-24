//! Drivers do kernel: cada peça de hardware no seu módulo.
//!
//! Conforme o projeto lógico (etapa 5): `tela` (framebuffer GOP +
//! motor de desenho), `teclado` e `mouse` (PS/2), `relogio` (RTC) e
//! `serial` (log de diagnóstico). A interface gráfica (shell) só fala
//! com estes módulos — nunca com portas de hardware diretamente.

//!
//! Quem chama: o `main.rs` (maestro) e a interface (`shell/`), sempre
//! através destas peças — nunca por portas de hardware diretas. É a
//! fronteira que permite trocar o hardware sem reescrever as telas.
//! Entrega: tela desenhável, teclas traduzidas, mouse com posição e
//! botões, data/hora reais e log de diagnóstico. NÃO faz ainda: não há
//! interrupções (tudo é sondagem), nem disco, rede ou som.
pub mod mouse;
pub mod relogio;
pub mod serial;
pub mod teclado;
pub mod tela;

use teclado::{ler_porta, Tecla, Teclado, ESTADO_DO_MOUSE, ESTADO_TEM_DADO, PORTA_DADOS, PORTA_ESTADO};

/// Entrada unificada: teclado + mouse sondados no mesmo controlador.
///
/// Como os dois dividem o controlador PS/2, a sondagem é uma só: o bit
/// 5 do estado diz de quem é cada byte. A interface recebe teclas
/// traduzidas por callback e consulta o mouse quando ele muda.
/// Entrada unificada: teclado + mouse no mesmo controlador PS/2.
///
/// Por que unificar: os dois dividem o chip 8042 e a mesma fila de
/// bytes. Se cada driver sondasse por conta própria, um roubaria os
/// bytes do outro. Aqui um único laço lê a fila e entrega cada byte
/// ao dono certo, conforme o bit de origem do estado.
pub struct Entrada {
    pub teclado: Teclado,
    pub mouse: mouse::Mouse,
    /// Clique completo (apertou) aguardando consumo. Sem isto, um
    /// clique rápido durante um redesenho longo se perderia: apertar e
    /// soltar chegariam no mesmo lote e o estado final seria "solto".
    clique_pendente: bool,
    soltou_pendente: bool,
}

impl Entrada {
    /// Cria a entrada com o cursor no centro da tela.
    /// Entradas: dimensões úteis da tela, para o mouse limitar o
    /// cursor e ele nunca sumir para fora do quadro.
    pub fn nova(largura_tela: i32, altura_tela: i32) -> Entrada {
        Entrada {
            teclado: Teclado::novo(),
            mouse: mouse::Mouse::novo(largura_tela, altura_tela),
            clique_pendente: false,
            soltou_pendente: false,
        }
    }

    /// Esvazia a fila do controlador uma vez, sem travar.
    /// Devolve `true` se o mouse mudou (mover/redesenhar o cursor).
    /// Cada tecla traduzida é entregue ao callback `ao_teclar`.
    /// Esvazia a fila do controlador uma vez, sem travar.
    ///
    /// Entrada: callback chamado para cada tecla traduzida, já com o
    /// estado das modificadoras daquele instante. Saída: `true` se o
    /// mouse mudou (quem chama marca a cena para redesenhar).
    ///
    /// Passo a passo da sondagem (polling):
    /// 1. Ler a porta de estado (0x64): o bit 0 diz se há byte
    ///    esperando. Se não há, sair na hora — sondar nunca pode
    ///    travar o laço principal esperando tecla que talvez não venha.
    /// 2. Havendo byte, ler a porta de dados (0x60). A ordem importa:
    ///    ler dados sem conferir o estado pegaria lixo/byte repetido;
    ///    e ler o byte é o que libera a fila para o próximo.
    /// 3. O bit 5 do estado diz a origem: mouse ou teclado. Entregar
    ///    ao dono errado transformaria movimento em "tecla" fantasma.
    /// 4. Byte do mouse: guardar se o botão esquerdo mudou de estado
    ///    (apertou/soltou) como evento pendente. Sem isso, um clique
    ///    rápido inteiro dentro de um lote se perderia, porque ao fim
    ///    do lote o botão já estaria solto de novo.
    /// 5. Byte do teclado: traduzir o scancode; se virou tecla de
    ///    verdade, entregar ao callback na hora, preservando a ordem.
    /// 6. Repetir até a fila esvaziar: um movimento de mouse gera
    ///    vários pacotes seguidos; processar só um por volta deixaria
    ///    o cursor atrasado em relação à mão.
    /// `unsafe` justificado: ler portas de E/S é instrução de máquina;
    /// só lemos as portas documentadas do controlador PS/2.
    pub fn sondar<F: FnMut(Tecla, &Teclado)>(&mut self, mut ao_teclar: F) -> bool {
        let mut mouse_mudou = false;
        loop {
            // SAFETY: portas do controlador PS/2.
            let estado = unsafe { ler_porta(PORTA_ESTADO) };
            if estado & ESTADO_TEM_DADO == 0 {
                break;
            }
            // SAFETY: só lemos porque o estado disse que há dado.
            let byte = unsafe { ler_porta(PORTA_DADOS) };
            if estado & ESTADO_DO_MOUSE != 0 {
                let antes = self.mouse.esquerdo;
                if self.mouse.processar(byte) {
                    mouse_mudou = true;
                    if self.mouse.esquerdo && !antes {
                        self.clique_pendente = true;
                    }
                    if !self.mouse.esquerdo && antes {
                        self.soltou_pendente = true;
                    }
                }
            } else if let Some(tecla) = self.teclado.processar(byte) {
                ao_teclar(tecla, &self.teclado);
            }
        }
        mouse_mudou
    }

    /// Consome o clique pendente (true uma única vez por aperto).
    /// Consome o clique pendente: devolve `true` uma única vez por
    /// aperto e limpa a marca. É o padrão "evento de borda": sem
    /// limpar, o mesmo clique seria tratado de novo a cada volta do
    /// laço (abriria e fecharia o menu sem parar).
    pub fn consumir_clique(&mut self) -> bool {
        let clique = self.clique_pendente;
        self.clique_pendente = false;
        clique
    }

    /// Consome o "soltou o botão" pendente (fim de arrasto).
    /// Idem para o "soltou o botão": é o sinal que encerra um arrasto
    /// de janela. Consumir uma vez só evita encerrar arrastos futuros.
    pub fn consumir_soltou(&mut self) -> bool {
        let soltou = self.soltou_pendente;
        self.soltou_pendente = false;
        soltou
    }
}
