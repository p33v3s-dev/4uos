//! A tela do kernel e o motor de desenho do ambiente gráfico.
//!
//! O que é o framebuffer? É a memória de pixels da placa de vídeo: cada
//! posição guarda a cor de um pixel, 4 bytes por pixel. O bootloader
//! obteve esse endereço do firmware (protocolo GOP) e o entregou no
//! `BootInfo`; depois da saída dos boot services ele continua válido.
//!
//! Como desenhamos sem piscar: nunca desenhamos direto no framebuffer.
//! Compomos a cena inteira num quadro reserva na memória do kernel
//! (o "backbuffer", técnica clássica de qualquer ambiente gráfico) e só
//! então copiamos o quadro pronto para a tela, de uma vez. Mouse se
//! mexendo, janela arrastando e relógio virando o segundo redesenham a
//! cena no quadro reserva — a tela só vê quadros completos.
//!
//! Também guardamos um segundo quadro com o fundo já pronto (papel de
//! parede ou abertura): compor uma cena nova começa copiando o fundo,
//! sem recalcular gradiente e ondas a cada movimento do mouse.
//!
//! Nada de desenho quadrado: retângulos têm cantos arredondados, círculos
//! e linhas têm borda suave (anti-aliasing por distância assinada, SDF),
//! textos usam fontes proporcionais pré-renderizadas com anti-aliasing
//! (scripts/gerar-assets.py) e sombras são camadas translúcidas.

//!
//! Quem chama: todo mundo que desenha — `main.rs`, `animacao.rs` e as
//! telas do `shell/`. Entrega: um quadro reserva para compor a cena
//! com formas suaves, textos proporcionais e imagens, e o ato de
//! apresentar o quadro pronto no framebuffer. NÃO faz ainda: não há
//! aceleração de GPU (cada pixel é calculado pela CPU), não há
//! janelas de verdade com recorte por aplicativo (a composição é uma
//! cena só, redesenhada inteira quando algo muda) e telas maiores que
//! 1920×1080 usam só a área que o quadro reserva cobre.
//!
//! O conjunto que precisa ser entendido junto (framebuffer,
//! backbuffer e apresentar):
//! 1. O framebuffer é a memória da placa de vídeo: escrever nele é
//!    aparecer na tela, na hora, pixel a pixel.
//! 2. Desenhar direto nele mostraria a cena sendo construída (fundo,
//!    depois janela, depois cursor) — o famoso piscar/rasgar.
//! 3. Por isso compomos tudo no quadro reserva (backbuffer), memória
//!    comum do kernel que ninguém vê, e só no fim copiamos o quadro
//!    completo de uma vez (`apresentar`). A tela só vê cenas prontas.
//! 4. Um segundo quadro guarda o fundo pronto (papel de parede ou
//!    abertura): cada cena nova começa copiando o fundo, em vez de
//!    recalcular gradiente e ondas a cada movimento do mouse.
use comum::BootInfo;

/// Uma cor RGB de 8 bits por canal.
#[derive(Clone, Copy, PartialEq)]
/// Uma cor RGB de 8 bits por canal (0..255 de vermelho, verde, azul).
/// Guardamos os canais separados para misturar cores com facilidade;
/// o empacotamento no formato do framebuffer acontece só na escrita.
pub struct Cor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Cor {
    /// Monta uma cor a partir dos três canais. `const` porque a
    /// paleta inteira é definida em tempo de compilação, sem custo.
    pub const fn rgb(r: u8, g: u8, b: u8) -> Cor {
        Cor { r, g, b }
    }
    /// Mistura duas cores: `t` de 0 (esta) a 255 (a outra).
    /// Mistura esta cor com outra: `t` de 0 (esta) a 255 (a outra).
    ///
    /// É a conta por trás de toda translucidez: cada canal vira a
    /// média ponderada `(a×(255-t) + b×t) / 255`. Com t=128, metade de
    /// cada — o "vidro fosco" da barra e as sombras nascem daqui,
    /// aplicados pixel a pixel sobre o que já estava no quadro.
    pub fn misturar(self, outra: Cor, t: u32) -> Cor {
        let m = |a: u8, b: u8| ((a as u32 * (255 - t) + b as u32 * t) / 255) as u8;
        Cor::rgb(m(self.r, outra.r), m(self.g, outra.g), m(self.b, outra.b))
    }
}

// Paleta própria do 4UOS (roxo neon sobre fundos profundos), a mesma do
// conceito aprovado — familiar como Windows/KDE, sem copiar arte alheia.
// Paleta própria do 4UOS. Nomear as cores (em vez de espalhar números
// hexadecimais pelas telas) garante que login, desktop e janela usem
// exatamente os mesmos tons — é a identidade visual virando código.
pub const PRETO: Cor = Cor::rgb(0, 0, 0);
pub const BRANCO: Cor = Cor::rgb(0xf7, 0xf4, 0xff);
pub const LILAS: Cor = Cor::rgb(0xc9, 0xb8, 0xe8);
pub const ROXO_SUAVE: Cor = Cor::rgb(0x9d, 0x8c, 0xc7);
pub const ROXO: Cor = Cor::rgb(0x7c, 0x3a, 0xed);
pub const ROXO_CLARO: Cor = Cor::rgb(0xa8, 0x55, 0xf7);
pub const AZUL_PROFUNDO: Cor = Cor::rgb(0x0b, 0x0b, 0x3d);
pub const VERDE_OK: Cor = Cor::rgb(0x7d, 0xe8, 0xa8);
pub const CINZA_TEXTO: Cor = Cor::rgb(0x3b, 0x36, 0x54);
pub const CINZA_SUAVE: Cor = Cor::rgb(0x6b, 0x66, 0x85);
pub const JANELA_FUNDO: Cor = Cor::rgb(0xf2, 0xf0, 0xfa);
pub const VERMELHO_FECHAR: Cor = Cor::rgb(0xe8, 0x11, 0x23);

/// Maior tela que o quadro reserva cobre (1920x1080). Telas maiores
/// mostram a cena no canto superior esquerdo sobre fundo preenchido —
/// limitação honesta desta entrega, registrada na documentação.
/// Tamanho máximo do quadro reserva. Dois quadros de 1920×1080×4 bytes
/// são ~16 MiB de memória estática: grandes demais para a pilha, por
/// isso vivem em `static`. O limite existe porque, sem alocador, o
/// tamanho precisa ser conhecido em tempo de compilação.
const MAX_LARGURA: usize = 1920;
const MAX_ALTURA: usize = 1080;

