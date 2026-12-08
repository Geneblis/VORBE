//! Undo/redo for scene edits (Ctrl+Z, Ctrl+Y / Ctrl+Shift+Z).
//!
//! Transform edits and new entities are detected by comparing the scene with the last
//! known state whenever no mouse button is held, so a whole gizmo or inspector drag
//! becomes one step, whatever made the change (viewport, inspector, console or MCP).
//! Deletions are recorded explicitly, because the entity is gone once it is noticed.

use std::collections::HashSet;

use bevy::{
    ecs::entity::{EntityHashMap, EntityHashSet},
    prelude::*,
    world_serialization::{DynamicWorld, DynamicWorldRoot, WorldAssetRoot},
};

use crate::{
    scene::{EditorEntity, ViewerState},
    scene_store,
    world_tools::WorldPreview,
};

const MAX_STEPS: usize = 100;

enum Change {
    /// Put these transforms back.
    Transforms(Vec<(Entity, Transform)>),
    /// Remove an entity (and its children) that was created.
    Despawn(Entity),
    Visibility(Entity, Visibility),
    Material(Handle<StandardMaterial>, MaterialValues),
    /// Bring back a removed entity and its children.
    Restore {
        snapshot: DynamicWorld,
        root: Entity,
        parent: Option<Entity>,
        editor: Vec<Entity>,
        scene_root: bool,
    },
}

#[derive(Clone, Copy, PartialEq)]
struct MaterialValues {
    color: Color,
    metallic: f32,
    roughness: f32,
}

impl From<&StandardMaterial> for MaterialValues {
    fn from(material: &StandardMaterial) -> Self {
        Self {
            color: material.base_color,
            metallic: material.metallic,
            roughness: material.perceptual_roughness,
        }
    }
}

#[derive(Resource, Default)]
pub struct History {
    undo: Vec<Change>,
    redo: Vec<Change>,
    transforms: EntityHashMap<Transform>,
    editor: EntityHashSet,
    epoch: u32,
    visibility: EntityHashMap<Visibility>,
    materials: std::collections::HashMap<AssetId<StandardMaterial>, MaterialValues>,
}

impl History {
    fn push(&mut self, change: Change) {
        self.undo.push(change);
        if self.undo.len() > MAX_STEPS {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Records what changed since the last scan (when `record`) and remembers the current state.
    fn scan(&mut self, world: &mut World, record: bool) {
        let (entities, _) = scene_store::scene_entity_ids(world);
        let mut moved = Vec::new();
        let mut visibility = EntityHashMap::default();
        let mut materials = std::collections::HashMap::new();
        for &entity in &entities {
            if let Some(&value) = world.get::<Visibility>(entity) {
                visibility.insert(entity, value);
                if record
                    && let Some(&previous) = self.visibility.get(&entity)
                    && previous != value
                {
                    self.push(Change::Visibility(entity, previous));
                    world.resource_mut::<ViewerState>().unsaved_edits = true;
                }
            }
            if let Some(handle) = world.get::<MeshMaterial3d<StandardMaterial>>(entity)
                && let Some(material) = world
                    .get_resource::<Assets<StandardMaterial>>()
                    .and_then(|assets| assets.get(handle.id()))
            {
                let value = MaterialValues::from(material);
                if materials.insert(handle.id(), value).is_none()
                    && record
                    && let Some(&previous) = self.materials.get(&handle.id())
                    && previous != value
                {
                    self.push(Change::Material(handle.0.clone(), previous));
                }
            }
        }
        self.visibility = visibility;
        self.materials = materials;
        let mut transforms = EntityHashMap::default();
        for entity in entities {
            let Some(&now) = world.get::<Transform>(entity) else {
                continue;
            };
            if let Some(&before) = self.transforms.get(&entity)
                && before != now
            {
                moved.push((entity, before));
            }
            transforms.insert(entity, now);
        }
        let mut query = world.query_filtered::<Entity, With<EditorEntity>>();
        let editor: EntityHashSet = query.iter(world).collect();
        if record {
            if !moved.is_empty() || editor != self.editor {
                world.resource_mut::<ViewerState>().unsaved_edits = true;
            }
            if !moved.is_empty() {
                self.push(Change::Transforms(moved));
            }
            let mut spawned: Vec<_> = editor.difference(&self.editor).copied().collect();
            spawned.sort();
            for entity in spawned {
                self.push(Change::Despawn(entity));
            }
        }
        self.transforms = transforms;
        self.editor = editor;
    }

    /// Points older steps at the new IDs of entities that were brought back.
    fn remap(&mut self, map: &EntityHashMap<Entity>) {
        let id = |entity: &mut Entity| {
            if let Some(&new) = map.get(entity) {
                *entity = new;
            }
        };
        for change in self.undo.iter_mut().chain(self.redo.iter_mut()) {
            match change {
                Change::Transforms(list) => list.iter_mut().for_each(|(entity, _)| id(entity)),
                Change::Visibility(entity, _) | Change::Despawn(entity) => id(entity),
                Change::Material(_, _) => {}
                Change::Restore { parent, .. } => {
                    if let Some(parent) = parent {
                        id(parent);
                    }
                }
            }
        }
    }
}

pub fn track_changes(world: &mut World) {
    let mouse_down = world
        .get_resource::<ButtonInput<MouseButton>>()
        .is_some_and(|buttons| buttons.get_pressed().next().is_some());
    if mouse_down || world.resource::<WorldPreview>().testing() {
        return;
    }
    let epoch = world.resource::<ViewerState>().history_epoch;
    world.resource_scope(|world, mut history: Mut<History>| {
        let same_scene = history.epoch == epoch;
        if !same_scene {
            history.undo.clear();
            history.redo.clear();
            history.epoch = epoch;
        }
        history.scan(world, same_scene);
    });
}

pub fn shortcuts(world: &mut World) {
    if world.resource::<ViewerState>().egui_wants_keyboard {
        return;
    }
    let keys = world.resource::<ButtonInput<KeyCode>>();
    if !keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]) {
        return;
    }
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if keys.just_pressed(KeyCode::KeyZ) {
        step(world, !shift);
    } else if keys.just_pressed(KeyCode::KeyY) {
        step(world, false);
    }
}

