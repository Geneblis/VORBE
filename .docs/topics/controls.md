# Controles e Navegação

O viewport do VORBE adota o modelo de navegação do **Godot** em 3D e um conjunto intuitivo de pan/zoom em 2D, além de seleção direta por clique e manipulação de transformações com trava de eixo.

## Navegação 3D (estilo Godot)

A máquina de estados `ViewportDrag` coordena o comportamento do ponteiro sobre o viewport central para impedir conflitos entre câmera e gizmos.[^1]

- **Freelook (`RMB + Arrastar`)**: gira a câmera no próprio eixo mantendo sua posição no espaço (`eye_position` fixa).
- **Voo livre (`RMB + W/A/S/D`)**: move a câmera para frente, trás e laterais; `E` e `Q` sobem e descem no eixo vertical global.
- **Modificadores de voo**: `Shift` aplica multiplicador `2.5x`, `Alt` aplica `0.3x` e `Scroll` durante `RMB` ajusta a velocidade base entre `0.5` e `60.0`.[^2]
- **Orbit (`MMB + Arrastar`)**: orbita ao redor do ponto `target`.
- **Pan (`Shift + MMB + Arrastar`)**: desliza o alvo no plano paralelo à câmera.
- **Zoom (`Scroll` ou `Ctrl + MMB`)**: aproxima ou afasta a distância do alvo entre `0.25` e `500.0`.

## Seleção e Gizmos 3D

Um clique com o botão esquerdo (`LMB`) dispara um raio pela câmera ativa (`viewport_to_world`) e testa interseção contra a `Aabb` mundial de cada entidade selecionável (`Mesh3d` ou `EditorEntity`), selecionando o acerto mais próximo.[^3]

Quando uma ferramenta de transformação (`Move`, `Rotate` ou `Scale`) está ativa e há uma entidade selecionada:

- Passar o cursor sobre uma seta (`Move`, `Scale`) ou um anel (`Rotate`) destaca o eixo em dourado. Arrastar com `LMB` a partir dele altera o `Transform` só nesse eixo, até soltar o botão.
- Clicar fora das setas e anéis apenas seleciona; não move a entidade.
- Segurar `X`, `Y` ou `Z` e arrastar com `LMB` em qualquer ponto do viewport também restringe a transformação ao eixo correspondente.[^4]

## Atalhos de Teclado

Quando um campo de texto da interface está em foco (`egui_wants_keyboard`), os atalhos do viewport são suspensos automaticamente para não interferir na digitação.[^5]

| Atalho | Contexto | Ação |
| --- | --- | --- |
| `Q` | 3D (sem `RMB`) | Ferramenta `Select` |
| `W` | 3D (sem `RMB`) | Ferramenta `Move` |
| `E` | 3D (sem `RMB`) | Ferramenta `Rotate` |
| `R` | 3D (sem `RMB`) | Ferramenta `Scale` |
| `F` | 3D / 2D | Focar entidade selecionada / resetar câmera 2D |
| `G` | 3D | Alternar visibilidade do grid |
| `Espaço` | 3D | Play / Pause do modo turntable |
| `Delete` / `Backspace` | 3D / 2D | Excluir entidade selecionada |
| `Ctrl+Z` | 3D | Desfazer mover, girar, escalar, criar ou excluir entidade (até 100 passos; trocar de cena limpa o histórico) |
| `Ctrl+Y` / `Ctrl+Shift+Z` | 3D | Refazer |
| `WASD` / `Setas` | 2D | Mover câmera 2D (pan) |

## Referências

[^1]: Máquina de estados `handle_viewport_pointer` em `src/ui.rs` (linhas 546–645).
[^2]: Métodos de voo, órbita, pan e zoom em `src/camera.rs` (linhas 86–142).
[^3]: Picking por raycast em `src/ui.rs` (linhas 647–691).
[^4]: Aplicação de ferramentas com `AxisLock` em `src/scene.rs` (linhas 197–238).
[^5]: Sistema `viewport_keyboard_controls` em `src/scene.rs` (linhas 383–443).
