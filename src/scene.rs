use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use bevy::{
    gizmos::config::GizmoConfigGroup,
    gltf::GltfAssetLabel,
    prelude::*,
    world_serialization::{DynamicWorldRoot, WorldAssetRoot},
};

use crate::camera::{CameraRig, EditorCamera2d, EditorCamera3d};

#[derive(Component)]
pub struct EditorEntity;

#[derive(Default, Reflect, GizmoConfigGroup)]
pub struct TransformGizmos;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ContentKind {
    #[default]
    Empty,
    Model3d,
    Image2d,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditorTool {
    #[default]
    Select,
    Move,
    Rotate,
    Scale,
}

impl EditorTool {
    pub fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Move => "Move",
            Self::Rotate => "Rotate",
            Self::Scale => "Scale",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AxisLock {
    X,
    Y,
    Z,
}

impl AxisLock {
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
        }
    }

    pub fn unit_vec(self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ViewportDrag {
    #[default]
    None,
    Freelook,
    Orbit,
    Pan,
    Zoom,
    Gizmo,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum BottomTab {
    #[default]
    Project,
    Animation,
    Assets,
    Console,
    Agents,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Workspace {
    ThreeD,
    TwoD,
    Render,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum InspectorTab {
    #[default]
    Entity,
    Render,
}

#[derive(
    Component, Clone, Copy, PartialEq, Eq, Debug, Reflect, serde::Deserialize, serde::Serialize,
)]
#[reflect(Component, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrimitiveKind {
    Cube,
    Sphere,
    Plane,
    PointLight,
    DirectionalLight,
    Empty,
}

#[derive(Clone, Component, Reflect)]
#[reflect(Component)]
pub struct PrimitiveMaterial {
    color: Color,
    metallic: f32,
    roughness: f32,
    emissive: LinearRgba,
}

impl PrimitiveMaterial {
    pub fn from_material(material: &StandardMaterial) -> Self {
        Self {
            color: material.base_color,
            metallic: material.metallic,
            roughness: material.perceptual_roughness,
            emissive: material.emissive,
        }
    }

    fn apply(&self, material: &mut StandardMaterial) {
        material.base_color = self.color;
        material.metallic = self.metallic;
        material.perceptual_roughness = self.roughness;
        material.emissive = self.emissive;
    }
}

#[derive(Clone, Debug)]
pub struct AssetEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_directory: bool,
}

#[derive(Resource)]
pub struct ViewerState {
    pub source_path: Option<PathBuf>,
    pub scene_path: Option<PathBuf>,
    pub scene_tabs: Vec<PathBuf>,
    pub display_name: String,
    pub kind: ContentKind,
    pub workspace_override: Option<Workspace>,
    pub frame_image: bool,
    pub root: Option<Entity>,
    pub selected: Option<Entity>,
    pub additional_selection: Vec<Entity>,
    pub selection_mode: bool,
    pub drag_origins: Vec<(Entity, Transform)>,
    pub drag_delta: Vec2,
    pub snap: bool,
    pub status: String,
    pub camera: CameraRig,
    pub tool: EditorTool,
    pub drag: ViewportDrag,
    pub gizmo_axis: Option<AxisLock>,
    pub playing: bool,
    pub show_grid: bool,
    pub show_axes: bool,
    pub show_gizmos: bool,
    pub show_help: bool,
    pub hierarchy_width: f32,
    pub inspector_width: f32,
    pub content_height: f32,
    pub show_hierarchy: bool,
    pub show_inspector: bool,
    pub show_content: bool,
    pub content_collapsed: bool,
    pub content_floating: bool,
    pub show_settings: bool,
    pub show_game_settings: bool,
    pub game_path_input: String,
    pub sun_enabled: bool,
    pub sun_illuminance: f32,
    pub ambient_edited: bool,
    pub default_spawn_scale: f32,
    pub bottom_tab: BottomTab,
    pub inspector_tab: InspectorTab,
    pub scene_filter: String,
    pub project_dir: PathBuf,
    pub project_root: PathBuf,
    pub pending_scene: Option<crate::scene_store::PendingScene>,
    pub load_status: &'static str,
    pub disk_conflict: bool,
    pub unsaved_edits: bool,
    pub scene_modified: Option<std::time::SystemTime>,
    pub history_epoch: u32,
    pub scanned_assets: Vec<AssetEntry>,
    pub console_logs: Vec<String>,
    pub console_command: String,
    pub console_filter: String,
    pub egui_wants_keyboard: bool,
    pub spawn_counter: u32,
}

impl Default for ViewerState {
    fn default() -> Self {
        let mut state = Self {
            source_path: None,
            scene_path: None,
            scene_tabs: Vec::new(),
            display_name: String::new(),
            kind: ContentKind::Empty,
            workspace_override: None,
            frame_image: false,
            root: None,
            selected: None,
            additional_selection: Vec::new(),
            selection_mode: false,
            drag_origins: Vec::new(),
            drag_delta: Vec2::ZERO,
            snap: false,
            status: "Choose or create a project to begin".into(),
            camera: CameraRig::default(),
            tool: EditorTool::Select,
            drag: ViewportDrag::None,
            gizmo_axis: None,
            playing: false,
            show_grid: true,
            show_axes: true,
            show_gizmos: true,
            show_help: false,
            hierarchy_width: 268.0,
            inspector_width: 304.0,
            content_height: 248.0,
            show_hierarchy: true,
            show_inspector: true,
            show_content: true,
            content_collapsed: false,
            content_floating: false,
            show_settings: false,
            show_game_settings: false,
            game_path_input: String::new(),
            sun_enabled: true,
            sun_illuminance: 10_000.0,
            ambient_edited: false,
            default_spawn_scale: 1.0,
            bottom_tab: BottomTab::Project,
            inspector_tab: InspectorTab::Entity,
            scene_filter: String::new(),
            project_dir: PathBuf::new(),
            project_root: PathBuf::new(),
            pending_scene: None,
            load_status: "idle",
            disk_conflict: false,
            unsaved_edits: false,
            scene_modified: None,
            history_epoch: 0,
            scanned_assets: Vec::new(),
            console_logs: vec!["[VORBE] Choose or create a project to begin".into()],
            console_command: String::new(),
            console_filter: String::new(),
            egui_wants_keyboard: false,
            spawn_counter: 0,
        };
        state.refresh_project_assets();
        state
    }
}

impl ViewerState {
    pub fn workspace(&self) -> Workspace {
        self.workspace_override.unwrap_or(match self.kind {
            ContentKind::Image2d => Workspace::TwoD,
            _ => Workspace::ThreeD,
        })
    }

