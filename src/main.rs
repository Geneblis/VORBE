mod bridge;
mod camera;
mod content_browser;
mod documents;
mod folder_colors;
mod history;
mod preview;
mod project;
mod scene;
mod scene_store;
mod thumbnails;
mod ui;
mod world_tools;

use bevy::{
    asset::{AssetPlugin, UnapprovedPathMode},
    camera::{CameraOutputMode, visibility::RenderLayers},
    prelude::*,
    render::render_resource::BlendState,
    window::WindowResolution,
};
use bevy_egui::{EguiGlobalSettings, EguiPlugin, EguiPrimaryContextPass, PrimaryEguiContext};

use crate::{
    camera::{EditorCamera2d, EditorCamera3d},
    scene::{
        ViewerState, draw_viewport_gizmos, report_scene_load_errors, update_editor_cameras,
        update_loaded_scene_view, viewport_keyboard_controls,
    },
    ui::editor_ui,
};

fn main() {
    let input = bridge::start();
    let mut app = App::new();
    app.insert_resource(bridge::AgentSession::new(input.is_some()));
    if let Some(input) = input {
        app.insert_resource(input);
    }
    app.insert_resource(ClearColor(Color::srgb(0.075, 0.082, 0.11)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.74, 0.82, 1.0),
            brightness: 420.0,
            ..default()
        })
        .insert_resource(EguiGlobalSettings {
            auto_create_primary_context: false,
            ..default()
        })
        .init_resource::<ViewerState>()
        .init_resource::<project::ProjectSession>()
        .init_resource::<history::History>()
        .init_resource::<world_tools::WorldPreview>()
        .init_resource::<documents::Documents>()
        .init_resource::<preview::ViewSettings>()
        .init_resource::<preview::AnimationPreview>()
        .register_type::<scene::PrimitiveKind>()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "VORBE — My Very Own Rust Bevy Engine".into(),
                        resolution: WindowResolution::new(1200, 800),
                        resize_constraints: WindowResizeConstraints {
                            min_width: 960.0,
                            min_height: 620.0,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                })
                .set(AssetPlugin {
                    unapproved_path_mode: UnapprovedPathMode::Allow,
                    ..default()
                }),
        )
        .add_plugins(EguiPlugin::default())
        .add_observer(scene_store::scene_ready)
        .add_systems(Startup, (setup_viewport, open_cli_asset))
        .add_systems(Update, bridge::process)
        .add_systems(
            Update,
            (
                update_editor_cameras,
                update_loaded_scene_view,
                report_scene_load_errors,
                viewport_keyboard_controls,
                draw_viewport_gizmos,
                preview::update_view_settings,
                world_tools::tick_gravity,
                preview::update_animations,
                preview::update_idle_mode,
                scene::restore_primitive_visuals,
                scene_store::detect_scene_conflict,
                scene_store::finish_scene_load,
            ),
        )
        .add_systems(Update, (history::shortcuts, history::track_changes).chain())
        .add_systems(EguiPrimaryContextPass, editor_ui)
        .run();
}

fn setup_viewport(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(5.0, 4.0, 7.0).looking_at(Vec3::ZERO, Vec3::Y),
        EditorCamera3d,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            is_active: false,
            order: 0,
            ..default()
        },
        EditorCamera2d,
    ));
    commands.spawn((
        PrimaryEguiContext,
        Camera2d,
        RenderLayers::none(),
        Camera {
            order: 1,
            output_mode: CameraOutputMode::Write {
                blend_state: Some(BlendState::ALPHA_BLENDING),
                clear_color: ClearColorConfig::None,
            },
            clear_color: ClearColorConfig::None,
            ..default()
        },
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 10_000.0,
            shadow_maps_enabled: false,
            ..default()
        },
        preview::PreviewSun,
        Name::new("Preview Sun"),
        Transform::from_xyz(4.0, 7.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn open_cli_asset(mut state: ResMut<ViewerState>, mut project: ResMut<project::ProjectSession>) {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--project" {
            if let Some(path) = args.next() {
                match project.open_folder(std::path::Path::new(&path)) {
                    Ok(_) => {
                        let root = project
                            .root()
                            .expect("project was just opened")
                            .to_path_buf();
                        state.project_dir = root.clone();
                        state.project_root = root;
                        state.refresh_project_assets();
                    }
                    Err(error) => state.log(format!("Cannot open project: {error}")),
                }
            }
        } else if arg == "--open"
            && let Some(path) = args.next()
        {
            let path = std::path::PathBuf::from(path);
            match path.canonicalize() {
                Ok(path) => project.pending_open = Some(path),
                Err(error) => state.log(format!("Cannot open asset: {error}")),
            }
        }
    }
}
