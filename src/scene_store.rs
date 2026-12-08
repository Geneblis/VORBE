use std::{
    collections::HashSet,
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
};

use bevy::{
    ecs::system::SystemState,
    prelude::*,
    world_serialization::{DynamicWorld, DynamicWorldBuilder, DynamicWorldRoot, WorldAssetRoot},
};

use crate::{
    scene::{self, ContentKind, EditorEntity, PrimitiveKind, ViewerState},
    world_tools::{WorldPreview, finish_gravity},
};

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
        .is_some_and(|name| {
            let name = name.to_ascii_lowercase();
            name.ends_with(".scn") || name.ends_with(".scn.ron")
        })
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
    state.log(format!("New Bevy scene: {}", name.trim()));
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
        return Err("Use the Bevy .scn or .scn.ron scene extension".into());
    }
    if world.resource::<WorldPreview>().testing() {
        return Err("Restore or keep the gravity test before saving".into());
    }

    let (entities, top_level) = scene_entity_ids(world);
    let type_registry = world.resource::<AppTypeRegistry>().clone();
    let registry = type_registry.read();
    let mut dynamic_world = scene_builder(world, &registry)
        .deny_component::<EditorEntity>()
        .extract_entities(entities.into_iter())
        .remove_empty_entities()
        .build();
    // The opened file's root is not saved, so its children become top-level again
    // instead of nesting one level deeper on every save.
    for entity in &mut dynamic_world.entities {
        let top = top_level.contains(&entity.entity);
        // Primitive meshes live only in memory and are rebuilt from `PrimitiveKind` on load.
        let primitive = world.get::<PrimitiveKind>(entity.entity).is_some();
        entity.components.retain(|component| {
            !(top && component.represents::<ChildOf>()
                || primitive
                    && (component.represents::<Mesh3d>()
                        || component.represents::<MeshMaterial3d<StandardMaterial>>()))
        });
    }
    let skipped = drop_unserializable(&mut dynamic_world, &registry);
    let serialized = dynamic_world
        .serialize(&registry)
        .map_err(|error| error.to_string())?;
    if !skipped.is_empty() {
        world.resource_mut::<ViewerState>().log(format!(
            "Scene saved without runtime-only components: {}",
            skipped.into_iter().collect::<Vec<_>>().join(", ")
        ));
    }
    write_scene_file(path, serialized.as_bytes()).map_err(|error| error.to_string())?;

    let modified = modified_time(path);
    let mut state = world.resource_mut::<ViewerState>();
    state.scene_path = Some(path.to_path_buf());
    state.scene_modified = modified;
    state.log(format!("Saved Bevy scene: {}", path.display()));
    Ok(())
}

/// A builder that skips components Bevy computes every frame or rebuilds from other
/// components when an entity is spawned.
pub(crate) fn scene_builder<'w>(
    world: &'w World,
    registry: &'w bevy::reflect::TypeRegistry,
) -> DynamicWorldBuilder<'w> {
    DynamicWorldBuilder::from_world(world, registry)
        .deny_component::<GlobalTransform>()
        .deny_component::<InheritedVisibility>()
        .deny_component::<ViewVisibility>()
        .deny_component::<bevy::camera::visibility::VisibilityClass>()
        .deny_component::<bevy::camera::primitives::Aabb>()
        .deny_component::<Children>()
        .deny_component::<bevy::transform::components::TransformTreeChanged>()
        .deny_component::<bevy::camera::primitives::CubemapFrusta>()
        .deny_component::<bevy::camera::visibility::CubemapVisibleEntities>()
}

/// Removes components the scene format cannot store (runtime caches, engine internals)
/// and returns their type names.
fn drop_unserializable(
    dynamic_world: &mut DynamicWorld,
    registry: &bevy::reflect::TypeRegistry,
) -> std::collections::BTreeSet<String> {
    let mut skipped = std::collections::BTreeSet::new();
    let mut probe = DynamicWorld {
        resources: Vec::new(),
        entities: Vec::new(),
    };
    for entity in &mut dynamic_world.entities {
        let components = std::mem::take(&mut entity.components);
        for component in components {
            probe.entities = vec![bevy::world_serialization::DynamicEntity {
                entity: entity.entity,
                components: vec![component],
            }];
            let ok = probe.serialize(registry).is_ok();
            let component = probe.entities.pop().unwrap().components.pop().unwrap();
            if ok {
                entity.components.push(component);
            } else {
                skipped.insert(
                    component
                        .get_represented_type_info()
                        .map_or("unknown", |info| info.type_path_table().short_path())
                        .to_owned(),
                );
            }
        }
    }
    skipped
}