    pub fn set_workspace(&mut self, workspace: Workspace) {
        self.workspace_override = Some(workspace);
        self.drag = ViewportDrag::None;
        self.drag_origins.clear();
        self.gizmo_axis = None;
    }

    pub fn select(&mut self, entity: Option<Entity>) {
        self.selected = entity;
        self.additional_selection.clear();
    }

    pub fn selected_entities(&self) -> impl Iterator<Item = Entity> + '_ {
        self.selected
            .into_iter()
            .chain(self.additional_selection.iter().copied())
    }

    pub fn toggle_selection(&mut self, entity: Entity) {
        if self.selected == Some(entity) {
            self.selected = self.additional_selection.pop();
        } else if let Some(index) = self
            .additional_selection
            .iter()
            .position(|&other| other == entity)
        {
            self.additional_selection.remove(index);
        } else if let Some(active) = self.selected.replace(entity) {
            self.additional_selection.push(active);
        }
    }

    pub fn remember_scene(&mut self, path: &Path) {
        if !self.scene_tabs.iter().any(|tab| tab == path) {
            if self.scene_tabs.len() == 16 {
                self.scene_tabs.remove(0);
            }
            self.scene_tabs.push(path.to_path_buf());
        }
    }

    pub fn log(&mut self, message: impl Into<String>) {
        let msg = message.into();
        self.status = msg.clone();
        self.push_console(format!("[VORBE] {msg}"));
    }

    pub fn push_console(&mut self, line: String) {
        self.console_logs.push(line);
        if self.console_logs.len() > 200 {
            let drain_count = self.console_logs.len() - 200;
            self.console_logs.drain(0..drain_count);
        }
    }

    pub fn refresh_project_assets(&mut self) {
        self.scanned_assets = scan_directory(&self.project_dir);
    }
}

pub fn classify_asset_path(path: &Path) -> Option<ContentKind> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    match ext.as_str() {
        "gltf" | "glb" => Some(ContentKind::Model3d),
        "png" | "jpg" | "jpeg" => Some(ContentKind::Image2d),
        "rs" | "toml" | "ron" | "json" | "wgsl" | "wesl" | "material" | "md" => {
            Some(ContentKind::Empty)
        }
        _ => None,
    }
}

pub fn scan_directory(dir: &Path) -> Vec<AssetEntry> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() && !path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Asset")
            .to_string();
        let is_directory = path.is_dir();
        items.push(AssetEntry {
            name,
            path,
            is_directory,
        });
    }
    items.sort_by(|a, b| {
        b.is_directory.cmp(&a.is_directory).then_with(|| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        })
    });
    items
}

pub fn matches_filter(name: &str, filter: &str) -> bool {
    let trimmed = filter.trim();
    if trimmed.is_empty() {
        return true;
    }
    name.to_ascii_lowercase()
        .contains(&trimmed.to_ascii_lowercase())
}

