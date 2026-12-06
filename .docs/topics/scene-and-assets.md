# Cenas, Assets e Limitações

O VORBE gerencia carregamento de arquivos externos, varredura de diretórios e ciclo de vida de entidades criadas no editor de forma segura.

## Formatos Suportados e Carregamento

A classificação de arquivos (`classify_asset_path`) reconhece cenas 3D (`.gltf`, `.glb`) e imagens 2D (`.png`, `.jpg`, `.jpeg`). Ao abrir um arquivo pelo diálogo nativo ou pelo painel `Project`, o carregador limpa a cena anterior (`clear_scene`), atualiza o diretório de projeto para a pasta do arquivo e instancia a cena ou sprite utilizando `override_unapproved()` no `AssetServer`, permitindo abrir arquivos de qualquer diretório do sistema sem enfraquecer a política padrão para assets internos.[^1]

## Entidades do Editor

É possível compor ou testar cenas sem arquivos externos usando `＋ Add Entity` ou o botão **Spawn Cube** no estado vazio. As primitivas (`Cube`, `Sphere`, `Plane`, `PointLight`, `Empty`) são posicionadas no alvo atual da câmera (`state.camera.target`) com a escala padrão configurada em `Import` e marcadas com o componente `EditorEntity` para limpeza e listagem consistentes.[^2]

## Limitações Conhecidas

- O botão **Play (`▶`) / Pause (`Ⅱ`)** executa uma prévia em modo *turntable* (rotação contínua da câmera ao redor do alvo) como atalho funcional enquanto o editor não possui grafo de reprodução de `AnimationPlayer` nem execução de código de jogo arbitrário.[^3]
- O VORBE não realiza serialização/gravação de cenas `.scn.ron` nem carregamento dinâmico de plugins Rust externos do jogo do usuário.
- A varredura da aba `Project` lê apenas o nível imediato da pasta selecionada (não recursiva).[^4]

## Verificação Executada

Os módulos `camera` e `scene` possuem testes unitários cobrindo invariância da posição do olho em `freelook_rotate`, deslocamento na base da câmera em `freelook_move`, órbita, pan, interseção `ray_aabb_hit`, clamping de zoom 2D, classificação de extensões, filtro case-insensitive e trava de eixo em `apply_tool_drag`.[^5]

## Referências

[^1]: Classificação, varredura e carregamento de assets em `src/scene.rs` (linhas 165–302).
[^2]: Criação e exclusão de entidades em `src/scene.rs` (linhas 304–381).
[^3]: Atualização turntable em `src/scene.rs` (linhas 383–399).
[^4]: Implementação de `scan_directory` em `src/scene.rs` (linhas 173–195).
[^5]: Suítes `tests` em `src/camera.rs` (linhas 200–263) e `src/scene.rs` (linhas 445–509).
