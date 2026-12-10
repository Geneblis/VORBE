# Plano de Ação: Evolução para Viewport Visual Bevy com MCP Nativo

Este documento descreve um plano sequencial em **5 fases** para transformar um projeto Bevy existente em um **viewport visual completo com cobertura ECS e suporte nativo a MCP** — mantendo o foco estrito em visualização, edição de cenas/materiais e testes, sem assumir o papel de IDE ou compilador.

> **Princípio Arquitetural Central:** Separe as crates e construa a camada de comandos reversíveis (`UndoHistory`) antes de implementar ferramentas de edição, inspetores avançados ou o servidor MCP. Isso evita reescritas estruturais no meio do projeto.

---

## Fase 0: Auditoria e Reorganização do Workspace

**Objetivo:** Isolar o código do editor do código do jogo e criar fronteiras limpas contra quebras de API frequentes do Bevy.

- [ ] **Separar o projeto em 3 crates (Topologia Híbrida):**
  - `viewport_core`: lógica do editor, painéis, documento de cena, Undo/Redo e servidor MCP.
  - `viewport_runtime`: crate leve adicionada ao jogo do usuário (carregador de cenas + ponte `bevy_remote`), preservando o `cargo run` tradicional.
  - `viewport_standalone`: executável fino que hospeda o `viewport_core` para conectar em jogos externos via BRP/IPC.
- [ ] **Fixar a base no Bevy 0.20.1 e criar adaptadores internos:** encapsular chamadas sensíveis (picking, câmera, serialização e shaders) atrás de funções/traits próprias para isolar futuras atualizações de versão.
- [ ] **Definir e travar a stack de UI:**
  - *Opção A (Velocidade):* Manter `bevy_egui` + `egui_dock`, garantindo bloqueio de foco do mouse entre UI e viewport.
  - *Opção B (Nativo ECS):* Migrar para **Bevy UI + `bevy_feathers` + `ViewportNode`** caso a UI ainda seja embrionária.
- [ ] **Documentar o fora de escopo desde o dia 1:** descartar plugins dinâmicos via DLL no Windows (teto de 65.535 símbolos da tabela PE), Shader Graph visual por nós e *light baking* próprio.

**Critério de pronto:** O workspace compila limpo, a cena atual abre dentro do shell do editor e nenhum código exclusivo do editor vaza para `viewport_runtime`.

---

## Fase 1: Camada de Comandos (Undo/Redo), Viewport 2D/3D e Cobertura ECS

**Objetivo:** Criar a espinha dorsal de edição segura e inspecionar/manipular qualquer entidade ou recurso do ECS.

> **Regra inegociável:** Nenhuma ferramenta (gizmo, inspetor ou MCP) altera o `World` diretamente — toda mutação passa pela fila de comandos reversíveis.

### 1.1 Sistema de `UndoHistory` Transacional
- [ ] Criar comandos explícitos e reversíveis (mover entidade, editar campo refletido, criar/apagar entidade) com rótulos legíveis (ex.: *"Desfazer Mover 3 Entidades"*).
- [ ] Implementar **coalescing** para agrupar arrastos contínuos (sliders e gizmos) em uma única transação ao soltar o mouse.
- [ ] Implementar **contexto modal** para que `Ctrl+Z` em campos de texto não desfaça alterações na cena.
- [ ] Adotar **IDs estáveis de editor** para remapear referências corretamente quando uma entidade apagada for restaurada.

### 1.2 Viewport Unificado 2D e 3D
- [ ] Renderizar a cena em textura (`RenderTarget::Image` + `ViewportNode` ou sub-viewport sincronizado em `PostUpdate`) para habilitar múltiplos viewports (Cena, Game View, Preview de Material).
- [ ] Integrar `PanOrbitCamera` nativa do Bevy 0.20 para 3D (perspectiva e ortográfica) e `Camera2d` com grade e *pixel-grid snapping* para 2D.
- [ ] Permitir alternância 2D/3D trocando apenas câmera, grade e backend de picking, sem recarregar a cena.

