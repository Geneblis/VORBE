# Fluxo de edição e diagnóstico

Propostas para tornar o VORBE mais confiável e confortável como visualizador e mini-editor de cenas, sem substituir uma IDE profissional nem executar o jogo completo.

## 1. Salvar e abrir cenas

Persistir as alterações feitas no VORBE é uma base para que transformações, composição 2D e mapas de tiles possam ser retomados.

- Definir um formato de cena pequeno e versionado, ou escolher conscientemente um formato Bevy compatível com os dados que o VORBE edita.
- Preservar referências a assets por caminhos claros e reportar referências ausentes ao abrir uma cena.
- Oferecer ações explícitas de novo, abrir, salvar e salvar como; indicar alterações não salvas antes de trocar ou fechar a cena.
- Considerar autosave de recuperação separado do arquivo principal, com opção de restaurar ou descartar a recuperação.
- Não sobrescrever silenciosamente arquivos de origem nem salvar em locais inesperados.

### Critérios sugeridos

- Salvar, fechar e reabrir preserva entidades, transformações, camadas e referências suportadas.
- Versões incompatíveis ou dados não suportados produzem mensagem clara, não uma cena parcialmente substituída sem aviso.
- A recuperação de autosave não altera o arquivo original até confirmação explícita.

## 2. Undo/redo

Adicionar histórico para operações destrutivas ou difíceis de repetir:

- Transformar, criar, duplicar ou excluir entidades.
- Alterar propriedades editáveis e visibilidade.
- Reordenar camadas ou pintar/apagar tiles quando o fluxo 2D existir.
- Expor `Undo`/`Redo` nos menus e atalhos, com indicação de operação e estado indisponível.

O histórico deve agrupar um arrasto contínuo como uma única operação e não registrar mudanças transitórias de câmera, hover ou seleção como edição da cena.

### Critérios sugeridos

- `Undo` restaura o estado anterior e `Redo` reaplica a mesma operação.
- Uma nova alteração após `Undo` invalida apenas o ramo de redo correspondente.
- Operações em sequência não deixam entidades duplicadas ou referências órfãs.

## 3. Diagnóstico da cena

Um painel leve deve explicar o que o VORBE conseguiu carregar e o que não consegue representar:

- Listar assets ausentes, caminhos inválidos e formatos não suportados.
- Indicar entidades ou componentes desconhecidos/ignorados na pré-visualização.
- Oferecer ação para localizar ou selecionar o item relacionado na árvore e no navegador de assets.
- Separar avisos recuperáveis de erros que impedem abrir ou visualizar a cena.
- Evitar transformar o painel num debugger de código ou num profiler completo.

### Critérios sugeridos

- Cada aviso identifica o item e descreve uma ação possível.
- Uma falha de asset não bloqueia a navegação no restante da cena quando for seguro continuar.
- Não exibir mensagens de sucesso quando o dado foi ignorado ou não carregou.

## 4. Câmera mais previsível

- Enquadrar a entidade selecionada e, quando não houver seleção, enquadrar o conteúdo visível da cena.
- Manter presets ortográficos úteis e uma alternância clara entre perspectiva e ortográfica.
- Expor ajuste simples da velocidade de navegação e oferecer reset da câmera.
- Considerar salvar alguns pontos de vista nomeados por cena para voltar rapidamente a áreas importantes.
- Evitar que mudança de seleção ou de ferramenta mova a câmera sem uma ação explícita.

## 5. Precisão de edição

- Disponibilizar encaixe independente para posição, rotação e escala, desligado por padrão ou com estado claramente visível.
- Manter campos numéricos para transformar entidades e mostrar unidades/formato usados.
- Permitir alternar entre eixos globais e locais, deixando o modo ativo aparente nos gizmos e nas propriedades.
- Preservar manipulação livre e os controles de eixo; os modos precisos devem complementar, não substituir, o uso direto do viewport.

## 6. Modos de inspeção e overlays

Adicionar toggles independentes para informações de diagnóstico visual, por exemplo:

- Bounds/contornos da seleção e eixos locais/globais.
- Colisores, quando os dados e o backend suportados estiverem disponíveis.
- Grid, ordem de desenho e limites do viewport/mapa 2D.
- Estado hover/seleção e indicação de elementos ocultos ou fora da área visível.

Os overlays devem ser visualmente distintos do conteúdo real, não alterar a cena e poder ser desligados individualmente.

## Ordem sugerida

1. **Persistência** de cena e referências.
2. **Undo/redo** para operações básicas de edição.
3. **Diagnóstico** de assets e dados não suportados.
4. Melhorias de **câmera** e enquadramento.
5. **Precisão de transformação** e toggles de inspeção.

A persistência vem primeiro porque os recursos seguintes aumentam a quantidade de trabalho que o usuário espera conseguir manter. Undo/redo e diagnóstico reduzem o risco de perda e de resultados confusos antes de ampliar as ferramentas de edição.

## Fora do escopo

- Edição de código, execução de scripts/plugins arbitrários, debugger de gameplay ou build do projeto do usuário.
- Editor completo de materiais, modelagem, animação, áudio ou lógica de jogo.
- Substituir Git ou outro sistema de controle de versão. Autosave é recuperação local, não versionamento.