/// Quadro reserva onde a cena é composta antes de ir para a tela.
///
/// SAFETY do `static mut`: uma única linha de execução, sem
/// interrupções desenhando — só o laço principal do kernel usa.
/// O quadro reserva (backbuffer) e o fundo guardado.
///
/// `static mut` + `unsafe` em cada acesso: o Rust não prova sozinho
/// que ninguém usa os quadros ao mesmo tempo; a garantia é do desenho
/// do sistema — uma única linha de execução, sem interrupções
/// desenhando. Se um dia houver threads/interrupções de desenho, este
/// é o primeiro lugar que precisará de trava de verdade.
static mut QUADRO: [u32; MAX_LARGURA * MAX_ALTURA] = [0; MAX_LARGURA * MAX_ALTURA];
/// Fundo pronto (abertura, login ou papel de parede) para recompor cenas.
static mut FUNDO: [u32; MAX_LARGURA * MAX_ALTURA] = [0; MAX_LARGURA * MAX_ALTURA];

/// A tela: framebuffer herdado + geometria do quadro reserva.
/// A tela: endereço do framebuffer herdado + geometria do quadro.
///
/// Campos que merecem explicação: `base` é o ponteiro cru para a
/// memória de vídeo (só `apresentar` escreve nele); `passo` é quantos
/// pixels uma linha ocupa NA MEMÓRIA, que pode ser maior que a
/// largura visível (o firmware pode alinhar as linhas) — usar a
/// largura no lugar do passo entortaria a imagem em diagonal;
/// `formato_bgr` diz a ordem dos canais no pixel, que varia conforme
/// o firmware; `canvas_*` é a área útil de desenho, limitada ao
/// quadro reserva.
pub struct Tela {
    base: *mut u32,
    /// Largura visível total (o quadro reserva pode ser menor).
    #[allow(dead_code)]
    pub largura: u32,
    pub altura: u32,
    passo: u32,
    formato_bgr: bool,
    /// Largura/altura úteis do quadro reserva (limitadas ao máximo).
    pub canvas_largura: u32,
    pub canvas_altura: u32,
}

impl Tela {
    /// Monta a tela a partir do `BootInfo`. Não apaga nada: a abertura
    /// continua exatamente como o bootloader deixou.
    /// Monta a tela a partir do `BootInfo`, sem apagar nada.
    ///
    /// Não apagar é deliberado: a abertura do bootloader continua na
    /// tela enquanto o kernel se prepara, e a primeira coisa que
    /// apresentamos já é o frame seguinte da animação. Apagar aqui
    /// criaria o piscar preto que todo o desenho evita.
    pub fn do_boot_info(info: &BootInfo) -> Tela {
        Tela {
            base: info.frame_buffer_base as *mut u32,
            largura: info.largura,
            altura: info.altura,
            passo: info.passo,
            formato_bgr: info.formato_bgr == 1,
            canvas_largura: info.largura.min(MAX_LARGURA as u32),
            canvas_altura: info.altura.min(MAX_ALTURA as u32),
        }
    }

    /// Empacota RGB num `u32` na ordem que o framebuffer espera.
    /// Em formato BGR os canais vermelho e azul trocam de lugar;
    /// ignorar isso mostraria a identidade roxa virada em outra cor.
    fn empacotar(&self, cor: Cor) -> u32 {
        let (r, g, b) = (cor.r as u32, cor.g as u32, cor.b as u32);
        if self.formato_bgr {
            b | (g << 8) | (r << 16)
        } else {
            r | (g << 8) | (b << 16)
        }
    }
    /// O caminho inverso: lê um pixel guardado de volta como cor.
    /// Necessário para misturar translucidez sobre o que já foi
    /// desenhado e para escurecer a cena no fade.
    fn desempacotar(&self, valor: u32) -> Cor {
        if self.formato_bgr {
            Cor::rgb((valor >> 16) as u8, (valor >> 8) as u8, valor as u8)
        } else {
            Cor::rgb(valor as u8, (valor >> 8) as u8, (valor >> 16) as u8)
        }
    }

    /// Escreve um pixel opaco no quadro reserva (não vai à tela ainda).
    /// Escreve um pixel opaco no quadro reserva (ainda invisível).
    ///
    /// Passo a passo: primeiro o recorte — coordenadas fora do canvas
    /// são ignoradas em silêncio, o que permite desenhar formas
    /// parcialmente fora da tela (janela arrastada para a borda, sombra
    /// maior que a janela) sem cada chamador conferir limites. Depois,
    /// o índice no quadro é `y × largura_máxima + x`: o quadro é um
    /// vetor linear, e a largura máxima (não a do canvas) é o passo
    /// dele — confundir os dois deslocaria cada linha. `unsafe`
    /// justificado: acesso ao `static mut`, com coordenadas já
    /// recortadas e uma única linha de execução.
    pub fn escrever(&self, x: i32, y: i32, cor: Cor) {
        if x < 0 || y < 0 || x as u32 >= self.canvas_largura || y as u32 >= self.canvas_altura {
            return;
        }
        // SAFETY: coordenadas recortadas para dentro do quadro reserva;
        // uma única linha de execução (ver QUADRO).
        unsafe {
            let quadro = &mut *core::ptr::addr_of_mut!(QUADRO);
            quadro[y as usize * MAX_LARGURA + x as usize] = self.empacotar(cor);
        }
    }

    /// Mistura uma cor translúcida sobre o pixel atual do quadro.
    /// `alpha` 0 = invisível, 255 = opaco. É a base de sombras, vidro
    /// fosco da barra, ondas do papel de parede e bordas suaves.
    /// Mistura uma cor translúcida sobre o pixel atual do quadro.
    ///
    /// É a operação mais importante do motor: sombras, vidro fosco,
    /// bordas suaves e letras anti-aliased são todos "misturar com
    /// alpha". Passo a passo: alpha 0 sai na hora (invisível, nem lê);
    /// alpha 255 vira escrita opaca direta; no meio, lê o pixel atual,
    /// mistura proporcionalmente e escreve de volta. Sem ler o atual,
    /// translucidez seria impossível — não saberíamos o que está
    /// embaixo para deixar aparecer parcialmente.
    pub fn misturar_pixel(&self, x: i32, y: i32, cor: Cor, alpha: u32) {
        if alpha == 0 || x < 0 || y < 0 || x as u32 >= self.canvas_largura || y as u32 >= self.canvas_altura {
            return;
        }
        if alpha >= 255 {
            self.escrever(x, y, cor);
            return;
        }
        // SAFETY: idem escrever().
        unsafe {
            let quadro = &mut *core::ptr::addr_of_mut!(QUADRO);
            let indice = y as usize * MAX_LARGURA + x as usize;
            let atual = self.desempacotar(quadro[indice]);
            quadro[indice] = self.empacotar(atual.misturar(cor, alpha));
        }
    }

    /// Pinta o quadro inteiro de uma cor só.
    /// Pinta o canvas inteiro de uma cor (começo de cena simples,
    /// como o console e o modo detalhado, que não têm papel de parede).
    pub fn preencher(&self, cor: Cor) {
        let valor = self.empacotar(cor);
        // SAFETY: uma única linha de execução (ver QUADRO).
        unsafe {
            let quadro = &mut *core::ptr::addr_of_mut!(QUADRO);
            for y in 0..self.canvas_altura as usize {
                for x in 0..self.canvas_largura as usize {
                    quadro[y * MAX_LARGURA + x] = valor;
                }
            }
        }
    }