### 1.3 Seleção e Manipulação Espacial
- [ ] Ativar a feature `picking` (`bevy_picking`), marcando sprites 2D com `Pickable` e grades/helpers do editor com `Pickable::IGNORE`.
- [ ] Integrar o `TransformGizmoPlugin` nativo.
- [ ] Renderizar ícones clicáveis para entidades sem malha (luzes, câmeras, spawns, áudio) em uma `RenderLayers` exclusiva do editor.

### 1.4 Painéis de Cobertura ECS
- [ ] **Outliner (Hierarquia):** construir árvore baseada em `ChildOf`/`Children` (e relacionamentos customizados), **filtrando obrigatoriamente `Internal`, `IsResource` e `EditorOnly`**.
- [ ] **Inspetor de Componentes:** leitura via `AppTypeRegistry` com:
  - Suporte a **componentes imutáveis** (clonar e reinserir).
  - Feature `reflect_documentation` (exibir comentários `///` do Rust como tooltip).
  - Feature `track_location` (mostrar arquivo e linha da última mutação).
- [ ] **Painéis Complementares:** aba de `Resources` (separando `Non-Send Data`), monitor/disparador manual para `Event` (Observers) e `Message`, visualizador de conflitos no grafo de `Schedule` e seletor de `State`.

**Critério de pronto:** É possível selecionar, transformar e editar qualquer entidade ou recurso 2D/3D, ver documentação inline dos structs do usuário e desfazer/refazer qualquer sequência sem quebrar referências.

---

## Fase 2: Documento de Cena, Troca de Cenas, Assets e Materiais

**Objetivo:** Separar o documento editável do estado de execução (`World` vivo) e oferecer gerenciamento completo de assets, texturas e materiais.

### 2.1 Documento de Cena em AST (Fonte da Verdade)
- [ ] Manter em memória a estrutura da cena compatível com a sintaxe `.bsn` do Bevy 0.20 (com ponte `DynamicWorld` / `WorldAssetRoot` para glTF e RON) sincronizada com o `World` do viewport.
- [ ] Separar marcadores **`EditorOnly`** (descarta entidade inteira ao salvar) e **`EditorOnlyVisuals`** (salva entidade/lógica, mas remove meshes/ícones de debug).
- [ ] **Blindagem contra edições externas:** preservar blocos de tipos desconhecidos no arquivo caso um struct Rust seja renomeado fora do editor, exibindo alerta visual sem apagar dados ou travar.

### 2.2 Gerenciamento e Troca de Cenas
- [ ] Suportar abertura de cenas de `assets/` em abas (salvando estado local em `.viewport_editor/`, ignorado no Git).
- [ ] Ao trocar de cena, limpar apenas a subárvore marcada com `ActiveSceneRoot`, preservando UI, câmera do editor e conexões ativas.
- [ ] Suportar prefabs aninhados (herança com sobrescrita de campos) e componente de override de materiais para sub-nós de glTF reaplicado no evento `WorldInstanceReady`.

### 2.3 Asset Browser com Operações Seguras
- [ ] Habilitar `filesystem_watcher` do `AssetPlugin` e importação por *drag-and-drop*.
- [ ] Gerar miniaturas assíncronas em câmera offscreen (`RenderLayers::layer(1)`).
- [ ] Criar **índice de referências** lendo `.bsn`, `.scn.ron` e materiais:
  - Ao excluir: avisar dependências quebradas e enviar para a lixeira do sistema.
  - Ao mover/renomear: reescrever caminhos automaticamente.
- [ ] Ocultar arquivos `.meta` na grade de arquivos e editá-los no Inspetor ao selecionar o asset principal.
- [ ] Incluir subcomando CLI *headless* para rodar o `AssetProcessor` em builds automatizados.

