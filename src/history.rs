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
    Transforms(Vec<(Entity, Transform)>),
    Parent(Entity, Option<Entity>, Transform),
    Despawn(Entity),
    Visibility(Entity, Visibility),
    Material(Handle<StandardMaterial>, MaterialValues),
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
    emissive: LinearRgba,
}

impl From<&StandardMaterial> for MaterialValues {
    fn from(material: &StandardMaterial) -> Self {
        Self {
            color: material.base_color,
            metallic: material.metallic,
            roughness: material.perceptual_roughness,
            emissive: material.emissive,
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
                    if world.get::<crate::scene::PrimitiveKind>(entity).is_some() {
                        world.resource_mut::<ViewerState>().unsaved_edits = true;
                    }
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
                Change::Parent(entity, parent, _) => {
                    id(entity);
                    if let Some(parent) = parent {
                        id(parent);
                    }
                }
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

pub fn reparent(world: &mut World, entity: Entity, parent: Option<Entity>) -> Result<(), String> {
    if world.resource::<WorldPreview>().testing() {
        return Err("Restore or keep the gravity test before moving an entity".into());
    }
    let root = world.resource::<ViewerState>().root;
    let document_root = root.filter(|root| world.get::<DynamicWorldRoot>(*root).is_some());
    let parent = parent.or(document_root);
    let (entities, _) = scene_store::scene_entity_ids(world);
    if root == Some(entity) || !entities.contains(&entity) {
        return Err("Only editable scene entities can be moved".into());
    }
    if let Some(parent) = parent
        && parent != document_root.unwrap_or(Entity::PLACEHOLDER)
        && (!entities.contains(&parent) || world.get::<WorldAssetRoot>(parent).is_some())
    {
        return Err("Choose an editable parent outside imported models".into());
    }
    let mut ancestor = parent;
    while let Some(current) = ancestor {
        if current == entity {
            return Err("An entity cannot become its own ancestor".into());
        }
        ancestor = world.get::<ChildOf>(current).map(ChildOf::parent);
    }
    let previous = parent_state(world, entity).ok_or("Entity has no Transform")?;
    if previous.0 == parent {
        return Ok(());
    }
    let global = world
        .get::<GlobalTransform>(entity)
        .ok_or("Entity has no world transform")?;
    let parent_global = match parent {
        Some(parent) => *world
            .get::<GlobalTransform>(parent)
            .ok_or("Parent has no world transform")?,
        None => GlobalTransform::IDENTITY,
    };
    if !parent_global.affine().matrix3.determinant().is_finite()
        || parent_global.affine().matrix3.determinant().abs() < f32::EPSILON
    {
        return Err("Parent has a non-invertible transform".into());
    }
    let next = global.reparented_to(&parent_global);
    let reconstructed = parent_global.mul_transform(next).affine();
    let original = global.affine();
    if !reconstructed.abs_diff_eq(original, 0.001) {
        return Err("The new parent would shear this entity".into());
    }
    world.resource_scope(|world, mut history: Mut<History>| {
        history.scan(world, true);
        set_parent(world, entity, parent, next);
        history.push(Change::Parent(entity, previous.0, previous.1));
        history.scan(world, false);
    });
    let mut state = world.resource_mut::<ViewerState>();
    state.unsaved_edits = true;
    state.log("Changed entity parent");
    Ok(())
}

fn parent_state(world: &World, entity: Entity) -> Option<(Option<Entity>, Transform)> {
    Some((
        world.get::<ChildOf>(entity).map(ChildOf::parent),
        *world.get::<Transform>(entity)?,
    ))
}

fn set_parent(world: &mut World, entity: Entity, parent: Option<Entity>, transform: Transform) {
    let mut entity = world.entity_mut(entity);
    entity.insert(transform);
    match parent {
        Some(parent) => {
            entity.insert(ChildOf(parent));
        }
        None => {
            entity.remove::<ChildOf>();
        }
    }
}

pub fn record_delete(world: &mut World, entity: Entity) {
    if world.get_entity(entity).is_err() {
        return;
    }
    let change = snapshot(world, entity);
    world.resource_mut::<History>().push(change);
}

fn snapshot(world: &mut World, root: Entity) -> Change {
    let mut entities = HashSet::from([root]);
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
            material.emissive = value.emissive;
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
        Change::Parent(entity, parent, transform) => {
            let previous = parent_state(world, entity)?;
            let parent = parent.filter(|&parent| world.get_entity(parent).is_ok());
            set_parent(world, entity, parent, transform);
            Some(Change::Parent(entity, previous.0, previous.1))
        }
        Change::Despawn(entity) => {
            world.get_entity(entity).ok()?;
            let inverse = snapshot(world, entity);
            let mut state = world.resource_mut::<ViewerState>();
            if state.selected == Some(entity) {
                state.select(None);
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
            state.select(Some(new_root));
            if scene_root {
                state.root = Some(new_root);
            }
            Some(Change::Despawn(new_root))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reparent_preserves_world_pose_and_undoes_without_a_second_transform_step() {
        let mut world = World::new();
        world.init_resource::<ViewerState>();
        world.init_resource::<History>();
        world.init_resource::<WorldPreview>();

        let first = world
            .spawn((
                EditorEntity,
                Transform::from_xyz(1.0, 0.0, 0.0),
                GlobalTransform::from_translation(Vec3::X),
            ))
            .id();
        let second = world
            .spawn((
                EditorEntity,
                Transform::from_xyz(5.0, 0.0, 0.0),
                GlobalTransform::from_translation(Vec3::X * 5.0),
            ))
            .id();
        let child = world
            .spawn((
                EditorEntity,
                ChildOf(first),
                Transform::from_xyz(2.0, 0.0, 0.0),
                GlobalTransform::from_translation(Vec3::X * 3.0),
            ))
            .id();

        assert!(reparent(&mut world, first, Some(child)).is_err());
        reparent(&mut world, child, Some(second)).unwrap();
        assert_eq!(parent_state(&world, child).unwrap().0, Some(second));
        assert_eq!(
            world.get::<Transform>(child).unwrap().translation,
            Vec3::NEG_X * 2.0
        );
        undo(&mut world);
        assert_eq!(parent_state(&world, child).unwrap().0, Some(first));
        assert_eq!(
            world.get::<Transform>(child).unwrap().translation,
            Vec3::X * 2.0
        );
        redo(&mut world);
        assert_eq!(parent_state(&world, child).unwrap().0, Some(second));
    }
}
