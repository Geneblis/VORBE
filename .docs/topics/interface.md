# Interface

A barra superior reúne **Configurações**, os workspaces **3D**, **2D** e **Render** e os comandos **Executar jogo** e **Parar jogo**. Os controles de transformação e navegação ficam dentro do viewport. O dock inferior reúne **Sistema de Arquivos**, **Animações** e **MCP & Agentes**.

Na **Hierarquia**, use a seta para abrir filhos e componentes vinculados. O olho aberto indica visibilidade, o olho riscado rosa indica ocultação local e o olho riscado âmbar indica ocultação herdada. Use **Nova** ou **Filho** para criar entidades. Arraste uma entidade sobre outra para mudar o pai preservando sua pose no mundo.

No **Inspetor**, edite nome, visibilidade, hierarquia, transformação e parâmetros de StandardMaterial quando disponíveis. **Render Rápido** reúne exposição, tonalidade, luz ambiente, luzes direcionais, sol de estúdio e gravidade. O workspace **Render** exibe os controles ao lado da prévia Bevy.

No **Sistema de Arquivos**, a busca e as categorias filtram a pasta atual. Use os botões para alternar entre grade e lista. Selecione um item para ver seus detalhes no **Visualizador de Assets**. Duplo clique abre cenas, modelos e imagens no VORBE e outros arquivos no editor externo. Configure `VORBE_EDITOR` com o caminho do executável desejado. Sem essa variável, o aplicativo usa a associação de arquivos do sistema.

## Painéis redimensionáveis

Arraste os divisores para ajustar a largura dos painéis, a altura do dock ou a proporção do visualizador de assets. Use **Recolher** para liberar espaço no viewport ou o botão de destacar para mover o dock. O menu **Configurações → Painéis** controla a visibilidade da hierarquia, do inspetor e do dock.

## Pastas e cores

O ícone de pasta com sinal de adição abre a criação de pasta no diretório atual. Digite um nome e confirme com Enter ou Create folder. Escape ou Cancel fecha o formulário.

Em qualquer visualização, clique com o botão direito na pasta para abrir, copiar o caminho ou escolher a cor em Folder color. Automatic usa uma cor pelo nome da pasta, ignorando diferenças de maiúsculas em nomes como Assets, Scenes, Scripts, Materials, Textures e Shaders. Pastas comuns usam cinza.

As escolhas manuais são guardadas por caminho em `vorbe/folder-colors.json` no diretório de configuração do usuário. No Linux é `$XDG_CONFIG_HOME` ou `~/.config`. No Windows é `%LOCALAPPDATA%`, com `%APPDATA%` como alternativa. No macOS é `~/Library/Application Support`. Renomear ou mover uma pasta muda o caminho associado à cor.

## Conexão do agente

O dock **MCP & Agentes** reúne as abas **Agentes** e **Console** e indica o estado da conexão. Abra a aba para consultar a versão, a última chamada concluída e seu resultado. Configurações copiadas recebem confirmação no painel. [Conexão MCP](../mcp.md)

O estado da conexão combina texto e ícone. As cores de pasta acompanham nomes, tipos e opções textuais. A busca oferece um botão para limpar, a seleção por teclado tem um contorno distinto e a criação de pasta mostra êxito ou erro junto ao formulário. [Heurísticas de usabilidade](https://www.nngroup.com/articles/ten-usability-heuristics/) · [WCAG 2.2: Uso da cor](https://www.w3.org/WAI/WCAG22/Understanding/use-of-color.html)


## Prévias de cena

Ao iniciar, crie ou abra uma pasta de projeto. O explorador começa na raiz escolhida. A pasta `assets/` é opcional e **Configurações → Projeto → Import files…** copia arquivos ou pastas para o diretório aberto no explorador, preservando arquivos existentes. Em **Configurações → Arquivo**, **New scene**, **Save scene** e **Open scene or asset…** trabalham com cenas serializadas do Bevy (`.scn` / `.scn.ron`), modelos GLTF/GLB e imagens. Cenas Rust não são executadas pelo VORBE; componentes customizados precisam estar registrados e disponíveis no editor. Abra **Render Rápido → World rendering** para medir o tamanho ocupado pelos meshes e ajustar a distância da câmera. **Size warning** define a referência usada no aviso do painel. Frame world ajusta o alvo e a distância da câmera de acordo com a medida.

Use X, Y e Z no gizmo para alternar as vistas Right, Top e Front. Perspective recupera a orientação inicial. Ao selecionar um objeto 3D, use W para translação, E para rotação ou R para escala. O eixo verde Y permite mover para cima e para baixo quando travado com Y. Os eixos e anéis de transformação são desenhados sobre a geometria para continuar visíveis dentro de objetos altos ou largos.

Em **Render Rápido → Gravity preview**, selecione um objeto acima do plano, configure **Floor Y** e use **Drop selected**. Lighting, World rendering e Gravity preview abrem e fecham separadamente. O teste termina quando a caixa do mesh toca o plano. Restore volta à posição inicial e Keep position guarda a posição atual. As demais entidades permanecem no lugar. O Console fornece as mesmas operações básicas por texto. [Guia MCP](../mcp.md)

## Executar o jogo

Na primeira vez, **Executar jogo** abre as configurações do executável. Digite o caminho absoluto ou relativo à raiz do projeto ou use **Browse…**. **Use executable** guarda a escolha durante a sessão. **Executar jogo** abre a janela do jogo Bevy. Ao fechar o jogo, o **Console** mostra as mensagens do processo e o resultado da execução.