pub fn apply_tool_drag(
    tool: EditorTool,
    transform: &mut Transform,
    drag_delta: Vec2,
    cam_right: Vec3,
    cam_up: Vec3,
    distance: f32,
    axis_lock: Option<AxisLock>,
) {
    match tool {
        EditorTool::Select => {}
        EditorTool::Move => {
            let scale = distance.max(0.5) * 0.002;
            let free_delta = (cam_right * drag_delta.x - cam_up * drag_delta.y) * scale;
            let delta = if let Some(axis) = axis_lock {
                let axis_vec = axis.unit_vec();
                axis_vec * free_delta.dot(axis_vec)
            } else {
                free_delta
            };
            transform.translation += delta;
        }
        EditorTool::Rotate => {
            let delta_rot = if let Some(axis) = axis_lock {
                let angle = (drag_delta.x - drag_delta.y) * 0.01;
                Quat::from_axis_angle(axis.unit_vec(), angle)
            } else {
                Quat::from_axis_angle(Vec3::Y, drag_delta.x * 0.01)
                    * Quat::from_axis_angle(cam_right, drag_delta.y * 0.01)
            };
            transform.rotation = (delta_rot * transform.rotation).normalize();
        }
        EditorTool::Scale => {
            let factor = (1.0 + (drag_delta.x - drag_delta.y) * 0.005).clamp(0.5, 2.0);
            match axis_lock {
                Some(AxisLock::X) => transform.scale.x *= factor,
                Some(AxisLock::Y) => transform.scale.y *= factor,
                Some(AxisLock::Z) => transform.scale.z *= factor,
                None => transform.scale *= factor,
            }
            transform.scale = transform
                .scale
                .clamp(Vec3::splat(0.01), Vec3::splat(1000.0));
        }
    }
}

pub fn pick_asset(start_dir: Option<&Path>) -> Option<PathBuf> {
    let mut dialog = rfd::FileDialog::new()
        .add_filter(
            "VORBE supported assets",
            &["gltf", "glb", "png", "jpg", "jpeg", "scn", "scn.ron"],
        )
        .add_filter("3D scenes", &["gltf", "glb"])
        .add_filter("2D images", &["png", "jpg", "jpeg"])
        .add_filter("Bevy scenes", &["scn", "scn.ron"]);
    if let Some(start_dir) = start_dir {
        dialog = dialog.set_directory(start_dir);
    }
    dialog.pick_file()
}

pub fn pick_folder() -> Option<PathBuf> {
    rfd::FileDialog::new().pick_folder()
}

pub fn update_loaded_scene_view(
    mut state: ResMut<ViewerState>,
    scene_roots: Query<&DynamicWorldRoot>,
    children: Query<&Children>,
    sprites: Query<(), With<Sprite>>,
    meshes: Query<(), With<Mesh3d>>,
    mut cameras: Query<&mut Camera>,
) {
    let Some(root) = state.root.filter(|root| scene_roots.get(*root).is_ok()) else {
        return;
    };

    let mut stack = vec![root];
    let mut has_sprite = false;
    let mut has_mesh = false;
    while let Some(entity) = stack.pop() {
        if entity != root {
            has_sprite |= sprites.contains(entity);
            has_mesh |= meshes.contains(entity);
            if let Ok(mut camera) = cameras.get_mut(entity) {
                camera.is_active = false;
            }
        }
        if let Ok(descendants) = children.get(entity) {
            stack.extend(descendants.iter());
        }
    }

    if has_sprite && !has_mesh {
        state.kind = ContentKind::Image2d;
    } else if has_mesh {
        state.kind = ContentKind::Model3d;
    }
}

pub fn report_scene_load_errors(
    mut state: ResMut<ViewerState>,
    roots: Query<&DynamicWorldRoot>,
    server: Res<AssetServer>,
    mut reported: Local<HashSet<AssetId<DynamicWorld>>>,
) {
    for root in &roots {
        let id = root.id();
        if reported.contains(&id) {
            continue;
        }
        if let Some(bevy::asset::LoadState::Failed(error)) = server.get_load_state(&root.0) {
            reported.insert(id);
            state.log(format!("Could not load Bevy scene: {error}"));
        }
    }
}

pub fn clear_scene(state: &mut ViewerState, commands: &mut Commands, editor_entities: &[Entity]) {
    state.workspace_override = None;
    let mut despawned = HashSet::new();
    if let Some(root) = state.root.take()
        && despawned.insert(root)
    {
        commands.entity(root).try_despawn();
    }
    for &entity in editor_entities {
        if despawned.insert(entity) {
            commands.entity(entity).try_despawn();
        }
    }
    state.source_path = None;
    state.pending_scene = None;
    state.load_status = "idle";
    state.disk_conflict = false;
    state.unsaved_edits = false;
    state.ambient_edited = false;
    commands.insert_resource(crate::default_ambient_light());
    state.scene_path = None;
    state.history_epoch = state.history_epoch.wrapping_add(1);
    state.display_name.clear();
    state.kind = ContentKind::Empty;
    state.select(None);
    state.playing = false;
    state.drag = ViewportDrag::None;
    state.drag_origins.clear();
    state.camera = CameraRig::default();
    state.log("Scene cleared");
}

