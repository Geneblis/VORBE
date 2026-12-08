use std::{collections::HashSet, fs, io::Write, path::Path};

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

#[derive(Clone)]
pub struct PendingScene {
    path: std::path::PathBuf,
    handle: Handle<DynamicWorld>,
    dependencies: Vec<bevy::asset::UntypedHandle>,
    modified: Option<std::time::SystemTime>,
}

struct SceneDependencies<'a> {
    server: &'a AssetServer,
    assets_dir: Option<std::path::PathBuf>,
    handles: Vec<bevy::asset::UntypedHandle>,
}

impl bevy::asset::LoadFromPath for SceneDependencies<'_> {
    fn load_from_path_erased(
        &mut self,
        kind: std::any::TypeId,
        path: bevy::asset::AssetPath<'static>,
    ) -> bevy::asset::UntypedHandle {
        let path = match &self.assets_dir {
            Some(root) if path.source().as_str().is_none() && path.path().is_relative() => {
                let resolved = bevy::asset::AssetPath::from(root.join(path.path()));
                if let Some(label) = path.label_cow() {
                    resolved.with_label(label)
                } else {
                    resolved
                }
            }
            _ => path,
        };
        let handle = self.server.load_builder().load_erased(kind, path);
        self.handles.push(handle.clone());
        handle
    }
}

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

    let state = world.resource::<ViewerState>();
    if state.load_status == "loading" {
        return Err("Wait for the scene to finish loading".into());
    }
    if state.scene_path.as_deref() == Some(path) && state.scene_modified != modified_time(path) {
        return Err("Scene changed on disk. Open the disk version or use Save as.".into());
    }
    let (entities, top_level) = scene_entity_ids(world);
    let type_registry = world.resource::<AppTypeRegistry>().clone();
    let registry = type_registry.read();
    let resources = world
        .resource::<ViewerState>()
        .root
        .and_then(|root| world.get::<DynamicWorldRoot>(root))
        .and_then(|root| world.get_resource::<Assets<DynamicWorld>>()?.get(&root.0))
        .into_iter()
        .flat_map(|source| &source.resources)
        .filter_map(|value| value.get_represented_type_info())
        .fold(
            bevy::world_serialization::WorldFilter::deny_all(),
            |filter, ty| filter.allow_by_id(ty.type_id()),
        );
    let mut dynamic_world = scene_builder(world, &registry)
        .with_resource_filter(resources)
        .extract_resources()
        .deny_component::<EditorEntity>()
        .extract_entities(entities.into_iter())
        .remove_empty_entities()
        .build();
    // The opened file's root is not saved, so its children become top-level again
    // instead of nesting one level deeper on every save.
    for entity in &mut dynamic_world.entities {
        let top = top_level.contains(&entity.entity);
        // Primitive meshes live only in memory and are rebuilt from `PrimitiveKind` on load.
        let kind = world.get::<PrimitiveKind>(entity.entity);
        let primitive = matches!(
            kind,
            Some(PrimitiveKind::Cube | PrimitiveKind::Plane | PrimitiveKind::Sphere)
        );
        entity.components.retain(|component| {
            !(kind.is_some() && !primitive && component.represents::<PrimitiveKind>()
                || top && component.represents::<ChildOf>()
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
    state.unsaved_edits = false;
    state.disk_conflict = false;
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

pub fn detect_scene_conflict(world: &mut World, mut elapsed: Local<f32>) {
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
    if modified != state.scene_modified && !state.disk_conflict {
        let mut state = world.resource_mut::<ViewerState>();
        state.disk_conflict = true;
        state.log("Scene changed on disk. Use Open to reload or Save as to keep your edits.");
    }
}

pub(crate) fn collect_scene_children(
    world: &World,
    parent: Entity,
    entities: &mut HashSet<Entity>,
) {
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
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    loop {
        let temp = parent.join(format!(
            ".vorbe-{}-{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let mut file = match fs::File::create_new(&temp) {
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            result => result?,
        };
        let result = file.write_all(bytes).and_then(|_| file.sync_all());
        drop(file);
        let result = result.and_then(|_| fs::rename(&temp, path));
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        return result;
    }
}

pub fn open_scene(world: &mut World, path: &Path) -> Result<(), String> {
    if !is_scene(path) {
        return Err("Choose a Bevy .scn or .scn.ron scene".into());
    }
    {
        let mut state = world.resource_mut::<ViewerState>();
        state.pending_scene = None;
        state.load_status = "failed";
    }
    let path = path.canonicalize().map_err(|error| error.to_string())?;
    if !path.is_file() {
        return Err("Bevy scene file does not exist".into());
    }

    use serde::de::DeserializeSeed;
    let modified = modified_time(&path);
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    let server = world.resource::<AssetServer>();
    let mut deps = SceneDependencies {
        server,
        handles: Vec::new(),
        assets_dir: world
            .get_resource::<crate::project::ProjectSession>()
            .and_then(|project| project.assets_dir()),
    };
    let mut reader = ron::de::Deserializer::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let scene = bevy::world_serialization::serde::WorldDeserializer {
        type_registry: &world.resource::<AppTypeRegistry>().read(),
        load_from_path: &mut deps,
    }
    .deserialize(&mut reader)
    .map_err(|e| reader.span_error(e).to_string())?;
    reader.end().map_err(|e| e.to_string())?;
    {
        let registry = world.resource::<AppTypeRegistry>().read();
        for component in scene.entities.iter().flat_map(|entity| &entity.components) {
            let ty = component
                .get_represented_type_info()
                .ok_or("Unknown component type")?;
            if registry
                .get_type_data::<ReflectComponent>(ty.type_id())
                .is_none()
            {
                return Err(format!("{} is not a registered component", ty.type_path()));
            }
        }
        for resource in &scene.resources {
            let ty = resource
                .get_represented_type_info()
                .ok_or("Unknown resource type")?;
            if registry
                .get_type_data::<ReflectResource>(ty.type_id())
                .is_none()
            {
                return Err(format!("{} is not a registered resource", ty.type_path()));
            }
        }
    }
    let dependencies = deps.handles;
    let handle = server.add(scene);
    let mut state = world.resource_mut::<ViewerState>();
    state.load_status = "loading";
    state.log(format!("Loading {}", path.display()));
    state.pending_scene = Some(PendingScene {
        path,
        handle,
        dependencies,
        modified,
    });
    Ok(())
}

pub fn finish_scene_load(world: &mut World) {
    use bevy::asset::{LoadState, RecursiveDependencyLoadState};
    let Some(pending) = world.resource::<ViewerState>().pending_scene.as_ref() else {
        return;
    };
    let server = world.resource::<AssetServer>();
    for id in std::iter::once(pending.handle.id().untyped())
        .chain(pending.dependencies.iter().map(|h| h.id()))
    {
        match (
            server.load_state(id),
            server.recursive_dependency_load_state(id),
        ) {
            (LoadState::Loaded, RecursiveDependencyLoadState::Loaded) => {}
            (LoadState::Failed(error), _) | (_, RecursiveDependencyLoadState::Failed(error)) => {
                let message = format!("Could not open {}: {error}", pending.path.display());
                let mut state = world.resource_mut::<ViewerState>();
                state.pending_scene = None;
                state.load_status = "failed";
                state.log(message);
                return;
            }
            _ => return,
        }
    }
    let PendingScene {
        path,
        handle,
        modified,
        ..
    } = world
        .resource_mut::<ViewerState>()
        .pending_scene
        .take()
        .unwrap();
    let name = scene_name(&path);
    new_scene(world, &name);
    let mut commands = SystemState::<SceneCommands>::new(world);
    {
        let (mut writer, mut state, _, _, _) = commands
            .get_mut(world)
            .expect("Scene resources are registered");

        let root = writer
            .spawn((
                DynamicWorldRoot(handle),
                Transform::default(),
                Visibility::default(),
                Name::new(name.clone()),
                EditorEntity,
            ))
            .id();
        state.load_status = "loading";
        state.root = Some(root);
        state.scene_modified = modified;
        state.scene_path = Some(path.clone());
        state.source_path = None;
        state.display_name = name;
        state.kind = ContentKind::Model3d;
        state.selected = Some(root);
        state.log(format!("Instantiating {}", path.display()));
    }
    commands.apply(world);
    world.resource_mut::<WorldPreview>().last_bounds = None;
}

pub fn scene_ready(
    event: On<bevy::world_serialization::WorldInstanceReady>,
    mut state: ResMut<ViewerState>,
) {
    if state.root == Some(event.entity) && state.pending_scene.is_none() {
        state.load_status = "ready";
        let name = state.display_name.clone();
        state.log(format!("Scene ready: {name}"));
    }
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
    #[derive(Component, Reflect, Default)]
    #[reflect(Component)]
    struct Health(u32);

    #[test]
    fn native_scene_round_trip_preserves_registered_types_and_hierarchy() {
        use bevy::asset::{AssetApp, AssetPlugin};
        use serde::de::DeserializeSeed;
        let mut editor = App::new();
        editor
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<DynamicWorld>()
            .init_resource::<WorldPreview>()
            .init_resource::<ViewerState>()
            .register_type::<Health>()
            .register_type::<ChildOf>()
            .register_type::<Transform>()
            .register_type::<Visibility>();
        let parent = editor.world_mut().spawn((EditorEntity, Health(73))).id();
        editor.world_mut().spawn((
            EditorEntity,
            Health(21),
            ChildOf(parent),
            Transform::from_scale(Vec3::splat(2.0)),
            Visibility::Hidden,
        ));
        let path =
            std::env::temp_dir().join(format!("vorbe-roundtrip-{}.scn.ron", std::process::id()));
        save_scene(editor.world_mut(), &path).unwrap();
        let mut runtime = App::new();
        runtime
            .add_plugins((MinimalPlugins, AssetPlugin::default()))
            .register_type::<Health>()
            .register_type::<ChildOf>()
            .register_type::<Transform>()
            .register_type::<Visibility>();
        let bytes = fs::read(&path).unwrap();
        let mut reader = ron::de::Deserializer::from_bytes(&bytes).unwrap();
        let mut server = runtime.world().resource::<AssetServer>();
        let registry = runtime.world().resource::<AppTypeRegistry>().clone();
        let scene = bevy::world_serialization::serde::WorldDeserializer {
            type_registry: &registry.read(),
            load_from_path: &mut server,
        }
        .deserialize(&mut reader)
        .unwrap();
        scene
            .write_to_world(runtime.world_mut(), &mut Default::default())
            .unwrap();
        let runtime = runtime.world_mut();
        let (child, parent, pose, visibility) = runtime
            .query::<(&Health, &ChildOf, &Transform, &Visibility)>()
            .single(runtime)
            .unwrap();
        assert_eq!(child.0, 21);
        assert_eq!(runtime.get::<Health>(parent.parent()).unwrap().0, 73);
        assert_eq!(pose.scale, Vec3::splat(2.0));
        assert_eq!(*visibility, Visibility::Hidden);

        for invalid in [
            "invalid ron",
            "(resources:{},entities:{1:{\"unregistered::Health\":(12)}})",
        ] {
            write_scene_file(&path, invalid.as_bytes()).unwrap();
            assert!(open_scene(editor.world_mut(), &path).is_err());
            assert_eq!(
                editor
                    .world_mut()
                    .query::<&Health>()
                    .iter(editor.world())
                    .count(),
                2
            );
            assert!(save_scene(editor.world_mut(), &path).is_err());
            assert_eq!(fs::read_to_string(&path).unwrap(), invalid);
        }
        fs::remove_file(path).unwrap();
    }
}
