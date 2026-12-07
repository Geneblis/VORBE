# Compilação e execução

Instale Rust estável com suporte à edição 2024 e o linker da plataforma. No Windows, use Visual Studio Build Tools com C++. Em Linux, são necessários um compilador C, pkg-config e bibliotecas de desenvolvimento para a janela e os diálogos nativos usados pelo Bevy e rfd. Drivers Vulkan ou outra API suportada por wgpu são necessários em execução.

```sh
cargo check --all-targets
cargo test
cargo run -- --open /caminho/cena.glb
cargo build --release -j 2
```

O executável fica em `target/release/vorbe`, com extensão `.exe` no Windows. A fonte Phosphor é incorporada. Distribua também a licença do VORBE e as licenças em `assets/fonts`.

## Orçamento de memória e disco

O perfil dev usa debug zero, incremental desativado e otimização de dependências em nível 2. O perfil release usa otimização por tamanho, LTO thin, uma unidade de geração de código e remoção de símbolos. Limite jobs em máquinas com pouca memória.

A meta de 8–16 GB de RAM refere-se ao processo editor com uma cena que caiba nesse orçamento. Instalação deve buscar até 20 GB para o repositório. Toolchain, cache Cargo e artefatos de compilação têm custos próprios e podem exceder esse orçamento durante o desenvolvimento.

Para medir o consumo em Linux, use um executável release com uma cena representativa e registre RSS máximo, tempo de carregamento, FPS e disco instalado. Meça cenas pequenas, texturas grandes e GLTF animados. Registre também driver, GPU e resolução. Uma compilação aprovada confirma compatibilidade de código, enquanto o orçamento depende dessas medições de execução.

Os presets de qualidade, carregamento sob demanda de texturas e descarte por orçamento ainda estão pendentes. Sombras começam desativadas e o alcance da câmera começa em 500 unidades.
