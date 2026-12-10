# VORBE

Versão de desenvolvimento **0.3.0** para Bevy 0.20.1.

![VORBE, viewport Bevy em Rust com MCP](assets/previews/banner.png)

**Seu projeto Bevy em uma janela.** Um visualizador em Rust para explorar projetos Bevy, testar a cena e trabalhar com um agente conectado por MCP.

[![Rust](https://img.shields.io/badge/Rust-edi%C3%A7%C3%A3o%202024-dea584?style=for-the-badge&logo=rust)](https://www.rust-lang.org/)
[![Bevy](https://img.shields.io/badge/Bevy-0.20.1-769bff?style=for-the-badge&logo=bevy)](https://bevy.org/)
[![MCP](https://img.shields.io/badge/MCP-stdio%20%7C%20HTTP%20local-9d5bff?style=for-the-badge)](.docs/mcp.md)
[![Licença MIT](https://img.shields.io/badge/Licen%C3%A7a-MIT-75c9b7?style=for-the-badge)](LICENSE)

[![Stars](https://img.shields.io/github/stars/Geneblis/VORBE?style=flat-square&color=9270ff)](https://github.com/Geneblis/VORBE/stargazers)
[![Forks](https://img.shields.io/github/forks/Geneblis/VORBE?style=flat-square&color=769bff)](https://github.com/Geneblis/VORBE/forks)
[![Issues](https://img.shields.io/github/issues/Geneblis/VORBE?style=flat-square&color=75c9b7)](https://github.com/Geneblis/VORBE/issues)
[![Em desenvolvimento](https://img.shields.io/badge/Status-Em%20desenvolvimento-9270ff?style=flat-square)](.docs/implementation-status.md)

[Visão geral](#visão-geral) · [Começar](#começar) · [Conexão MCP](#conexão-mcp) · [Prévias](#prévias) · [Tecnologias](#tecnologias) · [Atalhos](#atalhos) · [Contribuir](#contribuir)

![VORBE 0.3.0 em execução com abas de cena, hierarquia e inspeção de material](assets/previews/vorbe.jpg)

## Visão geral

O **VORBE** é um visualizador nativo para inspecionar cenas e fazer ajustes visuais durante o trabalho em projetos Bevy. O editor reúne inspeção, ajustes e testes de prévia para projetos feitos em Rust com Bevy.

| Área | O que dá para fazer |
| --- | --- |
| Viewport | Abrir GLTF/GLB e imagens. Selecionar, mover, girar e escalar entidades. Reproduzir clipes GLTF e ajustar a luz solar da prévia |
| Hierarquia e inspetor | Expandir entidades filhas e componentes vinculados, criar filhos pelo menu de contexto, conferir a visibilidade herdada e inspecionar transformações e materiais |
| Project | Abrir ou criar uma pasta de projeto, importar arquivos e pastas no diretório aberto, navegar pelo conteúdo e abrir cenas Bevy, modelos e imagens |
| Agents | Conferir o cliente conectado, sua versão e o resultado da última ferramenta MCP na aba ao lado do Console |
| Mundo e iluminação | Medir as dimensões dos meshes, enquadrar o mundo, configurar luz solar e ambiente e testar uma queda sobre um plano |
| Cenas Bevy | Abrir e salvar mundos serializados pelo Bevy em `.scn` ou `.scn.ron` |
| Layout | Redimensionar e recolher os painéis. **Play game** e **Animation preview** ficam no canto superior direito |

Ao iniciar, escolha **Create project…** ou **Open project…**. A pasta `assets/` é opcional. **Import…** copia arquivos ou pastas para o diretório aberto no explorador e preserva itens existentes. O editor exibe a versão definida no `Cargo.toml`. Cenas são mundos serializados nativamente pelo Bevy (`.scn` / `.scn.ron`), não código Rust. Tipos de componentes definidos pelo projeto precisam estar registrados e disponíveis no VORBE para serem carregados. A tabela de implementação acompanha os recursos disponíveis e o que ainda falta no explorador e no viewport. [Tabela de implementação](.docs/implementation-status.md) · [Evolução visual e funcional](.docs/editor-roadmap.md)

## Começar

1. Instale a versão estável do Rust pelo rustup, um linker nativo e um driver gráfico compatível com Bevy/wgpu. Consulte os pacotes do seu sistema. [Guia de instalação](.docs/setup.md)
2. Clone o repositório e entre na pasta.

   ```sh
   git clone --branch dev https://github.com/Geneblis/VORBE.git
   cd VORBE
   ```

3. Compile e inicie o VORBE. Na tela inicial, escolha ou crie a pasta do projeto.

   ```sh
   cargo run --locked
   ```

### Desenvolvimento

Faça as verificações na raiz do repositório. O Rust estável e os componentes `rustfmt` e `clippy` devem estar instalados.

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Abra uma cena diretamente com `cargo run --locked -- --project CAMINHO_DO_PROJETO --open CAMINHO_DA_CENA`. Ao editar a UI, confira no desktop a cena, a hierarquia e o Console. A atualização de versão mantém `Cargo.toml` e `Cargo.lock` sincronizados.

Para verificar também o transporte MCP local por HTTP, execute `cargo clippy --locked --features mcp-http --all-targets -- -D warnings`.

### Dicas de uso

- Arraste os divisores para redimensionar os painéis. O VORBE restaura as dimensões e a visibilidade dos painéis ao reabrir o projeto. Arraste uma entidade editável sobre outra na hierarquia para mudar o pai preservando a pose no mundo. Use Ctrl+Z para desfazer.
- Use **Multi** ou **Ctrl+clique** na hierarquia para selecionar várias entidades. Os gizmos aplicam a transformação ao grupo. O inspetor edita a entidade ativa. **View → Snap gizmos** ativa passos de 0,5 unidade, 15 graus e 0,1 de escala.
- Em **Animation preview**, arraste a linha do tempo para inspecionar a pose sem disparar eventos intermediários. É possível reproduzir em reverso e avançar ou recuar em passos de 1/30 s.
- Após abrir ou salvar uma cena RON, use suas abas para alternar entre documentos na sessão. O VORBE pede que você salve suas edições antes de trocar pela aba. As primitivas gravam a cor, a emissão, a metalicidade e a rugosidade na cena.
- Use **Preview text** no menu de contexto para ler scripts, shaders e outros arquivos UTF-8. Importe arquivos com **Import…** ou arrastando-os para o painel **Content**.
- Escolha a pasta do projeto na tela inicial. Use **Import…** para copiar arquivos ou pastas para o diretório aberto no explorador. As setas do caminho navegam pelas pastas e o ícone de pasta com sinal de adição cria uma pasta.
- Use o botão direito em uma pasta e abra **Folder color**. **Automatic** aplica a cor da categoria pelo nome. Pastas comuns ficam cinza. As escolhas manuais são locais por caminho de pasta.
- Configure `VORBE_EDITOR` com o caminho do seu editor. A associação de arquivos do sistema é usada quando a variável está ausente.
- Abra **Resources** para expandir **Lighting**, **World rendering** ou **Gravity preview**. O ícone de filme abre a reprodução e a linha do tempo dos clipes.

No painel **Project**, clique com o botão direito no espaço vazio para criar uma cena Bevy, um arquivo de texto ou uma pasta, ou importar arquivos naquele diretório. O menu de um arquivo permite abrir, duplicar, renomear e copiar o caminho.

Use **Add scene sun** em **Resources** ou **Scene Sun** no menu de criação para adicionar uma luz direcional que acompanha a cena. Os gizmos de transformação ficam visíveis sobre a geometria do objeto selecionado. **Prefer scene sun** desliga a luz de estúdio quando encontra um sol no projeto. **World rendering** expõe o alcance da câmera em unidades e o limiar de aviso de tamanho. **Frame world** preserva o alcance escolhido.

### Testar o jogo Bevy

Clique em **Play game** e informe o caminho absoluto ou relativo do executável já compilado do seu jogo Bevy. **Browse…** abre o seletor de arquivos quando disponível. O VORBE abre o jogo em um processo separado, com a pasta do projeto como diretório de trabalho. O executável escolhido fica salvo nas preferências locais por projeto. O jogo pode ler `VORBE_SCENE_PATH` para abrir a cena salva selecionada no editor. Ao fechar o jogo ou usar **Stop game**, o **Console** mostra o código de saída e reúne a saída padrão, os erros do jogo e os avisos e erros do editor. Em imagens, o ícone de filme também abre **Spritesheet preview**, com colunas, linhas, índice da célula, FPS e loop.

## Conexão MCP

No modo MCP, o **cliente inicia o binário** com `--mcp` e usa a entrada e a saída padrão para enviar JSON-RPC. Cada processo atende a uma sessão. O agente pode criar cenas, adicionar primitivas, mover, girar e escalar entidades, ajustar o sol e testar a gravidade. A conversa fica no aplicativo cliente. A aba **Agents** pode ativar **Read-only MCP** para liberar inspeções e bloquear edições do agente.

Abra **Agents**, ao lado de **Console**, para copiar a configuração, conferir o cliente e ver a última ferramenta executada. [Guia MCP e configuração](.docs/mcp.md)

O transporte HTTP é opcional. A feature `mcp-http` habilita um servidor autenticado em `127.0.0.1`, vinculado ao projeto da inicialização. [Configurar MCP por HTTP](.docs/mcp.md#transporte-http-opcional)

Uma inspeção retorna uma página compacta de nomes e IDs. Consulte a entidade pelo ID para obter seus detalhes. Por exemplo, envie `{"entity":"ID","scale":[1.5,2,1]}` para `set_transform`. Os demais campos da transformação mantêm seus valores. Use os comandos do **Console** para operações locais, digitando `help`.

## Prévias

![Controles da prévia de spritesheet no VORBE 0.3.0](assets/previews/animation.jpg)

**Iluminação.** Em **Resources → Lighting**, edite as luzes da cena e ajuste separadamente o sol de estúdio. A prévia tem controles de direção, cor, intensidade, sombras e três presets.

**Gravidade e tamanho do mundo.** Meça o volume dos meshes ou ajuste a dimensão máxima de referência. Eleve a entidade e abra **Resources → Gravity preview**. Use **Drop selected** para ver a queda até o plano de teste. **Restore** recupera a posição inicial e **Keep position** mantém o resultado. O teste usa um plano horizontal e as caixas dos meshes.

## Tecnologias

| Dependência | Papel |
| --- | --- |
| Rust 2024 | Código do aplicativo |
| Bevy 0.20.1 | Cenas, renderer, animação, imagens e ECS |
| bevy_egui 0.43.1 | Interface nativa |
| rfd 0.17 | Seleção de arquivos e pastas |
| serde_json 1 | Protocolo MCP e preferências locais |
| rmcp 3.13, Axum e Tokio | Transporte MCP HTTP opcional |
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
