use crate::{
    camera::EditorCamera3d,
    scene::{ContentKind, ViewerState},
};
use bevy::{animation::RepeatAnimation, gltf::Gltf, prelude::*};

#[derive(Component)]
pub struct PreviewSun;

#[derive(Resource)]
pub struct ViewSettings {
    pub azimuth: f32,
    pub elevation: f32,
    pub sun_color: [f32; 3],
    pub prefer_scene_sun: bool,
    pub shadows: bool,
    pub far: f32,
}

impl Default for ViewSettings {
    fn default() -> Self {
        Self {
            azimuth: 35.0,
            elevation: 50.0,
            sun_color: [1.0, 0.95, 0.88],
            prefer_scene_sun: true,
            shadows: false,
            far: 500.0,
        }
    }
}

pub fn update_view_settings(
    state: Res<ViewerState>,
    settings: Res<ViewSettings>,
    mut sun: Query<(&mut DirectionalLight, &mut Transform), With<PreviewSun>>,
    scene_suns: Query<(), (With<DirectionalLight>, Without<PreviewSun>)>,
    mut cameras: Query<&mut Projection, With<EditorCamera3d>>,
) {
    for (mut light, mut transform) in &mut sun {
        light.illuminance =
            if state.sun_enabled && !(settings.prefer_scene_sun && !scene_suns.is_empty()) {
                state.sun_illuminance
            } else {
                0.0
            };
        light.color = Color::srgb(
            settings.sun_color[0],
            settings.sun_color[1],
            settings.sun_color[2],
        );
        light.shadow_maps_enabled = settings.shadows;
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            settings.azimuth.to_radians(),
            -settings.elevation.to_radians(),
            0.0,
        );
    }
    for mut projection in &mut cameras {
        if let Projection::Perspective(perspective) = &mut *projection {
            perspective.far = settings.far;
        }
    }
}

#[derive(Resource)]
pub struct AnimationPreview {
    source: Option<(Entity, std::path::PathBuf)>,
    gltf: Option<Handle<Gltf>>,
    graph: Option<Handle<AnimationGraph>>,
    nodes: Vec<AnimationNodeIndex>,
    pub clips: Vec<(String, f32)>,
    pub selected: usize,
    pub playing: bool,
    pub speed: f32,
    pub looping: bool,
    pub reverse: bool,
    pub position: f32,
    pub seek: Option<f32>,
    pub restart: bool,
    pub targets: usize,
}

