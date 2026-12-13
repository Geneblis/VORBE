# Evolução visual e funcional do VORBE

O VORBE é um visualizador de cenas Bevy com explorador, inspetor e integração MCP. O objetivo é dar ao usuário um ambiente profissional para montar, visualizar e testar cenas. O renderer, a lógica do jogo e o processo de compilação pertencem ao projeto Bevy. A edição de código permanece no editor externo. A ordem abaixo prioriza o que se percebe e usa logo ao abrir uma cena.

## 1. Espaço de trabalho e edição da cena

| Melhoria | Como validar |
| --- | --- |
| Layout encaixável com abas arrastáveis e persistência por projeto. Presets para Cena, Animação e Jogo. | Reorganizar painéis, reabrir o projeto e recuperar a disposição e as larguras. |
| Barra com abas de cenas, nome do projeto, indicador de edição, modo de prévia e versão. | Alternar entre duas cenas e identificar qual precisa ser salva. |
| Hierarquia com seleção múltipla, reparenting por arrastar, ordenação e ações em lote. Ícones consistentes para luz, câmera, malha, áudio e componentes customizados. | Mover três entidades para um novo pai com opção de manter a posição no mundo e desfazer a operação de uma vez. |
| Inspetor com seções recolhíveis consistentes, valores mistos, reset por campo, copiar valores e avisos junto ao controle. | Alterar a escala de vários objetos sem perder outras propriedades. Ler os estados também com contraste elevado e sem depender só da cor. |
| Gizmos Local, World e View. Pivô por centro, origem ou objeto ativo. Snap de grade, ângulo e escala. | Alinhar peças modulares com precisão e conferir o resultado pelo gizmo e pelo valor no inspetor. |
| Navegação com vistas ortográficas, presets de câmera, área de segurança e seleção por caixa. | Montar uma sala nas vistas de frente e topo e voltar à perspectiva sem perder o enquadramento. |
| Content com árvore navegável, favoritos, busca recursiva, filtros, prévias 3D e metadados de importação. | Encontrar e arrastar para a cena um modelo fora de `assets/`, com identificação de tipo e de dependências. |

## 2. Cena com aparência de jogo

| Melhoria | Como validar |
| --- | --- |
| Aba Game com câmera ativa, molduras de resolução e proporções de tela. Modos Scene e Game com indicação clara do estado. | Alternar câmera de edição e câmera do jogo e conferir composição em 16:9 e em uma tela vertical. |
| Resources com perfis de iluminação, céu e ambiente HDR, exposição, tonemapping, neblina e sombras. Ícones no viewport para mostrar posição e alcance das luzes. | Salvar uma cena iluminada, reabrir e obter o mesmo resultado com a mesma exposição. |
| Materiais persistentes com miniatura, slots de textura, UV, normal, emissivo e transparência. Prévia de WGSL com erros do pipeline. | Ajustar um material, conferir no viewport e reabrir a cena com o material aplicado. |
| Linha do tempo com scrub, marcadores, edição de poses e associação de clipes por entidade. Inspetor de estados e transições do jogo quando o runtime os expuser. | Inspecionar uma animação quadro a quadro e repetir uma transição com as mesmas condições. |
| Prévia de partículas com seleção de emissor, semente, velocidade, tempo e orçamento. Exibição de áudio espacial, colliders, triggers, áreas navegáveis e outros dados enviados pelo jogo. | Congelar a simulação e identificar visualmente o efeito, o emissor e os limites relevantes. |
| Ferramentas visuais 2D para sprites, atlas, tilemaps, ordenação e composição da interface do jogo. | Montar e revisar uma tela com elementos que se adaptam às proporções escolhidas. |

## 3. Fluxo de produção e integração Bevy

| Melhoria | Como validar |
| --- | --- |
| Prévia por perfis locais com argumentos, diretório de trabalho e reinício. Pausa e passo a passo quando o jogo oferecer uma interface de depuração. | Iniciar um executável Bevy escolhido, inspecionar a sessão e voltar à cena editável após Stop. |
| Cenas portáveis com referências relativas, IDs estáveis, prefabs e instâncias, com detecção de mudanças em disco, salvamento seletivo e recuperação de sessão. | Copiar o projeto para outra máquina, abrir a mesma cena e localizar assets e entidades. |
| Inspeção do runtime, com entidades, componentes, resources, schedules e sistemas registrados pelo projeto. Modos de leitura e edição identificados na UI e no MCP. | Conferir que o viewport, o agente e o Bevy trabalham sobre a mesma cena e identificar campos aceitos ou indisponíveis. |
| Profiler com tempo de CPU/GPU, contagem de entidades, draw calls e consumo de memória. Overlays de debug para alcance, colisão e renderização. | Comparar uma cena pequena e uma pesada com GPU real, registrando RAM, disco e tempo de quadro separadamente. |
| Diagnósticos com entidade selecionável, componente afetado, referências quebradas e indicação da origem do erro. Registro das mudanças do MCP com revisão e desfazer. | Abrir uma cena com um asset ausente e chegar ao item afetado pelo aviso ou pela saída do agente. |
| Filtros, pesquisa e exportação de diagnóstico no Console. Links para entidades e arquivos quando o jogo informar a localização. | Selecionar apenas erros do jogo e abrir o arquivo correspondente no editor externo. |

O editor ganha utilidade primeiro com layout persistente, seleção múltipla, gizmos com snap e a aba Game. Esses recursos distinguem o fluxo de montagem de cenas do fluxo de revisão do jogo. Os controles de runtime dependem do que o projeto expõe ao editor. [Situação atual](implementation-status.md)
