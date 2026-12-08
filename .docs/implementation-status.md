# Situação das propostas

Este documento acompanha o que já foi implementado e os recursos ainda pendentes da integração.

| Área | Implementado | Pendente |
| --- | --- | --- |
| Hierarquia | Nós reais, expansão de filhos e componentes, criação de filhos, filtro com ancestrais, seleção e visibilidade herdada | Reparenting e seleção múltipla |
| Iluminação | Aba Lighting com sol, cor, lux, azimute, elevação, sombras, ambiente e presets. Luz direcional da cena salva em Bevy e preferência pelo sol da cena no viewport | Comparação fotométrica entre equipamentos |
| Viewport 3D | Seleção, transformações, distância de renderização e gizmo interativo de orientação X/Y/Z | Resolução interna adaptativa e LOD |
| Animação | Clipes GLTF, play, pause, stop, tempo, velocidade e loop | Prévia estrutural de UI |
| Assets | Grade e lista, miniaturas PNG/JPEG, ícones por tipo, pastas com cores, busca, menu contextual de criação, duplicação, renomeação e editor externo | Miniaturas renderizadas para modelos e materiais externos |
| Materiais | Cor, metalicidade e rugosidade StandardMaterial | Grafo de materiais e compilação de shaders |
| Diagnóstico | Componentes registrados, material, estado de carga, conflitos e transformações via MCP | Overlays, recursos ausentes, captura e comparação A/B |
| Integração IA | MCP stdio com inspeção paginada, transformação, primitivas, iluminação, cenas, limites e queda. Console com comandos locais | Integração com ECS de jogos Bevy em execução |
| Estrutura visual | Hierarquia à esquerda, viewport central, inspector à direita, explorador virtualizado inferior com aba Agents, divisores arrastáveis, painéis recolhíveis, abas coloridas, gradiente VORBE e ícones Phosphor usados pelo Renzora | Docking, múltiplos viewports e migração Ember |
| Cenas | Abrir e salvar cenas Bevy com Ctrl+S, substituição atômica do arquivo, detecção de conflito externo e estado de carga no MCP | Persistir materiais editados e ajustes em nós internos do GLTF |
| Mundo e 2D | Limites dos meshes, dimensão máxima de referência, enquadramento, queda reversível sobre plano e visualização de imagens | Colisões entre corpos, tilemaps e física de jogo |
| Recursos | Features selecionadas, sombras desativadas, lista virtualizada, atualização reativa e medição inicial de RAM | Benchmark em GPU, instalação release, orçamento de assets e streaming |

A adaptação mantém a base VORBE. A adoção integral do workspace Renzora envolve o Bevy modificado e o shell Ember daquele projeto, além de funcionalidades além do viewport.
