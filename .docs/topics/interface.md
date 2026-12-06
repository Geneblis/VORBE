# Interface do Editor

Todos os painéis, abas, menus e botões do VORBE são funcionais e conectados diretamente ao estado do editor (`ViewerState`) e aos recursos do Bevy.[^1]

## Barra Superior e Menus

- **File**: abrir asset 2D/3D (`Open 2D / 3D asset…`), recarregar asset atual (`Reload asset`), fechar cena (`Close scene`) e encerrar o aplicativo (`Quit`).
- **Edit**: focar câmera na seleção (`Focus selected`), resetar transformação (`Reset transform`) e excluir seleção (`Delete selected`).
- **View**: alternar `Grid`, `World axes` e `Transform gizmos`; aplicar presets de câmera (`Perspective`, `Top`, `Front`, `Right`) ou resetar câmera.
- **Debug**: habilitar/desabilitar luz direcional e registrar estatísticas da cena no console (`Log scene stats`).
- **Project**: escolher pasta de trabalho, atualizar lista de assets e limpar console.
- **Help**: abrir janela flutuante com resumo de controles e atalhos.
- **Play (`▶`) / Pause (`Ⅱ`)**: ativam ou pausam a rotação automática (turntable) ao visualizar cenas 3D.[^2]

## Toolbar Lateral Esquerda

Oferece troca rápida com destaque visual entre `Select` (`Q`), `Move` (`W`), `Rotate` (`E`), `Scale` (`R`) e ação imediata de `Focus` (`F`).[^3]

## Painel Direito (Árvore e Inspetor)

### Parte Superior

- **Scene Tree**: campo de busca em tempo real, menu `＋ Add Entity` (`Cube`, `Sphere`, `Plane`, `Point Light`, `Empty`) e lista hierárquica filtrada. Clique simples seleciona; clique duplo foca a câmera.
- **Import**: sliders para `Fly speed`, `Sensitivity`, `Spawn scale`, `Sun lux` e caixas de seleção de exibição do viewport.[^4]

### Parte Inferior

- **Components**: edição de `Translation`, `Rotation` em graus e `Scale`, botão `Reset Transform`, alternância de `Visibility` e ações rápidas (`Focus`, `Delete`).
- **Resources**: edição em tempo real de `ClearColor`, `GlobalAmbientLight` (cor e brilho) e parâmetros de `CameraRig`.
- **Systems**: telemetria ao vivo com FPS, tempo de frame em ms, modo ativo, ferramenta e contagem de entidades.[^5]

## Painel Inferior e Barra de Status

- **Project**: exibe os arquivos suportados encontrados na pasta selecionada; clicar em um item carrega o asset imediatamente. Inclui botões `Folder…`, `Refresh` e `Open asset…`.
- **Assets**: lista a raiz da cena e entidades criadas no editor para seleção rápida.
- **Console**: histórico de logs com rolagem automática e botão `Clear`.
- **Barra de Status**: exibe a última mensagem de status, ferramenta ativa, FPS e resumo dos controles Godot.[^6]

## Referências

[^1]: Sistema principal `editor_ui` e aplicação de tema em `src/ui.rs` (linhas 54–113).
[^2]: Menus superiores e controles `Play`/`Pause` em `src/ui.rs` (linhas 119–256).
[^3]: Toolbar lateral esquerda em `src/ui.rs` (linhas 452–481).
[^4]: Painel direito superior (`Scene Tree` e `Import`) em `src/ui.rs` (linhas 331–446).
[^5]: Abas `Components`, `Resources` e `Systems` em `src/ui.rs` (linhas 448–544).
[^6]: Painel inferior e barra de status em `src/ui.rs` (linhas 258–329).
