# VORBE

**Explore arquivos. Inspecione cenas. Conecte sua IA ao Bevy.**

[![Stars](https://img.shields.io/github/stars/Geneblis/VORBE?style=flat-square&color=9270ff)](https://github.com/Geneblis/VORBE/stargazers)
![Rust](https://img.shields.io/badge/Rust-2024-dea584?style=flat-square&logo=rust)
![Bevy](https://img.shields.io/badge/Bevy-0.20.1-5092ff?style=flat-square)
![MCP](https://img.shields.io/badge/MCP-stdio-9d5bff?style=flat-square)
[![MIT](https://img.shields.io/badge/license-MIT-75c9b7?style=flat-square)](LICENSE)

[Começar](#uso) · [Dependências](#dependências) · [Atalhos](#atalhos) · [MCP](.docs/mcp.md) · [Documentação](.docs/index.md)

---

![Viewport do VORBE com grade de conteúdo e painéis redimensionáveis](assets/previews/vorbe.jpg)

VORBE é um visualizador de cenas Bevy e editor de ajustes visuais em Rust. O usuário inspeciona a cena e uma IA pode consultar e ajustar a mesma sessão por MCP. A identidade visual mantém o gradiente azul e roxo.

## Uso

```sh
cargo run -- --open /caminho/absoluto/modelo.glb
cargo run -- --mcp --open /caminho/absoluto/modelo.glb
```

O modo `--mcp` abre o mesmo editor e recebe JSON-RPC por stdin, com uma mensagem por linha. Respostas usam stdout. O cliente MCP deve iniciar o binário com `--mcp` e ter acesso a uma sessão gráfica.

## Funcionalidades

- Viewports 3D e 2D com seleção, translação, rotação, escala e câmera livre.
- Painéis redimensionáveis e recolhíveis, barra de reprodução com Play, Pause, Stop e Restart, e abas de inspector com ícones e cores próprias.
- Hierarquia à esquerda com nós GLTF reais, expansão, filtro por descendentes, seleção, foco por duplo clique e uma coluna de visibilidade que distingue entidades ocultas das que herdam o estado do pai.
- Inspector à direita com transformação, visibilidade e ajustes de materiais StandardMaterial. Materiais compartilhados afetam todas as entidades que os utilizam.
- Sol da prévia com azimute, elevação, iluminância em lux, cor e sombras opcionais. Distância máxima da câmera configurável.
- Reprodução de clipes GLTF/GLB com seleção, play, pause, retorno ao início, busca temporal, velocidade e repetição. A rotação turntable continua disponível separadamente.
- Explorador Content com grade de ícones, lista, painel de pastas, caminho clicável e busca. Modelos e imagens abrem no viewport por duplo clique, e os demais arquivos abrem no editor externo.
- MCP com inspeção da cena, seleção, translação, visibilidade e ajustes do sol. A barra exibe o cliente conectado, e o botão de conexão mostra sua versão e a última chamada de ferramenta. IDs são strings que preservam a geração da entidade. A inspeção inclui diagnósticos de transformações inválidas e escalas próximas de zero.

Os ajustes de cena, materiais e iluminação pertencem à sessão atual. Arquivos de texto são abertos no editor externo escolhido pelo usuário. Cenas persistentes, undo/redo, edição de grafos de materiais, compilação de shaders, tilemaps e prévia de UI continuam no planejamento.

## Referência e créditos

A organização em hierarquia, viewport, inspector e navegador de conteúdo usa o Renzora Engine como referência. A integração preserva o aplicativo Bevy/egui do VORBE. O Renzora atual usa uma variante própria do Bevy e o toolkit Ember, cuja adoção completa ainda exigiria outra migração.

A fonte Phosphor foi obtida do Renzora Engine, commit `163266c97dd8d28a496da6b76a85745c4ce18432`. Seus arquivos de licença acompanham a fonte em `assets/fonts`. Os ícones usam os mesmos glifos Phosphor do projeto de referência.

- [Renzora Engine](https://github.com/renzora/engine)
- [Phosphor Icons](https://github.com/phosphor-icons/core)

![Modo lista, visibilidade e cliente MCP no VORBE](assets/previews/materials.jpg)

As capturas mostram a cena de teste Animated Cube, doada por Norbert Nopper ao projeto glTF Sample Models do Khronos Group.

## Dependências

| Biblioteca | Versão | Função |
| --- | --- | --- |
| Rust | Edição 2024 | Implementação do aplicativo |
| Bevy | 0.20.1 | ECS, renderer, cenas, animações e assets |
| bevy_egui | 0.43.1 | Interface nativa do editor |
| rfd | 0.17 | Seleção de arquivos e pastas |
| serde_json | 1 | Protocolo MCP JSON-RPC |
| Phosphor | Fonte incorporada | Ícones usados pelo Renzora |

O código do aplicativo usa Rust. A documentação usa Markdown. A fonte dos ícones e as capturas de tela são os assets da interface e da documentação.

## Atalhos

| Ação | Controle |
| --- | --- |
| Voar pela cena | Botão direito + WASD, Q e E |
| Orbitar | Botão do meio + arrastar |
| Pan | Shift + botão do meio |
| Zoom | Scroll |
| Selecionar, mover, girar e escalar | Q, W, E e R |
| Focar seleção | F ou duplo clique na hierarquia |
| Abrir pasta, modelo, imagem ou documento | Duplo clique no explorador |
| Reproduzir animação | Play na barra superior |

## Dicas de trabalho

- Arraste os divisores para ajustar os painéis ou use Window para recolhê-los.
- Abra a pasta do projeto em Folder e navegue pelo explorador inferior. Modelos e imagens abrem no viewport.
- Configure `VORBE_EDITOR` com o caminho do seu editor preferido. Os arquivos restantes abrem nele usando argumentos diretos.
- Use Import para ajustar o sol e o alcance da câmera. Comece com sombras desativadas e ative-as durante a revisão de iluminação.
- Use o ícone de filme no topo para escolher o clipe e ajustar o tempo. O botão de órbita gira a câmera independentemente da animação.
- Mantenha `target/` fora do Git. O Cargo baixa e compila as dependências localmente.

## Requisitos e metas de recursos

A implementação e a comunicação MCP usam Rust. O binário instalado inclui a fonte e dispensa Node.js, Python e navegador. O sistema operacional precisa de drivers gráficos compatíveis com Bevy/wgpu. Compilar requer Rust e um linker nativo. Detalhes em [.docs/setup.md](.docs/setup.md).

A referência de operação é 8–16 GB de RAM, buscando consumo menor em cenas pequenas. O repositório deve permanecer abaixo de 20 GB. Dependências compiladas, toolchain e assets do projeto aberto têm medições próprias. Consumo real depende de modelos, texturas, GPU, sistema e cena. Esses limites precisam de medições do executável com cenas representativas.

Áudio e gamepad foram removidos das features selecionadas. Sombras começam desativadas. Builds de desenvolvimento dispensam símbolos e cache incremental. A distribuição usa otimização por tamanho e remoção de símbolos. O cache de compilação e o toolchain devem ser medidos separadamente da instalação.

## Documentação

- [.docs/index.md](.docs/index.md)
- [.docs/architecture.md](.docs/architecture.md)
- [.docs/mcp.md](.docs/mcp.md)
- [.docs/implementation-status.md](.docs/implementation-status.md)

O badge de stars consulta o GitHub público e depende da visibilidade do repositório. Em um repositório privado, a consulta pública pode ficar indisponível.