impl Default for AnimationPreview {
    fn default() -> Self {
        Self {
            source: None,
            gltf: None,
            graph: None,
            nodes: Vec::new(),
            clips: Vec::new(),
            selected: 0,
            playing: false,
            speed: 1.0,
            looping: true,
            reverse: false,
            position: 0.0,
            seek: None,
            restart: false,
            targets: 0,
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct AnimationAssets<'w> {
    server: Res<'w, AssetServer>,
    gltfs: Res<'w, Assets<Gltf>>,
    clips: Res<'w, Assets<AnimationClip>>,
    graphs: ResMut<'w, Assets<AnimationGraph>>,
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct AnimationEntities<'w, 's> {
    children: Query<'w, 's, &'static Children>,
    model_roots: Query<'w, 's, &'static bevy::world_serialization::WorldAssetRoot>,
    parents: Query<'w, 's, &'static ChildOf>,
    players: Query<
        'w,
        's,
        (
            &'static mut AnimationPlayer,
            Option<&'static AnimationGraphHandle>,
        ),
    >,
}

pub fn update_animations(
    mut commands: Commands,
    state: Res<ViewerState>,
    mut preview: ResMut<AnimationPreview>,
    assets: AnimationAssets,
    entities: AnimationEntities,
) {
    let AnimationAssets {
        server,
        gltfs,
        clips,
        mut graphs,
    } = assets;
    let AnimationEntities {
        children,
        parents,
        model_roots,
        mut players,
    } = entities;
    let source = state
        .root
        .zip(state.source_path.clone())
        .filter(|_| state.kind == ContentKind::Model3d);
    let source = source.or_else(|| {
        let root = state.root?;
        let selected = state.selected.unwrap_or(root);
        let entity = std::iter::once(selected)
            .chain(parents.iter_ancestors(selected))
            .find(|e| model_roots.contains(*e))
            .or_else(|| {
                children
                    .iter_descendants(root)
                    .find(|e| model_roots.contains(*e))
            })?;
        let path = server.get_path(model_roots.get(entity).ok()?.id())?;
        Some((entity, path.path().to_path_buf()))
    });
    if source != preview.source {
        if let Some((previous, _)) = &preview.source
            && let Some(graph) = &preview.graph
        {
            for entity in std::iter::once(*previous).chain(children.iter_descendants(*previous)) {
                if let Ok((mut player, Some(active))) = players.get_mut(entity)
                    && active.0 == *graph
                {
                    player.stop_all();
                }
            }
        }
        *preview = AnimationPreview::default();
        preview.source = source.clone();
        if let Some((_, path)) = source {
            preview.gltf = Some(server.load_builder().override_unapproved().load(path));
        }
    }
    let Some((root, _)) = &preview.source else {
        return;
    };
    let root = *root;
    if preview.graph.is_none() {
        let Some(gltf) = preview.gltf.as_ref().and_then(|handle| gltfs.get(handle)) else {
            return;
        };
        if !gltf.animations.iter().all(|handle| clips.contains(handle)) {
            return;
        }
        preview.clips = gltf
            .animations
            .iter()
            .enumerate()
            .map(|(index, handle)| {
                let name = gltf
                    .named_animations
                    .iter()
                    .find(|(_, named)| *named == handle)
                    .map(|(name, _)| name.to_string())
                    .unwrap_or_else(|| format!("Clip {}", index + 1));
                (name, clips.get(handle).map_or(0.0, AnimationClip::duration))
            })
            .collect();
        let (graph, nodes) = AnimationGraph::from_clips(gltf.animations.clone());
        preview.graph = Some(graphs.add(graph));
        preview.nodes = nodes;
    }
    let Some(&node) = preview.nodes.get(preview.selected) else {
        return;
    };
    let graph = preview.graph.as_ref().unwrap().clone();
    let mut position = None;
    let mut targets = 0;
    for entity in std::iter::once(root).chain(children.iter_descendants(root)) {
        let Ok((mut player, current_graph)) = players.get_mut(entity) else {
            continue;
        };
        targets += 1;
        if current_graph.is_none_or(|current| current.0 != graph) {
            commands
                .entity(entity)
                .insert(AnimationGraphHandle(graph.clone()));
            player.stop_all();
        }
        if preview.restart {
            player.stop_all();
        }
        let active = player.play(node);
        active
            .set_speed(if preview.reverse {
                -preview.speed
            } else {
                preview.speed
            })
            .set_repeat(if preview.looping {
                RepeatAnimation::Forever
            } else {
                RepeatAnimation::Never
            });
        if let Some(time) = preview.seek {
            active.set_seek_time(time);
        }
        if preview.playing {
            active.resume();
        } else {
            active.pause();
        }
        position.get_or_insert(active.seek_time());
    }
    preview.targets = targets;
    if let Some(position) = position {
        preview.position = position;
    }
    if targets > 0 {
        preview.seek = None;
        preview.restart = false;
    }
}

pub fn update_idle_mode(
    state: Res<ViewerState>,
    preview: Res<AnimationPreview>,
    atlas: Res<AtlasPreview>,
    world_preview: Res<crate::world_tools::WorldPreview>,
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<bevy::winit::WinitSettings>,
) {
    use bevy::winit::UpdateMode;
    let active = state.playing
        || preview.playing
        || (atlas.enabled && atlas.playing && state.kind == ContentKind::Image2d)
        || world_preview.active()
        || state.drag != crate::scene::ViewportDrag::None
        || keys.get_pressed().next().is_some();
    settings.focused_mode = if active {
        UpdateMode::Continuous
    } else {
        UpdateMode::reactive(std::time::Duration::from_millis(100))
    };
    settings.unfocused_mode = UpdateMode::reactive_low_power(std::time::Duration::from_millis(250));
}

#[derive(Resource)]
pub struct AtlasPreview {
    pub enabled: bool,
    pub columns: u32,
    pub rows: u32,
    pub frame: u32,
    pub fps: f32,
    pub playing: bool,
    pub looping: bool,
    root: Option<Entity>,
    elapsed: f32,
}

impl Default for AtlasPreview {
    fn default() -> Self {
        Self {
            enabled: false,
            columns: 4,
            rows: 1,
            frame: 0,
            fps: 12.0,
            playing: false,
            looping: true,
            root: None,
            elapsed: 0.0,
        }
    }
}

fn atlas_rect(size: UVec2, columns: u32, rows: u32, frame: u32) -> Rect {
    let cell = size.as_vec2() / Vec2::new(columns as f32, rows as f32);
    let start = Vec2::new((frame % columns) as f32, (frame / columns) as f32) * cell;
    Rect::from_corners(start, start + cell)
}

pub fn update_atlas(
    state: Res<ViewerState>,
    mut preview: ResMut<AtlasPreview>,
    time: Res<Time>,
    images: Res<Assets<Image>>,
    mut sprites: Query<&mut Sprite>,
) {
    let root = state.root.filter(|_| state.kind == ContentKind::Image2d);
    if preview.root != root {
        preview.root = root;
        preview.frame = 0;
        preview.elapsed = 0.0;
        preview.playing = false;
    }
    let Some(root) = root else {
        return;
    };
    let Ok(mut sprite) = sprites.get_mut(root) else {
        return;
    };
    let Some(image) = images.get(&sprite.image) else {
        return;
    };
    let size = image.size();
    let columns = preview.columns.min(size.x).max(1);
    let rows = preview.rows.min(size.y).max(1);
    let total = columns * rows;
    let mut frame = preview.frame.min(total - 1);
    if preview.enabled && preview.playing {
        let frames = preview.elapsed + time.delta_secs() * preview.fps;
        preview.elapsed = frames.fract();
        let next = frame.saturating_add(frames as u32);
        frame = if preview.looping {
            next % total
        } else {
            next.min(total - 1)
        };
        if !preview.looping && frame == total - 1 {
            preview.playing = false;
        }
    }
    preview.frame = frame;
    let rect = preview
        .enabled
        .then(|| atlas_rect(size, columns, rows, frame));
    if sprite.rect != rect {
        sprite.rect = rect;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spritesheet_selects_cells_in_row_major_order() {
        let actual = atlas_rect(UVec2::new(128, 64), 4, 2, 6);
        assert_eq!(actual.min, Vec2::new(64.0, 32.0));
        assert_eq!(actual.max, Vec2::new(96.0, 64.0));
    }
}
