# VORBE

![VORBE, viewport Bevy em Rust com MCP](assets/previews/banner.png)

**Seu projeto Bevy em uma janela.** Um visualizador em Rust para explorar projetos Bevy, testar a cena e trabalhar com um agente conectado por MCP.

[![Rust](https://img.shields.io/badge/Rust-edi%C3%A7%C3%A3o%202024-dea584?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Bevy](https://img.shields.io/badge/Bevy-0.20.1-769bff?style=for-the-badge&logo=bevy)](https://bevy.org/)
[![MCP](https://img.shields.io/badge/MCP-stdio-9d5bff?style=for-the-badge)](.docs/mcp.md)
[![Licença MIT](https://img.shields.io/badge/Licen%C3%A7a-MIT-75c9b7?style=for-the-badge)](LICENSE)

[![Stars](https://img.shields.io/github/stars/Geneblis/VORBE?style=flat-square&color=9270ff)](https://github.com/Geneblis/VORBE/stargazers)
[![Forks](https://img.shields.io/github/forks/Geneblis/VORBE?style=flat-square&color=769bff)](https://github.com/Geneblis/VORBE/forks)
[![Issues](https://img.shields.io/github/issues/Geneblis/VORBE?style=flat-square&color=75c9b7)](https://github.com/Geneblis/VORBE/issues)
[![Em desenvolvimento](https://img.shields.io/badge/Status-Em%20desenvolvimento-9270ff?style=flat-square)](.docs/implementation-status.md)

[Visão geral](#visão-geral) · [Começar](#começar) · [Conexão MCP](#conexão-mcp) · [Prévias](#prévias) · [Tecnologias](#tecnologias) · [Atalhos](#atalhos) · [Contribuir](#contribuir)

![Viewport do VORBE com cena 3D, inspetor e explorador em grade](assets/previews/vorbe.jpg)

## Visão geral

O **VORBE — My Very Own Rust Bevy Engine** é um visualizador nativo para inspecionar cenas e fazer ajustes visuais durante o trabalho em projetos Bevy. O editor reúne inspeção, ajustes e testes de prévia para projetos feitos em Rust com Bevy.

| Área | O que dá para fazer |
| --- | --- |
| Viewport | Abrir GLTF/GLB e imagens. Selecionar, mover, girar e escalar entidades. Reproduzir clipes GLTF e ajustar a luz solar da prévia |
| Hierarquia e inspetor | Expandir entidades filhas e componentes vinculados, criar filhos pelo menu de contexto, conferir a visibilidade herdada e inspecionar transformações e materiais |
| Project | Abrir ou criar uma pasta de projeto, importar arquivos e pastas para `assets/`, navegar pelo conteúdo e abrir cenas Bevy, modelos e imagens |
| Agents | Conferir o cliente conectado, sua versão e o resultado da última ferramenta MCP na aba ao lado do Console |
| Mundo e iluminação | Medir as dimensões dos meshes, enquadrar o mundo, configurar luz solar e ambiente e testar uma queda sobre um plano |
| Cenas Bevy | Abrir e salvar mundos serializados pelo Bevy em `.scn` ou `.scn.ron` |
| Layout | Redimensionar e recolher os painéis. A reprodução fica no canto superior direito |

Ao iniciar, escolha **Create project…** ou **Open project…**. O VORBE prepara `assets/` e `scenes/`; **Import…** copia arquivos ou pastas para `assets/` sem substituir itens existentes. Cenas são mundos serializados nativamente pelo Bevy (`.scn` / `.scn.ron`), não código Rust. Tipos de componentes definidos pelo projeto precisam estar registrados e disponíveis no VORBE para serem carregados. A tabela de implementação acompanha os recursos disponíveis e o que ainda falta no explorador e no viewport. [Tabela de implementação](.docs/implementation-status.md)

## Começar

1. Instale a versão estável do Rust pelo rustup, um linker nativo e um driver gráfico compatível com Bevy/wgpu. Consulte os pacotes do seu sistema. [Guia de instalação](.docs/setup.md)
2. Clone o repositório e entre na pasta.

   ```sh
   git clone https://github.com/Geneblis/VORBE.git
   cd VORBE
   ```

3. Compile e inicie o VORBE; na tela inicial, escolha ou crie a pasta do projeto.

   ```sh
   cargo build --locked
   cargo run --locked
   ```

### Dicas de uso

- Escolha a pasta do projeto na tela inicial. Use **Import…** para copiar assets e pastas para `assets/`; as setas do caminho navegam pelas pastas e o ícone de pasta com sinal de adição cria uma pasta.
- Use o botão direito em uma pasta e abra **Folder color**. **Automatic** aplica a cor da categoria pelo nome. Pastas comuns ficam cinza. As escolhas manuais são locais por caminho de pasta.
- Configure `VORBE_EDITOR` com o caminho do seu editor. A associação de arquivos do sistema é usada quando a variável está ausente.
- Abra **Lighting** para ajustar o sol, as sombras e a luz ambiente. Use **World** para medir a cena. O menu **Gravity**, na barra superior, abre o teste de queda. **Import** mantém o alcance da câmera. O ícone de filme abre a seleção e a linha do tempo dos clipes.

No painel **Project**, clique com o botão direito no espaço vazio para criar uma cena Bevy, um arquivo de texto ou uma pasta, ou importar arquivos naquele diretório. O menu de um arquivo permite abrir, duplicar, renomear e copiar o caminho.

Use **Scene Sun** no menu de criação para adicionar uma luz direcional que acompanha a cena. **Prefer scene sun** desliga a luz de estúdio quando encontra um sol no projeto. O painel **World** expõe o alcance da câmera em unidades e o limiar de aviso de tamanho. **Frame world** preserva o alcance escolhido.

## Conexão MCP

No modo MCP, o **cliente inicia o binário** com `--mcp` e usa a entrada e a saída padrão para enviar JSON-RPC. Cada processo atende a uma sessão. O agente pode criar cenas, adicionar primitivas, mover, girar e escalar entidades, ajustar o sol e testar a gravidade. A conversa fica no aplicativo cliente.

Abra **Agents**, ao lado de **Console**, para copiar a configuração, conferir o cliente e ver a última ferramenta executada. [Guia MCP e configuração](.docs/mcp.md)

Uma inspeção retorna uma página compacta de nomes e IDs. Consulte a entidade pelo ID para obter seus detalhes. Por exemplo, envie `{"entity":"ID","scale":[1.5,2,1]}` para `set_transform`. Os demais campos da transformação mantêm seus valores. Use os comandos do **Console** para operações locais, digitando `help`.

![Aba Agents ao lado do Console exibindo o cliente MCP conectado](assets/previews/materials.jpg)

## Prévias

![Menu de criação de arquivos e cenas na biblioteca do VORBE](assets/previews/asset-menu.jpg)

**Iluminação.** Ajuste intensidade em lux, direção, cor e sombras do sol. A luz ambiente e três presets ajudam a revisar a leitura das formas.

![Painel Lighting ajustando o sol e as sombras no viewport](assets/previews/lighting.jpg)

**Gravidade e tamanho do mundo.** Meça o volume dos meshes ou ajuste a dimensão máxima de referência. Eleve a entidade e abra **Gravity** na barra superior. Use **Drop selected** para ver a queda até o plano de teste. **Restore** recupera a posição inicial e **Keep position** mantém o resultado. O teste usa um plano horizontal e as caixas dos meshes.

![Menu Gravity na barra superior e medidas da cena no painel World](assets/previews/gravity.jpg)

## Tecnologias

| Dependência | Papel |
| --- | --- |
| Rust 2024 | Código do aplicativo |
| Bevy 0.20.1 | Cenas, renderer, animação, imagens e ECS |
| bevy_egui 0.43.1 | Interface nativa |
| rfd 0.17 | Seleção de arquivos e pastas |
| serde_json 1 | Protocolo MCP e preferências locais |
| image | Miniaturas locais para imagens PNG e JPEG |

A referência de operação é **8–16 GB de RAM**, com objetivo de reduzir o uso em cenas pequenas. A meta de armazenamento do repositório é **até 20 GB**. `target/`, o toolchain e os assets abertos são medidos separadamente. O tamanho do projeto aberto influencia a memória usada em execução. [Arquitetura](.docs/architecture.md)

## Atalhos

| Ação | Controle |
| --- | --- |
| Salvar a cena ativa | Ctrl+S |
| Salvar com outro nome | Ctrl+Shift+S |
| Desfazer e refazer | Ctrl+Z e Ctrl+Shift+Z |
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

O Renzora Engine serviu de referência para a organização do viewport e do explorador. A captura do explorador inclui texturas da amostra Animated Cube, contribuída por Norbert Nopper ao Khronos Group. [Renzora Engine](https://github.com/renzora/engine)

O VORBE é distribuído sob a licença MIT. Badges do GitHub que consultam dados públicos dependem da visibilidade do repositório. [Licença](LICENSE) · [Contribuidores](https://github.com/Geneblis/VORBE/graphs/contributors)
