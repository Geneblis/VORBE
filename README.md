# VORBE

**VORBE** (*My Very Own Rust Bevy Engine*) é um visualizador de cenas e editor de viewport construído em **Rust**, **Bevy 0.20.1** e **bevy_egui 0.43.1**.

## Recursos Principais

- **Carregamento de assets 3D e 2D**: cenas `.gltf` / `.glb` no viewport 3D e imagens `.png` / `.jpg` / `.jpeg` no viewport 2D.
- **Navegação estilo Godot**: modo Freelook (`RMB + WASD/Q/E`), Orbit (`MMB`), Pan (`Shift + MMB`), Zoom (`Scroll` ou `Ctrl + MMB`) e controle de velocidade no voo.
- **Seleção e Transformação 3D**: seleção por clique (raycast AABB), gizmos visuais de `Select`, `Move`, `Rotate` e `Scale`, com trava de eixo opcional (`X`, `Y` ou `Z`).
- **Criação de Entidades**: menu `＋ Add Entity` para instanciar `Cube`, `Sphere`, `Plane`, `Point Light` e `Empty` diretamente na cena.
- **Editor completo**:
  - **Barra superior**: menus `File`, `Edit`, `View`, `Debug`, `Project`, `Help` e botões funcionais de `Play` (`▶`) e `Pause` (`Ⅱ`) em modo turntable.
  - **Painel direito**: abas `Scene Tree` (com filtro em tempo real), `Import` (configurações de câmera, escala e iluminação), `Components` (Transform em graus, Visibility e ações), `Resources` (`ClearColor`, `GlobalAmbientLight`, `CameraRig`) e `Systems` (FPS, frame time e contadores).
  - **Painel inferior**: abas `Project` (varredura de pasta e carregamento em 1 clique), `Assets` (entidades ativas) e `Console` (logs do editor).

## Controles e Atalhos

### Viewport 3D (estilo Godot)

| Entrada | Ação |
| --- | --- |
| `RMB + Arrastar` | Freelook (olhar ao redor mantendo a posição da câmera) |
| `RMB + W / A / S / D` | Voar para frente, esquerda, trás, direita |
| `RMB + E / Q` | Subir / descer durante o voo |
| `RMB + Shift / Alt` | Acelerar (`2.5x`) / desacelerar (`0.3x`) o voo |
| `RMB + Scroll` | Ajustar velocidade base de voo |
| `MMB + Arrastar` | Orbitar em volta do alvo |
| `Shift + MMB` | Pan (mover no plano da câmera) |
| `Ctrl + MMB` ou `Scroll` | Zoom |
| `LMB Clique` | Selecionar entidade via raycast |
| `LMB Arrastar` | Aplicar ferramenta ativa (`Move` / `Rotate` / `Scale`) |
| `X` / `Y` / `Z` (durante arrasto) | Travar transformação no eixo escolhido |

### Ferramentas e Ações

| Tecla | Ação |
| --- | --- |
| `Q` / `W` / `E` / `R` | Alternar entre `Select`, `Move`, `Rotate` e `Scale` |
| `F` | Focar câmera na entidade selecionada (ou resetar visão 2D) |
| `G` | Mostrar / ocultar grid |
| `Espaço` | Play / Pause da rotação turntable (3D) |
| `Delete` / `Backspace` | Excluir entidade selecionada |

### Viewport 2D

- `MMB` / `RMB + Arrastar` ou `WASD` / `Setas`: mover câmera (pan).
- `Scroll`: zoom.
- `F`: resetar zoom e posição.

## Arquitetura

- `src/main.rs`: inicialização do `App` Bevy, plugins e registro dos sistemas.
- `src/camera.rs`: matemática da câmera 3D/2D (`CameraRig`), presets (`Perspective`, `Top`, `Front`, `Right`) e interseção raio-AABB (`ray_aabb_hit`).
- `src/scene.rs`: estado global (`ViewerState`), varredura de assets, spawn/remoção de entidades, manipulação de transformações, atalhos de teclado e renderização de gizmos.
- `src/ui.rs`: interface `bevy_egui`, máquina de estados de ponteiro do viewport e janela de ajuda.

## Como Executar e Testar

```powershell
cargo run
cargo test
cargo check --all-targets
```

> **Dica sobre o tamanho da pasta `target/`**: em modo debug, o Bevy gera arquivos de símbolos (`.pdb`) e cache incremental grandes (~8–10 GB). Para reduzir para ~2 GB, defina `debug = 0` em `[profile.dev.package."*"]` e `incremental = false` em `[profile.dev]` no `Cargo.toml`, ou use `cargo sweep` periodicamente.

## Documentação Offline

A documentação completa de alto nível fica em `.docs/`. Para abrir no navegador, abra o arquivo `.docs/index.html` diretamente.

Para reconstruir o HTML após editar os arquivos Markdown em `.docs/`:

```powershell
python <path-to-offline-docs>/scripts/build.py --docs .docs --title "VORBE Documentation"
```
