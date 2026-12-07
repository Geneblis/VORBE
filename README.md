# VORBE

**Seu projeto Bevy em uma janela.** Abra cenas, explore assets e acompanhe o cliente MCP conectado ao viewport.

[![Rust](https://img.shields.io/badge/Rust-edi%C3%A7%C3%A3o%202024-dea584?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Bevy](https://img.shields.io/badge/Bevy-0.20.1-769bff?style=for-the-badge&logo=bevy)](https://bevy.org/)
[![MCP](https://img.shields.io/badge/MCP-stdio-9d5bff?style=for-the-badge)](.docs/mcp.md)
[![Licença MIT](https://img.shields.io/badge/Licen%C3%A7a-MIT-75c9b7?style=for-the-badge)](LICENSE)

[![Stars](https://img.shields.io/github/stars/Geneblis/VORBE?style=flat-square&color=9270ff)](https://github.com/Geneblis/VORBE/stargazers)
[![Forks](https://img.shields.io/github/forks/Geneblis/VORBE?style=flat-square&color=769bff)](https://github.com/Geneblis/VORBE/forks)
[![Issues](https://img.shields.io/github/issues/Geneblis/VORBE?style=flat-square&color=75c9b7)](https://github.com/Geneblis/VORBE/issues)
[![Em desenvolvimento](https://img.shields.io/badge/Status-Em%20desenvolvimento-9270ff?style=flat-square)](.docs/implementation-status.md)

[Visão geral](#visão-geral) · [Começar](#começar) · [Conexão MCP](#conexão-mcp) · [Tecnologias](#tecnologias) · [Atalhos](#atalhos) · [Contribuir](#contribuir)

![Viewport do VORBE com cena 3D, inspetor e explorador em grade](assets/previews/vorbe.jpg)

## Visão geral

O **VORBE — My Very Own Rust Bevy Engine** é um visualizador nativo para inspecionar cenas e fazer ajustes visuais durante o trabalho em projetos Bevy. O código do aplicativo é Rust e a documentação é em português.

| Área | O que dá para fazer |
| --- | --- |
| Viewport | Abrir GLTF/GLB e imagens. Selecionar, mover, girar e escalar entidades. Reproduzir clipes GLTF e ajustar a luz solar da prévia |
| Hierarquia e inspetor | Filtrar nós, conferir a visibilidade herdada, inspecionar transformações e ajustar materiais StandardMaterial |
| Content | Navegar por pastas, alternar grade e lista, buscar arquivos, criar pastas e personalizar suas cores. O duplo clique abre modelos e imagens no viewport e encaminha os demais ao editor externo |
| Agents | Conferir o cliente conectado, sua versão e o resultado da última ferramenta MCP na aba ao lado do Console |
| Layout | Redimensionar e recolher os painéis. A reprodução fica no canto superior direito |

Os ajustes de cena, materiais e iluminação pertencem à sessão atual. A tabela de implementação acompanha os recursos disponíveis e o que ainda falta no explorador e no viewport. [Tabela de implementação](.docs/implementation-status.md)

## Começar

1. Instale a versão estável do Rust pelo rustup, um linker nativo e um driver gráfico compatível com Bevy/wgpu. Consulte os pacotes do seu sistema. [Guia de instalação](.docs/setup.md)
2. Clone o repositório e entre na pasta.

   ```sh
   git clone https://github.com/Geneblis/VORBE.git
   cd VORBE
   ```

3. Compile e abra um modelo.

   ```sh
   cargo build --locked
   cargo run --locked -- --open /caminho/absoluto/modelo.glb
   ```

### Dicas de uso

- Abra a pasta do projeto em **Folder…**. Use as setas do caminho para subir, a busca para filtrar e o ícone de pasta com sinal de adição para criar uma pasta.
- Use o botão direito em uma pasta e abra **Folder color**. **Automatic** aplica a cor da categoria pelo nome. Pastas comuns ficam cinza. As escolhas manuais são locais por caminho de pasta.
- Configure `VORBE_EDITOR` com o caminho do seu editor. A associação de arquivos do sistema é usada quando a variável está ausente.
- Em **Import**, ajuste a luz solar, as sombras e o alcance da câmera. O ícone de filme abre a seleção e a linha do tempo dos clipes.

## Conexão MCP

No modo MCP, o **cliente inicia o binário** com `--mcp` e usa a entrada e a saída padrão para enviar JSON-RPC. Cada processo atende a uma sessão. O VORBE exibe a cena e executa as ferramentas de inspeção e ajuste. A conversa fica no aplicativo cliente.

Abra **Agents**, ao lado de **Console**, para copiar a configuração, conferir o cliente e ver a última ferramenta executada. [Guia MCP e configuração](.docs/mcp.md)

![Aba Agents ao lado do Console exibindo o cliente MCP conectado](assets/previews/materials.jpg)

## Tecnologias

| Dependência | Papel |
| --- | --- |
| Rust 2024 | Código do aplicativo |
| Bevy 0.20.1 | Cenas, renderer, animação, imagens e ECS |
| bevy_egui 0.43.1 | Interface nativa |
| rfd 0.17 | Seleção de arquivos e pastas |
| serde_json 1 | Protocolo MCP e preferências locais |
| Phosphor | Fonte de ícones incorporada |

A referência de operação é **8–16 GB de RAM**, com objetivo de reduzir o uso em cenas pequenas. A meta de armazenamento do repositório é **até 20 GB**. `target/`, o toolchain e os assets abertos são medidos separadamente. O tamanho do projeto aberto influencia a memória usada em execução. [Arquitetura](.docs/architecture.md)

## Atalhos

| Ação | Controle |
| --- | --- |
| Voar pela cena | Botão direito + WASD, Q e E |
| Orbitar | Botão do meio + arrastar |
| Deslocar a câmera | Shift + botão do meio |
| Zoom | Scroll |
| Selecionar, mover, girar e escalar | Q, W, E e R |
| Focar a seleção | F ou duplo clique na hierarquia |
| Abrir o item selecionado no explorador | Enter ou duplo clique |

[Guia da interface](.docs/topics/interface.md) · [Índice da documentação](.docs/index.md)

## Estrutura do projeto

| Caminho | Conteúdo |
| --- | --- |
| `src/` | Aplicativo Rust, viewport, explorador e ponte MCP |
| `assets/` | Fonte Phosphor e capturas do projeto |
| `.docs/` | Guias, arquitetura e tabela de implementação |

## Contribuir

Para propor mudanças, abra uma issue ou um pull request. Num relato de erro, inclua o sistema operacional, a versão do Rust, os passos para reproduzir e o que apareceu no Console. Execute `cargo fmt --check` e `cargo test --locked` antes de enviar. [Issues do VORBE](https://github.com/Geneblis/VORBE/issues)

## Créditos e licença

A organização do viewport e a iconografia usam o Renzora Engine como referência. A fonte Phosphor veio do commit `163266c97dd8d28a496da6b76a85745c4ce18432` do Renzora e acompanha suas licenças em `assets/fonts`. As capturas usam a cena Animated Cube, contribuída por Norbert Nopper ao Khronos Group. [Renzora Engine](https://github.com/renzora/engine) · [Phosphor Icons](https://github.com/phosphor-icons/core)

O VORBE é distribuído sob a licença MIT. Badges do GitHub que consultam dados públicos dependem da visibilidade do repositório. [Licença](LICENSE) · [Contribuidores](https://github.com/Geneblis/VORBE/graphs/contributors)
