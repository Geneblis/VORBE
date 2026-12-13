# Situação das propostas

Este documento acompanha o que já foi implementado e os recursos ainda pendentes da integração.

| Área | Implementado | Pendente |
| --- | --- | --- |
| Hierarquia | Árvore de entidades e componentes, criação de filhos, filtro com ancestrais, seleção múltipla, visibilidade herdada e reparenting por arraste com histórico | Relacionamentos ECS customizados |
| Iluminação | Resources com luzes direcionais, ambiente e sol de estúdio. Luzes direcionais e ambiente editado acompanham o arquivo de cena Bevy | Comparação fotométrica entre equipamentos |
| Viewport 3D | Seleção, transformações, distância de renderização, gizmo de orientação X/Y/Z e controles de transformação sobrepostos à geometria | Resolução interna adaptativa e LOD |
| Animação | Clipes glTF com play, pause, stop, tempo, velocidade e loop. Spritesheets com células, FPS e loop | Edição de pesos e transições do `AnimationGraph` |
| Assets | Grade e lista, miniaturas PNG/JPEG, ícones por tipo, pastas com cores, busca, menu contextual de criação, duplicação, renomeação e editor externo. Estrutura de pastas livre e importação no diretório aberto | Miniaturas renderizadas para modelos e materiais externos |
| Materiais | Cor, metalicidade, rugosidade e emissão de `StandardMaterial` com persistência nas primitivas | Materiais reutilizáveis, mapas PBR e overrides persistentes de glTF |
| Diagnóstico | Componentes registrados, material, estado de carga, conflitos e transformações via MCP | Overlays, recursos ausentes, captura e comparação A/B |
| Integração IA | MCP stdio e HTTP local opcional com inspeção paginada, modo somente leitura, transformação, primitivas, iluminação, cenas, limites e queda | Integração com ECS de jogos Bevy em execução |
| Estrutura visual | Hierarquia à esquerda, viewport central, inspector à direita, explorador virtualizado inferior com aba Agents, divisores arrastáveis, painéis recolhíveis, abas coloridas, gradiente VORBE e ícones Phosphor usados pelo Renzora | Docking, múltiplos viewports e migração Ember |
| Cenas | Abas de cenas RON, Ctrl+S, substituição atômica do arquivo, detecção de conflito externo e estado de carga no MCP | Prefabs aninhados e preservação de tipos desconhecidos |
| Prévia do jogo | Play e Stop de um executável Bevy configurado por projeto, com saída e erros no Console | Pausa e passo no runtime, inspeção ao vivo do ECS |
| Mundo e 2D | World rendering e Gravity preview recolhíveis em Resources, limites dos meshes, enquadramento, queda reversível sobre plano e visualização de imagens | Colisões entre corpos, tilemaps e física de jogo |
| Recursos | Features selecionadas, sombras desativadas, lista virtualizada, atualização reativa e medição inicial de RAM | Benchmark em GPU, instalação release, orçamento de assets e streaming |

A adaptação mantém a base VORBE. A adoção integral do workspace Renzora envolve o Bevy modificado e o shell Ember daquele projeto, além de funcionalidades além do viewport.


## Comportamento de cenas e do histórico

O editor abre o novo mundo depois de validar seus tipos e carregar suas dependências. O MCP expõe o caminho da cena, o estado de abertura e a presença de alterações locais ou externas. Um arquivo alterado em disco pode ser reaberto explicitamente. **Salvar como** permite preservar as edições locais em outro arquivo.

A gravação usa um arquivo temporário no mesmo diretório e substitui o destino após sincronizar os dados. O editor remove caches calculados pelo Bevy e ordena as entidades para manter o diff estável. A raiz auxiliar usada durante a abertura fica fora do arquivo. A forma das primitivas internas é reconstruída a partir de `PrimitiveKind`. Um jogo que as consome precisa registrar esse tipo e reconstruir a malha. Luzes direcionais utilizam o próprio componente Bevy.

O histórico agrupa um arraste em uma operação e acompanha transformações, visibilidade e ajustes de material. O editor captura a subárvore antes de excluir uma entidade e remapeia os identificadores quando a restaura. Edições de material compartilhado afetam as entidades que usam aquele material durante a sessão.

## Estado da versão 1.0.0

A interface nativa reúne os workspaces 3D, 2D e Render, a hierarquia, o inspetor e o dock de arquivos, animações e MCP.

A versão acrescenta abas de cenas RON durante a sessão, arraste da hierarquia com desfazer/refazer, gravação de material nas primitivas, prévia de spritesheets e arquivos de texto, filtro do Console e executável do Play salvo nas preferências locais. O transporte MCP HTTP é opcional e o controle somente leitura vale para os dois transportes.

A integração Play usa processo separado. O jogo pode consumir `VORBE_SCENE_PATH` quando a cena ativa está salva. A separação em crates, a sincronização ao vivo do ECS via BRP, a pausa e o passo a passo no runtime, os prefabs, o editor completo de materiais e texturas, o índice de dependências de assets e a captura MCP offscreen continuam no roteiro. O Bevy 0.20.1 inclui a macro Rust `bsn!` e ainda não disponibiliza carregamento oficial de arquivos `.bsn`. Cenas RON seguem como formato editável.