    /// Guarda o quadro atual como fundo pronto para recompor cenas.
    /// Guarda o quadro atual como fundo pronto para recompor cenas.
    ///
    /// Copia só a área útil do canvas, linha a linha: copiar o buffer
    /// máximo inteiro (16 MiB) a cada troca de tela pesaria na
    /// emulação sem mudar um pixel visível. Quem chama: as preparações
    /// de fundo do `main.rs`, logo depois de desenhar o fundo.
    pub fn salvar_fundo(&self) {
        // Copia só a área útil do canvas (não o buffer máximo): em
        // emulação, copiar 16 MiB a cada cena deixaria o mouse pesado.
        // SAFETY: uma única linha de execução (ver QUADRO/FUNDO).
        unsafe {
            let quadro = &*core::ptr::addr_of!(QUADRO);
            let fundo = &mut *core::ptr::addr_of_mut!(FUNDO);
            for y in 0..self.canvas_altura as usize {
                let inicio = y * MAX_LARGURA;
                let fim = inicio + self.canvas_largura as usize;
                fundo[inicio..fim].copy_from_slice(&quadro[inicio..fim]);
            }
        }
    }

    /// Começa uma cena nova a partir do fundo guardado.
    /// Começa uma cena nova copiando o fundo guardado para o quadro.
    /// É o primeiro passo de quase todo desenho de tela: sem ele, os
    /// restos da cena anterior (cursor velho, janela na posição antiga)
    /// ficariam por baixo da cena nova, como fantasmas.
    pub fn restaurar_fundo(&self) {
        // SAFETY: uma única linha de execução (ver QUADRO/FUNDO).
        unsafe {
            let fundo = &*core::ptr::addr_of!(FUNDO);
            let quadro = &mut *core::ptr::addr_of_mut!(QUADRO);
            for y in 0..self.canvas_altura as usize {
                let inicio = y * MAX_LARGURA;
                let fim = inicio + self.canvas_largura as usize;
                quadro[inicio..fim].copy_from_slice(&fundo[inicio..fim]);
            }
        }
    }

    /// Copia o quadro pronto para o framebuffer: a tela vê a cena
    /// completa de uma vez, sem piscar nem mostrar desenho pela metade.
    /// Apresenta o quadro pronto no framebuffer, em brilho cheio.
    /// É o único momento em que a cena composta fica visível.
    pub fn apresentar(&self) {
        self.apresentar_brilho(255);
    }

    /// Como `apresentar`, mas escurecendo tudo por `brilho`/255 — é o
    /// fade suave entre abertura, login e área de trabalho.
    /// Copia o quadro para o framebuffer, com brilho ajustável.
    ///
    /// Passo a passo:
    /// 1. Percorrer o canvas linha a linha, respeitando o `passo` do
    ///    framebuffer (pixels por linha na memória de vídeo).
    /// 2. Se o brilho for menor que 255, escurecer cada canal na
    ///    proporção — é assim que o fade apresenta a mesma cena cada
    ///    vez mais clara, sem redesenhar nada.
    /// 3. Escrever com `write_volatile`: memória de vídeo não é
    ///    memória comum; o compilador não pode presumir que escritas
    ///    repetidas são inúteis nem reordená-las, porque cada uma é
    ///    um pixel aparecendo. Sem `volatile`, otimizações poderiam
    ///    descartar parte da cópia e a tela mostraria quadro velho.
    /// `unsafe` justificado: ponteiro do framebuffer vindo do
    /// `BootInfo`, válido após a saída dos boot services, e só
    /// escrevemos dentro da área visível calculada.
    pub fn apresentar_brilho(&self, brilho: u32) {
        // SAFETY: o framebuffer GOP do BootInfo continua válido após a
        // saída dos boot services; copiamos só a área visível, linha a
        // linha respeitando o passo (pixels por linha na memória).
        unsafe {
            let quadro = &*core::ptr::addr_of!(QUADRO);
            for y in 0..self.canvas_altura as usize {
                for x in 0..self.canvas_largura as usize {
                    let mut valor = quadro[y * MAX_LARGURA + x];
                    if brilho < 255 {
                        let cor = self.desempacotar(valor);
                        let escurecer = |c: u8| (c as u32 * brilho / 255) as u8;
                        valor = self.empacotar(Cor::rgb(
                            escurecer(cor.r),
                            escurecer(cor.g),
                            escurecer(cor.b),
                        ));
                    }
                    core::ptr::write_volatile(
                        self.base.add(y * self.passo as usize + x),
                        valor,
                    );
                }
            }
        }
    }

    // -- Formas suaves -----------------------------------------------------

    /// Retângulo simples (com translucidez opcional).
    /// Retângulo simples, com translucidez opcional.
    /// Serve para véus e barras; formas com canto vivo de propósito
    /// (o fio de luz da barra, o cursor de texto) usam esta.
    pub fn retangulo(&self, x: i32, y: i32, largura: i32, altura: i32, cor: Cor, alpha: u32) {
        for py in y..y + altura {
            for px in x..x + largura {
                self.misturar_pixel(px, py, cor, alpha);
            }
        }
    }

    /// Retângulo de cantos arredondados com borda suave.
    ///
    /// A técnica: para cada pixel, calculamos a distância até a borda
    /// (SDF — função de distância assinada). Dentro = opaco, fora =
    /// nada, e na faixa de 1 pixel da borda misturamos proporcional —
    /// é isso que tira o serrilhado dos cantos.
    /// Retângulo de cantos arredondados com borda suave (SDF).
    ///
    /// O conceito, para quem nunca viu: em vez de decidir pixel a pixel
    /// "dentro ou fora" (o que serrilha a diagonal do canto),
    /// calculamos a DISTÂNCIA de cada pixel até a borda da forma —
    /// a função de distância assinada (SDF). Longe dentro: opaco.
    /// Longe fora: nada. Na faixa de 1 pixel em volta da borda, a
    /// cobertura é proporcional à distância, e misturamos a cor nessa
    /// proporção: o olho enxerga uma curva lisa onde só há pixels
    /// quadrados parcialmente pintados. Todas as formas suaves deste
    /// arquivo (círculo, anel, linha, arco) usam a mesma ideia.
    pub fn retangulo_arredondado(
        &self,
        x: i32,
        y: i32,
        largura: i32,
        altura: i32,
        raio: i32,
        cor: Cor,
        alpha: u32,
    ) {
        self.retangulo_arredondado_evitando(x, y, largura, altura, raio, cor, alpha, None)
    }

