use crate::{
    preview::ViewSettings,
    project::ProjectSession,
    scene::{PrimitiveKind, ViewerState},
    scene_store,
    world_tools::{self, WorldPreview},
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
    pub read_only: bool,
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
            read_only: self.read_only,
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
                let result = call_from_agent(world, &request["params"]);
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

pub(crate) fn tools() -> Value {
    let id = json!({"type":"string"});
    let xyz = json!({"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3});
    let toggle = json!({"type":"boolean"});
    let number = json!({"type":"number"});
    json!({"tools":[
        schema("inspect_scene", "List scene nodes, or query one entity.", json!({
            "entity":id,"filter":{"type":"string"},"detail":{"enum":["compact","full"]},
            "offset":{"type":"integer","minimum":0},"limit":{"type":"integer","minimum":1,"maximum":100}
        }), &[]),
        schema("set_transform", "Update local position, XYZ Euler degrees or scale.", json!({
            "entity":id,"translation":xyz,"rotation_degrees":xyz,"scale":{"anyOf":[number,xyz]}
        }), &["entity"]),
        schema("ecs_type_format_guide", "Inspect a registered reflected type by its full Bevy type path.", json!({"type_path":{"type":"string"}}), &["type_path"]),
        schema("reparent_entity", "Move an editable entity to a new parent and preserve its world pose.", json!({"entity":id,"parent":{"type":["string","null"]}}), &["entity","parent"]),
        schema("inspect_animation", "List preview animation clips and playback position.", json!({}), &[]),
        schema("preview_animation", "Control playback of the editor animation preview.", json!({"action":{"enum":["play","pause","seek"]},"seconds":{"type":"number"}}), &["action"]),
        schema("select_entity", "Select an entity in the viewport.", json!({"entity":id}), &["entity"]),
        schema("set_visibility", "Update local visibility.", json!({"entity":id,"visible":toggle}), &["entity","visible"]),
        schema("set_sun", "Update preview sunlight.", json!({
            "azimuth":number,"elevation":number,"lux":number,"color":xyz,"enabled":toggle,"shadows":toggle
        }), &[]),
        schema("inspect_world", "Measure mesh bounds and optionally frame them.", json!({"max_size":number,"fit":toggle}), &[]),
        schema("gravity_preview", "Test a drop against a horizontal plane.", json!({
            "action":{"enum":["start","status","restore","keep"]},"entity":id,"gravity":number,"floor":number
        }), &["action"]),
        schema("spawn_primitive", "Add a basic entity and return its ID.", json!({
            "kind":{"enum":["cube","sphere","plane","point_light","directional_light","empty"]},"translation":xyz
        }), &["kind"]),
        schema("history", "Undo or redo the last scene edit.", json!({
            "action":{"enum":["undo","redo"]}
        }), &["action"]),
        schema("delete_entity", "Delete an entity and its children. Undo restores it.", json!({"entity":id}), &["entity"]),
        schema("scene_file", "Create a scene or save/open a Bevy .scn.ron scene in the project folder.", json!({
            "action":{"enum":["new","save","open"]},"name":{"type":"string"}
        }), &["action","name"])
    ]})
}

fn schema(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({"name":name,"description":description,
        "inputSchema":{"type":"object","properties":properties,"required":required,"additionalProperties":false}})
}

fn entity_arg(world: &World, arg: &Value) -> Result<Entity, String> {
    let bits = arg
        .as_str()
        .and_then(|id| id.parse::<u64>().ok())
        .ok_or("Invalid entity ID")?;
    let entity = Entity::try_from_bits(bits).ok_or("Invalid entity ID")?;
    if !world_tools::in_scene(world, entity) {
        return Err("Entity is absent or outside the loaded scene".into());
    }
    Ok(entity)
}

fn inspect(world: &mut World, args: &Value) -> Result<Value, String> {
    if let Some(arg) = args.get("entity") {
        let entity = entity_arg(world, arg)?;
        return Ok(entity_details(world, entity));
    }
    let full = match args["detail"].as_str() {
        None | Some("compact") => false,
        Some("full") => true,
        _ => return Err("Use compact or full detail".into()),
    };
    let filter = args["filter"].as_str().unwrap_or("").trim().to_lowercase();
    let offset = args["offset"].as_u64().unwrap_or(0);
    let limit = args["limit"].as_u64().unwrap_or(40).clamp(1, 100) as usize;
    let mut query = world.query::<(Entity, Option<&Name>)>();
    let mut matching: Vec<_> = query
        .iter(world)
        .filter_map(|(entity, name)| {
            if (filter.is_empty()
                || name.is_some_and(|name| name.as_str().to_lowercase().contains(&filter)))
                && world_tools::in_scene(world, entity)
            {
                Some(entity)
            } else {
                None
            }
        })
        .collect();
    matching.sort_unstable_by_key(|entity| entity.index());
    let total = matching.len();
    let offset = usize::try_from(offset).unwrap_or(usize::MAX).min(total);
    let end = offset.saturating_add(limit).min(total);
    let rows: Vec<_> = matching[offset..end]
        .iter()
        .map(|&entity| {
            if full {
                entity_details(world, entity)
            } else {
                let name = world.get::<Name>(entity).map(Name::as_str);
                let parent = world
                    .get::<ChildOf>(entity)
                    .map(|relation| relation.parent().to_bits().to_string());
                json!([entity.to_bits().to_string(), name, parent])
            }
        })
        .collect();
    let mut result = json!({"entities":rows,"total":total});
    if let Some(state) = world.get_resource::<ViewerState>() {
        result["unsaved_edits"] = json!(state.unsaved_edits);
        result["scene_path"] = json!(state.scene_path);
        result["scene_status"] = json!(state.load_status);
        result["disk_conflict"] = json!(state.disk_conflict);
    }
    if let Some(time) = world.get_resource::<Time<bevy::time::Real>>() {
        result["frame_ms"] = json!(time.delta_secs_f64() * 1000.0);
    }
    if !full {
        result["fields"] = json!(["entity", "name", "parent"]);
    }
    if end < total {
        result["next"] = json!(end);
    }
    Ok(result)
}

fn entity_details(world: &World, entity: Entity) -> Value {
    let transform = world.get::<Transform>(entity);
    let mut issues = Vec::new();
    if let Some(transform) = transform {
        if !transform.translation.is_finite()
            || !transform.scale.is_finite()
            || !transform.rotation.is_finite()
        {
            issues.push("Non-finite transform");
        }
        if transform.scale.abs().min_element() < 0.0001 {
            issues.push("Near-zero scale");
        }
    }
    let mut result = json!({
        "entity":entity.to_bits().to_string(),
        "name":world.get::<Name>(entity).map(Name::as_str),
        "parent":world.get::<ChildOf>(entity).map(|relation|relation.parent().to_bits().to_string()),
        "translation":transform.map(|pose|pose.translation.to_array()),
        "rotation":transform.map(|pose|pose.rotation.to_array()),
        "scale":transform.map(|pose|pose.scale.to_array()),
        "visible":world.get::<Visibility>(entity).map(|value|*value != Visibility::Hidden)
    });
    if let Ok(components) = world.inspect_entity(entity) {
        let registry = world
            .get_resource::<AppTypeRegistry>()
            .map(|registry| registry.read());
        let mut types: Vec<_> = components
            .map(|(_, info)| {
                info.type_id()
                    .and_then(|id| registry.as_ref()?.get(id))
                    .map(|ty| ty.type_info().type_path().to_owned())
                    .unwrap_or_else(|| info.name().to_string())
            })
            .collect();
        types.sort();
        result["components"] = json!(types);
    }
    if let Some(handle) = world.get::<MeshMaterial3d<StandardMaterial>>(entity)
        && let Some(material) = world
            .get_resource::<Assets<StandardMaterial>>()
            .and_then(|assets| assets.get(&handle.0))
    {
        result["material"] =
            json!({"metallic": material.metallic, "roughness": material.perceptual_roughness});
    }
    if !issues.is_empty() {
        result["issues"] = json!(issues);
    }
    result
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

fn vector(value: &Value, name: &str) -> Result<Vec3, String> {
    let values = value
        .as_array()
        .filter(|array| array.len() == 3)
        .ok_or_else(|| format!("Expected three {name} values"))?;
    let mut vector = [0.0; 3];
    for (axis, value) in values.iter().enumerate() {
        vector[axis] = value.as_f64().ok_or_else(|| format!("Invalid {name}"))? as f32;
    }
    let result = Vec3::from_array(vector);
    if !result.is_finite() {
        return Err(format!("{name} must be finite"));
    }
    Ok(result)
}

fn optional_number(args: &Value, key: &str, min: f32, max: f32) -> Result<Option<f32>, String> {
    args.get(key)
        .map(|_| number(args, key, min, max))
        .transpose()
}

fn boolean(args: &Value, key: &str) -> Result<Option<bool>, String> {
    args.get(key)
        .map(|value| {
            value
                .as_bool()
                .ok_or_else(|| format!("Expected {key} boolean"))
        })
        .transpose()
}

fn apply_transform(world: &mut World, entity: Entity, args: &Value) -> Result<(), String> {
    let translation = args
        .get("translation")
        .map(|value| vector(value, "translation"))
        .transpose()?;
    let rotation = args
        .get("rotation_degrees")
        .map(|value| vector(value, "rotation_degrees"))
        .transpose()?;
    let scale = args
        .get("scale")
        .map(|value| {
            let scale = if let Some(uniform) = value.as_f64() {
                Vec3::splat(uniform as f32)
            } else {
                vector(value, "scale")?
            };
            if !scale.is_finite() || scale.abs().min_element() < 0.0001 {
                return Err("Each scale magnitude must be at least 0.0001 and finite".to_owned());
            }
            Ok(scale)
        })
        .transpose()?;
    if translation.is_none() && rotation.is_none() && scale.is_none() {
        return Err("Provide translation, rotation_degrees or scale".into());
    }
    if world
        .get_resource::<WorldPreview>()
        .is_some_and(|preview| preview.overrides(entity))
    {
        return Err("Restore or keep the gravity test before editing this entity".into());
    }
    let mut transform = world
        .get_mut::<Transform>(entity)
        .ok_or("Entity has no Transform")?;
    if let Some(translation) = translation {
        transform.translation = translation;
    }
    if let Some(rotation) = rotation {
        let degrees = rotation % Vec3::splat(360.0);
        transform.rotation = Quat::from_euler(
            EulerRot::XYZ,
            degrees.x.to_radians(),
            degrees.y.to_radians(),
            degrees.z.to_radians(),
        );
    }
    if let Some(scale) = scale {
        transform.scale = scale;
    }
    Ok(())
}

fn apply_sun(world: &mut World, args: &Value) -> Result<(), String> {
    let azimuth = optional_number(args, "azimuth", -180.0, 180.0)?;
    let elevation = optional_number(args, "elevation", -90.0, 90.0)?;
    let lux = optional_number(args, "lux", 0.0, 100_000.0)?;
    let enabled = boolean(args, "enabled")?;
    let shadows = boolean(args, "shadows")?;
    let color = args
        .get("color")
        .map(|value| {
            let color = vector(value, "color")?;
            if color.min_element() < 0.0 || color.max_element() > 1.0 {
                return Err("Color channels must be between 0 and 1".to_owned());
            }
            Ok(color.to_array())
        })
        .transpose()?;
    let settings = &mut *world.resource_mut::<ViewSettings>();
    if let Some(value) = azimuth {
        settings.azimuth = value;
    }
    if let Some(value) = elevation {
        settings.elevation = value;
    }
    if let Some(value) = shadows {
        settings.shadows = value;
    }
    if let Some(value) = color {
        settings.sun_color = value;
    }
    let state = &mut *world.resource_mut::<ViewerState>();
    if let Some(value) = lux {
        state.sun_illuminance = value;
    }
    if let Some(value) = enabled.or(lux.map(|value| value > 0.0)) {
        state.sun_enabled = value;
    }
    Ok(())
}

fn gravity(world: &mut World, args: &Value) -> Result<Value, String> {
    match args["action"].as_str() {
        Some("start") => {
            let g = optional_number(args, "gravity", 0.1, 100.0)?;
            let floor = optional_number(args, "floor", -5_000.0, 5_000.0)?;
            let entity = if let Some(arg) = args.get("entity") {
                entity_arg(world, arg)?
            } else {
                world
                    .resource::<ViewerState>()
                    .selected
                    .ok_or("Select a scene entity first")?
            };
            world_tools::start_gravity(world, entity, g, floor)?;
        }
        Some("restore") => {
            world_tools::finish_gravity(world, false);
        }
        Some("keep") => {
            world_tools::finish_gravity(world, true);
        }
        Some("status") => {}
        _ => return Err("Use start, status, restore or keep".into()),
    }
    Ok(json!({"status":world.resource::<WorldPreview>().gravity_status()}))
}

fn scene_file(world: &mut World, args: &Value) -> Result<Value, String> {
    let name = args["name"]
        .as_str()
        .map(str::trim)
        .filter(|name| {
            !name.is_empty() && name.chars().count() <= 120 && !name.chars().any(char::is_control)
        })
        .ok_or("Use a name of 1 to 120 characters")?;
    match args["action"].as_str() {
        Some("new") => scene_store::new_scene(world, name),
        Some(action @ ("open" | "save")) => {
            if name.contains(['/', '\\', ':']) {
                return Err("Use a filename in the current project folder".into());
            }
            let name = if scene_store::is_scene(std::path::Path::new(name)) {
                name.to_owned()
            } else {
                format!("{name}.scn.ron")
            };
            let scenes_dir = world
                .resource::<ProjectSession>()
                .scenes_dir()
                .ok_or("Open a project before saving or opening a scene")?;
            let path = scenes_dir.join(name);
            if action == "save" {
                scene_store::save_scene(world, &path)?;
            } else {
                scene_store::open_scene(world, &path)?;
            }
        }
        _ => return Err("Use new, open or save".into()),
    }
    Ok(json!({"updated":true,"scene_status":world.resource::<ViewerState>().load_status}))
}

pub(crate) fn call_from_agent(world: &mut World, params: &Value) -> Result<Value, String> {
    if world.resource::<AgentSession>().read_only
        && !matches!(
            params["name"].as_str(),
            Some("inspect_scene" | "inspect_animation" | "ecs_type_format_guide")
        )
    {
        return Err("The editor has enabled read-only MCP access".into());
    }
    call(world, params)
}

fn type_guide(world: &World, args: &Value) -> Result<Value, String> {
    use bevy::reflect::{TypeInfo, serde::TypedReflectSerializer, std_traits::ReflectDefault};
    let type_path = args["type_path"]
        .as_str()
        .ok_or("Use a full Bevy type path")?;
    let registry = world.resource::<AppTypeRegistry>().read();
    let registration = registry
        .get_with_type_path(type_path)
        .ok_or("Type is not registered in this editor")?;
    let fields: Vec<_> = match registration.type_info() {
        TypeInfo::Struct(info) => info
            .iter()
            .map(|field| json!({"name":field.name(),"type":field.type_path()}))
            .collect(),
        TypeInfo::TupleStruct(info) => info
            .iter()
            .map(|field| json!({"index":field.index(),"type":field.type_path()}))
            .collect(),
        _ => Vec::new(),
    };
    let example = registration.data::<ReflectDefault>().and_then(|value| {
        serde_json::to_value(TypedReflectSerializer::new(
            value.default().as_ref(),
            &registry,
        ))
        .ok()
    });
    Ok(json!({
        "type_path":type_path,
        "fields":fields,
        "example":example,
        "registered_component":registration.data::<bevy::ecs::reflect::ReflectComponent>().is_some(),
    }))
}

pub fn call(world: &mut World, params: &Value) -> Result<Value, String> {
    let name = params["name"].as_str().unwrap_or("");
    let args = &params["arguments"];
    match name {
        "inspect_scene" => return inspect(world, args),
        "ecs_type_format_guide" => return type_guide(world, args),
        "reparent_entity" => {
            let entity = entity_arg(world, &args["entity"])?;
            let parent = args.get("parent").ok_or("Provide a parent ID or null")?;
            let parent = if parent.is_null() {
                None
            } else {
                Some(entity_arg(world, parent)?)
            };
            crate::history::reparent(world, entity, parent)?;
        }
        "inspect_animation" => {
            let preview = world.resource::<crate::preview::AnimationPreview>();
            return Ok(
                json!({"clips":preview.clips,"selected":preview.selected,"seconds":preview.position,"playing":preview.playing,"targets":preview.targets}),
            );
        }
        "preview_animation" => {
            let mut preview = world.resource_mut::<crate::preview::AnimationPreview>();
            let duration = preview
                .clips
                .get(preview.selected)
                .ok_or("No loaded animation clip")?
                .1;
            match args["action"].as_str() {
                Some("play") => preview.playing = true,
                Some("pause") => preview.playing = false,
                Some("seek") => preview.seek = Some(number(args, "seconds", 0.0, duration)?),
                _ => return Err("Use play, pause or seek".into()),
            }
        }
        "inspect_world" => {
            let max_size = optional_number(args, "max_size", 1.0, 50_000.0)?;
            let fit = boolean(args, "fit")?.unwrap_or(false);
            if let Some(max_size) = max_size {
                world.resource_mut::<WorldPreview>().max_size = max_size;
            }
            let bounds = world_tools::inspect_world(world, fit);
            let limit = world.resource::<WorldPreview>().max_size;
            return Ok(match bounds {
                Some(bounds) => json!({"min":bounds.min.to_array(),"max":bounds.max.to_array(),
                    "size":bounds.size().to_array(),"max_size":limit,"over_budget":bounds.exceeds(limit)}),
                None => json!({"bounds":null,"max_size":limit}),
            });
        }
        "set_sun" => apply_sun(world, args)?,
        "gravity_preview" => return gravity(world, args),
        "scene_file" => return scene_file(world, args),
        "history" => match args["action"].as_str() {
            Some("undo") => crate::history::undo(world),
            Some("redo") => crate::history::redo(world),
            _ => return Err("Use undo or redo".into()),
        },
        "delete_entity" => {
            let entity = entity_arg(world, &args["entity"])?;
            crate::history::record_delete(world, entity);
            let mut state = world.resource_mut::<ViewerState>();
            if state.selected == Some(entity) {
                state.select(None);
            }
            if state.root == Some(entity) {
                state.root = None;
            }
            world.entity_mut(entity).despawn();
        }
        "spawn_primitive" => {
            let kind = serde_json::from_value::<PrimitiveKind>(args["kind"].clone())
                .map_err(|_| "Unknown primitive kind")?;
            let translation = args
                .get("translation")
                .map(|value| vector(value, "translation"))
                .transpose()?;
            let entity = scene_store::spawn_at(world, kind, translation);
            return Ok(json!({"entity":entity.to_bits().to_string()}));
        }
        "select_entity" | "set_visibility" | "set_transform" => {
            let entity = entity_arg(world, &args["entity"])?;
            match name {
                "select_entity" => world.resource_mut::<ViewerState>().select(Some(entity)),
                "set_visibility" => {
                    let visible = boolean(args, "visible")?.ok_or("Expected visible boolean")?;
                    let mut visibility = world
                        .get_mut::<Visibility>(entity)
                        .ok_or("Entity has no Visibility")?;
                    *visibility = if visible {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
                _ => apply_transform(world, entity, args)?,
            }
        }
        _ => return Err("Unknown tool".into()),
    }
    Ok(json!({"updated":true}))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::EditorEntity;

    fn scene() -> World {
        let mut world = World::new();
        world.insert_resource(ViewerState::default());
        world.insert_resource(ViewSettings::default());
        world
    }

    #[test]
    fn agent_read_only_mode_blocks_mutations_without_disabling_inspection() {
        let mut world = scene();
        world.insert_resource(AgentSession {
            read_only: true,
            ..default()
        });
        let change = json!({"name":"set_transform","arguments":{}});
        let error = call_from_agent(&mut world, &change).unwrap_err();
        assert!(error.contains("read-only"));
        assert!(
            call_from_agent(&mut world, &json!({"name":"inspect_scene","arguments":{}})).is_ok()
        );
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
        let result = inspect(&mut world, &json!({"detail":"full"})).unwrap();
        let nodes = result["entities"].as_array().unwrap();
        assert_eq!(nodes.len(), 2);
        let expected_id = child.to_bits().to_string();
        assert!(
            nodes
                .iter()
                .any(|node| node["entity"].as_str() == Some(expected_id.as_str()))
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
    fn scale_and_rotation_preserve_unspecified_translation() {
        let mut world = scene();
        let entity = world
            .spawn((EditorEntity, Transform::from_xyz(3., 4., 5.)))
            .id();
        let entity_id = entity.to_bits().to_string();
        call(
            &mut world,
            &json!({"name":"set_transform","arguments":{
                "entity":entity_id,"scale":2.5,"rotation_degrees":[0, 90, 0]
            }}),
        )
        .unwrap();
        let saved = *world.get::<Transform>(entity).unwrap();
        assert_eq!(saved.translation, Vec3::new(3., 4., 5.));
        assert_eq!(saved.scale, Vec3::splat(2.5));
        assert!((saved.rotation * Vec3::X).abs_diff_eq(Vec3::NEG_Z, 0.0001));
        assert!(
            call(
                &mut world,
                &json!({"name":"set_transform","arguments":{
                    "entity":entity_id,"translation":[1, 2, 3],"scale":[1, 0, 1]
                }})
            )
            .is_err()
        );
        assert_eq!(*world.get::<Transform>(entity).unwrap(), saved);
    }

    #[test]
    fn compact_inspection_pages_without_unrequested_transforms() {
        let mut world = scene();
        let first = world
            .spawn((EditorEntity, Name::new("Cube A"), Transform::default()))
            .id();
        world.spawn((EditorEntity, Name::new("Cube B"), Transform::default()));
        world.spawn((EditorEntity, Name::new("Light"), Transform::default()));
        let result = inspect(&mut world, &json!({"filter":"CUBE","limit":1})).unwrap();
        assert_eq!(result["total"], 2);
        assert_eq!(result["next"], 1);
        assert_eq!(
            result["entities"][0],
            json!([first.to_bits().to_string(), "Cube A", null])
        );
        let details = inspect(&mut world, &json!({"entity":first.to_bits().to_string()})).unwrap();
        assert_eq!(details["scale"], json!([1.0, 1.0, 1.0]));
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
