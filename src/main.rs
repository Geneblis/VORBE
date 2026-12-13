mod bridge;
#[cfg(feature = "mcp-http")]
mod bridge_http;
mod camera;
mod content_browser;
mod documents;
mod editor_logs;
mod folder_colors;
mod game_runner;
mod history;
mod layout;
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
    gizmos::{AppGizmoBuilder, config::GizmoConfig},
    log::LogPlugin,
    prelude::*,
    render::{render_resource::BlendState, view::Tonemapping},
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

const APP_NAME: &str = "VORBE";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

fn default_ambient_light() -> GlobalAmbientLight {
    GlobalAmbientLight {
        color: Color::srgb(0.74, 0.82, 1.0),
        brightness: 420.0,
        ..default()
    }
}

fn main() {
    let input = bridge::start();
    let mut app = App::new();
    #[cfg(feature = "mcp-http")]
    match bridge_http::start() {
        Ok(Some(http)) => {
            app.insert_resource(http);
        }
        Ok(None) => {}
        Err(error) => {
            eprintln!("VORBE MCP HTTP: {error}");
            return;
        }
    }

    #[cfg(feature = "mcp-http")]
    app.add_systems(Update, bridge_http::process);
    #[cfg(not(feature = "mcp-http"))]
    if std::env::args().any(|arg| arg == "--mcp-http") {
        eprintln!("Build VORBE with --features mcp-http to enable MCP HTTP");
        return;
    }
    app.insert_resource(bridge::AgentSession::new(input.is_some()));
    if let Some(input) = input {
        app.insert_resource(input);
    }
    app.insert_resource(ClearColor(Color::srgb(0.102, 0.125, 0.169)))
        .insert_resource(default_ambient_light())
        .insert_resource(EguiGlobalSettings {
            auto_create_primary_context: false,
            ..default()
        })
        .init_resource::<ViewerState>()
        .init_resource::<project::ProjectSession>()
        .init_resource::<history::History>()
        .init_resource::<world_tools::WorldPreview>()
        .init_resource::<documents::Documents>()
        .init_resource::<game_runner::GameRunner>()
        .init_resource::<preview::ViewSettings>()
        .init_resource::<preview::AnimationPreview>()
        .init_resource::<preview::AtlasPreview>()
        .register_type::<scene::PrimitiveKind>()
        .register_type::<scene::PrimitiveMaterial>()
        .register_type::<GlobalAmbientLight>()
        .add_plugins(
            DefaultPlugins
                .set(LogPlugin {
                    custom_layer: editor_logs::layer,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: format!("{APP_NAME} {APP_VERSION}"),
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
        .insert_gizmo_config(
            scene::TransformGizmos,
            GizmoConfig {
                depth_bias: -1.0,
                line: bevy::gizmos::config::GizmoLineConfig {
                    width: 3.0,
                    ..default()
                },
                ..default()
            },
        )
        .add_plugins(EguiPlugin::default())
        .add_observer(scene_store::scene_ready)
        .add_systems(Startup, (setup_viewport, open_cli_asset))
        .add_systems(Update, bridge::process)
        .add_systems(
            Update,
            (game_runner::update_game, editor_logs::update_editor_logs),
        )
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
                preview::update_atlas,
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
        Tonemapping::AcesFitted,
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
                    Ok(root) => {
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