pub fn load_asset(
    path: PathBuf,
    state: &mut ViewerState,
    commands: &mut Commands,
    asset_server: &AssetServer,
    editor_entities: &[Entity],
) {
    state.workspace_override = None;
    let Some(kind) = classify_asset_path(&path) else {
        state.log("Unsupported format. Choose GLTF, GLB, PNG or JPG.");
        return;
    };
    if kind == ContentKind::Empty {
        state.log("Open text assets through the Project browser.");
        return;
    }
    if !path.is_file() {
        state.log("Asset file does not exist.");
        return;
    }
    clear_scene(state, commands, editor_entities);
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Untitled asset")
        .to_string();
    state.source_path = Some(path.clone());
    state.display_name = file_name.clone();
    if let Some(parent) = path
        .parent()
        .filter(|parent| parent.starts_with(&state.project_root))
    {
        state.project_dir = parent.to_path_buf();
        state.refresh_project_assets();
    }
    state.camera = CameraRig::default();
    match kind {
        ContentKind::Model3d => {
            let scene_asset = GltfAssetLabel::Scene(0).from_asset(path.clone());
            let handle = asset_server
                .load_builder()
                .override_unapproved()
                .load(scene_asset);
            let root = commands
                .spawn((
                    WorldAssetRoot(handle),
                    Transform::from_scale(Vec3::splat(state.default_spawn_scale)),
                    Visibility::default(),
                    Name::new(file_name),
                    EditorEntity,
                ))
                .id();
            state.kind = ContentKind::Model3d;
            state.root = Some(root);
            state.select(Some(root));
            state.log(format!("Loaded 3D scene: {}", path.display()));
        }
        ContentKind::Image2d => {
            let handle: Handle<Image> = asset_server
                .load_builder()
                .override_unapproved()
                .load(path.clone());
            let root = commands
                .spawn((
                    Sprite::from_image(handle),
                    Transform::default(),
                    Visibility::default(),
                    Name::new(file_name),
                    EditorEntity,
                ))
                .id();
            state.kind = ContentKind::Image2d;
            state.frame_image = true;
            state.root = Some(root);
            state.select(Some(root));
            state.log(format!("Loaded 2D image: {}", path.display()));
        }
        ContentKind::Empty => {}
    }
}

fn primitive_visual(
    kind: PrimitiveKind,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Option<(Mesh3d, MeshMaterial3d<StandardMaterial>)> {
    let (mesh, color): (Mesh, _) = match kind {
        PrimitiveKind::Cube => (
            Cuboid::new(1.0, 1.0, 1.0).into(),
            Color::srgb(0.45, 0.58, 0.92),
        ),
        PrimitiveKind::Sphere => (Sphere::new(0.5).into(), Color::srgb(0.64, 0.44, 0.92)),
        PrimitiveKind::Plane => (
            Plane3d::default().mesh().size(4.0, 4.0).into(),
            Color::srgb(0.24, 0.27, 0.36),
        ),
        PrimitiveKind::DirectionalLight | PrimitiveKind::PointLight | PrimitiveKind::Empty => {
            return None;
        }
    };
    Some((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: color,
            ..default()
        })),
    ))
}

type AddedPrimitives<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static PrimitiveKind,
        Option<&'static Mesh3d>,
        Option<&'static PrimitiveMaterial>,
    ),
    Added<PrimitiveKind>,
>;

pub fn restore_primitive_visuals(
    mut commands: Commands,
    added: AddedPrimitives,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, kind, mesh, appearance) in &added {
        if mesh.is_some_and(|mesh| meshes.contains(&mesh.0)) {
            continue;
        }
        if let Some(visual) = primitive_visual(*kind, &mut meshes, &mut materials) {
            if let Some(appearance) = appearance
                && let Some(mut material) = materials.get_mut(&visual.1.0)
            {
                appearance.apply(&mut material);
            }
            commands.entity(entity).insert(visual);
        }
    }
}

