# VORBE documentation

[English README](../README.en.md) · [Documentação em português](index.md)

- [Workbench and scene editing](workbench.en.md)
- [MCP setup and tool reference](mcp.en.md)

## Build and run

Use stable Rust with support for the 2024 edition, a native linker, and a graphics driver supported by wgpu. On Windows, install Visual Studio Build Tools with the C++ workload. On Linux, install a C toolchain, pkg-config, and the system libraries required by Bevy's X11 windowing and rfd's native dialogs.

```sh
cargo run --locked
cargo run --locked -- --project /path/to/project --open /path/to/scene.scn.ron
cargo build --release --locked
```

The release executable is `target/release/vorbe`, or `target/release/vorbe.exe` on Windows. When distributing binaries, include the [project license](../LICENSE) and the [bundled font and icon licenses](../assets/fonts).

## Project and scene files

Open or create a project folder at startup. The folder can use its existing asset layout. Import copies files and directories into the folder open in the file browser and preserves existing files.

VORBE edits Bevy serialized scenes (`.scn` and `.scn.ron`). Project-specific components must be registered with Bevy reflection and available to the editor before their scene data can load. The viewport also opens glTF/GLB and PNG/JPEG files for preview. For standalone scripts and shaders, double-click the file or choose **Abrir no editor externo**. `VORBE_EDITOR` overrides the system file association.

## Architecture

Bevy handles ECS, scene serialization, assets, rendering, and animation. The workbench runs inside the native application using `bevy_egui`. The viewport, inspector, Console, and MCP tools act on the live editor world. Imported models and serialized scenes use Bevy's asset systems. The optional HTTP transport passes tool calls to the same editor thread that handles the stdio transport.
