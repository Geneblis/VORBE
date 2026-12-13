# Workbench and scene editing

[English documentation](index.en.md) · [Guia em português](topics/interface.md)

## Layout

The top bar switches between **3D**, **2D**, and **Render**. Open **Configurações** for project commands and panel visibility. Drag dividers to resize the hierarchy, inspector, dock, or asset preview. Use **Recolher** to collapse the bottom dock or the detach button to move it into its own floating window.

- **Hierarquia** shows the scene tree. Use **Nova** to add an entity or **Filho** to add a child. Drag an editable entity onto another entity to change its parent while preserving its world pose. Hold Ctrl or enable **Multi** to select several entities.
- **Inspetor** edits the active entity. Available fields depend on its components. Transform, hierarchy, local visibility, and supported standard material properties are editable.
- **Render Rápido** and the **Render** workspace offer camera and tone mapping controls, a studio sun, scene lights, world bounds, and gravity preview.
- **Sistema de Arquivos** filters and previews project files. Use its context menu to create a scene, folder, or text file, or to import assets.
- **Animações** previews glTF clips and spritesheets. Scrub the timeline to inspect a pose or use the transport to play, pause, loop, reverse, or step by 1/30 second.
- **MCP & Agentes** contains the agent connection panel and the Console.

## Controls

| Action | Input |
| --- | --- |
| Save the active scene | Ctrl+S |
| Save the scene under a new name | Ctrl+Shift+S |
| Undo or redo | Ctrl+Z or Ctrl+Shift+Z |
| Fly the 3D camera | Right mouse button + WASD, Q, and E |
| Orbit the 3D camera | Middle mouse button + drag |
| Pan the 3D camera | Shift + middle mouse button + drag |
| Zoom | Scroll |
| Select, move, rotate, or scale | Q, W, E, or R |
| Frame the selection | F or double-click its hierarchy row |
| Open the selected file | Enter or double-click |

## Run a built Bevy game

Use **Executar jogo** and select the game executable. VORBE starts the executable in a separate process with the project folder as its working directory. A game can read `VORBE_SCENE_PATH` to locate the active saved scene. The Console shows the process output and exit status.
