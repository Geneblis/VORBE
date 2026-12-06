# Pré-visualização de animações e UI Bevy

Adicionar ferramentas de inspeção para conteúdo animado e interfaces de usuário, mantendo o VORBE como visualizador de cenas e mini-editor — não como runtime do jogo nem editor geral de código.

## Pré-visualização de animações

### Controles gerais da cena

- Disponibilizar `Play`, `Pause` e `Stop` para reproduzir animações compatíveis no viewport, sem confundir esses controles com a rotação *turntable* da câmera.
- Ao pausar, congelar o estado de reprodução; ao parar, retornar ao início ou ao estado anterior, conforme a política definida para a sessão.
- Expor uma linha do tempo simples com posição atual, duração, avanço por passo, velocidade e repetição opcional. Evitar, inicialmente, edição de curvas e criação de animações.
- Se não houver clipe compatível, manter os controles desabilitados e informar o motivo.

### Ação contextual nas propriedades

- Na inspeção de uma entidade ou de um `AnimationPlayer`, listar os clipes associados e oferecer um botão **Play Animation** por clipe.
- Exibir estado do clipe selecionado (parado, reproduzindo ou pausado), tempo decorrido e duração; permitir parar ou reiniciar a reprodução sem perder a seleção da entidade.
- Quando um clipe afetar várias entidades, deixar claro qual alvo/ramo da hierarquia será animado; selecionar uma entidade que não seja alvo não deve sugerir que o clipe funcionará nela.

### Escopo e critérios

- Começar pela reprodução de clipes e alvos reconhecidos pelo suporte de animação da versão de Bevy adotada, incluindo animações carregadas por formatos que já sejam suportados.
- Não executar scripts, eventos arbitrários, gameplay ou sistemas do projeto como requisito para reproduzir um clipe.
- Indicar recursos ausentes ou incompatíveis em vez de mostrar controles que aparentem funcionar.
- Garantir que os controles gerais e os contextuais comandem a mesma sessão de reprodução.

## Pré-visualização de UI com Bevy UI

### Fluxo proposto

- Permitir abrir uma cena ou composição Bevy que contenha componentes `bevy_ui` e apresentá-la numa superfície de pré-visualização dedicada, com resolução e proporção ajustáveis.
- Exibir hierarquia de nós, limites/layout calculados e ordem de desenho para facilitar inspecionar elementos que estejam deslocados, recortados ou sobrepostos.
- Selecionar um elemento na prévia ou na árvore e expor propriedades visuais suportadas, como texto, imagem, tamanho, alinhamento, espaçamento, cor, borda e visibilidade.
- Oferecer overlays opcionais de bounds, clipping e ordem visual, além de uma atualização explícita quando assets ou dados de prévia mudarem.
- Permitir simular estados visuais básicos de interação (por exemplo, hover/pressed) somente quando implementáveis de forma isolada, sem invocar callbacks ou lógica do jogo.

### Limites importantes

- Distinguir **prévia estrutural** — renderizar a hierarquia e os componentes UI suportados — de **prévia de runtime**, que depende de sistemas, recursos e dados vivos do jogo. A primeira é o objetivo inicial.
- Não prometer carregar automaticamente qualquer UI do projeto: atualmente, o VORBE abre `.gltf`/`.glb` e imagens, e não declara um fluxo de carregamento de cenas Bevy com UI.
- Para interfaces que dependam de código do jogo, deixar a IDE profissional responsável por executar o aplicativo. Uma eventual integração futura precisaria de um contrato explícito e seguro de preview, não de carregar plugins arbitrários.
- Exibir claramente fontes, imagens ou componentes indisponíveis e manter o painel responsivo a diferentes resoluções e proporções.

### Outras melhorias relacionadas

- Presets de proporção/resolução comuns e escala de visualização para inspecionar layouts responsivos.
- Filtro para isolar UI ou alternar entre a UI e o conteúdo 3D da cena, preservando a prévia combinada.
- Busca por nome/tipo na hierarquia, foco no elemento escolhido e sincronização da seleção entre árvore, viewport e propriedades.
- Aviso visual para texto/imagem ausente, conteúdo cortado ou elementos fora da área de preview.

## Implementação incremental sugerida

1. Identificar e listar clipes e seus alvos; habilitar reprodução básica apenas para formatos e componentes compatíveis.
2. Adicionar os botões gerais e `Play Animation` contextual, compartilhando o mesmo estado de reprodução.
3. Explorar uma prévia estrutural de UI usando entidades/componentes Bevy UI suportados e dimensionar a superfície por resolução.
4. Acrescentar hierarquia, seleção e overlays de diagnóstico antes de considerar estados interativos.
