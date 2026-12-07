use bevy::{
    camera::primitives::{Aabb, MeshAabb},
    prelude::*,
};

use crate::scene::{EditorEntity, ViewerState};

#[derive(Clone, Copy)]
pub struct Bounds {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds {
    pub fn size(self) -> Vec3 {
        self.max - self.min
    }

    pub fn center(self) -> Vec3 {
        self.min.midpoint(self.max)
    }

    pub fn exceeds(self, limit: f32) -> bool {
        self.size().max_element() > limit
    }
}

pub fn mesh_bounds(transform: &GlobalTransform, aabb: &Aabb) -> Bounds {
    let center = transform.transform_point(aabb.center.into());
    let affine = transform.affine();
    let half = affine.matrix3.x_axis.abs() * aabb.half_extents.x
        + affine.matrix3.y_axis.abs() * aabb.half_extents.y
        + affine.matrix3.z_axis.abs() * aabb.half_extents.z;
    let half = Vec3::from(half);
    Bounds {
        min: center - half,
        max: center + half,
    }
}

pub fn in_scene(world: &World, entity: Entity) -> bool {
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

fn is_under(world: &World, entity: Entity, root: Entity) -> bool {
    let mut current = entity;
    loop {
        if current == root {
            return true;
        }
        let Some(parent) = world.get::<ChildOf>(current) else {
            return false;
        };
        current = parent.parent();
    }
}

fn current_transform(world: &World, entity: Entity) -> Option<GlobalTransform> {
    let local = *world.get::<Transform>(entity)?;
    let Some(parent) = world.get::<ChildOf>(entity) else {
        return Some(GlobalTransform::from(local));
    };
    Some(current_transform(world, parent.parent())?.mul_transform(local))
}

pub fn bounds(world: &mut World, root: Option<Entity>) -> Option<Bounds> {
    let mut parts = world.query::<(Entity, &Mesh3d, Option<&Aabb>)>();
    let meshes = world.get_resource::<Assets<Mesh>>();
    parts
        .iter(world)
        .filter(|(entity, _, _)| {
            root.map_or_else(
                || in_scene(world, *entity),
                |root| is_under(world, *entity, root),
            )
        })
        .filter_map(|(entity, mesh, aabb)| {
            let aabb = aabb.copied().or_else(|| meshes?.get(&mesh.0)?.get_aabb())?;
            Some(mesh_bounds(&current_transform(world, entity)?, &aabb))
        })
        .filter(|bounds| bounds.min.is_finite() && bounds.max.is_finite())
        .reduce(|a, b| Bounds {
            min: a.min.min(b.min),
            max: a.max.max(b.max),
        })
}

#[derive(Clone, Copy)]
struct GravityDrop {
    entity: Entity,
    original: Vec3,
    down: Vec3,
    distance: f32,
    elapsed: f32,
    anchor: Vec3,
    extent: f32,
    settled: bool,
}

#[derive(Resource)]
pub struct WorldPreview {
    pub max_size: f32,
    pub last_bounds: Option<Bounds>,
    pub gravity: f32,
    pub floor: f32,
    drop: Option<GravityDrop>,
}

impl Default for WorldPreview {
    fn default() -> Self {
        Self {
            max_size: 1_000.0,
            last_bounds: None,
            gravity: 9.81,
            floor: 0.0,
            drop: None,
        }
    }
}

impl WorldPreview {
    pub fn gravity_status(&self) -> &'static str {
        match self.drop {
            Some(drop) if drop.settled => "Settled",
            Some(_) => "Falling",
            None => "Ready",
        }
    }

    pub fn active(&self) -> bool {
        self.drop.is_some_and(|drop| !drop.settled)
    }

    pub fn testing(&self) -> bool {
        self.drop.is_some()
    }

    pub fn overrides(&self, entity: Entity) -> bool {
        self.drop.is_some_and(|drop| drop.entity == entity)
    }
}

pub fn inspect_world(world: &mut World, fit_camera: bool) -> Option<Bounds> {
    let result = bounds(world, None);
    world.resource_mut::<WorldPreview>().last_bounds = result;
    if fit_camera && let Some(bounds) = result {
        let extent = bounds.size().max_element();
        let mut state = world.resource_mut::<ViewerState>();
        state.camera.target = bounds.center();
        let distance = (extent * 1.65).clamp(1.5, crate::camera::MAX_DISTANCE);
        state.camera.distance = distance;
        if let Some(mut view) = world.get_resource_mut::<crate::preview::ViewSettings>() {
            view.far = view.far.max((distance + extent).min(5_000.0));
        }
    }
    result
}

pub fn start_gravity(
    world: &mut World,
    entity: Entity,
    gravity: Option<f32>,
    floor: Option<f32>,
) -> Result<&'static str, String> {
    if !in_scene(world, entity) {
        return Err("Choose a scene entity".into());
    }
    let settings = world.resource::<WorldPreview>();
    if settings.testing() {
        return Err("Restore or keep the current gravity test first".into());
    }
    let floor = floor.unwrap_or(settings.floor);
    let bounds = bounds(world, Some(entity)).ok_or("Selected entity has no 3D mesh bounds")?;
    let distance = bounds.min.y - floor;
    if distance <= 0.001 || !distance.is_finite() {
        return Err("Raise the selection above the test floor first".into());
    }
    let original = world
        .get::<Transform>(entity)
        .ok_or("Entity has no transform")?
        .translation;
    let down = match world.get::<ChildOf>(entity) {
        Some(parent) => current_transform(world, parent.parent())
            .ok_or("Parent has no world transform")?
            .affine()
            .inverse()
            .transform_vector3(Vec3::NEG_Y),
        None => Vec3::NEG_Y,
    };
    if !down.is_finite() || !original.is_finite() {
        return Err("The selected transform cannot be simulated".into());
    }
    let settings = &mut *world.resource_mut::<WorldPreview>();
    settings.gravity = gravity.unwrap_or(settings.gravity);
    settings.floor = floor;
    settings.drop = Some(GravityDrop {
        entity,
        original,
        down,
        distance,
        elapsed: 0.0,
        extent: bounds.size().max_element().clamp(2.0, 120.0),
        anchor: Vec3::new(bounds.center().x, floor, bounds.center().z),
        settled: false,
    });
    Ok("Falling")
}

