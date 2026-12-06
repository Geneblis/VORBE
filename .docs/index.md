# VORBE — Documentação

Documentação de alto nível do **VORBE** (*My Very Own Rust Bevy Engine*), um visualizador de cenas e editor de viewport construído com Rust, Bevy e `bevy_egui`.

## Visão Geral

O VORBE combina um viewport interativo em Bevy (3D e 2D) com uma interface de editor inspirada em engines modernas, oferecendo navegação estilo Godot, seleção por raycast, gizmos de transformação, criação de entidades primitivas, navegador de projeto e inspetor de componentes e recursos em tempo real.[^1]

## Guias e Tópicos

- [Configuração e Build](setup.md): requisitos, comandos de execução e testes, otimização do tamanho da pasta `target/` e geração desta documentação offline.
- [Arquitetura](architecture.md): organização em módulos profundos, fronteiras de responsabilidade, fluxo de sistemas no Bevy ECS e diagrama de dependências.
- [Controles e Navegação](topics/controls.md): navegação estilo Godot em 3D e 2D, seleção por raycast, gizmos com trava de eixo e tabela completa de atalhos.
- [Interface do Editor](topics/interface.md): descrição de todos os menus, barras, abas do painel direito, navegador inferior, toolbar lateral e janela de ajuda.
- [Cenas, Assets e Limitações](topics/scene-and-assets.md): formatos suportados, carregamento de caminhos externos, varredura de pastas, ciclo de vida de entidades e limitações conhecidas.

## Início Rápido

```powershell
cargo run
```

Abra uma cena `.gltf`/`.glb` ou imagem `.png`/`.jpg` pelo menu **File**, pelo painel **Project**, ou clique em **Spawn Cube** diretamente no viewport vazio para iniciar uma cena 3D.[^2]

## Referências

[^1]: Ponto de entrada e configuração de plugins em `src/main.rs` (linhas 1–94).
[^2]: Interface inicial e estado vazio do viewport em `src/ui.rs` (linhas 480–528).