pub fn spawn_primitive(
    kind: PrimitiveKind,
    state: &mut ViewerState,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) -> Entity {
    state.spawn_counter += 1;
    let idx = state.spawn_counter;
    if state.kind != ContentKind::Model3d {
        state.workspace_override = None;
        state.kind = ContentKind::Model3d;
        if state.display_name.is_empty() {
            state.display_name = "Untitled scene".into();
        }
    }
    let spawn_pos = state.camera.target;
    let scale = Vec3::splat(state.default_spawn_scale);

    let name = Name::new(format!("{kind:?}_{idx}"));
    let entity = match kind {
        PrimitiveKind::DirectionalLight => commands
            .spawn((
                DirectionalLight {
                    illuminance: 10_000.0,
                    shadow_maps_enabled: true,
                    ..default()
                },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.6, -0.87, 0.0)),
                Visibility::default(),
                name,
                EditorEntity,
            ))
            .id(),
        PrimitiveKind::PointLight => commands
            .spawn((
                PointLight {
                    intensity: 120_000.0,
                    shadow_maps_enabled: true,
                    ..default()
                },
                Transform::from_translation(spawn_pos + Vec3::Y * 1.5),
                Visibility::default(),
                name,
                EditorEntity,
            ))
            .id(),
        PrimitiveKind::Empty => commands
            .spawn((
                Transform::from_translation(spawn_pos),
                Visibility::default(),
                name,
                EditorEntity,
            ))
            .id(),
        _ => {
            let mut entity = commands.spawn((
                Transform::from_translation(spawn_pos).with_scale(scale),
                Visibility::default(),
                name,
                EditorEntity,
            ));
            if let Some(visual) = primitive_visual(kind, meshes, materials) {
                entity.insert(visual);
            }
            entity.id()
        }
    };

    commands.entity(entity).insert(kind);
    state.select(Some(entity));
    state.log(format!("Spawned {kind:?} (#{idx})"));
    entity
}

pub fn delete_selected(
    state: &mut ViewerState,
    commands: &mut Commands,
    editor_entities: &[Entity],
) {
    let Some(entity) = state.selected.take() else {
        state.log("No entity selected to delete");
        return;
    };
    commands.entity(entity).try_despawn();
    if state.root == Some(entity) {
        state.root = None;
        state.source_path = None;
        state.display_name.clear();
    }
    let has_remaining = editor_entities.iter().any(|&e| e != entity) || state.root.is_some();
    if !has_remaining && state.kind != ContentKind::Image2d {
        state.kind = ContentKind::Empty;
        state.playing = false;
    }
    state.log(format!("Deleted entity {}", entity.index()));
}

pub fn focus_selected(state: &mut ViewerState, global_transforms: &Query<&GlobalTransform>) {
    if state.kind == ContentKind::Image2d {
        state.camera.reset_2d();
        state.log("Reset 2D view");
        return;
    }
    if let Some(entity) = state.selected
        && let Ok(gt) = global_transforms.get(entity)
    {
        state.camera.focus_on(gt.translation(), 2.0);
        state.log("Focused camera on selected entity");
        return;
    }
    state.camera.focus_on(Vec3::ZERO, 3.0);
    state.log("Focused camera on origin");
}

type CameraViews<'w, 's, Active, Other> =
    Query<'w, 's, (&'static mut Transform, &'static mut Camera), (With<Active>, Without<Other>)>;

pub fn update_editor_cameras(
    time: Res<Time>,
    mut state: ResMut<ViewerState>,
    mut cameras_3d: CameraViews<EditorCamera3d, EditorCamera2d>,
    mut cameras_2d: CameraViews<EditorCamera2d, EditorCamera3d>,
) {
    if state.playing && state.kind == ContentKind::Model3d {
        state.camera.tick_turntable(time.delta_secs());
    }
    let is_2d = state.workspace() == Workspace::TwoD;
    for (mut transform, mut camera) in &mut cameras_3d {
        camera.is_active = !is_2d;
        transform.translation = state.camera.eye_position();
        transform.look_at(state.camera.target, Vec3::Y);
    }
    for (mut transform, mut camera) in &mut cameras_2d {
        camera.is_active = is_2d;
        transform.translation = Vec3::new(state.camera.pan_2d.x, state.camera.pan_2d.y, 1000.0);
        transform.scale = Vec3::splat(1.0 / state.camera.zoom_2d.clamp(0.05, 20.0));
    }
}