pub fn finish_gravity(world: &mut World, keep: bool) -> bool {
    let Some(drop) = world.resource_mut::<WorldPreview>().drop.take() else {
        return false;
    };
    if !keep && let Some(mut transform) = world.get_mut::<Transform>(drop.entity) {
        transform.translation = drop.original;
    }
    true
}

pub fn tick_gravity(
    time: Res<Time>,
    mut preview: ResMut<WorldPreview>,
    mut transforms: Query<&mut Transform>,
    mut gizmos: Gizmos,
) {
    let gravity = preview.gravity;
    let Some(drop) = &mut preview.drop else {
        return;
    };
    let Ok(mut transform) = transforms.get_mut(drop.entity) else {
        preview.drop = None;
        return;
    };
    if !drop.settled {
        drop.elapsed += time.delta_secs();
        let offset = 0.5 * gravity * drop.elapsed.powi(2);
        drop.settled = offset >= drop.distance;
        transform.translation = drop.original + drop.down * offset.min(drop.distance);
    }
    let x = Vec3::X * drop.extent;
    let z = Vec3::Z * drop.extent;
    let color = Color::srgb(0.36, 0.85, 0.74);
    let corners = [
        drop.anchor - x - z,
        drop.anchor + x - z,
        drop.anchor + x + z,
        drop.anchor - x + z,
    ];
    for index in 0..4 {
        gizmos.line(corners[index], corners[(index + 1) % 4], color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_bounds_respect_rotation_and_scale() {
        let transform = GlobalTransform::from(
            Transform::from_xyz(5.0, 2.0, 0.0)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::new(2.0, 1.0, 1.0)),
        );
        let aabb = Aabb::from_min_max(-Vec3::ONE, Vec3::ONE);
        let bounds = mesh_bounds(&transform, &aabb);
        assert!(
            bounds
                .center()
                .abs_diff_eq(Vec3::new(5.0, 2.0, 0.0), 0.0001)
        );
        assert!(bounds.size().abs_diff_eq(Vec3::new(2.0, 4.0, 2.0), 0.0001));
        assert!(bounds.exceeds(3.0));
    }
}
