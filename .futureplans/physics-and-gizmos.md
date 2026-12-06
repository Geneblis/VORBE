# Teste de física e gizmos

## Botão para testar física

Adicionar uma ação explícita, por exemplo **Test Physics**, inspirada no botão Havok do GECK. O objetivo é inspecionar o comportamento físico de uma cena sem transformar o VORBE num ambiente de execução de jogos.

### Comportamento proposto

- Alternar entre edição e simulação da cena carregada, com controles visíveis de iniciar, pausar, avançar um passo e parar.
- Deixar claro quando a simulação está ativa; ao parar, restaurar o estado anterior da cena, salvo se no futuro houver uma ação explícita para aplicar alterações.
- Restringir a simulação aos componentes e objetos que o VORBE suportar. Não executar scripts, sistemas de gameplay nem o aplicativo Bevy do projeto.
- Exibir erros ou limitações quando a cena não tiver os dados necessários para simulação.

### Decisões antes de implementar

- Escolher um backend de física compatível com a versão de Bevy adotada e definir os componentes suportados.
- Especificar o ciclo de vida da simulação, incluindo pausa, passo único, parada e restauração de transformações.
- Separar a visualização de colisores da simulação dinâmica. A primeira pode ajudar na inspeção mesmo quando não há backend de física configurado.

O manifesto atual não lista uma dependência de física. Portanto, o botão não deve aparentar simular corpos físicos até que a integração e seus limites estejam definidos.

## Melhorias nos gizmos de rotação

- Clicar ou arrastar o anel de um eixo (`X`, `Y` ou `Z`) deve selecionar e rotacionar **somente naquele eixo**; o eixo ativo continua visível durante o gesto.
- Melhorar a leitura dos anéis: aumentar o tamanho aparente e a área interativa sem fazê-los ocupar uma fração imprevisível da tela ao mudar o zoom.
- Diferenciar claramente eixos disponíveis, eixo sob o ponteiro e eixo selecionado, com cores consistentes e contraste suficiente sobre objetos claros e escuros.
- Ao passar o ponteiro sobre um anel, destacar o alvo antes de iniciar o arrasto. Não iniciar uma rotação de eixo ao clicar fora dos anéis.
- Considerar encaixe angular opcional e indicação numérica durante o arrasto, mantendo a rotação livre como comportamento padrão.
- Preservar o comportamento existente de trava por teclado (`X`, `Y`, `Z`) e definir como ele interage com a seleção direta de um anel.

## Critérios de aceitação sugeridos

- Um gesto iniciado num anel só altera o eixo correspondente; testar os três eixos e direções de arrasto.
- A rotação atualiza a indicação do eixo ativo, e o gesto não altera a entidade ao começar fora de um alvo interativo.
- O tamanho visual e a hitbox dos gizmos permanecem utilizáveis em zooms próximos e distantes.
- Iniciar e parar um teste de física não deixa alterações residuais acidentais na cena.
