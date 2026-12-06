# Melhorias do viewport 2D e tilemaps

## Situação atual

O modo 2D atual exibe uma imagem (`.png`, `.jpg` ou `.jpeg`) como sprite e oferece pan, zoom e reset da câmera. Ainda não há cena 2D com múltiplos objetos, tileset, tilemap, seleção 2D ou ordenação configurável.

## Objetivo

Evoluir o modo de imagem para um visualizador e mini-editor 2D capaz de organizar sprites e mapas de tiles em camadas. Manter o foco na composição e inspeção visual; não criar um editor de imagens, uma ferramenta de desenho ou um ambiente de programação de jogos.

## Tileset

- Permitir escolher uma imagem como atlas e configurar tamanho da célula (`tile width`/`tile height`), margem inicial e espaçamento entre tiles.
- Exibir uma grade sobre o atlas, seleção de um tile e uma prévia em escala ampliada; oferecer zoom e pan no atlas sem alterar o arquivo original.
- Informar dimensões do atlas e tiles inválidos/incompletos, sem presumir que toda imagem tenha dimensões perfeitamente divisíveis.
- Associar tiles a metadados visuais mínimos quando útil, como nome e identificador estável. Colisão e propriedades de gameplay ficam fora da primeira versão.

## Mapas de tiles

- Criar uma área de cena 2D com grade configurável e encaixe do cursor à célula.
- Permitir selecionar um tile no atlas e pintar células, apagar uma célula e selecionar tiles já colocados.
- Oferecer ações básicas de preenchimento/retângulo somente após o fluxo de seleção e pintura estar previsível.
- Exibir limites do mapa, origem e coordenadas da célula sob o cursor; oferecer pan, zoom, enquadrar mapa e alternância de grade.
- Permitir várias camadas de tilemap e sprites independentes, com visibilidade e bloqueio por camada.

## Prioridade e ordem de desenho

Tornar evidente **o que aparece na frente e o que fica atrás**:

- Apresentar uma lista de camadas nomeadas com ordem explícita, controle numérico e ações para mover acima/abaixo.
- Definir visualmente a regra: camadas com prioridade maior são desenhadas à frente; explicar empates e manter a ordem estável.
- Exibir prioridade e camada nas propriedades do objeto selecionado; permitir ordenar tiles/sprites dentro da camada usando uma regra consistente.
- Manter prioridade de desenho separada da ordem hierárquica de organização, para que reordenar a lista de entidades não altere a imagem sem aviso.
- Se houver compatibilidade futura com ordenação por coordenada Y, tratá-la como modo opcional e explicitamente configurado — não como surpresa misturada à prioridade manual.

## Ferramentas de inspeção e uso

- Seleção por clique, destaque de bounds, informação de posição/célula e edição simples de transformação 2D.
- Controles de camada para mostrar/ocultar e bloquear edição, evitando selecionar acidentalmente o fundo.
- Zoom adequado a arte pixelada e não pixelada, com opção de visualizar em escala 1:1 e guias de proporção/resolução.
- Mensagens claras quando o atlas, tile ou mapa não puder ser exibido; operações de pintura não devem modificar a imagem fonte.

## Indicadores de saúde e acessibilidade

- Exibir contagens leves da cena: entidades, malhas, materiais e imagens/texturas, além de contagens específicas do modo 2D, como tiles, camadas e atlases carregados.
- Listar referências ausentes ou inválidas, como textura/atlas não encontrado ou tile que aponta para uma região inexistente; permitir localizar o elemento relacionado.
- Manter esses indicadores como resumo de inspeção, sem profiler, análise de desempenho detalhada ou execução de lógica de jogo.
- Oferecer escala ajustável da interface separada do zoom do viewport e controles de contraste para painéis, grade, seleção e gizmos.
- Identificar eixos e estados de seleção também por rótulos, formas ou padrões — por exemplo, `X`/`Y` — para não depender somente das cores.

### Critérios sugeridos

- Contagens e referências ausentes atualizam após abrir ou atualizar a cena e não bloqueiam a navegação.
- Escala da interface não altera o zoom da cena; contraste e estados permanecem distinguíveis em temas claros e escuros.
- Eixos, seleção e foco continuam identificáveis sem depender da percepção de uma cor específica.

## Persistência e compatibilidade

Um fluxo de criação precisa salvar e reabrir a composição. Antes de implementar, decidir entre um formato de cena pequeno do VORBE ou uma representação compatível com os formatos Bevy suportados; não deixar tilesets/mapas existirem apenas em memória.

Definir também como caminhos de imagem são guardados, como referências ausentes são reportadas e como a ordem de camadas é traduzida para a renderização 2D do Bevy. O comportamento do editor deve corresponder ao resultado renderizado.

## Fora do escopo inicial

- Edição de pixels, pincéis, filtros ou exportação de spritesheet.
- Sistemas de animação 2D, colisão/gameplay ou execução de scripts.
- Editor completo de níveis com lógica de jogo. Esses aspectos continuam no projeto Bevy e na IDE profissional.

## Sequência incremental

1. Separar visualização de imagem da edição de uma composição 2D e permitir selecionar/organizar sprites.
2. Definir o formato de cena e validar salvar/reabrir antes de investir em autoria de mapas.
3. Construir atlas com dimensões, margem, espaçamento e seleção de tile.
4. Pintar/apagar tiles numa grade e organizar o mapa em camadas.
5. Adicionar prioridade de desenho explícita e inspeção de seleção; considerar ferramentas opcionais (preenchimento, Y-sort ou metadados adicionais) somente com critérios de ordenação e formato definidos.

## Critérios de aceitação sugeridos

- Um tile selecionado no atlas corresponde à mesma região da imagem ao ser colocado no mapa.
- Grade, margem e espaçamento configurados refletem exatamente a área clicável dos tiles.
- A prioridade exibida corresponde à ordem observada no viewport e permanece estável em empate.
- Ocultar/bloquear uma camada tem efeito visível e evita alterações acidentais.
- Salvar, fechar e reabrir preserva tileset, mapa, transformações e ordem de camadas.
