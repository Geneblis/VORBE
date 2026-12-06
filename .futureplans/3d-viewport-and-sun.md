# Viewport 3D, qualidade e sol global

Propostas futuras de visualização e configuração para o VORBE. Elas devem melhorar a inspeção da cena sem fazer o editor executar código arbitrário nem alterar silenciosamente as configurações do jogo.

## Complementos solicitados para o viewport 2D

Manter estas opções alinhadas ao plano de [viewport 2D e tilemaps](2d-viewport-and-tilemaps.md):

- **Orientação do mapa**: começar com grade ortogonal; considerar isométrica como extensão. Só adicionar grade hexagonal se houver um caso de uso claro. A orientação escolhida deve afetar grade, coordenadas, encaixe e seleção de tiles de forma consistente.
- **Inspeção de colisão**: oferecer overlays para visualizar formas, limites e camadas de colisão dos dados suportados. A visualização não cria nem executa lógica de física/gameplay e deve indicar quando o tile não tem dados de colisão.
- **Pixel art**: permitir filtro nearest-neighbor, zoom em múltiplos inteiros e prévia em resolução-alvo para evitar borrões. A opção deve ser específica da prévia e não modificar a imagem fonte.

## Draw distance no viewport 3D

Expor a distância de visualização como configuração identificável do **viewport**, separada de qualquer configuração de runtime do jogo:

- Ter um modo **Fixo**, com limites de início/fim visíveis e um controle de distância máxima.
- Considerar um modo **Dinâmico/Adaptativo**, que ajuste o alcance dentro de limites configurados para tentar manter uma meta de fluidez do viewport.
- Exibir o alcance atual e os limites; oferecer override manual e ação de reset para o perfil padrão.
- Se houver transição gradual/fade, permitir desligá-la e manter objetos próximos estáveis.
- Evitar que o modo adaptativo oscile rapidamente: usar limites, histerese e tempo mínimo entre ajustes.
- Diferenciar objetos realmente ausentes de objetos fora do alcance da câmera, por exemplo com uma indicação discreta no outliner/árvore.

O modo adaptativo deve ser opcional e limitado à prévia. Não deve reescrever LODs, configurações de renderização do projeto ou código do jogo sem uma operação explícita de exportação/aplicação suportada.

## Presets de resolução e qualidade

Disponibilizar presets de pré-visualização com os nomes solicitados:

- **Muito baixo**
- **Médio**
- **Alto**
- **Ultra**

Cada perfil deve indicar o que muda. Separar, quando possível:

- resolução-alvo da prévia (largura e altura);
- escala de renderização do viewport;
- proporção/aspect ratio;
- qualidade de sombras e outros custos visuais suportados.

O preset **Ultra** não deve prometer mais qualidade que o renderer ou a plataforma suportam. Permitir resolução personalizada como extensão, sem esconder a resolução ativa. Diferenciar explicitamente a resolução da janela do VORBE da resolução de saída do jogo.

As opções devem ser inicialmente **perfis de visualização**. Se futuramente forem aplicadas à configuração do jogo, exigir ação explícita, mostrar quais valores serão gravados e oferecer confirmação/reversão. Não editar arquivos de projeto ou configurações externas por efeito colateral da troca de preset.

## Sombras no viewport

- Adicionar toggle para habilitar/desabilitar sombras na prévia, independente da visibilidade das luzes.
- Oferecer níveis simples de qualidade compatíveis com os presets de visualização e informar quando uma opção não é suportada.
- Expor controles de inspeção essenciais, como suavidade/qualidade e alcance de sombras, somente se forem configuráveis no renderer adotado.
- Permitir verificar se o sol global está gerando sombras e destacar quando o objeto ou material não pode recebê-las.
- Manter sombras como configuração de renderização da prévia até que exista um formato explícito para persistir configurações de cena.

Evitar inicialmente controles avançados específicos de uma técnica gráfica. O painel precisa explicar limitações e não mostrar sucesso quando a plataforma ignorar uma opção.

## Sol global do jogo

Adicionar uma seção **Global Sun** para configurar a luz direcional que representa a iluminação solar geral da cena:

- ligar/desligar o sol global;
- ajustar direção por controle visual (azimute/elevação ou gizmo), com indicação legível dos eixos;
- ajustar intensidade/iluminância com unidade e faixa informadas;
- ajustar cor, com possibilidade de temperatura de cor se a conversão estiver definida;
- configurar se o sol projeta sombras e usar as opções de sombra suportadas pelo viewport;
- exibir uma indicação da direção da luz no viewport e permitir restaurar valores padrão.

### Relação com a iluminação existente

- Distinguir o sol direcional de luz ambiente/iluminação global; alterar um não deve modificar o outro implicitamente.
- Definir como agir quando a cena já contém uma ou mais luzes direcionais: identificar a luz escolhida como sol ou avisar sobre múltiplas candidatas, sem duplicar luzes silenciosamente.
- Indicar se os valores mostrados são um **override do VORBE** ou os valores carregados da cena.
- Para que a configuração pertença ao jogo, persistir somente por um formato de cena/configuração suportado e com confirmação explícita. Não prometer alterar todos os níveis ou executar sistemas do projeto.
- O preview do sol deve ser reproduzível: mesmos valores e cena devem produzir a mesma configuração visual dentro das limitações do renderer.

## Interface e estados

- Agrupar alcance, resolução/qualidade, sombras e sol numa seção de visualização/iluminação sem misturar controles de edição de código ou gameplay.
- Mostrar perfil ativo, resolução efetiva, estado adaptativo e estado das sombras.
- Diferenciar valores padrão, overrides temporários e valores salvos na cena.
- Oferecer um reset por seção e um reset completo do perfil de visualização.
- Quando a cena não suportar um controle, mantê-lo desabilitado com explicação em vez de aceitar uma alteração sem efeito.

## Sequência incremental sugerida

1. Consolidar um perfil **de prévia** com resolução explícita, presets Muito baixo/Médio/Alto/Ultra e toggle de sombras.
2. Expandir a configuração do sol direcional existente, separando-a da luz ambiente e identificando overrides.
3. Implementar draw distance fixo, medindo os resultados no viewport.
4. Avaliar o modo adaptativo com limites e estabilidade; mantê-lo opcional.
5. Definir persistência/aplicação ao jogo somente depois de existir um formato de cena claro e seguro.
6. Desenvolver os complementos 2D em conjunto com tilesets/tilemaps e validar orientação, colisão visual e pixel art por formato.

## Critérios de aceitação sugeridos

- Trocar um perfil altera apenas os parâmetros descritos e mostra a resolução efetiva.
- O modo adaptativo nunca sai dos limites escolhidos nem muda alcance de forma oscilante.
- Desabilitar sombras não modifica materiais nem configurações salvas do jogo.
- O controle de sol não duplica luzes e distingue claramente direção, intensidade, cor e estado de sombra.
- Overrides temporários podem ser restaurados; valores persistentes só são gravados por ação explícita.
- Orientação, overlay de colisão e pixel art no modo 2D não alteram os assets fonte.
