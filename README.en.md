# VORBE

**VORBE 1.0.0** is a native scene editor and viewport for Bevy 0.20.1. Open a Bevy project, inspect and edit its scenes and assets, preview animations, and work with an agent over MCP.

[README em português](README.md) · [English documentation](.docs/index.en.md)

![The VORBE 3D workspace showing the Aurora scene, hierarchy, inspector, and asset browser](assets/previews/workspace-3d.jpg)

## What you can do

- Open Bevy scenes (`.scn` and `.scn.ron`), glTF/GLB models, and PNG or JPEG images.
- Select entities in the viewport or hierarchy. Edit transforms, visibility, parent relationships, and supported PBR material properties.
- Switch between **3D**, **2D**, and **Render**. Preview lighting, scrub glTF animation clips, and play spritesheets.
- Browse, filter, preview, and import files from the project folder. Open Rust scripts and shaders in your external editor.
- Run a built Bevy game as a separate process and inspect its output in the Console.
- Connect an MCP client to inspect and edit the active scene. The agent dock shows the connection and latest tool result.

## Start from source

Install stable Rust with a native linker and a graphics driver supported by wgpu. See the [build and setup guide](.docs/index.en.md#build-and-run) for platform requirements.

```sh
git clone --branch v1.0.0 https://github.com/Geneblis/VORBE.git
cd VORBE
cargo run --locked
```

Choose **Criar projeto…** to create a project or **Abrir projeto…** to open an existing folder. Set `VORBE_EDITOR` to your editor executable if you want to override the system file association.

## MCP

Use `--mcp` to connect over standard input and output. An authenticated local HTTP transport is available through the `mcp-http` Cargo feature. [MCP configuration and tool guide](.docs/mcp.en.md)

## Workspaces

![The 2D workspace showing a sprite and its asset preview](assets/previews/workspace-2d.jpg)

![The Render workspace showing lighting controls and the animation timeline](assets/previews/workspace-render.jpg)

## Contributing

Run the checks below from the repository root. For interface changes, also open a scene in the desktop editor and check the viewport, hierarchy, inspector, and dock.

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets --features mcp-http -- -D warnings
```

VORBE is distributed under the [MIT license](LICENSE).