pub fn viewport_keyboard_controls(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut state: ResMut<ViewerState>,
    mut commands: Commands,
    global_transforms: Query<&GlobalTransform>,
    editor_entities: Query<Entity, (With<EditorEntity>, Without<ChildOf>)>,
) {
    if state.egui_wants_keyboard {
        return;
    }
    let dt = time.delta_secs();
    if state.workspace() == Workspace::TwoD {
        let mut dir = Vec2::ZERO;
        if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
            dir.y += 1.0;
        }
        if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
            dir.y -= 1.0;
        }
        if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
            dir.x += 1.0;
        }
        if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
            dir.x -= 1.0;
        }
        state.camera.move_2d(dir, dt);
        if keys.just_pressed(KeyCode::KeyF) {
            state.frame_image = true;
        }
        return;
    }

    if state.drag == ViewportDrag::Freelook {
        let input = crate::camera::FlyInput {
            forward: (keys.pressed(KeyCode::KeyW) as i32 - keys.pressed(KeyCode::KeyS) as i32)
                as f32,
            right: (keys.pressed(KeyCode::KeyD) as i32 - keys.pressed(KeyCode::KeyA) as i32) as f32,
            up: (keys.pressed(KeyCode::KeyE) as i32 - keys.pressed(KeyCode::KeyQ) as i32) as f32,
            fast: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight),
            slow: keys.pressed(KeyCode::AltLeft) || keys.pressed(KeyCode::AltRight),
        };
        state.camera.freelook_move(input, dt);
        return;
    }

    if keys.just_pressed(KeyCode::KeyQ) {
        state.tool = EditorTool::Select;
    } else if keys.just_pressed(KeyCode::KeyW) {
        state.tool = EditorTool::Move;
    } else if keys.just_pressed(KeyCode::KeyE) {
        state.tool = EditorTool::Rotate;
    } else if keys.just_pressed(KeyCode::KeyR) {
        state.tool = EditorTool::Scale;
    } else if keys.just_pressed(KeyCode::KeyF) {
        focus_selected(&mut state, &global_transforms);
    } else if keys.just_pressed(KeyCode::KeyG) {
        state.show_grid = !state.show_grid;
    } else if keys.just_pressed(KeyCode::Delete) || keys.just_pressed(KeyCode::Backspace) {
        let ids: Vec<Entity> = editor_entities.iter().collect();
        delete_selected(&mut state, &mut commands, &ids);
    } else if keys.just_pressed(KeyCode::Space) && state.kind == ContentKind::Model3d {
        state.playing = !state.playing;
    }
}

pub fn draw_viewport_gizmos(
    mut gizmos: Gizmos,
    mut transforms: Gizmos<TransformGizmos>,
    state: Res<ViewerState>,
    global_transforms: Query<&GlobalTransform>,
) {
    if state.workspace() == Workspace::TwoD {
        return;
    }
    if state.show_grid {
        let extent = 40.0;
        for index in -40..=40 {
            let position = index as f32;
            let color = if index == 0 {
                Color::srgba(0.23, 0.53, 1.0, 0.9)
            } else if index % 5 == 0 {
                Color::srgba(0.45, 0.50, 0.62, 0.30)
            } else {
                Color::srgba(0.38, 0.42, 0.52, 0.13)
            };
            gizmos.line(
                Vec3::new(-extent, 0.0, position),
                Vec3::new(extent, 0.0, position),
                color,
            );
            gizmos.line(
                Vec3::new(position, 0.0, -extent),
                Vec3::new(position, 0.0, extent),
                color,
            );
        }
    }
    if state.show_axes {
        gizmos.line(Vec3::ZERO, Vec3::X * 8.0, Color::srgb(1.0, 0.22, 0.28));
        gizmos.line(Vec3::ZERO, Vec3::Y * 8.0, Color::srgb(0.28, 0.88, 0.36));
        gizmos.line(Vec3::ZERO, Vec3::Z * 8.0, Color::srgb(0.22, 0.50, 1.0));
    }
    if state.show_gizmos
        && let Some(entity) = state.selected
        && let Ok(gt) = global_transforms.get(entity)
    {
        let origin = gt.translation();
        let length = gizmo_length(state.camera.distance);
        if state.tool == EditorTool::Select {
            draw_tool_gizmo(&mut gizmos, state.tool, origin, length, state.gizmo_axis);
        } else {
            draw_tool_gizmo(
                &mut transforms,
                state.tool,
                origin,
                length,
                state.gizmo_axis,
            );
        }
    }
}

pub fn gizmo_length(camera_distance: f32) -> f32 {
    (camera_distance * 0.14).clamp(0.4, 6.0)
}

fn ring_plane(axis: AxisLock) -> (Vec3, Vec3) {
    match axis {
        AxisLock::X => (Vec3::Y, Vec3::Z),
        AxisLock::Y => (Vec3::X, Vec3::Z),
        AxisLock::Z => (Vec3::X, Vec3::Y),
    }
}

const RING_SEGMENTS: usize = 32;

fn ring_points(center: Vec3, u: Vec3, v: Vec3, radius: f32) -> impl Iterator<Item = Vec3> {
    let step = std::f32::consts::TAU / RING_SEGMENTS as f32;
    (0..=RING_SEGMENTS).map(move |i| {
        let angle = i as f32 * step;
        center + (u * angle.cos() + v * angle.sin()) * radius
    })
}

