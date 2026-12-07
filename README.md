# VORBE

VORBE é um visualizador de cenas Bevy e editor de ajustes visuais em Rust. O usuário inspeciona a cena e uma IA pode consultar e ajustar a mesma sessão por MCP. A identidade visual mantém o gradiente azul e roxo.

## Uso

```sh
cargo run -- --open /caminho/absoluto/modelo.glb
cargo run -- --mcp --open /caminho/absoluto/modelo.glb
```

O modo `--mcp` abre o mesmo editor e recebe JSON-RPC por stdin, com uma mensagem por linha. Respostas usam stdout. O cliente MCP deve iniciar o binário com `--mcp` e ter acesso a uma sessão gráfica.

## Funcionalidades

- Viewports 3D e 2D com seleção, translação, rotação, escala e câmera livre.
- Hierarquia à esquerda com nós GLTF reais, expansão, filtro por descendentes, seleção, foco por duplo clique e visibilidade local por entidade.
- Inspector à direita com transformação, visibilidade e ajustes de materiais StandardMaterial. Materiais compartilhados afetam todas as entidades que os utilizam.
- Sol da prévia com azimute, elevação, iluminância em lux, cor e sombras opcionais. Distância máxima da câmera configurável.
- Reprodução de clipes GLTF/GLB com seleção, play, pause, retorno ao início, busca temporal, velocidade e repetição. A rotação turntable continua disponível separadamente.
- Project browser com abertura por duplo clique de modelos, imagens e arquivos de texto suportados. Arquivos de texto têm abas e salvamento explícito com detecção de alterações externas.
- MCP com inspeção da cena, seleção, translação, visibilidade e ajustes do sol. IDs são strings que preservam a geração da entidade. A inspeção inclui diagnósticos de transformações inválidas e escalas próximas de zero.

Os ajustes de cena, materiais e iluminação pertencem à sessão atual. O editor de texto grava o arquivo apenas ao clicar em Save. Cenas persistentes, undo/redo, edição de grafos de materiais, compilação de shaders, tilemaps e prévia de UI continuam no planejamento.

## Referência e créditos

A organização em hierarquia, viewport, inspector e navegador de conteúdo usa o Renzora Engine como referência. A integração preserva o aplicativo Bevy/egui do VORBE. O Renzora atual usa uma variante própria do Bevy e o toolkit Ember, cuja adoção completa ainda exigiria outra migração.

A fonte Phosphor foi obtida do Renzora Engine, commit `163266c97dd8d28a496da6b76a85745c4ce18432`. Seus arquivos de licença acompanham a fonte em `assets/fonts`. Os ícones usam os mesmos glifos Phosphor do projeto de referência.

- [Renzora Engine](https://github.com/renzora/engine)
- [Phosphor Icons](https://github.com/phosphor-icons/core)

## Requisitos e metas de recursos

A implementação e a comunicação MCP usam Rust. O binário instalado inclui a fonte e dispensa Node.js, Python e navegador. O sistema operacional precisa de drivers gráficos compatíveis com Bevy/wgpu. Compilar requer Rust e um linker nativo. Detalhes em [.docs/setup.md](.docs/setup.md).

A meta de operação é até 4 GB de RAM para cenas compatíveis com esse orçamento. A meta de instalação é 2–5 GB, com teto de 20 GB. Consumo real depende de modelos, texturas, GPU, sistema e cena. Esses limites precisam de medições do executável com cenas representativas.

Áudio e gamepad foram removidos das features selecionadas. Sombras começam desativadas. Builds de desenvolvimento dispensam símbolos e cache incremental. A distribuição usa otimização por tamanho e remoção de símbolos. O cache de compilação e o toolchain devem ser medidos separadamente da instalação.

## Documentação

- [.docs/index.md](.docs/index.md)
- [.docs/architecture.md](.docs/architecture.md)
- [.docs/mcp.md](.docs/mcp.md)
- [.futureplans/status.md](.futureplans/status.md)
