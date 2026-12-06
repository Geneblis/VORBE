# Navegador de assets do projeto

Evoluir a aba `Project` para facilitar localizar e identificar assets, sem assumir responsabilidades de importação, autoria ou gestão de dependências próprias de um editor completo.

## Proposta de interface

- Mostrar pastas com ícones e hierarquia navegável; indicar o caminho da pasta atual e permitir voltar à raiz.
- Oferecer visualizações alternáveis:
  - **Ícones/grade**, com tamanho das miniaturas ajustável por controle de zoom.
  - **Lista**, para priorizar nome, tipo e caminho em pastas densas.
  - **Pré-visualização**, em painel lateral ou inferior, para o item selecionado quando o formato suportar.
- Permitir reorganizar a área de navegação e conteúdo em uma composição vertical ou horizontal, sem perder a seleção ao alternar o layout.
- Diferenciar tipos por ícones simples e consistentes. Usar miniaturas reais apenas para formatos e conteúdos que o visualizador já consiga carregar com segurança.
- Adicionar filtro textual e, se isso continuar simples, filtros por tipo e pasta; manter `Refresh` e a abertura rápida de assets existentes.

## Limites de escopo

- A lista deve refletir os arquivos existentes no projeto, não se tornar um gerenciador de importação, pacotes, versões ou dependências.
- Não editar assets nem fornecer ferramentas de criação de materiais, scripts ou modelos.
- Tornar explícito quais formatos podem ser pré-visualizados e apresentar uma indicação compreensível para os demais.
- A navegação recursiva, caso seja adicionada, deve evitar diretórios gerados e lidar com erros de leitura sem travar a interface.

## Sequência incremental

1. Melhorar identificação de pastas e tipos e permitir alternar entre grade e lista.
2. Adicionar controle de tamanho dos ícones e pré-visualização somente para os formatos já suportados.
3. Avaliar painel redimensionável e filtros a partir do uso real, evitando complexidade de layout prematura.

## Critérios de aceitação sugeridos

- Alternar modo de exibição e zoom não altera os caminhos nem abre outro asset por engano.
- Pastas e tipos são distinguíveis sem depender exclusivamente da cor.
- A pré-visualização indica estados de carregamento/erro e não bloqueia a interação com o painel.
- A interface continua responsiva em pastas com muitos itens e deixa claro o escopo de varredura.
