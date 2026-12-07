use crate::{
    preview::ViewSettings,
    scene::{EditorEntity, ViewerState},
};
use bevy::prelude::*;
use serde_json::{Value, json};
use std::{
    io::{self, BufRead, Write},
    sync::{Mutex, mpsc},
};

#[derive(Resource)]
pub struct McpInput(Mutex<mpsc::Receiver<Value>>);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Connection {
    #[default]
    Disabled,
    Waiting,
    Initializing,
    Connected,
    Disconnected,
}

#[derive(Resource, Default)]
pub struct AgentSession {
    pub connection: Connection,
    pub client_name: String,
    pub client_version: String,
    pub last_tool: Option<(String, bool)>,
}

impl AgentSession {
    pub fn new(enabled: bool) -> Self {
        Self {
            connection: if enabled {
                Connection::Waiting
            } else {
                Connection::Disabled
            },
            ..default()
        }
    }

    fn initialize(&mut self, info: &Value) {
        self.connection = Connection::Initializing;
        self.client_name = client_label(&info["name"]);
        self.client_version = client_label(&info["version"]);
        self.last_tool = None;
    }

    fn ready(&mut self) {
        if self.connection == Connection::Initializing {
            self.connection = Connection::Connected;
        }
    }

    fn disconnect(&mut self) {
        *self = Self {
            connection: Connection::Disconnected,
            ..default()
        };
    }

    pub fn label(&self) -> &str {
        match self.connection {
            Connection::Disabled => "Agent offline",
            Connection::Waiting => "Waiting for agent",
            Connection::Initializing => "Connecting agent",
            Connection::Connected if self.client_name.is_empty() => "MCP client",
            Connection::Connected => &self.client_name,
            Connection::Disconnected => "Agent disconnected",
        }
    }
}

fn client_label(value: &Value) -> String {
    value
        .as_str()
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .take(80)
        .collect::<String>()
        .trim()
        .to_owned()
}

pub fn start() -> Option<McpInput> {
    if !std::env::args().any(|arg| arg == "--mcp") {
        return None;
    }
    let (sender, receiver) = mpsc::sync_channel(64);
    std::thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            match serde_json::from_str(&line) {
                Ok(request) => {
                    if sender.send(request).is_err() {
                        break;
                    }
                }
                Err(_) => emit(
                    json!({"jsonrpc":"2.0", "id":null, "error":{"code":-32700,"message":"Invalid JSON"}}),
                ),
            }
        }
    });
    Some(McpInput(Mutex::new(receiver)))
}

fn emit(value: Value) {
    let mut stdout = io::stdout().lock();
    let _ = writeln!(stdout, "{value}");
    let _ = stdout.flush();
}

