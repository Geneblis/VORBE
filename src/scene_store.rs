use std::{
    collections::HashMap,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
};

use bevy::{ecs::system::SystemState, prelude::*};
use serde::{Deserialize, Serialize};

use crate::{
    preview::ViewSettings,
    scene::{self, ContentKind, EditorEntity, PrimitiveKind, ViewerState},
    world_tools::{WorldPreview, finish_gravity},
};

const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
const MAX_PRIMITIVES: usize = 2_048;

#[derive(Deserialize, Serialize)]
struct SceneFile {
    version: u32,
    name: String,
    source: Option<AssetSource>,
    primitives: Vec<ScenePrimitive>,
    lighting: SceneLighting,
    max_world_size: f32,
    gravity: f32,
    floor: f32,
}

#[derive(Deserialize, Serialize)]
struct AssetSource {
    path: PathBuf,
    pose: Pose,
}

#[derive(Deserialize, Serialize)]
struct ScenePrimitive {
    kind: PrimitiveKind,
    name: String,
    pose: Pose,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parent: Option<SceneParent>,
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum SceneParent {
    Source,
    Primitive(usize),
}

fn validate_parents(primitives: &[ScenePrimitive], has_source: bool) -> Result<(), String> {
    for entry in primitives {
        let mut link = entry.parent;
        let mut depth = 0;
        while let Some(parent) = link {
            link = match parent {
                SceneParent::Source if has_source => None,
                SceneParent::Source => return Err("Scene hierarchy has no source root".into()),
                SceneParent::Primitive(index) if depth < primitives.len() => {
                    depth += 1;
                    primitives
                        .get(index)
                        .ok_or("Scene hierarchy has an invalid parent")?
                        .parent
                }
                SceneParent::Primitive(_) => return Err("Scene hierarchy contains a cycle".into()),
            };
        }
    }
    Ok(())
}

#[derive(Deserialize, Serialize)]
struct Pose {
    translation: [f32; 3],
    rotation: [f32; 4],
    scale: [f32; 3],
    visibility: String,
}

impl Pose {
    fn capture(transform: &Transform, visibility: &Visibility) -> Self {
        let visibility = match visibility {
            Visibility::Inherited => "inherit",
            Visibility::Hidden => "hidden",
            Visibility::Visible => "visible",
        };
        Self {
            translation: transform.translation.to_array(),
            rotation: transform.rotation.to_array(),
            scale: transform.scale.to_array(),
            visibility: visibility.into(),
        }
    }

    fn decode(&self) -> Result<(Transform, Visibility), String> {
        let translation = Vec3::from_array(self.translation);
        let rotation = Quat::from_array(self.rotation);
        let scale = Vec3::from_array(self.scale);
        if !translation.is_finite()
            || !scale.is_finite()
            || !rotation.is_finite()
            || !(0.0001..=10_000.0).contains(&rotation.length_squared())
        {
            return Err("Invalid scene transform".into());
        }
        let visibility = match self.visibility.as_str() {
            "inherit" => Visibility::Inherited,
            "visible" => Visibility::Visible,
            "hidden" => Visibility::Hidden,
            _ => return Err("Invalid scene visibility".into()),
        };
        Ok((
            Transform {
                translation,
                rotation: rotation.normalize(),
                scale,
            },
            visibility,
        ))
    }
}

#[derive(Deserialize, Serialize)]
struct SceneLighting {
    enabled: bool,
    lux: f32,
    azimuth: f32,
    elevation: f32,
    color: [f32; 3],
    shadows: bool,
    draw_distance: f32,
    ambient_lux: Option<f32>,
}

type SceneCommands<'w, 's> = (
    Commands<'w, 's>,
    ResMut<'w, ViewerState>,
    Res<'w, AssetServer>,
    ResMut<'w, Assets<Mesh>>,
    ResMut<'w, Assets<StandardMaterial>>,
);

pub fn is_scene(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.to_ascii_lowercase().ends_with(".vorbe.json"))
}

pub fn new_scene(world: &mut World, name: &str) {
    finish_gravity(world, false);
    let mut query = world.query_filtered::<Entity, With<EditorEntity>>();
    let ids: Vec<_> = query.iter(world).collect();
    let mut commands = SystemState::<(Commands, ResMut<ViewerState>)>::new(world);
    let (mut writer, mut state) = commands
        .get_mut(world)
        .expect("Scene resources are registered");
    scene::clear_scene(&mut state, &mut writer, &ids);
    state.display_name = name.trim().to_owned();
    state.kind = ContentKind::Model3d;
    state.log(format!("New scene: {}", name.trim()));
    commands.apply(world);
    world.resource_mut::<WorldPreview>().last_bounds = None;
}

