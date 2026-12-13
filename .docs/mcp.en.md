# Model Context Protocol

[English documentation](index.en.md) · [Guia MCP em português](mcp.md)

## Standard input and output

Build VORBE with `cargo build --locked`. Configure the client with the absolute executable path and a project that the editor can open in a graphical session.

```json
{
  "mcpServers": {
    "vorbe": {
      "command": "/absolute/path/to/vorbe",
      "args": ["--mcp", "--project", "/absolute/path/to/project"]
    }
  }
}
```

Add `--open /absolute/path/to/scene.scn.ron` to open a scene or supported asset at startup. The transport sends one JSON-RPC message per line. Stdout carries protocol messages and stderr carries editor logs. Open **MCP & Agentes → Agentes** to see the client and latest tool result or enable **Read-only MCP**.

## Tool reference

Call `tools/list` for current argument schemas.

| Tool | Use |
| --- | --- |
| `inspect_scene` | List scene entities or look up one entity by ID. Use optional name filters and pagination |
| `ecs_type_format_guide` | Inspect a registered reflected Bevy type and its fields |
| `select_entity`, `set_transform`, `set_visibility` | Select an entity and change its local transform or visibility |
| `reparent_entity` | Change the parent and preserve the entity's world pose |
| `spawn_primitive`, `delete_entity`, `history` | Add primitives, remove entities, and undo or redo changes |
| `inspect_animation`, `preview_animation` | Inspect clips and seek, play, or pause the preview |
| `inspect_world`, `set_sun`, `gravity_preview` | Measure mesh bounds, frame the world, adjust preview lighting, or test a drop |
| `scene_file` | Create, open, or save a serialized scene within the project |

For a compact response, start with `inspect_scene` and a name filter. Follow the response's `next` value with `offset` for additional results. Entity IDs are strings and refer to the current live scene. With `set_transform`, send only the fields that should change.

```json
{
  "name": "set_transform",
  "arguments": {
    "entity": "4294967295",
    "rotation_degrees": [0, 45, 0],
    "scale": [1.5, 2, 1]
  }
}
```

## Local HTTP transport

Build with `cargo build --locked --features mcp-http`. Set `VORBE_MCP_TOKEN` privately to a unique token of 32–256 characters and start the editor with `--mcp-http --project /absolute/path/to/project`. Configure the client to use `http://127.0.0.1:7707/mcp` and `Authorization: Bearer TOKEN`. The listener accepts IPv4 loopback connections and binds tool calls to the startup project. Keep the token outside version control.