pub fn process(world: &mut World) {
    let Some(input) = world.get_resource::<McpInput>() else {
        return;
    };
    let mut requests = Vec::with_capacity(32);
    let mut disconnected = false;
    {
        let receiver = input.0.lock().unwrap();
        for _ in 0..32 {
            match receiver.try_recv() {
                Ok(request) => requests.push(request),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
    }
    for request in requests {
        let Some(id) = request.get("id").cloned() else {
            if request["method"] == "notifications/initialized" {
                world.resource_mut::<AgentSession>().ready();
            }
            continue;
        };
        let result = match request["method"].as_str().unwrap_or("") {
            "initialize" => {
                world
                    .resource_mut::<AgentSession>()
                    .initialize(&request["params"]["clientInfo"]);
                json!({"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"vorbe","version":env!("CARGO_PKG_VERSION")}})
            }
            "ping" => json!({}),
            "tools/list" => tools(),
            "tools/call" => {
                let result = call(world, &request["params"]);
                let session = &mut *world.resource_mut::<AgentSession>();
                if session.connection == Connection::Connected {
                    let name = client_label(&request["params"]["name"]);
                    session.last_tool = Some((name, result.is_ok()));
                }
                match result {
                    Ok(value) => {
                        json!({"content":[{"type":"text","text":value.to_string()}],"isError":false})
                    }
                    Err(error) => json!({"content":[{"type":"text","text":error}],"isError":true}),
                }
            }
            _ => {
                emit(
                    json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
                );
                continue;
            }
        };
        emit(json!({"jsonrpc":"2.0","id":id,"result":result}));
    }
    if disconnected {
        world.resource_mut::<AgentSession>().disconnect();
        world.remove_resource::<McpInput>();
    }
}

fn tools() -> Value {
    json!({"tools":[
        {"name":"inspect_scene","description":"Read scene hierarchy, local transforms, visibility and diagnostics from the live VORBE viewport.","inputSchema":{"type":"object","properties":{},"additionalProperties":false}},
        {"name":"select_entity","description":"Select a scene entity in the viewport.","inputSchema":{"type":"object","properties":{"entity":{"type":"string"}},"required":["entity"],"additionalProperties":false}},
        {"name":"set_visibility","description":"Set local scene entity visibility for this session.","inputSchema":{"type":"object","properties":{"entity":{"type":"string"},"visible":{"type":"boolean"}},"required":["entity","visible"],"additionalProperties":false}},
        {"name":"set_transform","description":"Set local translation of a scene entity for this session.","inputSchema":{"type":"object","properties":{"entity":{"type":"string"},"translation":{"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3}},"required":["entity","translation"],"additionalProperties":false}},
        {"name":"set_sun","description":"Adjust preview sun direction and illuminance for this session.","inputSchema":{"type":"object","properties":{"azimuth":{"type":"number","minimum":-180,"maximum":180},"elevation":{"type":"number","minimum":-90,"maximum":90},"lux":{"type":"number","minimum":0,"maximum":100000}},"required":["azimuth","elevation","lux"],"additionalProperties":false}}
    ]})
}

fn belongs_to_scene(world: &World, entity: Entity) -> bool {
    let mut current = entity;
    loop {
        if world.get::<EditorEntity>(current).is_some() {
            return true;
        }
        let Some(parent) = world.get::<ChildOf>(current) else {
            return false;
        };
        current = parent.parent();
    }
}

pub fn snapshot(world: &mut World) -> Value {
    let mut query = world.query::<(
        Entity,
        Option<&Name>,
        Option<&Transform>,
        Option<&Visibility>,
        Option<&ChildOf>,
    )>();
    let entities: Vec<_> = query.iter(world).filter(|(entity, _, _, _, _)| belongs_to_scene(world, *entity)).map(|(entity, name, transform, visibility, parent)| {
        let issues = transform.map(|transform| {
            let mut issues = Vec::new();
            if !transform.translation.is_finite() || !transform.scale.is_finite() || !transform.rotation.is_finite() { issues.push("Non-finite transform"); }
            if transform.scale.abs().min_element() < 0.0001 { issues.push("Near-zero scale"); }
            issues
        }).unwrap_or_default();
        json!({"entity":entity.to_bits().to_string(),"name":name.map(Name::as_str),"parent":parent.map(|p|p.parent().to_bits().to_string()),"translation":transform.map(|t|t.translation.to_array()),"rotation":transform.map(|t|t.rotation.to_array()),"scale":transform.map(|t|t.scale.to_array()),"visible":visibility.map(|v|*v != Visibility::Hidden),"issues":issues})
    }).collect();
    json!({"entities":entities,"status":world.resource::<ViewerState>().status,"persistence":"session"})
}

fn number(args: &Value, key: &str, min: f32, max: f32) -> Result<f32, String> {
    let value = args[key]
        .as_f64()
        .ok_or_else(|| format!("Missing number {key}"))? as f32;
    if !value.is_finite() || value < min || value > max {
        return Err(format!("{key} outside supported range"));
    }
    Ok(value)
}

fn call(world: &mut World, params: &Value) -> Result<Value, String> {
    let name = params["name"].as_str().unwrap_or("");
    let args = &params["arguments"];
    if name == "inspect_scene" {
        return Ok(snapshot(world));
    }
    if name == "set_sun" {
        let azimuth = number(args, "azimuth", -180.0, 180.0)?;
        let elevation = number(args, "elevation", -90.0, 90.0)?;
        let lux = number(args, "lux", 0.0, 100_000.0)?;
        let mut settings = world.resource_mut::<ViewSettings>();
        settings.azimuth = azimuth;
        settings.elevation = elevation;
        let mut state = world.resource_mut::<ViewerState>();
        state.sun_enabled = lux > 0.0;
        state.sun_illuminance = lux;
        return Ok(json!({"updated":true}));
    }
    if !matches!(name, "select_entity" | "set_visibility" | "set_transform") {
        return Err("Unknown tool".into());
    }
    let bits = args["entity"]
        .as_str()
        .and_then(|id| id.parse::<u64>().ok())
        .ok_or("Invalid entity ID")?;
    let entity = Entity::try_from_bits(bits).ok_or("Invalid entity ID")?;
    if !belongs_to_scene(world, entity) {
        return Err("Entity is absent or outside the loaded scene".into());
    }
    match name {
        "select_entity" => world.resource_mut::<ViewerState>().selected = Some(entity),
        "set_visibility" => {
            let visible = args["visible"]
                .as_bool()
                .ok_or("Expected visible boolean")?;
            let mut visibility = world
                .get_mut::<Visibility>(entity)
                .ok_or("Entity has no Visibility")?;
            *visibility = if visible {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
        "set_transform" => {
            let values = args["translation"]
                .as_array()
                .filter(|array| array.len() == 3)
                .ok_or("Expected three translation values")?;
            let mut translation = [0.0; 3];
            for (index, value) in values.iter().enumerate() {
                translation[index] = value.as_f64().ok_or("Invalid translation")? as f32;
                if !translation[index].is_finite() {
                    return Err("Translation must be finite".into());
                }
            }
            world
                .get_mut::<Transform>(entity)
                .ok_or("Entity has no Transform")?
                .translation = Vec3::from_array(translation);
        }
        _ => unreachable!(),
    }
    Ok(json!({"updated":true}))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> World {
        let mut world = World::new();
        world.insert_resource(ViewerState::default());
        world.insert_resource(ViewSettings::default());
        world
    }

    #[test]
    fn agent_status_waits_for_handshake_and_clears_identity_on_disconnect() {
        let mut session = AgentSession::new(true);
        assert_eq!(session.label(), "Waiting for agent");
        session.ready();
        assert_eq!(session.label(), "Waiting for agent");

        session.initialize(&json!({"name": "Codex", "version": "1.0"}));
        assert_eq!(session.label(), "Connecting agent");
        session.ready();
        assert_eq!(session.label(), "Codex");
        assert_eq!(session.client_version, "1.0");

        session.last_tool = Some(("inspect_scene".into(), true));
        session.disconnect();
        assert_eq!(session.label(), "Agent disconnected");
        assert!(session.client_name.is_empty());
        assert!(session.last_tool.is_none());
    }

    #[test]
    fn inspection_includes_nested_nodes_and_excludes_editor_camera() {
        let mut world = scene();
        let root = world
            .spawn((EditorEntity, Name::new("Root"), Transform::default()))
            .id();
        let child = world
            .spawn((Name::new("Child"), Transform::default(), ChildOf(root)))
            .id();
        world.spawn((Name::new("Camera"), Transform::default()));
        let result = snapshot(&mut world);
        let nodes = result["entities"].as_array().unwrap();
        assert_eq!(nodes.len(), 2);
        assert!(
            nodes
                .iter()
                .any(|node| node["entity"] == child.to_bits().to_string())
        );
    }

    #[test]
    fn transform_rejects_partial_invalid_input_without_mutating_entity() {
        let mut world = scene();
        let entity = world.spawn((EditorEntity, Transform::default())).id();
        let result = call(
            &mut world,
            &json!({"name":"set_transform","arguments":{"entity":entity.to_bits().to_string(),"translation":[3,4,"invalid"]}}),
        );
        assert!(result.is_err());
        assert_eq!(
            world.get::<Transform>(entity).unwrap().translation,
            Vec3::ZERO
        );
    }

    #[test]
    fn sun_validation_is_atomic() {
        let mut world = scene();
        let azimuth = world.resource::<ViewSettings>().azimuth;
        let result = call(
            &mut world,
            &json!({"name":"set_sun","arguments":{"azimuth":12,"elevation":400,"lux":5000}}),
        );
        assert!(result.is_err());
        assert_eq!(world.resource::<ViewSettings>().azimuth, azimuth);
    }

    #[test]
    fn tools_cannot_modify_viewport_camera() {
        let mut world = scene();
        let camera = world
            .spawn((Transform::default(), Visibility::Inherited))
            .id();
        let result = call(
            &mut world,
            &json!({"name":"set_visibility","arguments":{"entity":camera.to_bits().to_string(),"visible":false}}),
        );
        assert!(result.is_err());
        assert_eq!(
            *world.get::<Visibility>(camera).unwrap(),
            Visibility::Inherited
        );
    }
}