    /// Como o retângulo arredondado, mas pulando uma área retangular
    /// (a sombra da janela não precisa pintar embaixo dela mesma —
    /// economiza mais de um milhão de misturas por quadro em emulação).
    #[allow(clippy::too_many_arguments)]
    /// Idem, pulando uma área retangular (otimização da sombra).
    ///
    /// Passo a passo da conta por pixel:
    /// 1. O raio é limitado à metade do menor lado: raio maior que
    ///    isso não é canto arredondado, é outra forma.
    /// 2. `dx`/`dy` medem quanto o pixel está além do "miolo" reto da
    ///    forma (a parte sem curva), a partir do centro.
    /// 3. Miolo longe da borda (dx e dy bem negativos): pintar direto,
    ///    sem raiz quadrada — é o caminho rápido da maior parte da área.
    /// 4. Perto da borda: a distância real combina a parte fora dos
    ///    eixos (Pitágoras) com a parte dentro, menos o raio. Sinal
    ///    negativo = dentro, positivo = fora, zero = na borda.
    /// 5. Cobertura = 0,5 − distância, limitada a 0..1: pixel centrado
    ///    na borda fica meio pintado; meio pixel para dentro, cheio.
    /// A área evitada existe porque a sombra da janela não precisa
    /// pintar embaixo da própria janela (ninguém vê): pular esse miolo
    /// economiza mais de um milhão de misturas por quadro em emulação.
    fn retangulo_arredondado_evitando(
        &self,
        x: i32,
        y: i32,
        largura: i32,
        altura: i32,
        raio: i32,
        cor: Cor,
        alpha: u32,
        evitar: Option<(i32, i32, i32, i32)>,
    ) {
        let raio = raio.min(largura / 2).min(altura / 2).max(0) as f32;
        let (cx, cy) = (x as f32 + largura as f32 / 2.0, y as f32 + altura as f32 / 2.0);
        let (hx, hy) = (largura as f32 / 2.0 - raio, altura as f32 / 2.0 - raio);
        for py in y - 1..y + altura + 1 {
            for px in x - 1..x + largura + 1 {
                if let Some((ex, ey, el, ea)) = evitar {
                    if px >= ex && px < ex + el && py >= ey && py < ey + ea {
                        continue;
                    }
                }
                let dx = absoluto(px as f32 + 0.5 - cx) - hx;
                let dy = absoluto(py as f32 + 0.5 - cy) - hy;
                if dx <= -1.0 && dy <= -1.0 {
                    // Miolo longe da borda: opaco direto, sem SDF.
                    self.misturar_pixel(px, py, cor, alpha);
                    continue;
                }
                let fora_x = dx.max(0.0);
                let fora_y = dy.max(0.0);
                let distancia =
                    raiz_quadrada(fora_x * fora_x + fora_y * fora_y) + dx.max(dy).min(0.0) - raio;
                let cobertura = limitar01(0.5 - distancia);
                if cobertura > 0.0 {
                    self.misturar_pixel(px, py, cor, (alpha as f32 * cobertura) as u32);
                }
            }
        }
    }

    /// Sombra suave de janela/cartão: camadas arredondadas translúcidas
    /// deslocadas para baixo, cada vez maiores e mais fracas.
    /// Sombra suave de janela/cartão.
    ///
    /// Não há borrão (blur) de verdade aqui: empilhamos 5 retângulos
    /// arredondados translúcidos, cada vez maiores, mais fracos e um
    /// pouco mais para baixo. O olho lê esse degradê em degraus finos
    /// como sombra difusa — truque clássico de quem desenha sem GPU.
    /// Deslocar para baixo simula luz vindo de cima, como nos sistemas
    /// que o conceito imita.
    pub fn sombra(&self, x: i32, y: i32, largura: i32, altura: i32, raio: i32) {
        for camada in 0..5 {
            let expansao = camada * 3;
            self.retangulo_arredondado_evitando(
                x - expansao,
                y - expansao + 6 + camada * 2,
                largura + expansao * 2,
                altura + expansao * 2,
                raio + expansao,
                PRETO,
                26 - camada as u32 * 4,
                Some((x, y, largura, altura)),
            );
        }
    }

    /// Círculo cheio com borda suave.
    /// Círculo cheio com borda suave: distância do pixel ao centro
    /// menos o raio, cobertura proporcional na faixa da borda (SDF,
    /// ver `retangulo_arredondado`). O laço cobre o quadrado em volta
    /// do círculo com 1 pixel de margem, para a borda suave caber.
    pub fn circulo(&self, cx: i32, cy: i32, raio: i32, cor: Cor, alpha: u32) {
        for py in cy - raio - 1..cy + raio + 2 {
            for px in cx - raio - 1..cx + raio + 2 {
                let dx = px as f32 + 0.5 - cx as f32;
                let dy = py as f32 + 0.5 - cy as f32;
                let distancia = raiz_quadrada(dx * dx + dy * dy) - raio as f32;
                let cobertura = limitar01(0.5 - distancia);
                if cobertura > 0.0 {
                    self.misturar_pixel(px, py, cor, (alpha as f32 * cobertura) as u32);
                }
            }
        }
    }

    /// Anel (circunferência com espessura) de borda suave — relógio
    /// analógico, ícone de energia, contorno do avatar.
    /// Anel (circunferência com espessura) de borda suave.
    /// A distância vira "quão longe do raio ideal": valor absoluto,
    /// porque tanto faz estar um pouco dentro ou um pouco fora da
    /// circunferência — a tinta cobre `espessura/2` para cada lado.
    pub fn anel(&self, cx: i32, cy: i32, raio: i32, espessura: f32, cor: Cor, alpha: u32) {
        let alcance = raio + espessura as i32 + 2;
        for py in cy - alcance..cy + alcance {
            for px in cx - alcance..cx + alcance {
                let dx = px as f32 + 0.5 - cx as f32;
                let dy = py as f32 + 0.5 - cy as f32;
                let distancia = absoluto(raiz_quadrada(dx * dx + dy * dy) - raio as f32);
                let cobertura = limitar01(espessura / 2.0 + 0.5 - distancia);
                if cobertura > 0.0 {
                    self.misturar_pixel(px, py, cor, (alpha as f32 * cobertura) as u32);
                }
            }
        }
    }

