# Situação das propostas

Este documento acompanha o que já foi implementado e os recursos ainda pendentes da integração.

| Área | Implementado | Pendente |
| --- | --- | --- |
| Hierarquia | Nós reais, expansão de filhos e componentes, criação de filhos, filtro com ancestrais, seleção e visibilidade herdada | Reparenting e seleção múltipla |
| Iluminação | Resources com luzes direcionais, ambiente e sol de estúdio. Luzes direcionais e ambiente editado acompanham o arquivo de cena Bevy | Comparação fotométrica entre equipamentos |
| Viewport 3D | Seleção, transformações, distância de renderização, gizmo de orientação X/Y/Z e controles de transformação sobrepostos à geometria | Resolução interna adaptativa e LOD |
| Animação | Clipes GLTF, play, pause, stop, tempo, velocidade e loop | Prévia estrutural de UI |
| Assets | Grade e lista, miniaturas PNG/JPEG, ícones por tipo, pastas com cores, busca, menu contextual de criação, duplicação, renomeação e editor externo. Estrutura de pastas livre e importação no diretório aberto | Miniaturas renderizadas para modelos e materiais externos |
| Materiais | Cor, metalicidade e rugosidade StandardMaterial | Grafo de materiais e compilação de shaders |
| Diagnóstico | Componentes registrados, material, estado de carga, conflitos e transformações via MCP | Overlays, recursos ausentes, captura e comparação A/B |
| Integração IA | MCP stdio com inspeção paginada, transformação, primitivas, iluminação, cenas, limites e queda. Console com comandos locais | Integração com ECS de jogos Bevy em execução |
| Estrutura visual | Hierarquia à esquerda, viewport central, inspector à direita, explorador virtualizado inferior com aba Agents, divisores arrastáveis, painéis recolhíveis, abas coloridas, gradiente VORBE e ícones Phosphor usados pelo Renzora | Docking, múltiplos viewports e migração Ember |
| Cenas | Abrir e salvar cenas Bevy com Ctrl+S, substituição atômica do arquivo, detecção de conflito externo e estado de carga no MCP | Persistir materiais editados e ajustes em nós internos do GLTF |
| Prévia do jogo | Play e Stop de um executável Bevy já compilado, com saída e erros no Console | Perfis persistentes e inspeção do ECS em execução |
| Mundo e 2D | World rendering e Gravity preview recolhíveis em Resources, limites dos meshes, enquadramento, queda reversível sobre plano e visualização de imagens | Colisões entre corpos, tilemaps e física de jogo |
| Recursos | Features selecionadas, sombras desativadas, lista virtualizada, atualização reativa e medição inicial de RAM | Benchmark em GPU, instalação release, orçamento de assets e streaming |

A adaptação mantém a base VORBE. A adoção integral do workspace Renzora envolve o Bevy modificado e o shell Ember daquele projeto, além de funcionalidades além do viewport.


## Comportamento de cenas e do histórico

O editor abre o novo mundo depois de validar seus tipos e carregar suas dependências. O MCP expõe o caminho da cena, o estado de abertura e a presença de alterações locais ou externas. Um arquivo alterado em disco pode ser reaberto explicitamente. **Salvar como** permite preservar as edições locais em outro arquivo.

A gravação usa um arquivo temporário no mesmo diretório e substitui o destino após sincronizar os dados. O editor remove caches calculados pelo Bevy e ordena as entidades para manter o diff estável. A raiz auxiliar usada durante a abertura fica fora do arquivo. A forma das primitivas internas é reconstruída a partir de `PrimitiveKind`. Um jogo que as consome precisa registrar esse tipo e reconstruir a malha. Luzes direcionais utilizam o próprio componente Bevy.

O histórico agrupa um arraste em uma operação e acompanha transformações, visibilidade e ajustes de material. O editor captura a subárvore antes de excluir uma entidade e remapeia os identificadores quando a restaura. Edições de material compartilhado afetam as entidades que usam aquele material durante a sessão.