pub fn spawn_at(world: &mut World, kind: PrimitiveKind, translation: Option<Vec3>) -> Entity {
    let mut commands = SystemState::<SceneCommands>::new(world);
    let (mut writer, mut state, _, mut meshes, mut materials) = commands
        .get_mut(world)
        .expect("Scene resources are registered");
    let id = scene::spawn_primitive(kind, &mut state, &mut writer, &mut meshes, &mut materials);
    if let Some(translation) = translation {
        writer
            .entity(id)
            .entry::<Transform>()
            .and_modify(move |mut transform| {
                transform.translation = translation;
            });
    }
    commands.apply(world);
    id
}

pub fn save_scene(world: &mut World, path: &Path) -> Result<(), String> {
    if !is_scene(path) {
        return Err("Use the .vorbe.json scene extension".into());
    }
    if world.resource::<WorldPreview>().testing() {
        return Err("Restore or keep the gravity test before saving".into());
    }
    let state = world.resource::<ViewerState>();
    let settings = world.resource::<ViewSettings>();
    let world_preview = world.resource::<WorldPreview>();
    let source = state
        .source_path
        .as_ref()
        .zip(state.root)
        .map(|(asset, root)| {
            let asset = asset.canonicalize().map_err(|error| error.to_string())?;
            let relative = path
                .parent()
                .and_then(|parent| parent.canonicalize().ok())
                .and_then(|parent| asset.strip_prefix(parent).ok())
                .map(Path::to_path_buf);
            let transform = world
                .get::<Transform>(root)
                .ok_or("Source transform unavailable")?;
            let visibility = world
                .get::<Visibility>(root)
                .ok_or("Source visibility unavailable")?;
            Ok::<_, String>(AssetSource {
                path: relative.unwrap_or(asset),
                pose: Pose::capture(transform, visibility),
            })
        })
        .transpose()?;

    let mut file = SceneFile {
        version: 1,
        name: if state.display_name.is_empty() {
            "Untitled scene".into()
        } else {
            state.display_name.clone()
        },
        source,
        primitives: Vec::new(),
        lighting: SceneLighting {
            enabled: state.sun_enabled,
            lux: state.sun_illuminance,
            azimuth: settings.azimuth,
            elevation: settings.elevation,
            color: settings.sun_color,
            shadows: settings.shadows,
            draw_distance: settings.far,
            ambient_lux: world
                .get_resource::<GlobalAmbientLight>()
                .map(|light| light.brightness),
        },
        max_world_size: world_preview.max_size,
        gravity: world_preview.gravity,
        floor: world_preview.floor,
    };
    let mut query = world.query::<(
        Entity,
        &PrimitiveKind,
        &Name,
        &Transform,
        &Visibility,
        Option<&ChildOf>,
    )>();
    let mut entries: Vec<_> = query.iter(world).collect();
    if entries.len() > MAX_PRIMITIVES {
        return Err(format!("Scene has more than {MAX_PRIMITIVES} primitives"));
    }
    entries.sort_by_key(|(entity, ..)| entity.index());
    let indices: HashMap<_, _> = entries
        .iter()
        .enumerate()
        .map(|(index, (entity, ..))| (*entity, index))
        .collect();
    let source = world.resource::<ViewerState>().root;
    for (_, kind, name, transform, visibility, parent) in entries {
        let parent = parent
            .map(|link| {
                let parent = link.parent();
                if Some(parent) == source {
                    Ok(SceneParent::Source)
                } else {
                    indices
                        .get(&parent)
                        .copied()
                        .map(SceneParent::Primitive)
                        .ok_or("Only source roots and primitives can be saved as parents")
                }
            })
            .transpose()?;
        let pose = Pose::capture(transform, visibility);
        pose.decode()?;
        file.primitives.push(ScenePrimitive {
            kind: *kind,
            name: name.as_str().into(),
            pose,
            parent,
        });
    }
    if let Some(source) = &file.source {
        source.pose.decode()?;
    }
    let bytes = serde_json::to_vec_pretty(&file).map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("Scene document exceeds 2 MiB".into());
    }
    write_scene_file(path, &bytes).map_err(|error| error.to_string())?;
    let mut state = world.resource_mut::<ViewerState>();
    state.scene_path = Some(path.to_path_buf());
    state.refresh_project_assets();
    state.log(format!("Saved scene: {}", path.display()));
    Ok(())
}

fn write_scene_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let pending = path.with_extension("json.tmp");
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&pending)?;
    let result = (|| {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&pending, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&pending);
    }
    result
}

