# Interface

A barra superior mantém o gradiente azul e roxo do VORBE. A primeira linha reúne os menus. Na segunda, os controles de painéis ficam à esquerda, e a reprodução fica à direita. A barra superior oferece **Play game** e **Stop game** para o executável Bevy. A janela **Animation preview** tem botões separados para iniciar, pausar, parar e reiniciar o clipe. O ícone de filme abre os controles de clipe e o ícone de órbita alterna a rotação automática da câmera.

A hierarquia à esquerda exibe as raízes e os descendentes da cena. A coluna de olhos permanece alinhada à direita em todos os níveis. O olho aberto indica visibilidade, o olho riscado rosa indica ocultação local e o olho riscado âmbar indica ocultação herdada. O inspector permite escolher entre Inherit, Visible e Hidden. Use a seta de cada entidade para abrir ou recolher seus filhos e itens vinculados, como malha, material e transformação. Pelo menu de contexto de uma primitiva ou raiz de asset, **Add child** cria uma entidade filha. Os vínculos são preservados no documento de cena.

O explorador Content tem um painel lateral de pastas e um caminho clicável. Os botões ao lado da busca alternam entre grade com ícones Phosphor coloridos e lista compacta com nome e tipo. A busca filtra o conteúdo da pasta aberta. Arraste a borda superior do painel para ajustar sua altura.

Duplo clique abre modelos e imagens suportados no viewport e outros arquivos no editor externo. Configure `VORBE_EDITOR` com o caminho do executável desejado. Sem essa variável, o aplicativo usa a associação de arquivos do sistema.

A aba Import reúne navegação e alcance da câmera. No inspetor à direita, **Resources → Lighting** reúne luz ambiente, luzes direcionais da cena e sol de estúdio. O **Components** permite ajustar a transformação das entidades e parâmetros de StandardMaterial.

## Painéis redimensionáveis

Arraste a borda interna da hierarquia ou do inspector para alterar a largura. Arraste a borda superior do explorador para alterar a altura. A câmera e a seleção acompanham a área central. Os botões na segunda linha da barra ou o menu Window permitem recolher e reabrir os três painéis sem perder a largura ou altura escolhida durante a sessão.

O inspector usa três ícones Phosphor do conjunto usado pelo Renzora. Components está em azul, Resources em verde e Systems em roxo. A aba ativa tem fundo e linha inferior na cor da categoria.

## Pastas e cores

O ícone de pasta com sinal de adição abre a criação de pasta no diretório atual. Digite um nome e confirme com Enter ou Create folder. Escape ou Cancel fecha o formulário.

Em qualquer visualização, clique com o botão direito na pasta para abrir, copiar o caminho ou escolher a cor em Folder color. Automatic usa uma cor pelo nome da pasta, ignorando diferenças de maiúsculas em nomes como Assets, Scenes, Scripts, Materials, Textures e Shaders. Pastas comuns usam cinza.

As escolhas manuais são guardadas por caminho em `vorbe/folder-colors.json` no diretório de configuração do usuário. No Linux é `$XDG_CONFIG_HOME` ou `~/.config`. No Windows é `%LOCALAPPDATA%`, com `%APPDATA%` como alternativa. No macOS é `~/Library/Application Support`. Renomear ou mover uma pasta muda o caminho associado à cor.

## Conexão do agente

A aba Agents fica ao lado de Console e mostra o cliente MCP ou o estado da conexão no próprio rótulo. Abra a aba para consultar a versão, a última chamada concluída e seu resultado. Configurações copiadas recebem confirmação no painel. [Conexão MCP](../mcp.md)

O estado da conexão combina texto e ícone. As cores de pasta acompanham nomes, tipos e opções textuais. A busca oferece um botão para limpar, a seleção por teclado tem um contorno distinto e a criação de pasta mostra êxito ou erro junto ao formulário. [Heurísticas de usabilidade](https://www.nngroup.com/articles/ten-usability-heuristics/) · [WCAG 2.2: Uso da cor](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html)


## Prévias de cena

Ao iniciar, crie ou abra uma pasta de projeto. O explorador começa na raiz escolhida. A pasta `assets/` é opcional e **Import…** copia arquivos ou pastas para o diretório aberto no explorador, preservando arquivos existentes. No menu File, **New scene**, **Save scene** e **Open scene or asset…** trabalham com cenas serializadas do Bevy (`.scn` / `.scn.ron`), modelos GLTF/GLB e imagens. Cenas Rust não são executadas pelo VORBE; componentes customizados precisam estar registrados e disponíveis no editor. Abra **Resources → World rendering** para medir o tamanho ocupado pelos meshes e ajustar a distância da câmera. **Size warning** define a referência usada no aviso do painel. Frame world ajusta o alvo e a distância da câmera de acordo com a medida.

Use X, Y e Z no gizmo para alternar as vistas Right, Top e Front. Perspective recupera a orientação inicial. Ao selecionar um objeto 3D, use W para translação, E para rotação ou R para escala. O eixo verde Y permite mover para cima e para baixo quando travado com Y. Os eixos e anéis de transformação são desenhados sobre a geometria para continuar visíveis dentro de objetos altos ou largos.

Em **Resources → Gravity preview**, selecione um objeto acima do plano, configure **Floor Y** e use **Drop selected**. Lighting, World rendering e Gravity preview abrem e fecham separadamente. O teste termina quando a caixa do mesh toca o plano. Restore volta à posição inicial e Keep position guarda a posição atual. As demais entidades permanecem no lugar. O Console fornece as mesmas operações básicas por texto. [Guia MCP](../mcp.md)

## Executar o jogo

Na primeira vez, **Play game** abre as configurações do executável. Digite o caminho absoluto ou relativo à raiz do projeto ou use **Browse…**. **Use executable** guarda a escolha durante a sessão. **Play game** abre a janela do jogo Bevy. Ao fechar o jogo, o **Console** mostra as mensagens do processo e o resultado da execução.