### 2.4 Editor de Texturas e Materiais (3D e 2D)
- [ ] **Texturas:** expor `ImageLoaderSettings` (`is_srgb: true` apenas para cor/emissivo; `false` para normal, roughness, metallic e AO) e `CompressedImageSaverSettings` do Bevy 0.20 (mipmaps automáticos, alpha `Premultiplied` e perfis BCn/ASTC/Basis).
- [ ] **Materiais:** painel com esfera/plano de preview ao vivo em `RenderLayers::layer(1)` cobrindo:
  - `StandardMaterial` (PBR, emissão HDR > 1.0, paralaxe, clearcoat, anisotropia, transmissão).
  - Materiais 2D do Bevy 0.20 (`SpriteMaterial` e `ExtendedMaterial2d`).
  - Auto-detecção de conjuntos PBR/ORM por sufixo ao importar pastas.
  - Salvamento local na cena ou reutilizável em `assets/materials/`.

**Critério de pronto:** Importar texturas/modelos pelo editor, montar e editar materiais PBR e 2D, alternar entre cenas em abas, renomear assets sem quebrar referências e reabrir o projeto intacto.

---

## Fase 3: Play-in-Editor (PIE), Iluminação, Animações e Scripts Read-Only

**Objetivo:** Adicionar ciclos rápidos de teste, inspeção visual avançada e integração fluida com o IDE externo do usuário.

### 3.1 Play-in-Editor (PIE)
- [ ] **Modo In-Process (padrão rápido):**
  - Rodar sistemas de gameplay condicionados ao estado `EditorPlayState::Playing`.
  - Tirar snapshot da cena e dos recursos refletidos antes do *Play*, **excluindo componentes transientes internos** (ex.: caches de física).
  - Configurar **`FallbackErrorHandler`** do Bevy 0.20 para interceptar panics de gameplay, encerrar o modo Play, restaurar o snapshot e exibir o erro no console sem fechar o editor.
  - Adicionar controles de *Play*, *Pause*, *Step* (1 tick em `FixedUpdate`) e *Stop* (com opção de manter ajustes feitos ao vivo).
- [ ] **Modo Out-of-Process (expansão):** lançar o executável compilado pelo usuário em `target/debug/` e injetar a cena da memória via BRP/IPC. Manter compatibilidade passiva com hot-patching externo (`subsecond` / `bevy_simple_subsecond_system`).

### 3.2 Painel de Iluminação e Modos de Renderização
- [ ] Adicionar seletor rápido no viewport para **Lit, Unlit, Wireframe** (`WireframePlugin`) e **Depth/Normals** via passes customizados no Render Graph baseado em sistemas ECS (`Core3d`/`Core2d`).
- [ ] Criar painel de Ambiente/Iluminação com `DirectionalLight`, `PointLight`, `SpotLight`, Area Lights, toggle de **`ContactShadows`**, `Atmosphere`/volumetric fog, ajustes de **Solari** (GI) e pós-processamento de câmera (HDR, Tonemapping, Bloom linear, Vignette e Lens Distortion).

### 3.3 Visualizador de Animações (3D e 2D)
- [ ] **3D:** inspecionar `AnimationPlayer` e `AnimationGraph` com sliders de peso de mistura e transições. Na timeline, usar **`set_seek_time`** no *scrubbing* manual e **`seek_to`** na reprodução para testar `AnimationEvent`s.
- [ ] **2D:** visualizador de `Sprite` + `TextureAtlasLayout` com grade de células/índices, controle de FPS e loop.

### 3.4 Visualizador de Scripts (Somente Leitura) e Console
- [ ] Exibir `.rs`, `.wesl`/`.wgsl`, `.bsn` e `.ron` usando `syntect` ou `tree-sitter` (somente leitura, com índice rápido de structs e sistemas).
- [ ] Adicionar comando configurável **"Abrir no IDE"** (ex.: `code --goto {file}:{line}` ou `zed {file}:{line}`) integrado ao Asset Browser e ao `track_location` do Inspetor.
- [ ] Capturar logs no console interno via `LogPlugin::custom_layer` e exibir métricas leves (`FrameTimeGraphPlugin`, `RenderDiagnosticsPlugin`).
- [ ] *(Opcional)* Ler passivamente a saída de `cargo check --message-format=json` (ignorando linhas que não começam com `{`) para listar erros sem assumir papel de compilador.