pub fn open_scene(world: &mut World, path: &Path) -> Result<(), String> {
    if !is_scene(path) {
        return Err("Use the .vorbe.json scene extension".into());
    }
    let path = path.canonicalize().map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    fs::File::open(&path)
        .and_then(|file| file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes))
        .map_err(|error| error.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("Scene document exceeds 2 MiB".into());
    }
    let file: SceneFile = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if file.version != 1 || file.primitives.len() > MAX_PRIMITIVES {
        return Err("Unsupported scene version or primitive count".into());
    }
    validate_parents(&file.primitives, file.source.is_some())?;
    let asset = file
        .source
        .as_ref()
        .map(|source| {
            let asset = path.parent().unwrap_or(Path::new(".")).join(&source.path);
            if !asset.is_file()
                || !matches!(
                    scene::classify_asset_path(&asset),
                    Some(ContentKind::Model3d | ContentKind::Image2d)
                )
            {
                return Err("Scene source is missing or unsupported".to_owned());
            }
            Ok((asset, source.pose.decode()?))
        })
        .transpose()?;
    let poses = file
        .primitives
        .iter()
        .map(|entry| entry.pose.decode())
        .collect::<Result<Vec<_>, _>>()?;
    new_scene(world, &file.name);
    let mut commands = SystemState::<SceneCommands>::new(world);
    {
        let (mut writer, mut state, server, mut meshes, mut materials) = commands
            .get_mut(world)
            .expect("Scene resources are registered");
        if let Some((asset, (transform, visibility))) = asset {
            scene::load_asset(asset, &mut state, &mut writer, &server, &[]);
            if let Some(root) = state.root {
                writer.entity(root).insert((transform, visibility));
            }
        }
        let mut spawned = Vec::with_capacity(file.primitives.len());
        for (entry, (transform, visibility)) in file.primitives.into_iter().zip(poses) {
            let entity = scene::spawn_primitive(
                entry.kind,
                &mut state,
                &mut writer,
                &mut meshes,
                &mut materials,
            );
            writer
                .entity(entity)
                .insert((Name::new(entry.name), transform, visibility));
            spawned.push((entity, entry.parent));
        }
        for &(entity, link) in &spawned {
            let parent = match link {
                Some(SceneParent::Source) => state.root,
                Some(SceneParent::Primitive(index)) => Some(spawned[index].0),
                None => None,
            };
            if let Some(parent) = parent {
                writer.entity(entity).insert(ChildOf(parent));
            }
        }
        state.display_name = file.name;
        state.scene_path = Some(path.clone());
        state.sun_enabled = file.lighting.enabled;
        state.sun_illuminance = file.lighting.lux.clamp(0.0, 100_000.0);
        if let Some(parent) = path.parent() {
            state.project_dir = parent.to_path_buf();
            state.refresh_project_assets();
        }
        state.log(format!("Opened scene: {}", path.display()));
    }
    commands.apply(world);
    let settings = &mut *world.resource_mut::<ViewSettings>();
    settings.azimuth = file.lighting.azimuth.clamp(-180.0, 180.0);
    settings.elevation = file.lighting.elevation.clamp(-90.0, 90.0);
    settings.sun_color = file.lighting.color.map(|channel| channel.clamp(0.0, 1.0));
    settings.shadows = file.lighting.shadows;
    settings.far = file.lighting.draw_distance.clamp(10.0, 5_000.0);
    if let Some(lux) = file.lighting.ambient_lux
        && let Some(mut ambient) = world.get_resource_mut::<GlobalAmbientLight>()
    {
        ambient.brightness = lux.clamp(0.0, 2_000.0);
    }
    let preview = &mut *world.resource_mut::<WorldPreview>();
    preview.max_size = file.max_world_size.clamp(1.0, 50_000.0);
    preview.gravity = file.gravity.clamp(0.1, 100.0);
    preview.floor = file.floor.clamp(-5_000.0, 5_000.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn primitive(parent: Option<SceneParent>) -> ScenePrimitive {
        ScenePrimitive {
            kind: PrimitiveKind::Empty,
            name: "Node".into(),
            pose: Pose::capture(&Transform::default(), &Visibility::Inherited),
            parent,
        }
    }

    #[test]
    fn scene_hierarchy_accepts_forward_references_and_rejects_cycles() {
        let child = primitive(Some(SceneParent::Primitive(1)));
        assert!(validate_parents(&[child, primitive(Some(SceneParent::Source))], true).is_ok());
        let child = primitive(Some(SceneParent::Primitive(1)));
        assert!(
            validate_parents(&[child, primitive(Some(SceneParent::Primitive(0)))], false).is_err()
        );
        assert!(validate_parents(&[primitive(Some(SceneParent::Source))], false).is_err());
    }
}