/// Entities to save, and the children of opened scene roots that must lose their parent link.
pub(crate) fn scene_entity_ids(world: &mut World) -> (Vec<Entity>, HashSet<Entity>) {
    let mut query = world.query_filtered::<Entity, With<EditorEntity>>();
    let editor_entities: Vec<_> = query.iter(world).collect();
    let (dynamic_roots, editor_entities): (Vec<_>, Vec<_>) = editor_entities
        .into_iter()
        .partition(|entity| world.get::<DynamicWorldRoot>(*entity).is_some());
    let mut entities: HashSet<_> = editor_entities.into_iter().collect();
    let mut top_level = HashSet::new();
    for root in dynamic_roots {
        if let Some(children) = world.get::<Children>(root) {
            top_level.extend(children.iter());
        }
        collect_scene_children(world, root, &mut entities);
    }
    let mut entities: Vec<_> = entities.into_iter().collect();
    // Stable order keeps saved scene files diff-friendly.
    entities.sort();
    (entities, top_level)
}

fn modified_time(path: &Path) -> Option<std::time::SystemTime> {
    fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// Reopens the current scene when its file changes on disk, e.g. edited in a text editor.
pub fn reload_changed_scene(world: &mut World, mut elapsed: Local<f32>) {
    *elapsed += world.resource::<Time>().delta_secs();
    if *elapsed < 0.5 {
        return;
    }
    *elapsed = 0.0;
    let state = world.resource::<ViewerState>();
    let Some(path) = state.scene_path.clone() else {
        return;
    };
    let modified = modified_time(&path);
    if modified.is_none() || modified == state.scene_modified {
        return;
    }
    if world.resource::<WorldPreview>().testing() {
        return;
    }
    world
        .resource_mut::<ViewerState>()
        .log("Scene file changed on disk; reloading (unsaved viewport edits are discarded)");
    // Without this the asset server could hand back the cached, outdated scene.
    world.resource::<AssetServer>().reload(path.clone());
    if let Err(error) = open_scene(world, &path) {
        let mut state = world.resource_mut::<ViewerState>();
        state.scene_modified = modified;
        state.log(error);
    }
}

pub(crate) fn collect_scene_children(world: &World, parent: Entity, entities: &mut HashSet<Entity>) {
    let children: Vec<_> = world
        .get::<Children>(parent)
        .map(|children| children.iter().collect())
        .unwrap_or_default();
    for child in children {
        if !entities.insert(child) {
            continue;
        }
        if world.get::<WorldAssetRoot>(child).is_none() {
            collect_scene_children(world, child, entities);
        }
    }
}

fn write_scene_file(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

pub fn open_scene(world: &mut World, path: &Path) -> Result<(), String> {
    if !is_scene(path) {
        return Err("Choose a Bevy .scn or .scn.ron scene".into());
    }
    let path = path.canonicalize().map_err(|error| error.to_string())?;
    if !path.is_file() {
        return Err("Bevy scene file does not exist".into());
    }

    let name = scene_name(&path);
    new_scene(world, &name);
    let mut commands = SystemState::<SceneCommands>::new(world);
    {
        let (mut writer, mut state, server, _, _) = commands
            .get_mut(world)
            .expect("Scene resources are registered");
        let handle: Handle<DynamicWorld> = server.load(path.clone());
        let root = writer
            .spawn((
                DynamicWorldRoot(handle),
                Transform::default(),
                Visibility::default(),
                Name::new(name.clone()),
                EditorEntity,
            ))
            .id();
        state.root = Some(root);
        state.scene_modified = modified_time(&path);
        state.scene_path = Some(path.clone());
        state.source_path = None;
        state.display_name = name;
        state.kind = ContentKind::Model3d;
        state.selected = Some(root);
        state.log(format!("Opened Bevy scene: {}", path.display()));
    }
    commands.apply(world);
    world.resource_mut::<WorldPreview>().last_bounds = None;
    Ok(())
}

fn scene_name(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled scene");
    let lowercase = name.to_ascii_lowercase();
    for suffix in [".scn.ron", ".scn"] {
        if lowercase.ends_with(suffix) {
            return name[..name.len() - suffix.len()].to_owned();
        }
    }
    name.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_only_bevy_scene_extensions() {
        assert!(is_scene(Path::new("level.scn")));
        assert!(is_scene(Path::new("level.scn.ron")));
        assert!(is_scene(Path::new("LEVEL.SCN.RON")));
        assert!(!is_scene(Path::new("level.vorbe.json")));
        assert!(!is_scene(Path::new("level.ron")));
    }

    #[test]
    fn strips_scene_extensions_from_display_names() {
        assert_eq!(scene_name(Path::new("level.scn.ron")), "level");
        assert_eq!(scene_name(Path::new("level.scn")), "level");
        assert_eq!(scene_name(Path::new("LEVEL.SCN.RON")), "LEVEL");
    }
}
