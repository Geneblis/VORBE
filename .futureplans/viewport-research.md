# Pesquisa de engines e ideias para o viewport

Pesquisa exploratória em documentação oficial de Unity, Godot e Unreal Engine, consultada em **6 de dezembro de 2026**. Os produtos têm escopos muito maiores que o VORBE; as referências abaixo servem para identificar padrões de interação, não para replicar todos os recursos.

## Padrões observados

### Assets e organização

- **Unity**: a janela Project organiza pastas numa árvore, mostra ícones por tipo e oferece layouts de uma ou duas colunas. A segunda coluna permite pré-visualizar o item; o controle de tamanho dos ícones também permite chegar a uma visualização em lista. Há busca e filtros por tipo/rótulo.
- **Godot**: o seletor de arquivos do Project Manager oferece grade e lista, além de favoritos e locais recentes. É um exemplo de controles de navegação úteis sem obrigar a expor todos os recursos de autoria da engine.
- **Unreal**: o Content Browser é orientado a navegar, filtrar e organizar assets e pastas; pode ficar acoplado ou ser aberto como Content Drawer. Para o VORBE, vale aproveitar a clareza de navegação, não as funções de migração, coleções e gestão de conteúdo.

### Viewport, câmera e física

- **Unity**: o Scene view documenta pan, órbita, zoom, flythrough, velocidade ajustável da câmera e um ponto de pivô. O Physics Debugger visualiza geometria de colisão e permite inspecionar informações e contatos/consultas. Isso sustenta a separação entre controles de câmera, overlays de depuração e simulação.
- **Godot**: a documentação de física descreve um ciclo de atualização física em taxa fixa e alerta que a física não é determinística. Isso recomenda tratar a simulação do VORBE como ferramenta de inspeção, não como garantia de reprodução idêntica ou substituta do jogo executado.
- **Unreal**: distingue **Play In Editor**, que inicia o jogo e dá controle ao jogador, de **Simulate In Editor**, que simula sem criar um jogador e sem mover a câmera. A documentação também destaca pausa, retomada, avanço de frame e que mudanças da sessão não são mantidas por padrão. Essa distinção é especialmente adequada ao escopo reduzido do VORBE.
- **Bevy 0.20.1**: a API de animação separa clipes, alvos e controle de reprodução (`AnimationClip`, `AnimationTargetId`, `AnimationPlayer`) e oferece grafos para combinar animações. O módulo `bevy_ui` fornece nós de interface com layout Flexbox e CSS Grid. Isso permite pensar em reprodução/inspeção com componentes nativos, mas não significa que o VORBE atual já carregue cenas Bevy com animações ou UI.

## Ideias adicionais para o viewport do VORBE

Ordenadas por utilidade para um visualizador/mini-editor, não por compromisso de implementação:

1. **Orientação e câmera**: indicador de eixos clicável para vistas ortográficas, alternância perspectiva/ortográfica e velocidade de navegação ajustável. Complementa os presets `Top`, `Front` e `Right` existentes.
2. **Foco previsível**: enquadrar a seleção com `F`, com distância e pivô consistentes; oferecer enquadramento da cena quando nada estiver selecionado.
3. **Overlays claros**: controles independentes para grid, eixos, gizmos e colisores; estado visível no viewport e contraste que não dependa apenas da cor.
4. **Inspeção de seleção**: realce ao passar o ponteiro, contorno ou bounds da entidade selecionada e uma indicação discreta do nome/transformação quando isso ajudar a leitura.
5. **Precisão de transformação**: manter seleção de eixo nos anéis, oferecer encaixe opcional e mostrar o valor alterado enquanto se arrasta; evitar construir ferramentas de modelagem.
6. **Diagnóstico leve**: manter FPS e tempo de frame e considerar contagem de entidades/objetos com colisores; evitar profiler, depurador de código ou painel de gameplay abrangente.
7. **Qualidade de uso**: atalhos consistentes, dicas ao passar o ponteiro e botão de reset para controles do viewport; preferências de layout somente se houver demanda observada.
8. **Animações**: controles gerais de play/pause/stop, posição e velocidade, mais `Play Animation` nas propriedades de um clipe/alvo selecionado. Limitar a prévia a animações carregadas e reconhecidas.
9. **UI Bevy**: pré-visualização estrutural em resoluções selecionáveis, hierarquia clicável, seleção sincronizada com propriedades e overlays para bounds, clipping e ordem de desenho. Não executar sistemas de gameplay para construir a interface.
10. **Inspeção visual combinada**: alternar entre cena, UI e composição combinada; destacar conteúdo ausente ou fora da área visível sem tentar substituir o debugger da IDE.

## Fora do escopo

- Executar código, plugins ou sistemas arbitrários do projeto Bevy.
- Substituir IDE, depurador, ferramenta de build, editor de scripts ou pipeline de assets.
- Reproduzir as capacidades completas de edição de níveis, autoria de animação, materiais, modelagem ou gameplay de Unity, Godot ou Unreal. Pré-visualização simples de clipes compatíveis não equivale a um editor de animação.

## Fontes oficiais

- Unity — [Project window reference](https://docs.unity.com/en-us/engine/6000.6/manual/unity-editor/editor-windows-views-reference/project-view).
- Unity — [Scene view navigation](https://docs.unity.com/en-us/engine/6000.6/manual/unity-editor/editor-windows-views-reference/using-the-scene-view/scene-view-navigation).
- Unity — [Physics Debug window reference](https://docs.unity.com/en-us/engine/6000.6/manual/physics-section/physics-overview/physics-debug-visualization).
- Godot — [Editor introduction](https://docs.godotengine.org/en/stable/tutorials/editor/index.html) e [Using the Project Manager](https://docs.godotengine.org/en/stable/tutorials/editor/project_manager.html).
- Godot — [Physics introduction](https://docs.godotengine.org/en/stable/tutorials/physics/physics_introduction.html).
- Unreal Engine — [Level Editor](https://dev.epicgames.com/documentation/en-us/unreal-engine/level-editor-in-unreal-engine), [Content Browser](https://dev.epicgames.com/documentation/en-us/unreal-engine/content-browser-in-unreal-engine) e [Playing and Simulating](https://dev.epicgames.com/documentation/en-us/unreal-engine/playing-and-simulating-in-unreal-engine).
- Bevy 0.20.1 — [Animation API](https://docs.rs/bevy/0.20.1/bevy/animation/index.html) e [UI API](https://docs.rs/bevy/0.20.1/bevy/ui/index.html).
- Bevy — [UI overflow example](https://bevy.org/examples/ui-user-interface/overflow/), demonstrando nós, clipping e estado visual de hover.

## Como aplicar a pesquisa

Priorizar navegação e visualização simples de assets, gizmos previsíveis e overlays de inspeção. Tratar física como uma decisão posterior de backend. Reavaliar fontes e compatibilidade antes de implementar, pois documentações e versões das engines mudam.
