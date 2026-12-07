# Interface

A barra superior mantém o gradiente azul e roxo do VORBE. A primeira linha reúne os menus. Na segunda, os controles de painéis ficam à esquerda, e a conexão MCP e a reprodução ficam à direita. O grupo de reprodução tem botões separados para iniciar, pausar, parar e reiniciar o clipe. O ícone de filme abre os controles de clipe e o ícone de órbita alterna a rotação automática da câmera.

A hierarquia à esquerda exibe as raízes e os descendentes da cena. A coluna de olhos permanece alinhada à direita em todos os níveis. O olho aberto indica visibilidade, o olho riscado rosa indica ocultação local e o olho riscado âmbar indica ocultação herdada. O inspector permite escolher entre Inherit, Visible e Hidden.

O explorador Content tem um painel lateral de pastas e um caminho clicável. Os botões ao lado da busca alternam entre grade com ícones Phosphor coloridos e lista compacta com nome e tipo. A busca filtra o conteúdo da pasta aberta. Arraste a borda superior do painel para ajustar sua altura.

Duplo clique abre modelos e imagens suportados no viewport e outros arquivos no editor externo. Configure `VORBE_EDITOR` com o caminho do executável desejado. Sem essa variável, o aplicativo usa a associação de arquivos do sistema.

A aba Import reúne navegação, iluminação solar e alcance da câmera. O inspector à direita permite ajustar transformação e parâmetros de StandardMaterial.

## Painéis redimensionáveis

Arraste a borda interna da hierarquia ou do inspector para alterar a largura. Arraste a borda superior do explorador para alterar a altura. A câmera e a seleção acompanham a área central. Os botões na segunda linha da barra ou o menu Window permitem recolher e reabrir os três painéis sem perder a largura ou altura escolhida durante a sessão.

O inspector usa três ícones Phosphor do conjunto usado pelo Renzora. Components está em azul, Resources em verde e Systems em roxo. A aba ativa tem fundo e linha inferior na cor da categoria.

O botão junto aos controles de reprodução mostra a conexão MCP. Abra-o para ver o nome e a versão fornecidos pelo cliente, a última chamada de ferramenta e seu resultado. [Conexão MCP](../mcp.md)