pub fn gizmo_axis_at(
    tool: EditorTool,
    origin: Vec3,
    len: f32,
    cursor: Vec2,
    radius: f32,
    project: impl Fn(Vec3) -> Option<Vec2>,
) -> Option<AxisLock> {
    let mut best: Option<(AxisLock, f32)> = None;
    for axis in [AxisLock::X, AxisLock::Y, AxisLock::Z] {
        let points: Vec<Vec3> = match tool {
            EditorTool::Select => return None,
            EditorTool::Move | EditorTool::Scale => vec![origin, origin + axis.unit_vec() * len],
            EditorTool::Rotate => {
                let (u, v) = ring_plane(axis);
                ring_points(origin, u, v, len * 0.85).collect()
            }
        };
        let screen: Option<Vec<Vec2>> = points.into_iter().map(&project).collect();
        let Some(screen) = screen else {
            continue;
        };
        for pair in screen.windows(2) {
            let distance = distance_to_segment(cursor, pair[0], pair[1]);
            if distance <= radius && best.is_none_or(|(_, best)| distance < best) {
                best = Some((axis, distance));
            }
        }
    }
    best.map(|(axis, _)| axis)
}

fn distance_to_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = if ab.length_squared() > f32::EPSILON {
        ((point - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0)
    } else {
        0.0
    };
    point.distance(a + ab * t)
}

fn draw_tool_gizmo<Config: GizmoConfigGroup>(
    gizmos: &mut Gizmos<Config>,
    tool: EditorTool,
    origin: Vec3,
    len: f32,
    active: Option<AxisLock>,
) {
    let gold = Color::srgb(1.0, 0.82, 0.28);
    let pick = |axis: AxisLock, color: Color| if active == Some(axis) { gold } else { color };
    let red = pick(AxisLock::X, Color::srgb(1.0, 0.25, 0.30));
    let green = pick(AxisLock::Y, Color::srgb(0.28, 0.90, 0.38));
    let blue = pick(AxisLock::Z, Color::srgb(0.28, 0.56, 1.0));

    match tool {
        EditorTool::Select => {
            let h = len * 0.55;
            let corners = [
                origin + Vec3::new(-h, -h, -h),
                origin + Vec3::new(h, -h, -h),
                origin + Vec3::new(h, h, -h),
                origin + Vec3::new(-h, h, -h),
                origin + Vec3::new(-h, -h, h),
                origin + Vec3::new(h, -h, h),
                origin + Vec3::new(h, h, h),
                origin + Vec3::new(-h, h, h),
            ];
            for (a, b) in [
                (0, 1),
                (1, 2),
                (2, 3),
                (3, 0),
                (4, 5),
                (5, 6),
                (6, 7),
                (7, 4),
                (0, 4),
                (1, 5),
                (2, 6),
                (3, 7),
            ] {
                gizmos.line(corners[a], corners[b], gold);
            }
        }
        EditorTool::Move => {
            for (dir, perp, color) in [
                (Vec3::X, Vec3::Y, red),
                (Vec3::Y, Vec3::X, green),
                (Vec3::Z, Vec3::Y, blue),
            ] {
                let tip = origin + dir * len;
                gizmos.line(origin, tip, color);
                gizmos.line(tip, tip - dir * (len * 0.16) + perp * (len * 0.08), color);
                gizmos.line(tip, tip - dir * (len * 0.16) - perp * (len * 0.08), color);
            }
        }
        EditorTool::Rotate => {
            for (axis, color) in [
                (AxisLock::X, red),
                (AxisLock::Y, green),
                (AxisLock::Z, blue),
            ] {
                let (u, v) = ring_plane(axis);
                gizmos.linestrip(ring_points(origin, u, v, len * 0.85), color);
            }
        }
        EditorTool::Scale => {
            let cap = len * 0.08;
            for (dir, p1, p2, color) in [
                (Vec3::X, Vec3::Y, Vec3::Z, red),
                (Vec3::Y, Vec3::X, Vec3::Z, green),
                (Vec3::Z, Vec3::X, Vec3::Y, blue),
            ] {
                let end = origin + dir * len;
                gizmos.line(origin, end, color);
                gizmos.line(end - p1 * cap, end + p1 * cap, color);
                gizmos.line(end - p2 * cap, end + p2 * cap, color);
            }
        }
    }
}