    /// Linha grossa com pontas e bordas suaves (ponteiros, ícones).
    /// Linha grossa com pontas arredondadas e bordas suaves.
    ///
    /// Passo a passo: para cada pixel da caixa em volta do segmento,
    /// projetamos o pixel sobre a reta do segmento (o parâmetro `t`,
    /// limitado a 0..1 para as pontas não esticarem infinitamente),
    /// achamos o ponto mais próximo do segmento e medimos a distância
    /// até ele. Cobertura proporcional a essa distância dá a borda
    /// suave e, de quebra, pontas redondas — é o que faz ponteiros do
    /// relógio e ícones parecerem desenhados, não serrilhados.
    /// Segmento de comprimento zero vira ponto (t = 0), sem divisão
    /// por zero.
    pub fn linha(&self, x0: i32, y0: i32, x1: i32, y1: i32, espessura: f32, cor: Cor, alpha: u32) {
        let margem = espessura as i32 + 2;
        let (min_x, max_x) = (x0.min(x1) - margem, x0.max(x1) + margem);
        let (min_y, max_y) = (y0.min(y1) - margem, y0.max(y1) + margem);
        let (ax, ay) = (x0 as f32, y0 as f32);
        let (bx, by) = (x1 as f32 - ax, y1 as f32 - ay);
        let comprimento2 = bx * bx + by * by;
        for py in min_y..max_y {
            for px in min_x..max_x {
                let (pxf, pyf) = (px as f32 + 0.5 - ax, py as f32 + 0.5 - ay);
                // Projeção do pixel no segmento, limitada às pontas.
                let t = if comprimento2 > 0.0 {
                    limitar01((pxf * bx + pyf * by) / comprimento2)
                } else {
                    0.0
                };
                let dx = pxf - bx * t;
                let dy = pyf - by * t;
                let distancia = raiz_quadrada(dx * dx + dy * dy);
                let cobertura = limitar01(espessura / 2.0 + 0.5 - distancia);
                if cobertura > 0.0 {
                    self.misturar_pixel(px, py, cor, (alpha as f32 * cobertura) as u32);
                }
            }
        }
    }

    /// Arco de circunferência (ícone de rede): ângulos em graus,
    /// 0 = direita, crescendo no sentido horário (y para baixo).
    /// Arco de circunferência (ícones de rede e energia).
    ///
    /// É o anel com um teste a mais: além da distância ao raio, o
    /// ângulo do pixel precisa estar entre início e fim. Ângulos em
    /// graus, 0 à direita, crescendo no sentido horário porque na tela
    /// o y cresce para baixo — o contrário do círculo trigonométrico
    /// da escola, detalhe que inverteria o ícone se esquecido.
    pub fn arco(
        &self,
        cx: i32,
        cy: i32,
        raio: i32,
        espessura: f32,
        inicio_graus: f32,
        fim_graus: f32,
        cor: Cor,
        alpha: u32,
    ) {
        let alcance = raio + espessura as i32 + 2;
        for py in cy - alcance..cy + alcance {
            for px in cx - alcance..cx + alcance {
                let dx = px as f32 + 0.5 - cx as f32;
                let dy = py as f32 + 0.5 - cy as f32;
                let distancia = absoluto(raiz_quadrada(dx * dx + dy * dy) - raio as f32);
                let cobertura = limitar01(espessura / 2.0 + 0.5 - distancia);
                if cobertura <= 0.0 {
                    continue;
                }
                let mut angulo = atan2_graus(dy, dx);
                if angulo < 0.0 {
                    angulo += 360.0;
                }
                if angulo >= inicio_graus && angulo <= fim_graus {
                    self.misturar_pixel(px, py, cor, (alpha as f32 * cobertura) as u32);
                }
            }
        }
    }

    // -- Papel de parede ---------------------------------------------------

    /// Papel de parede do conceito: gradiente azul→roxo profundo, brilho
    /// suave e ondas translúcidas na parte de baixo. Com `desfocado`
    /// (login), escurece e suaviza — o fundo fosco atrás do cartão,
    /// como no Windows, mas com arte e cores próprias.
    /// Papel de parede do conceito, desenhado por fórmula (sem imagem).
    ///
    /// Passo a passo das camadas:
    /// 1. Gradiente vertical azul profundo → roxo, linha a linha, com
    ///    um brilho diagonal vindo do canto superior direito misturado
    ///    por pixel. Sem imagem de fundo, o papel de parede se adapta
    ///    a qualquer resolução e não pesa no binário.
    /// 2. Três ondas senoidais translúcidas na parte de baixo: para
    ///    cada coluna, a altura da curva é seno(x) com amplitude e
    ///    fase próprias; pintamos uma fita de luz sobre a curva (mais
    ///    forte no centro, desvanecendo nas bordas) e um véu abaixo
    ///    dela, mais denso com a profundidade. Somar um segundo seno
    ///    mais rápido evita a onda perfeitamente regular, com cara de
    ///    desenho de matemática.
    /// 3. Se `desfocado` (login), um véu escuro translúcido por cima
    ///    de tudo: não é desfoque de verdade, mas entrega a mesma
    ///    leitura visual — fundo recuado, cartão de login legível.
    /// Quem chama guarda o resultado como fundo; este cálculo pesado
    /// roda só na troca de tela, não a cada movimento do mouse.
    pub fn papel_de_parede(&self, desfocado: bool) {
        let (l, a) = (self.canvas_largura as i32, self.canvas_altura as i32);
        for y in 0..a {
            // Gradiente vertical: azul profundo em cima, roxo embaixo.
            let t = (y * 255 / a.max(1)) as u32;
            let base = AZUL_PROFUNDO.misturar(Cor::rgb(0x3b, 0x0f, 0x6e), t);
            for x in 0..l {
                // Brilho diagonal suave vindo do canto superior direito.
                let brilho = ((x * 2 + (a - y)) * 40 / (l * 2 + a)).min(40) as u32;
                let cor = base.misturar(ROXO, brilho);
                self.escrever(x, y, cor);
            }
        }
        // Ondas: três curvas senoidais translúcidas com preenchimento
        // abaixo, como as fitas de luz do conceito aprovado.
        let ondas: [(f32, f32, f32, Cor, u32); 3] = [
            (0.74, 26.0, 0.0, ROXO_CLARO, 46),
            (0.80, 34.0, 1.7, ROXO, 60),
            (0.87, 22.0, 3.4, Cor::rgb(0xd8, 0xb4, 0xfe), 40),
        ];
        for (altura_rel, amplitude, fase, cor, alpha) in ondas {
            for x in 0..l {
                let onda_y = a as f32 * altura_rel
                    + seno(x as f32 / l as f32 * 6.2831 * 1.35 + fase) * amplitude
                    + seno(x as f32 / l as f32 * 6.2831 * 3.1 + fase * 2.0) * amplitude * 0.35;
                // Fita de luz sobre a curva + véu abaixo dela.
                for dy in -3i32..4 {
                    let forca = (4 - dy.abs()) as u32;
                    self.misturar_pixel(x, onda_y as i32 + dy, cor, alpha * forca / 4);
                }
                let inicio = onda_y as i32 + 4;
                for y in inicio..a {
                    let profundidade = ((y - inicio) * 30 / (a - inicio).max(1)).min(30) as u32;
                    self.misturar_pixel(x, y, cor, alpha / 3 + profundidade / 2);
                }
            }
        }
        if desfocado {
            // Véu escuro por cima: o login fica legível e com cara de
            // vidro fosco sobre o papel de parede.
            self.retangulo(0, 0, l, a, Cor::rgb(0x12, 0x05, 0x33), 92);
        }
    }

    // -- Imagens embutidas -------------------------------------------------

