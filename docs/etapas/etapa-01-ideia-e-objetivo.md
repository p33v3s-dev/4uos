# Projeto 1 — 4UOS, sistema operacional do zero

- **Nome do sistema (escolhido pelo criador em 2026-12-23):** **4UOS**, pronuncia-se *for-you-OS* — “para você” em inglês, em estilo código (4 = *for*, U = *you*), no padrão macOS/iOS. Verificação inicial: nenhum sistema operacional com esse nome exato; vizinhos UOS (UnionTech), u-OS (Weidmüller) e YouOS exigem busca formal de marca antes de uso comercial. `4uos.com` já registrado por terceiros; nome de repositório no GitHub aparentemente livre na checagem.

## Etapa 1 — Ideia e objetivo

- **Ideia em uma frase:** construir um sistema operacional do zero, peça por peça, documentado de forma didática, para o criador entender como tudo funciona nos mínimos detalhes — do primeiro byte que o processador executa até um programa rodando sobre o sistema.
- **Objetivo:** um sistema mínimo, próprio e compreensível por inteiro, que evolui em entregas pequenas e verificáveis: boot, kernel, memória, interrupções, drivers básicos, sistema de arquivos, processos e uma interface simples — cada peça explicada antes, durante e depois de ser construída.
- **Experiência final desejada (definida pelo criador):** 1) tela de abertura com a logo animada do P33V3S rodando, sem círculo de carregamento girando embaixo da logo; 2) a qualquer momento da abertura, pressionar **Esc** alterna o modo detalhado, com as mensagens do que está acontecendo, como no Linux (Esc foi escolhido pelo criador porque Ctrl+Alt+Del reinicia a máquina ou entra na BIOS); Esc de novo volta à abertura; 3) depois, uma tela de login idêntica à do Windows no layout (avatar circular central, nome, campo de senha, opções de entrada e ícones no canto inferior direito), com arte própria; 4) após o login, a área de trabalho do sistema, com janelas e barra de tarefas parecida com a do KDE (lançador, botões dos programas abertos e relógio/data), podendo abrir os programas — começando pelo relógio, que mostra data e hora; 5) na tela de login ou na área de trabalho, **Ctrl+Alt+F2** abre o Shell (console de texto) e **Ctrl+Alt+F1** volta à tela gráfica, como nos consoles virtuais do Linux. O visual deve ser super parecido com o Windows/KDE na familiaridade e no capricho — se possível, até mais bonito — com identidade visual própria do P33V3S, sem copiar artes, ícones ou marcas da Microsoft ou do KDE.
- **Objetivo de aprendizagem:** ao final, o criador saberá explicar, com as próprias palavras e sem decorar, como um computador liga, como o kernel assume o controle, como memória e processos são gerenciados, como drivers falam com o hardware e como programas usam o sistema — e saberá construir e testar cada uma dessas peças.
- **Não-objetivos:** não é um produto para vender; não é (nesta fase) o sistema desktop baseado em FreeBSD para uso diário — esse continua sendo um projeto futuro, separado; não busca compatibilidade com Windows, Linux ou FreeBSD; não busca rodar em hardware real no início (máquina virtual primeiro); não busca desempenho nem recursos avançados antes de entender o básico.
- **Repositório (estrutura prevista, a confirmar pelo criador):** será criado um repositório próprio para este sistema operacional, com bootloader e kernel no mesmo repositório, cada peça na sua pasta (`bootloader/`, `kernel/`, `drivers/`, `userland/`, `docs/`, `tests/`), porque os dois precisam combinar exatamente e evoluir, ser testados e versionados juntos.
- **Forma de trabalho:** metodologia de 12 etapas do P33V3S, template de projeto, documentação didática em português com diagramas, entregas pequenas com critério de aceite, aprovação do criador antes de executar cada etapa e retrospectiva de aprendizado ao final de cada entrega.
- **Critério de saída da etapa 1:** ideia, objetivo, objetivo de aprendizagem e não-objetivos aprovados pelo criador.

## Checklist das 12 etapas

- [x] 1. Ideia e objetivo escritos, com objetivo de aprendizagem
- [x] 2. Pesquisa com evidências e fontes registradas
- [x] 3. Requisitos elicitados, com IDs e critérios de aceite
- [x] 4. Projeto conceitual (domínio, glossário, contexto)
- [x] 5. Projeto lógico (módulos, dados, fluxos, ADRs)
- [x] 6. Projeto físico (tecnologias, pastas, infraestrutura, testes)
- [ ] 7. Plano exato apresentado e aprovado pelo criador
- [ ] 8. Implementação em branch curta, commits convencionais
- [ ] 9. Testes e revisão, CI verde
- [ ] 10. Merge na `main`, tag SemVer, release e changelog
- [ ] 11. Documentação completa e conferida
- [ ] 12. Retrospectiva: explicar de volta o que foi aprendido

- **Conceito visual aprovado pelo criador (2026-12-23):** `conceito/conceito-so-do-zero-v5.png` — quatro telas: abertura com logo animada, modo detalhado via Esc (a imagem conceitual ainda mostra a dica antiga; a tecla vigente é Esc), login idêntico ao Windows e área de trabalho com painel estilo KDE.
