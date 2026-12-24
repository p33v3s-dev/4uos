# 08 — Limitações, escopo e requisitos

Este capítulo é o retrato honesto do 4UOS na versão **v0.3.0 —
Ambiente gráfico**: o que ele faz, o que ele **não** foi projetado
para fazer, quais são as limitações de hoje e quais requisitos
guiam o projeto — os funcionais (o que o sistema deve fazer), os
não funcionais (como ele deve ser) e os **inversos** (o que ele
deliberadamente não é e não faz: os não-objetivos e o fora de
escopo). Requisito inverso também é requisito: é ele que impede o
projeto de inchar e perder o rumo.

A fonte original dos requisitos é a
[etapa 3 — Requisitos](../etapas/etapa-03-requisitos.md), aprovada
pelo criador; aqui eles aparecem atualizados com o estado real da
v0.3.0: o que já está entregue, o que está parcial e o que ainda
falta.

## Como testar: login e senha

Para qualquer pessoa testar, sem adivinhar nada:

| Onde | Usuário | Senha |
|---|---|---|
| Tela de login gráfica | **Usuário** (já vem preenchido na tela) | **`4uos`** |
| Shell de texto (Ctrl+Alt+F2) | qualquer nome de usuário | **`4uos`** |

A senha `4uos` é de **demonstração pública**: aparece escrita na
própria tela de login, de propósito, para qualquer pessoa conseguir
entrar e ver o sistema. Ela não protege nada — é uma fechadura de
brinquedo enquanto o sistema aprende a andar. Senha de verdade,
guardada como hash (impressão digital, nunca em texto puro), é
entrega futura (decisão D-02 da etapa 3).

## O que o 4UOS faz hoje (v0.3.0)

- **Liga por UEFI** x86-64 com bootloader próprio, sem depender de
  bootloader de terceiros.
- **Abertura animada** com a logo real do P33V3S (60 quadros, luz
  passando por todo o rabo orbital), sem círculo de carregamento.
- **Kernel assume sem piscar**: o bootloader entrega a tela acesa e
  o estado da animação; o kernel continua do quadro seguinte, igual
  ao Windows.
- **Modo detalhado com Esc** na abertura e no login, com mensagens
  reais do bootloader e do kernel (resolução, memória, hora).
- **Login** idêntico ao Windows no layout, com arte própria:
  digitar a senha (bolinhas), errar (o campo treme e avisa), entrar
  com Enter ou clicando na seta.
- **Área de trabalho estilo KDE**: papel de parede, ícone de
  programa, barra de tarefas translúcida com lançador/menu, botão
  da janela aberta e relógio/data atualizando.
- **Programa relógio** em janela: analógico com segundos suaves,
  digital com segundos, data por extenso em português; arrastar,
  minimizar, maximizar, fechar e reabrir.
- **Mouse PS/2** com cursor, clique e arrasto; **teclado PS/2** com
  modificadoras (Ctrl, Alt, Shift).
- **Shell de texto** com Ctrl+Alt+F2 (só login) e Ctrl+Alt+F1
  voltando à tela gráfica sem perder a sessão nem as janelas.
- **Relógio de hardware (RTC)** lido direto do chip, para a hora e
  a data reais.
- **ISO bootável** em toda release, para testar em máquina virtual
  (QEMU, VirtualBox, VMware) sem instalar nada.
- **Documentação completa**: este manual, a galeria de telas e o
  código-fonte comentado passo a passo em português.

## Limitações de hoje

Limitação não é defeito escondido: é o tamanho atual do sistema,
declarado. Cada item abaixo tem uma entrega futura planejada ou uma
decisão registrada.

| Limitação | Por quê | Futuro |
|---|---|---|
| Senha de demonstração pública `4uos`, sem proteção real | Primeiro o caminho gráfico inteiro; segurança de verdade pede hash com sal e definição de senha | D-02, planejado para a v0.5.0 |
| Links e ícones do login (“Esqueci minha senha”, acessibilidade, rede, energia) são visuais, sem ação | Layout idêntico primeiro; comportamento depois | Entregas futuras do ambiente |
| Relógio roda dentro do kernel, não como programa separado | Ainda não há processos nem chamadas de sistema | RF-10, planejado para a v0.7.0 |
| Shell só faz login, sem comandos | Decisão do criador (D-05): primeiro o console alternável | Comandos em entregas futuras |
| Teclado e mouse por sondagem (o kernel pergunta sem parar), sem interrupções | Mais simples de entender e provar | Interrupções na v0.4.0 |
| Kernel lê o mapa de memória, mas ainda não gerencia memória | Gestão de memória é uma peça própria | Entregas do kernel (RF-10) |
| Sem rede, sem USB, sem disco/arquivos, sem som | Fora do caminho mínimo abertura→login→desktop | Fora de escopo por enquanto |
| Resolução até 1920×1080 (quadro reserva) | Tamanho fixo do backbuffer | Revisitar quando houver gestão de memória |
| Só UEFI x86-64; não liga em BIOS legado nem em ARM | Direção técnica aprovada na etapa 2 | Sem plano de mudar |
| Bootloader não assinado: Secure Boot precisa estar desligado | Assinatura exige chave e processo próprios | Sem plano nesta fase |
| Alvo é máquina virtual (QEMU+OVMF); hardware real não é testado | RN-04: VM primeiro, com segurança | Hardware real só muito depois |
| Em emulação sem KVM, redesenho e animação são mais lentos | O PC emulado roda por software | Normal em VM; melhora com KVM/hardware |
| Um usuário só, sem contas, sem permissões | Login de demonstração nesta fase | Junto com a senha de verdade |

## O que o 4UOS NÃO foi projetado para fazer

