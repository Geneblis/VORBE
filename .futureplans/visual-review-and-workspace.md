# Revisão visual e workspace

Recursos opcionais para tornar a inspeção e a revisão de cenas mais eficientes sem adicionar ferramentas de autoria de jogo.

## Seleção múltipla e isolamento

- Selecionar mais de uma entidade pela árvore ou pelo viewport, com indicação clara do conjunto selecionado.
- Ocultar, mostrar, bloquear edição ou isolar temporariamente as entidades selecionadas; oferecer uma ação para restaurar a visibilidade anterior.
- Enquadrar a seleção como conjunto e, se edição múltipla for suportada, deixar explícito quais operações afetam todos os itens.
- Não fazer seleção múltipla ou edição em grupo alterar hierarquia ou valores sem indicação.

### Critérios sugeridos

- Isolar/restaurar não perde o estado de visibilidade que cada entidade tinha antes.
- Alterações em grupo oferecem feedback do conjunto afetado e podem ser desfeitas pelo histórico de edição.

## Comparação visual A/B

- Permitir alternar entre a cena atual e uma referência salva, captura ou configuração de visualização.
- Manter câmera, enquadramento e condições de comparação consistentes para facilitar avaliar mudanças de composição, iluminação e transformação.
- Indicar qual lado/estado está ativo e evitar editar acidentalmente a referência.
- Tratar a comparação como recurso de inspeção; não executar duas instâncias do jogo nem prometer equivalência de runtime.

A comparação depende de um formato de persistência ou de um mecanismo explícito de captura da referência. Definir primeiro o que é comparado: estado salvo da cena, screenshot ou parâmetros de viewport; não misturar esses conceitos.

## Captura do viewport

- Salvar uma imagem do conteúdo visível com tamanho/resolução escolhidos.
- Incluir opcionalmente informações de revisão, como nome da cena, data, preset de câmera e modo de visualização, sem alterar a cena.
- Permitir copiar ou escolher o destino e avisar claramente quando a captura falhar.
- Nunca incluir dados extras, como caminhos locais completos, sem necessidade e consentimento explícito.

## Modos de renderização para inspeção

Oferecer modos independentes e claramente identificados, por exemplo:

- **Normal**: visualização habitual da cena.
- **Unlit**: inspecionar cores/texturas sem contribuição de iluminação, quando o pipeline renderizado permitir.
- **Wireframe**: observar geometria e sobreposição de malhas, se houver suporte confiável na versão do renderer.

Esses modos devem afetar apenas a apresentação do viewport, não os materiais ou assets fonte. Se um modo não for suportado por uma plataforma ou tipo de objeto, informar isso em vez de sugerir que a cena inteira foi alterada.

## Layout recuperável

- Salvar a disposição dos painéis do VORBE entre sessões e oferecer **Reset Layout** para voltar ao padrão.
- Preservar abas abertas, larguras e alturas razoáveis dos painéis, evitando guardar dimensões inválidas para a janela atual.
- Manter um layout padrão simples e não exigir configuração antes do primeiro uso.

## Ordem sugerida

1. Seleção múltipla, ocultar/bloquear e isolar, porque melhoram a inspeção diária.
2. Layout recuperável, com opção de reset e sem configuração obrigatória.
3. Captura de viewport para compartilhar revisões.
4. Modos de renderização somente após confirmar suporte técnico e comportamento por plataforma.
5. Comparação A/B depois que persistência e formato da referência estiverem definidos.

## Limites de escopo

- Não transformar comparação em execução paralela ou debugger do jogo.
- Não editar modelos, materiais ou código através dos modos de visualização.
- Não ocultar estados de erro, diferenças ou limitações de suporte atrás de uma aparência de sucesso.