**Critério de pronto:** Dar Play no viewport, pausar e avançar frame a frame, simular um panic de gameplay sem derrubar o editor, fazer *scrubbing* de uma animação e clicar em um erro/componente para abrir a linha exata no IDE externo.

---

## Fase 4: Servidor MCP Nativo (Spec 2026-07-28 + BRP + Visão)

**Objetivo:** Expor o editor de forma segura, transacional e visualmente inspecionável para agentes de IA.

### 4.1 Transporte e Conformidade
- [ ] Embarcar o SDK oficial **`rmcp`** (versão 2.0+, preferencialmente linha 3.x) com suporte à spec **MCP `2026-07-28`** (Streamable HTTP *stateless* com headers `Mcp-Method` e `Mcp-Name`, sem vulnerabilidades de DNS Rebinding e `CVE-2026-63128`).
- [ ] Oferecer Streamable HTTP local como padrão e adaptador **Stdio** para clientes CLI.

### 4.2 Endurecimento de Segurança
- [ ] Escutar estritamente em `127.0.0.1` validando headers `Host` e `Origin`.
- [ ] Exigir token local por projeto salvo fora do Git (permissão `0600` em POSIX).
- [ ] Adicionar na UI: botão imediato de **Modo Read-Only**, confirmação humana via MRTR (`input_required`) para deleção de arquivos e interruptores por **Toolset** (retornando `tools/list` em ordem determinística com `ttlMs` e `cacheScope`).

### 4.3 Ponte Assíncrona e Transacional
- [ ] Conectar o servidor Tokio ao ECS via canal limitado: toda mutação executa em série na thread principal do Bevy e grava uma transação única no **`UndoHistory`** (um único `Ctrl+Z` desfaz a ação inteira da IA).

### 4.4 Schema ECS e Visão Confiável
- [ ] Reaproveitar os 23 métodos nativos do `bevy_remote` e adicionar `ecs_type_format_guide` (consultando `AppTypeRegistry` para devolver exemplos JSON válidos e retornar o formato esperado nas mensagens de erro).
- [ ] Expor `viewport_capture_screenshot` usando **`Screenshot::image`** na textura offscreen + Observer em **`ScreenshotCaptured`**, retornando PNG em base64 (funciona mesmo com a janela minimizada/oculta).

### 4.5 Organização em 7 Toolsets Enxutos
- [ ] `ecs` (inspeção, queries, mutação refletida e guia de tipos)
- [ ] `scene` (abrir, salvar, alternar abas, prefabs)
- [ ] `viewport` (câmera, modo 2D/3D, render modes, screenshot)
- [ ] `assets/materials` (listar, importar, editar materiais e texturas)
- [ ] `animation` (inspecionar grafo, seek, pesos)
- [ ] `pie` (play, pause, step, stop, envio de inputs sintéticos)
- [ ] `diagnostics/scripts` (logs, métricas, leitura de código)

**Critério de pronto:** Conectar um agente MCP ao editor, pedir para inspecionar a hierarquia, ajustar material/iluminação, capturar screenshot para validação visual, rodar o PIE por alguns frames e desfazer toda a edição da IA com um único `Ctrl+Z`.

---

## Mapa Resumo de Execução

| Fase | Foco Principal | Maior Risco Eliminado |
| :--- | :--- | :--- |
| **Fase 0** | Separação em 3 crates + adaptadores Bevy 0.20 | Acoplamento do jogo ao editor e dor de cabeça em updates do Bevy |
| **Fase 1** | `UndoHistory`, Viewport 2D/3D, Picking/Gizmos, ECS | Reescrita geral por falta de Undo e vazamento de `Internal`/`IsResource` |
| **Fase 2** | AST `.bsn`, troca de cenas, Asset Browser, Materiais | Corrupção de cena ao salvar `World` vivo e assets/PBR quebrados |
| **Fase 3** | PIE com rollback, Iluminação, Animação, Scripts RO | Panics derrubando o editor e perda de foco tentando virar IDE |
| **Fase 4** | `rmcp` (Spec 2026-07-28), BRP, Screenshot offscreen | Vulnerabilidades locais, alucinação de JSON e estouro de contexto da IA |