pub fn undo(world: &mut World) {
    step(world, true);
}

pub fn redo(world: &mut World) {
    step(world, false);
}

fn step(world: &mut World, undo: bool) {
    if world.resource::<WorldPreview>().testing() {
        world
            .resource_mut::<ViewerState>()
            .log("Restore or keep the gravity test before undoing");
        return;
    }
    let message = world.resource_scope(|world, mut history: Mut<History>| {
        // Edits not scanned yet (e.g. typed this frame) become their own step first.
        history.scan(world, true);
        let change = if undo {
            history.undo.pop()
        } else {
            history.redo.pop()
        };
        let Some(change) = change else {
            return if undo {
                "Nothing to undo"
            } else {
                "Nothing to redo"
            };
        };
        if let Some(inverse) = apply(world, &mut history, change) {
            world.resource_mut::<ViewerState>().unsaved_edits = true;
            if undo {
                history.redo.push(inverse);
            } else {
                history.undo.push(inverse);
            }
        }
        history.scan(world, false);
        if undo { "Undo" } else { "Redo" }
    });
    world.resource_mut::<ViewerState>().log(message);
}

/// Call before despawning `entity` so the deletion can be undone.
pub fn record_delete(world: &mut World, entity: Entity) {
    if world.get_entity(entity).is_err() {
        return;
    }
    let change = snapshot(world, entity);
    world.resource_mut::<History>().push(change);
}

fn snapshot(world: &mut World, root: Entity) -> Change {
    let mut entities = HashSet::from([root]);
    // A glTF root respawns its own children from the asset.
    if world.get::<WorldAssetRoot>(root).is_none() {
        scene_store::collect_scene_children(world, root, &mut entities);
    }
    let editor = entities
        .iter()
        .copied()
        .filter(|entity| world.get::<EditorEntity>(*entity).is_some())
        .collect();
    let parent = world.get::<ChildOf>(root).map(ChildOf::parent);
    let scene_root = world.resource::<ViewerState>().root == Some(root);
    let registry = world.resource::<AppTypeRegistry>().clone();
    let registry = registry.read();
    let snapshot = scene_store::scene_builder(world, &registry)
        // Its children are part of the snapshot; respawning the file would duplicate them.
        .deny_component::<DynamicWorldRoot>()
        .extract_entities(entities.into_iter())
        .build();
    Change::Restore {
        snapshot,
        root,
        parent,
        editor,
        scene_root,
    }
}

fn apply(world: &mut World, history: &mut History, change: Change) -> Option<Change> {
    match change {
        Change::Visibility(entity, value) => {
            let mut current = world.get_mut::<Visibility>(entity)?;
            Some(Change::Visibility(
                entity,
                std::mem::replace(&mut *current, value),
            ))
        }
        Change::Material(handle, value) => {
            let mut assets = world.get_resource_mut::<Assets<StandardMaterial>>()?;
            let mut material = assets.get_mut(&handle)?;
            let inverse = MaterialValues::from(&*material);
            material.base_color = value.color;
            material.metallic = value.metallic;
            material.perceptual_roughness = value.roughness;
            Some(Change::Material(handle, inverse))
        }
        Change::Transforms(list) => {
            let mut inverse = Vec::new();
            for (entity, transform) in list {
                if let Some(mut current) = world.get_mut::<Transform>(entity) {
                    inverse.push((entity, *current));
                    *current = transform;
                }
            }
            (!inverse.is_empty()).then_some(Change::Transforms(inverse))
        }
        Change::Despawn(entity) => {
            world.get_entity(entity).ok()?;
            let inverse = snapshot(world, entity);
            let mut state = world.resource_mut::<ViewerState>();
            if state.selected == Some(entity) {
                state.selected = None;
            }
            if state.root == Some(entity) {
                state.root = None;
            }
            world.entity_mut(entity).despawn();
            Some(inverse)
        }
        Change::Restore {
            mut snapshot,
            root,
            parent,
            editor,
            scene_root,
        } => {
            let mut map = EntityHashMap::default();
            match parent.filter(|parent| world.get_entity(*parent).is_ok()) {
                Some(parent) => {
                    map.insert(parent, parent);
                }
                None => {
                    // The parent is gone; bring the entity back at the top level.
                    for entity in &mut snapshot.entities {
                        if entity.entity == root {
                            entity
                                .components
                                .retain(|component| !component.represents::<ChildOf>());
                        }
                    }
                }
            }
            if let Err(error) = snapshot.write_to_world(world, &mut map) {
                world
                    .resource_mut::<ViewerState>()
                    .log(format!("Cannot undo the deletion: {error}"));
                return None;
            }
            for old in editor {
                if let Some(&new) = map.get(&old) {
                    world.entity_mut(new).insert(EditorEntity);
                }
            }
            history.remap(&map);
            let new_root = *map.get(&root)?;
            let mut state = world.resource_mut::<ViewerState>();
            state.selected = Some(new_root);
            if scene_root {
                state.root = Some(new_root);
            }
            Some(Change::Despawn(new_root))
        }
    }
}