    /// Desenha um frame da animação da logo (mesmo algoritmo bilinear do
    /// bootloader, para a transição ser invisível) no quadro reserva.
    /// Desenha um frame da animação da logo, ampliado com suavidade.
    ///
    /// Entradas: paleta (256 cores), índices do frame decodificado,
    /// tamanho de origem e onde/com que tamanho desenhar. É o mesmo
    /// algoritmo do bootloader — se fosse diferente, a logo mudaria
    /// de aspecto no instante da entrega e a transição piscaria.
    ///
    /// Passo a passo da ampliação bilinear:
    /// 1. Para cada pixel de destino, achar a posição correspondente
    ///    na origem em ponto fixo (×256): a parte inteira é o pixel
    ///    de origem, a fração diz "quanto andamos" para o vizinho.
    /// 2. Pegar as cores dos 4 pixels de origem em volta (via paleta).
    /// 3. Misturar os dois de cima pela fração horizontal, os dois de
    ///    baixo idem, e os resultados pela fração vertical. Ampliar
    ///    copiando o pixel mais próximo deixaria a logo quadriculada;
    ///    a mistura bilinear é o que mantém a arte lisa em tela cheia.
    pub fn frame_da_logo(
        &self,
        paleta: &[u8],
        indices: &[u8],
        origem: (u32, u32),
        centro_x: i32,
        topo: i32,
        destino: u32,
    ) {
        let (origem_l, origem_a) = origem;
        let inicio_x = centro_x - destino as i32 / 2;
        let cor = |x: usize, y: usize| -> [u32; 3] {
            let indice = indices[y * origem_l as usize + x] as usize;
            [
                paleta[indice * 3] as u32,
                paleta[indice * 3 + 1] as u32,
                paleta[indice * 3 + 2] as u32,
            ]
        };
        for dy in 0..destino {
            let oy = (dy * origem_a * 256 / destino).min((origem_a - 1) * 256);
            let (y0, fy) = ((oy / 256) as usize, (oy % 256) as u32);
            let y1 = (y0 + 1).min(origem_a as usize - 1);
            for dx in 0..destino {
                let ox = (dx * origem_l * 256 / destino).min((origem_l - 1) * 256);
                let (x0, fx) = ((ox / 256) as usize, (ox % 256) as u32);
                let x1 = (x0 + 1).min(origem_l as usize - 1);
                let (c00, c10, c01, c11) = (cor(x0, y0), cor(x1, y0), cor(x0, y1), cor(x1, y1));
                let mut canais = [0u8; 3];
                for c in 0..3 {
                    let cima = c00[c] * (256 - fx) + c10[c] * fx;
                    let baixo = c01[c] * (256 - fx) + c11[c] * fx;
                    canais[c] = ((cima * (256 - fy) + baixo * fy) / 65536).min(255) as u8;
                }
                self.escrever(
                    inicio_x + dx as i32,
                    topo + dy as i32,
                    Cor::rgb(canais[0], canais[1], canais[2]),
                );
            }
        }
    }

    /// Desenha um texto a partir de máscara alpha pré-renderizada (os
    /// textos fixos da abertura), misturando sobre o fundo atual.
    /// Desenha texto a partir de máscara alpha pré-renderizada.
    /// Cada byte da máscara é a "tinta" daquele pixel (0 = nada,
    /// 255 = cor cheia): misturamos a cor nessa proporção sobre o
    /// fundo. É como os textos fixos da abertura têm borda suave sem
    /// precisarmos de fonte de verdade nesta etapa do boot.
    pub fn texto_mascara(
        &self,
        mascara: &[u8],
        dimensoes: (u32, u32),
        centro_x: i32,
        topo: i32,
        cor: Cor,
    ) {
        let inicio_x = centro_x - dimensoes.0 as i32 / 2;
        let (largura, altura) = dimensoes;
        for y in 0..altura {
            for x in 0..largura {
                let alpha = mascara[(y * largura + x) as usize] as u32;
                if alpha > 0 {
                    self.misturar_pixel(inicio_x + x as i32, topo + y as i32, cor, alpha);
                }
            }
        }
    }

    /// Avatar circular com a arte real da logo (assets/avatar.rgb,
    /// gerado da logo oficial), recorte circular de borda suave e anel.
    /// Avatar circular com a arte real da logo, recorte suave e anel.
    ///
    /// Passo a passo: sombra deslocada atrás; para cada pixel do
    /// quadrado em volta, a distância ao centro decide a cobertura do
    /// recorte circular (SDF); dentro do círculo, a cor vem da arte
    /// real amostrada com mistura bilinear (como em `frame_da_logo`),
    /// para a logo não quadricular ao mudar de tamanho; por fim o
    /// anel lilás por cima marca a borda. Desenhar um círculo roxo
    /// qualquer seria mais fácil, mas o conceito pede a arte real.
    pub fn avatar(&self, cx: i32, cy: i32, raio: i32) {
        const AVATAR: &[u8] = include_bytes!("../../assets/avatar.rgb");
        const LADO: i32 = 320;
        // Sombra e anel de destaque atrás do círculo.
        self.circulo(cx, cy + 4, raio + 2, PRETO, 90);
        for py in cy - raio - 1..cy + raio + 2 {
            for px in cx - raio - 1..cx + raio + 2 {
                let dx = px as f32 + 0.5 - cx as f32;
                let dy = py as f32 + 0.5 - cy as f32;
                let distancia = raiz_quadrada(dx * dx + dy * dy) - raio as f32;
                let cobertura = limitar01(0.5 - distancia);
                if cobertura <= 0.0 {
                    continue;
                }
                // Amostragem bilinear da arte real dentro do círculo.
                let u = (px - (cx - raio)) as f32 / (raio * 2) as f32 * (LADO - 1) as f32;
                let v = (py - (cy - raio)) as f32 / (raio * 2) as f32 * (LADO - 1) as f32;
                let (x0, y0) = (u as i32, v as i32);
                let (fx, fy) = (u - x0 as f32, v - y0 as f32);
                let amostra = |x: i32, y: i32| -> [f32; 3] {
                    let x = x.clamp(0, LADO - 1) as usize;
                    let y = y.clamp(0, LADO - 1) as usize;
                    let i = (y * LADO as usize + x) * 3;
                    [AVATAR[i] as f32, AVATAR[i + 1] as f32, AVATAR[i + 2] as f32]
                };
                let (c00, c10, c01, c11) = (
                    amostra(x0, y0),
                    amostra(x0 + 1, y0),
                    amostra(x0, y0 + 1),
                    amostra(x0 + 1, y0 + 1),
                );
                let mut canais = [0u8; 3];
                for c in 0..3 {
                    let cima = c00[c] * (1.0 - fx) + c10[c] * fx;
                    let baixo = c01[c] * (1.0 - fx) + c11[c] * fx;
                    canais[c] = (cima * (1.0 - fy) + baixo * fy) as u8;
                }
                self.misturar_pixel(
                    px,
                    py,
                    Cor::rgb(canais[0], canais[1], canais[2]),
                    (255.0 * cobertura) as u32,
                );
            }
        }
        self.anel(cx, cy, raio, 2.0, LILAS, 160);
    }