Estes são os **requisitos inversos** — não-objetivos e fora de
escopo declarados. Se um dia algum deles mudar, muda por decisão
registrada do criador, não por acidente.

1. **Não é produto para vender.** É projeto de aprendizagem do
   P33V3S: aprender como um sistema funciona, construindo um.
2. **Não é o sistema desktop baseado em FreeBSD** (projeto futuro e
   separado). O 4UOS é do zero, sem base de outro sistema.
3. **Não busca compatibilidade** com Windows, Linux ou FreeBSD:
   não roda programas deles, não lê os formatos deles, não imita
   as interfaces internas deles. O visual familiar é só layout,
   com arte própria — sem copiar artes, ícones ou marcas da
   Microsoft ou do KDE.
4. **Não é para uso diário nem para guardar arquivos**: não há
   disco, rede ou segurança de verdade nesta fase. Não coloque
   nada importante nele.
5. **Não é rápido nem completo**: desempenho e recursos avançados
   vêm depois do básico entendido. Primeiro funciona e se explica;
   depois otimiza.
6. **Não suporta hardware variado**: sem drivers de rede, Wi-Fi,
   USB, GPU ou som. O hardware alvo é o PC emulado padrão
   (UEFI/GOP, PS/2, RTC).
7. **Não usa Ctrl+Alt+Del** para nada: o firmware intercepta e
   reinicia ou entra na BIOS. O modo detalhado é o Esc (D-01).
8. **Não guarda senha em texto puro** — nunca, nem na versão de
   demonstração a senha é um segredo guardado: é pública e
   declarada. Quando houver senha de verdade, será hash.
9. **Não publica nada sem aprovação**: cada entrega é mostrada e
   testada antes de publicar; artes nunca são substituídas.

## Requisitos funcionais (RF) — estado na v0.3.0

| ID | Requisito | Estado |
|---|---|---|
| RF-01 | Boot UEFI x86-64 com bootloader próprio, framebuffer GOP, mapa de memória, saída dos boot services e entrega ao kernel | ✅ Entregue (v0.2.0) |
| RF-02 | Abertura com logo animada, sem círculo de carregamento | ✅ Entregue (v0.1.1, continuada pelo kernel na v0.2.0) |
| RF-03 | Esc alterna o modo detalhado na abertura; Esc de novo volta | ✅ Entregue (v0.1.2; mensagens do kernel na v0.2.0) |
| RF-04 | Login idêntico ao Windows no layout, arte própria | ✅ Entregue (v0.3.0) |
| RF-05 | Login valida a senha antes da área de trabalho; senha nunca em texto puro | ⚠️ Parcial: valida a senha de demonstração `4uos`; hash é futuro (D-02) |
| RF-06 | Área de trabalho com janelas abrir/mover/focar/fechar | ✅ Entregue (v0.3.0, janela do relógio) |
| RF-07 | Barra de tarefas estilo KDE com lançador, botões, ícones e relógio/data | ✅ Entregue (v0.3.0) |
| RF-08 | Programa relógio com data e hora, atualizado pelo RTC | ✅ Entregue (v0.3.0; ainda dentro do kernel) |
| RF-09 | Teclado e mouse PS/2, incluindo modificadoras | ✅ Entregue (v0.3.0, por sondagem) |
| RF-10 | Kernel gerencia memória, interrupções, temporizador e processos, com chamadas de sistema documentadas | ⏳ Futuro: hoje lê o mapa de memória e o TSC; gestão e processos vêm nas próximas entregas |
| RF-11 | Ctrl+Alt+F2 abre o Shell (só login) do login ou do desktop; Ctrl+Alt+F1 volta sem perder a sessão | ✅ Entregue (v0.3.0) |

## Requisitos não funcionais (RNF)

| ID | Requisito | Como se cumpre hoje |
|---|---|---|
| RNF-01 | Tudo em Rust `no_std`; assembly só dentro do Rust, isolado e documentado | Bootloader, kernel e drivers em Rust; assembly só em trechos pequenos comentados |
| RNF-02 | `unsafe` mínimo, justificado e comentado | Cada bloco `unsafe` explica por que é necessário e por que é seguro |
| RNF-03 | Segurança: senha nunca em texto puro; sem copiar artes/marcas de terceiros | Senha atual é demonstração pública declarada; arte e ícones próprios |
| RNF-04 | Didático: documentação em português claro, com diagramas | Este manual, galeria de telas e código comentado passo a passo |
| RNF-05 | Entregas pequenas verificáveis no QEMU+OVMF; `main` íntegra; rollback por tag | Cada versão com ISO testável, tag, release e CHANGELOG |
| RNF-06 | Visual familiar tipo Windows/KDE, se possível mais bonito, identidade roxa própria | Conceito v5 aprovado, seguido nas telas reais |

## Regras do projeto (RN)

| ID | Regra |
|---|---|
| RN-01 | Aprendizagem, não vender; não é o futuro sistema FreeBSD |
| RN-02 | Licença BSD 2-Clause; nome/chave só no copyright da LICENSE; demais documentos dizem só “o criador” |
| RN-03 | Bootloader e kernel no mesmo repositório, pastas por módulo |
| RN-04 | Máquina virtual primeiro; hardware real só muito depois |
| RN-05 | Nada publicado sem mostrar e receber o “pode”; artes nunca substituídas |

## Para onde vai

O planejamento completo está na
[etapa 7 — Planejamento](../etapas/etapa-07-planejamento.md). Em
resumo: interrupções e entrada de verdade, senha com hash,
processos com o relógio como programa separado e, no fim, a
experiência completa documentada com retrospectiva — cada passo
pequeno, testável e explicado, como manda a metodologia.

Volte ao [índice do manual](README.md) ou veja as
[telas do sistema](../telas/README.md).
