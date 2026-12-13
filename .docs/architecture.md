# Arquitetura

O aplicativo continua baseado em Bevy 0.20.1 e bevy_egui 0.43.1. A câmera renderiza dentro do painel central. O retângulo acompanha o redimensionamento dos painéis, e a seleção converte as coordenadas do ponteiro para o espaço da câmera. A interface controla os componentes da mesma World.

| Arquivo | Responsabilidade |
| --- | --- |
| `src/main.rs` | Recursos, plugins, câmeras, sol e argumentos de inicialização |
| `src/camera.rs` | CameraRig, navegação, presets e interseções |
| `src/scene.rs` | Estado do editor, assets, seleção, entidades, transformações e gizmos |
| `src/ui.rs` | Painéis, hierarquia recursiva, inspector, materiais, controles de animação e tema |
| `src/preview.rs` | Sol da prévia, alcance da câmera e reprodução de animações GLTF |
| `src/content_browser.rs` | Pasta atual, busca e visualizações virtualizadas em grade e lista |
| `src/documents.rs` | Abertura de arquivos no editor externo e acompanhamento dos processos |
| `src/game_runner.rs` | Lançamento do executável escolhido, coleta de saída e ciclo do processo |
| `src/editor_logs.rs` | Avisos e erros do editor recebidos pelo Console |
| `src/bridge.rs` | Servidor MCP stdio, inspeção e operações sobre entidades da cena |
| `src/scene_store.rs` | Documento de cena versionado, com carga validada e gravação atômica |
| `src/world_tools.rs` | Limites de meshes e prévia reversível de queda |
| `src/thumbnails.rs` | Geração em segundo plano e cache de miniaturas |


## Hierarquia

A árvore parte de entidades marcadas com EditorEntity e percorre Children. ChildOf identifica os pais. O filtro mantém ancestrais de nós correspondentes. A visibilidade exibida é local. Um nó com Visibility herdada ainda pode ficar oculto quando um ancestral está oculto.

## Iluminação

Em **Resources → Lighting**, o sol de estúdio usa a entidade PreviewSun. Luzes direcionais da cena continuam disponíveis em Resources e Components. Os ajustes de luz direcional e de GlobalAmbientLight acompanham o documento Bevy. O sol de estúdio e seus presets pertencem à prévia.

## Animação

Ao carregar um GLTF, o editor obtém os clipes, nomes e durações e monta um AnimationGraph. AnimationPlayers dentro da raiz carregada recebem o grafo. Trocar um clipe interrompe os anteriores e busca o instante zero. Pause conserva o tempo. Stop pausa e busca zero. A seleção da árvore continua independente dos alvos animados.

## Assets e documentos

Modelos GLTF/GLB e imagens PNG/JPG/JPEG usam AssetServer. Arquivos de texto e outros formatos são encaminhados ao editor externo. VORBE_EDITOR escolhe o executável. Os caminhos são passados como argumentos diretos, sem interpolação em shell. O explorador navega por pastas e virtualiza as linhas visíveis. As cores manuais usam um JSON no diretório de configuração do usuário. A atualização lê as escolhas mais recentes sob um bloqueio e grava um arquivo temporário antes da substituição. A prévia de shaders e partículas ainda requer integração específica.

## Recursos

O manifesto seleciona o renderer 3D, sprites 2D, animação, gizmos, carregamento de cenas, imagens, janela e integração egui. O conjunto dispensa áudio e gamepad. Bibliotecas transitivas do renderer continuam necessárias. A fonte de ícones é incorporada ao executável.

A interface usa o toolkit egui existente. A estrutura de painéis e a iconografia têm referência no Renzora. Docking com janelas flutuantes e múltiplos viewports ainda depende de implementação.

## Arquivos externos

O editor permite carregar caminhos externos selecionados pelo usuário, incluindo as dependências relativas de GLTF. AssetPlugin usa UnapprovedPathMode::Allow para viabilizar arquivos fora da pasta assets. Modelos locais podem referenciar outros arquivos locais. O aplicativo deve abrir projetos de origem conhecida. Os arquivos Rust do projeto são encaminhados ao editor externo.

## Prévia do executável Bevy

O usuário escolhe um executável local já construído. A configuração pertence ao projeto durante a sessão e o processo usa a raiz do projeto como diretório de trabalho. O VORBE executa o arquivo diretamente, captura stdout e stderr em leitores separados e mostra o resultado no Console ao encerrar o jogo. O Console combina essa saída com mensagens do editor e eventos WARN e ERROR do Bevy usado no viewport. A lista guarda as últimas 200 linhas.

## Atualização em repouso

Sem animação, rotação de câmera, arrasto ou tecla pressionada, a janela usa atualização reativa com intervalo de 100 ms. Durante interação e reprodução, o modo é contínuo. Fora de foco, o intervalo é 250 ms. A janela responde a eventos de entrada e o MCP continua sendo processado.


## Cenas e prévias

A abertura de um projeto começa pela raiz escolhida. A importação copia para a pasta atual. A pasta convencional `assets/` é opcional. A abertura de uma cena no projeto procura referências relativas primeiro em `assets/`, depois na raiz e ao lado da cena. Uma cena aberta fora do projeto pode resolver arquivos ao seu lado. Referências absolutas e fontes Bevy explícitas preservam seu caminho. O Console e o MCP usam `scenes/` ao salvar cenas por nome e podem criar esse diretório sob demanda. A carga valida o documento antes de trocar a cena atual.

O grid e os eixos do mundo respeitam a profundidade da cena. Alças e anéis do objeto selecionado usam um grupo de gizmos Bevy desenhado sobre a geometria, com o mesmo pivô e comprimento usados para a seleção pelo mouse.

A queda usa deslocamento vertical calculado por tempo e a caixa do mesh em coordenadas de mundo. Essa ferramenta fornece uma prévia rápida de apoio em um plano. O limite de tamanho mede a maior dimensão ocupada pelos meshes e alimenta um aviso. A grade do explorador decodifica de forma assíncrona imagens de até 4.096 pixels por eixo e mantém até 64 miniaturas em memória.