    /// Cursor do mouse (seta com contorno, máscaras geradas por script).
    /// Cursor do mouse: seta branca com contorno escuro.
    /// Duas máscaras alpha (contorno primeiro, preenchimento depois):
    /// o contorno é o que faz a seta continuar visível sobre fundo
    /// claro e escuro. O deslocamento (-2, -1) coloca a PONTA da seta
    /// exatamente na posição do mouse — é a ponta que clica, não o
    /// centro do desenho. Quem chama desenha o cursor por último,
    /// para ele ficar por cima de tudo.
    pub fn cursor(&self, x: i32, y: i32) {
        const PREENCHIMENTO: &[u8] = include_bytes!("../../assets/cursor-preenchimento.alpha");
        const CONTORNO: &[u8] = include_bytes!("../../assets/cursor-contorno.alpha");
        for (mascara, cor) in [(CONTORNO, Cor::rgb(0x1a, 0x12, 0x2e)), (PREENCHIMENTO, BRANCO)] {
            for py in 0..40i32 {
                for px in 0..28i32 {
                    let alpha = mascara[(py * 28 + px) as usize] as u32;
                    if alpha > 0 {
                        self.misturar_pixel(x + px - 2, y + py - 1, cor, alpha);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Fontes proporcionais suaves (atlas pré-renderizados)
// ---------------------------------------------------------------------------

// As fontes são atlas pré-renderizados pelo script de assets: para
// cada caractere, uma máscara alpha (a tinta de cada pixel) e a
// largura de avanço. Pré-renderizar fora do kernel evita embutir um
// interpretador de fonte (TrueType) inteiro só para escrever textos.
mod fonte_base {
    // CELULA é da fonte antiga de célula fixa; hoje só CARACTERES importa.
    #![allow(dead_code)]
    include!("../../assets/fonte.rs");
}
mod fontes {
    include!("../../assets/fontes.rs");
}

/// Uma fonte proporcional: altura da linha, largura de avanço de cada
/// caractere e as máscaras alpha concatenadas, na ordem de CARACTERES.
/// Uma fonte proporcional pronta para desenhar.
///
/// `larguras[i]` é quanto o cursor avança depois do i-ésimo
/// caractere de `CARACTERES` (um "i" avança pouco, um "m" avança
/// muito — daí "proporcional", ao contrário da célula fixa antiga).
/// `dados` concatena as máscaras alpha de todos os glifos, sem
/// separadores: o começo de cada glifo é a soma das áreas
/// (largura × altura) dos anteriores, calculada ao desenhar.
pub struct Fonte {
    pub altura: u32,
    larguras: &'static [u8],
    dados: &'static [u8],
}

// Os tamanhos/pesos usados pelas telas. Cada um é um atlas próprio
// gerado pelo script; trocar o visual de um texto é trocar a fonte
// na chamada, sem tocar em geometria.
pub const FONTE_PEQUENA: Fonte = Fonte {
    altura: fontes::FONTE_PEQUENA_ALTURA,
    larguras: &fontes::FONTE_PEQUENA_LARGURAS,
    dados: include_bytes!("../../assets/fonte-pequena.alpha"),
};
pub const FONTE_NORMAL: Fonte = Fonte {
    altura: fontes::FONTE_NORMAL_ALTURA,
    larguras: &fontes::FONTE_NORMAL_LARGURAS,
    dados: include_bytes!("../../assets/fonte-normal.alpha"),
};
pub const FONTE_LEVE: Fonte = Fonte {
    altura: fontes::FONTE_LEVE_ALTURA,
    larguras: &fontes::FONTE_LEVE_LARGURAS,
    dados: include_bytes!("../../assets/fonte-leve.alpha"),
};
pub const FONTE_MEDIA: Fonte = Fonte {
    altura: fontes::FONTE_MEDIA_ALTURA,
    larguras: &fontes::FONTE_MEDIA_LARGURAS,
    dados: include_bytes!("../../assets/fonte-media.alpha"),
};
pub const FONTE_NEGRITO: Fonte = Fonte {
    altura: fontes::FONTE_NEGRITO_ALTURA,
    larguras: &fontes::FONTE_NEGRITO_LARGURAS,
    dados: include_bytes!("../../assets/fonte-negrito.alpha"),
};
pub const FONTE_TITULO: Fonte = Fonte {
    altura: fontes::FONTE_TITULO_ALTURA,
    larguras: &fontes::FONTE_TITULO_LARGURAS,
    dados: include_bytes!("../../assets/fonte-titulo.alpha"),
};
pub const FONTE_GRANDE: Fonte = Fonte {
    altura: fontes::FONTE_GRANDE_ALTURA,
    larguras: &fontes::FONTE_GRANDE_LARGURAS,
    dados: include_bytes!("../../assets/fonte-grande.alpha"),
};

impl Fonte {
    /// Posição do caractere na ordem do atlas, ou `None` se a fonte
    /// não tem esse glifo (quem chama usa o espaço, índice 0).
    fn indice(&self, caractere: char) -> Option<usize> {
        fonte_base::CARACTERES.chars().position(|c| c == caractere)
    }
    /// Largura em pixels do texto nesta fonte (soma dos avanços).
    /// Largura do texto em pixels: soma dos avanços de cada caractere.
    /// É a medida que permite centralizar e alinhar à direita de
    /// verdade, em vez de chutar pela quantidade de letras.
    pub fn largura(&self, texto: &str) -> i32 {
        texto
            .chars()
            .map(|c| match self.indice(c) {
                Some(i) => self.larguras[i] as i32,
                None => self.larguras[0] as i32,
            })
            .sum()
    }
    /// Desenha o texto a partir do canto esquerdo; devolve a largura.
    /// Desenha o texto a partir do canto esquerdo; devolve a largura.
    ///
    /// Passo a passo:
    /// 1. Pré-calcular onde cada glifo começa dentro de `dados`
    ///    (soma das áreas anteriores). Fazer isso a cada chamada evita
    ///    guardar uma tabela extra por fonte; o custo é pequeno perto
    ///    de pintar os pixels.
    /// 2. Para cada caractere, achar seu índice no atlas (desconhecido
    ///    vira espaço, nunca quebra) e percorrer sua máscara: cada
    ///    byte de tinta mistura a cor do texto naquela proporção —
    ///    é o anti-aliasing da letra, a borda suave em vez de degraus.
    /// 3. O `alpha` geral multiplica a tinta: permite texto
    ///    translúcido (links do login) com a mesma máscara.
    /// 4. Avançar o cursor pela largura do glifo e repetir. Devolver
    ///    a largura total ajuda quem monta linhas com trechos coloridos
    ///    lado a lado (como o "[ OK ]" do modo detalhado).
    pub fn desenhar(&self, tela: &Tela, texto: &str, x: i32, y: i32, cor: Cor, alpha: u32) -> i32 {
        let mut cursor_x = x;
        let mut deslocamento = 0usize;
        // Deslocamentos dos glifos no atlas: soma das áreas anteriores.
        // Calculamos na hora para não guardar tabela extra.
        let mut deslocamentos = [0usize; 160];
        for (i, largura) in self.larguras.iter().enumerate() {
            deslocamentos[i] = deslocamento;
            deslocamento += *largura as usize * self.altura as usize;
        }
        for caractere in texto.chars() {
            let indice = self.indice(caractere).unwrap_or(0);
            let largura = self.larguras[indice] as i32;
            let glifo = &self.dados[deslocamentos[indice]..];
            for gy in 0..self.altura as i32 {
                for gx in 0..largura {
                    let tinta = glifo[(gy * largura + gx) as usize] as u32;
                    if tinta > 0 {
                        tela.misturar_pixel(
                            cursor_x + gx,
                            y + gy,
                            cor,
                            tinta * alpha / 255,
                        );
                    }
                }
            }
            cursor_x += largura;
        }
        cursor_x - x
    }
    /// Desenha centralizado em `centro_x`.
    /// Desenha centralizado em `centro_x`: mede antes, desenha depois.
    /// Medir com a mesma fonte é o que centraliza de verdade.
    pub fn desenhar_centralizado(
        &self,
        tela: &Tela,
        texto: &str,
        centro_x: i32,
        y: i32,
        cor: Cor,
        alpha: u32,
    ) {
        let x = centro_x - self.largura(texto) / 2;
        self.desenhar(tela, texto, x, y, cor, alpha);
    }
    /// Desenha alinhado à direita em `direita_x`.
    /// Desenha alinhado à direita em `direita_x` (hora/data da barra):
    /// o texto termina sempre no mesmo lugar, cresça ele para a esquerda.
    pub fn desenhar_direita(
        &self,
        tela: &Tela,
        texto: &str,
        direita_x: i32,
        y: i32,
        cor: Cor,
        alpha: u32,
    ) {
        let x = direita_x - self.largura(texto);
        self.desenhar(tela, texto, x, y, cor, alpha);
    }
}

/// Compatibilidade com o modo detalhado: escreve com a fonte normal e
/// devolve a largura (antes era célula fixa; agora proporcional).
/// Atalho do modo detalhado: fonte normal, opaca, a partir da esquerda.
pub fn escrever_texto(tela: &Tela, texto: &str, x: i32, y: i32, cor: Cor) {
    FONTE_NORMAL.desenhar(tela, texto, x, y, cor, 255);
}
/// Largura na fonte normal, para alinhar trechos lado a lado.
pub fn largura_texto(texto: &str) -> u32 {
    FONTE_NORMAL.largura(texto) as u32
}

// ---------------------------------------------------------------------------
// Matemática mínima (sem biblioteca): seno e arco-tangente aproximados
// ---------------------------------------------------------------------------


/// Valor absoluto de um float (o `abs` da biblioteca padrão não existe
/// no `no_std`; este é o nosso, de uma linha).
/// Valor absoluto de float (o `abs` da biblioteca padrão não existe
/// no `no_std` sem biblioteca de matemática; este é o nosso).
fn absoluto(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

/// Limita um float ao intervalo 0..1 (cobertura de borda suave).
/// Limita ao intervalo 0..1: cobertura de borda nunca é negativa
/// nem passa de cheia, mesmo com distância fora da faixa.
fn limitar01(x: f32) -> f32 {
    if x < 0.0 {
        0.0
    } else if x > 1.0 {
        1.0
    } else {
        x
    }
}

/// Raiz quadrada pelo método de Newton: o `sqrt` da biblioteca padrão
/// não existe no `no_std` e o alvo bare-metal compila sem SSE, então
/// estimamos pelo expoente do float e refinamos com 4 iterações —
/// precisão de sobra para distância de pixel.
/// Raiz quadrada pelo método de Newton, sem biblioteca.
///
/// Por que à mão: no `no_std` bare-metal não há `sqrt` pronto para
/// este alvo. Passo a passo: uma estimativa inicial pelo truque de
/// bits do expoente (metade do expoente ≈ raiz, em ordem de grandeza)
/// e 4 refinamentos de Newton — cada um troca a estimativa pela média
/// entre ela e `x/estimativa`, convergindo rápido. Precisão de sobra
/// para distância de pixel; não usar onde precisão científica importa.
fn raiz_quadrada(x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    // Estimativa inicial: metade do expoente (truque clássico de bits).
    let mut estimativa = f32::from_bits((x.to_bits() >> 1) + 0x1FC0_0000);
    for _ in 0..4 {
        estimativa = 0.5 * (estimativa + x / estimativa);
    }
    estimativa
}

/// Seno aproximado por série de Taylor com redução de faixa — chega de
/// sobra para ondas do papel de parede e ponteiros do relógio.
/// Seno aproximado por série de Taylor, sem biblioteca.
///
/// Passo a passo: primeiro reduzir o ângulo para a faixa -π..π
/// (seno se repete a cada 2π; fora dessa faixa a série perde
/// precisão), depois aplicar o polinômio de Taylor aninhado. Chega
/// para ondas do papel de parede e ponteiros do relógio, onde um
/// erro na quarta casa decimal não move um pixel.
pub fn seno(x: f32) -> f32 {
    let mut x = x % 6.2831855;
    if x > 3.1415927 {
        x -= 6.2831855;
    } else if x < -3.1415927 {
        x += 6.2831855;
    }
    let x2 = x * x;
    x * (1.0 - x2 / 6.0 * (1.0 - x2 / 20.0 * (1.0 - x2 / 42.0)))
}

/// Cosseno via seno deslocado.
/// Cosseno é o seno deslocado de um quarto de volta (π/2).
pub fn cosseno(x: f32) -> f32 {
    seno(x + 1.5707963)
}

/// Arco-tangente de y/x em graus (-180..180), aproximação racional.
/// Ângulo do vetor (x, y) em graus (-180..180), aproximação racional.
/// Usado só para decidir se um pixel está dentro do arco desenhado;
/// os ajustes de ±180 corrigem o quadrante, porque a divisão y/x
/// sozinha não distingue lados opostos do círculo.
fn atan2_graus(y: f32, x: f32) -> f32 {
    if x == 0.0 {
        return if y > 0.0 { 90.0 } else { -90.0 };
    }
    let z = y / x;
    let atan = z / (1.0 + 0.28 * z * z); // radianos aproximados
    let graus = atan * 57.29578;
    if x < 0.0 {
        if y >= 0.0 {
            graus + 180.0
        } else {
            graus - 180.0
        }
    } else {
        graus
    }
}
