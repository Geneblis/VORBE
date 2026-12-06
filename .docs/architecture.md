# Arquitetura

O VORBE é estruturado em módulos profundos com fronteiras claras: cada módulo concentra um domínio completo atrás de uma interface enxuta, evitando acoplamento direto entre matemática de câmera, estado da cena e widgets de interface.

## Visão Geral dos Módulos

```mermaid
flowchart TD
    main["main.rs (Bootstrap & ECS Schedule)"] --> camera["camera.rs (CameraRig & Ray-AABB)"]
    main --> scene["scene.rs (ViewerState, Entidades & Gizmos)"]
    main --> ui["ui.rs (Shell bevy_egui & Pointer State)"]
    ui --> camera
    ui --> scene
    scene --> camera
```

### `main` — Inicialização e Agendamento

Responsável apenas por configurar o `App` do Bevy, definir recursos iniciais (`ClearColor`, `GlobalAmbientLight`, `EguiGlobalSettings`, `ViewerState`), criar as câmeras `EditorCamera3d`, `EditorCamera2d` e o contexto primário do `egui`, além de registrar os sistemas de `Update` e `EguiPrimaryContextPass`.[^1]

### `camera` — Rig de Câmera e Picking Geométrico

Encapsula toda a matemática espacial 3D e 2D em `CameraRig`, incluindo rotação `freelook_rotate` (que preserva a posição do olho da câmera durante o voo), movimento no referencial da câmera (`freelook_move`), órbita, pan, zoom, presets (`Perspective`, `Top`, `Front`, `Right`), rotação automática turntable e interseção raio-AABB (`ray_aabb_hit`) pelo método dos slabs.[^2]

### `scene` — Estado Global, Entidades e Sistemas de Cena

Centraliza `ViewerState`, enumerações de ferramentas e abas, descoberta de assets em disco (`scan_directory`), manipulação de transformações (`apply_tool_drag`), criação/exclusão de primitivas (`spawn_primitive`, `delete_selected`), controle de teclado (`viewport_keyboard_controls`) e renderização dos gizmos (`draw_viewport_gizmos`).[^3]

### `ui` — Shell do Editor e Entrada de Ponteiro

Agrupa os recursos e queries do Bevy via `SystemParam` (`EditorWorld` e `EditorQueries`), evitando conflitos de empréstimo mutável em tempo de execução, e divide a interface em painéis dedicados: barra superior, barra de status, painel inferior, painel direito, toolbar lateral, viewport central e modal de ajuda.[^4]

## Referências

[^1]: Configuração do `App` e sistemas iniciais em `src/main.rs` (linhas 1–96).
[^2]: Implementação de `CameraRig`, `ray_aabb_hit` e testes unitários em `src/camera.rs` (linhas 1–263).
[^3]: `ViewerState`, sistemas de teclado/gizmo e testes unitários em `src/scene.rs` (linhas 1–509).
[^4]: `EditorWorld`, `EditorQueries` e `editor_ui` em `src/ui.rs` (linhas 1–103).
