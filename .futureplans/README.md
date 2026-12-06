# Planos futuros do VORBE

Este diretório reúne propostas, não funcionalidades já implementadas. A ideia central é manter o VORBE como **visualizador de cenas e mini-editor de cenas para Bevy**. Ele deve ajudar a inspecionar, organizar e fazer ajustes visuais rápidos; edição de código, criação de sistemas de jogo e o restante do desenvolvimento continuam sendo trabalho de uma IDE profissional.

## Propostas

- [Teste de física e gizmos](physics-and-gizmos.md): modo de simulação controlado e melhorias nos gizmos de transformação.
- [Navegador de assets](project-assets.md): organização visual da aba `Project`, layouts alternáveis e pré-visualização.
- [Pré-visualização de animações e UI](animation-and-ui-preview.md): controles de animação e inspeção de interfaces Bevy dentro do editor.
- [Viewport 2D e tilemaps](2d-viewport-and-tilemaps.md): organização em camadas, configuração de tilesets e edição básica de mapas 2D.
- [Viewport 3D e sol global](3d-viewport-and-sun.md): draw distance, presets de resolução, sombras e configuração de iluminação solar, além de complementos 2D solicitados.
- [Fluxo de edição e diagnóstico](editor-workflow-and-diagnostics.md): persistência, undo/redo, diagnóstico de cena, câmera, precisão e overlays.
- [Revisão visual e workspace](visual-review-and-workspace.md): seleção múltipla, comparação A/B, captura de viewport, modos de inspeção e layout.
- [Pesquisa e melhorias de viewport](viewport-research.md): padrões observados em Unity, Godot e Unreal e ideias compatíveis com o escopo do projeto.

## Princípios para priorizar

1. Melhorar leitura, navegação e inspeção da cena antes de adicionar ferramentas de autoria abrangentes.
2. Preferir incrementos pequenos, reversíveis e testáveis; não executar código arbitrário do projeto.
3. Preservar a diferença entre **visualizar/simular uma cena** e **executar o jogo**.
4. Antes de propor uma integração de física, decidir qual backend e quais componentes o VORBE realmente suportará. O `Cargo.toml` atual não declara um backend de física.
5. Priorizar pré-visualizações fiéis de dados e componentes Bevy suportados; não executar sistemas de gameplay arbitrários para obter uma prévia.