pub fn snap_transform(tool: EditorTool, original: &Transform, next: &mut Transform) {
    let snap = |delta: Vec3, step: f32| (delta / step).round() * step;
    match tool {
        EditorTool::Select => {}
        EditorTool::Move => {
            next.translation =
                original.translation + snap(next.translation - original.translation, 0.5);
        }
        EditorTool::Rotate => {
            let rotation = next.rotation * original.rotation.inverse();
            let (axis, angle) = rotation.to_axis_angle();
            let step = 15.0_f32.to_radians();
            next.rotation = (Quat::from_axis_angle(axis, (angle / step).round() * step)
                * original.rotation)
                .normalize();
        }
        EditorTool::Scale => {
            next.scale = (original.scale + snap(next.scale - original.scale, 0.1))
                .clamp(Vec3::splat(0.01), Vec3::splat(1000.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gizmo_snap_keeps_the_starting_offset_and_locks_untouched_axes() {
        let origin = Transform::from_xyz(0.2, 1.1, -0.3);
        let mut next = origin;
        next.translation.x += 0.73;
        snap_transform(EditorTool::Move, &origin, &mut next);
        assert!(
            next.translation
                .abs_diff_eq(Vec3::new(0.7, 1.1, -0.3), 1e-5)
        );
    }

    #[test]
    fn ctrl_toggle_promotes_an_active_entity_and_resets_on_regular_selection() {
        let mut world = World::new();
        let first = world.spawn_empty().id();
        let second = world.spawn_empty().id();
        let mut state = ViewerState::default();
        state.select(Some(first));
        state.toggle_selection(second);
        assert_eq!(
            state.selected_entities().collect::<Vec<_>>(),
            [second, first]
        );
        state.toggle_selection(second);
        assert_eq!(state.selected, Some(first));
        state.toggle_selection(second);
        state.select(Some(first));
        assert_eq!(state.selected_entities().collect::<Vec<_>>(), [first]);
    }

    #[test]
    fn classify_asset_path_handles_supported_and_unknown_extensions() {
        assert_eq!(
            classify_asset_path(Path::new("model.glb")),
            Some(ContentKind::Model3d)
        );
        assert_eq!(
            classify_asset_path(Path::new("scene.GLTF")),
            Some(ContentKind::Model3d)
        );
        assert_eq!(
            classify_asset_path(Path::new("tex.PNG")),
            Some(ContentKind::Image2d)
        );
        assert_eq!(
            classify_asset_path(Path::new("photo.jpeg")),
            Some(ContentKind::Image2d)
        );
        assert_eq!(classify_asset_path(Path::new("notes.txt")), None);
        assert_eq!(classify_asset_path(Path::new("no_ext")), None);
    }

    #[test]
    fn matches_filter_is_case_insensitive_and_handles_empty() {
        assert!(matches_filter("Cube_1", ""));
        assert!(matches_filter("Cube_1", "   "));
        assert!(matches_filter("Cube_1", "cube"));
        assert!(matches_filter("PointLight_2", "LIGHT"));
        assert!(!matches_filter("Sphere_1", "cube"));
    }

    #[test]
    fn apply_tool_drag_move_axis_lock_restricts_other_axes() {
        let mut t = Transform::default();
        apply_tool_drag(
            EditorTool::Move,
            &mut t,
            Vec2::new(50.0, -30.0),
            Vec3::X,
            Vec3::Y,
            10.0,
            Some(AxisLock::X),
        );
        assert!(t.translation.x > 0.0);
        assert_eq!(t.translation.y, 0.0);
        assert_eq!(t.translation.z, 0.0);
    }

    #[test]
    fn apply_tool_drag_scale_clamps_positive() {
        let mut t = Transform::from_scale(Vec3::splat(0.02));
        apply_tool_drag(
            EditorTool::Scale,
            &mut t,
            Vec2::new(-500.0, 500.0),
            Vec3::X,
            Vec3::Y,
            5.0,
            None,
        );
        assert!(t.scale.x >= 0.01);
        assert!(t.scale.y >= 0.01);
        assert!(t.scale.z >= 0.01);
    }

    #[test]
    fn gizmo_hit_test_picks_the_handle_under_the_cursor() {
        let project = |p: Vec3| Some(Vec2::new(p.x, -p.y) * 100.0);
        let hit = |tool, cursor| gizmo_axis_at(tool, Vec3::ZERO, 1.0, cursor, 8.0, project);
        assert_eq!(
            hit(EditorTool::Move, Vec2::new(60.0, 3.0)),
            Some(AxisLock::X)
        );
        assert_eq!(
            hit(EditorTool::Move, Vec2::new(2.0, -70.0)),
            Some(AxisLock::Y)
        );
        assert_eq!(hit(EditorTool::Move, Vec2::new(50.0, -50.0)), None);
        assert_eq!(hit(EditorTool::Select, Vec2::new(60.0, 0.0)), None);
        assert_eq!(
            hit(EditorTool::Rotate, Vec2::new(60.0, -60.0)),
            Some(AxisLock::Z)
        );
    }

    #[test]
    fn apply_tool_drag_rotate_changes_orientation() {
        let mut t = Transform::default();
        let before = t.rotation;
        apply_tool_drag(
            EditorTool::Rotate,
            &mut t,
            Vec2::new(40.0, 0.0),
            Vec3::X,
            Vec3::Y,
            5.0,
            Some(AxisLock::Y),
        );
        assert!(before.angle_between(t.rotation) > 0.1);
    }
}
