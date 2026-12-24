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

use comum::BootInfo;

/// Uma cor RGB de 8 bits por canal.
#[derive(Clone, Copy, PartialEq)]
pub struct Cor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Cor {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Cor {
        Cor { r, g, b }
    }
    /// Mistura duas cores: `t` de 0 (esta) a 255 (a outra).
    pub fn misturar(self, outra: Cor, t: u32) -> Cor {
        let m = |a: u8, b: u8| ((a as u32 * (255 - t) + b as u32 * t) / 255) as u8;
        Cor::rgb(m(self.r, outra.r), m(self.g, outra.g), m(self.b, outra.b))
    }
}

// Paleta própria do 4UOS (roxo neon sobre fundos profundos), a mesma do
// conceito aprovado — familiar como Windows/KDE, sem copiar arte alheia.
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
const MAX_LARGURA: usize = 1920;
const MAX_ALTURA: usize = 1080;

/// Quadro reserva onde a cena é composta antes de ir para a tela.
///
/// SAFETY do `static mut`: uma única linha de execução, sem
/// interrupções desenhando — só o laço principal do kernel usa.
static mut QUADRO: [u32; MAX_LARGURA * MAX_ALTURA] = [0; MAX_LARGURA * MAX_ALTURA];
/// Fundo pronto (abertura, login ou papel de parede) para recompor cenas.
static mut FUNDO: [u32; MAX_LARGURA * MAX_ALTURA] = [0; MAX_LARGURA * MAX_ALTURA];

/// A tela: framebuffer herdado + geometria do quadro reserva.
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

    fn empacotar(&self, cor: Cor) -> u32 {
        let (r, g, b) = (cor.r as u32, cor.g as u32, cor.b as u32);
        if self.formato_bgr {
            b | (g << 8) | (r << 16)
        } else {
            r | (g << 8) | (b << 16)
        }
    }
    fn desempacotar(&self, valor: u32) -> Cor {
        if self.formato_bgr {
            Cor::rgb((valor >> 16) as u8, (valor >> 8) as u8, valor as u8)
        } else {
            Cor::rgb(valor as u8, (valor >> 8) as u8, (valor >> 16) as u8)
        }
    }

    /// Escreve um pixel opaco no quadro reserva (não vai à tela ainda).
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
    pub fn apresentar(&self) {
        self.apresentar_brilho(255);
    }

    /// Como `apresentar`, mas escurecendo tudo por `brilho`/255 — é o
    /// fade suave entre abertura, login e área de trabalho.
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
pub struct Fonte {
    pub altura: u32,
    larguras: &'static [u8],
    dados: &'static [u8],
}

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
    fn indice(&self, caractere: char) -> Option<usize> {
        fonte_base::CARACTERES.chars().position(|c| c == caractere)
    }
    /// Largura em pixels do texto nesta fonte (soma dos avanços).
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
pub fn escrever_texto(tela: &Tela, texto: &str, x: i32, y: i32, cor: Cor) {
    FONTE_NORMAL.desenhar(tela, texto, x, y, cor, 255);
}
pub fn largura_texto(texto: &str) -> u32 {
    FONTE_NORMAL.largura(texto) as u32
}

// ---------------------------------------------------------------------------
// Matemática mínima (sem biblioteca): seno e arco-tangente aproximados
// ---------------------------------------------------------------------------


/// Valor absoluto de um float (o `abs` da biblioteca padrão não existe
/// no `no_std`; este é o nosso, de uma linha).
fn absoluto(x: f32) -> f32 {
    if x < 0.0 { -x } else { x }
}

/// Limita um float ao intervalo 0..1 (cobertura de borda suave).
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
pub fn cosseno(x: f32) -> f32 {
    seno(x + 1.5707963)
}

/// Arco-tangente de y/x em graus (-180..180), aproximação racional.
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
