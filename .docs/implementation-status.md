# Situação das propostas

Este documento acompanha o que já foi implementado e os recursos ainda pendentes da integração.

| Área | Implementado | Pendente |
| --- | --- | --- |
| Hierarquia | Nós reais, expansão, filtro com ancestrais, seleção, foco, coluna de visibilidade e indicação de ocultação herdada | Reparenting, seleção múltipla e undo |
| Sol global | Sol exclusivo da prévia, cor, lux, azimute, elevação e sombras | Persistência e identificação de sol importado |
| Viewport 3D | Alcance fixo da câmera, seleção, transformações e gizmos existentes | Resolução interna, presets, alcance adaptativo e LOD |
| Animação | Clipes GLTF, play, pause, stop, tempo, velocidade e loop | Inspeção contextual por alvo e prévia estrutural de UI |
| Assets | Grade e lista, ícones por tipo, navegação e criação de pastas, cores automáticas e personalizadas, busca e editor externo | Miniaturas de modelos e imagens |
| Materiais | Cor, metalicidade e rugosidade StandardMaterial | Grafo de materiais e compilação de shaders |
| Diagnóstico | Transformações não finitas e escala próxima de zero via MCP | Overlays, recursos ausentes, captura e comparação A/B |
| Integração IA | CLI para abrir assets e MCP stdio, nome e versão do cliente, estado da sessão e última chamada de ferramenta | Persistência de cena e integração com projetos Bevy arbitrários |
| Estrutura visual | Hierarquia à esquerda, viewport central, inspector à direita, explorador virtualizado inferior com aba Agents, divisores arrastáveis, painéis recolhíveis, abas coloridas, gradiente VORBE e ícones Phosphor usados pelo Renzora | Docking, múltiplos viewports e migração Ember |
| Física e 2D | Navegação e imagens 2D existentes | Simulação, tilemaps, colisão e orientação de grades |
| Recursos | Features selecionadas, sombras desativadas, lista virtualizada, atualização reativa e medição inicial de RAM | Benchmark em GPU, instalação release, orçamento de assets e streaming |

A adaptação mantém a base VORBE. A adoção integral do workspace Renzora envolve o Bevy modificado e o shell Ember daquele projeto, além de funcionalidades além do viewport.
