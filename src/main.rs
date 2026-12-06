mod camera;
mod scene;
mod ui;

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
        draw_viewport_gizmos, update_editor_cameras, viewport_keyboard_controls, ViewerState,
    },
    ui::editor_ui,
};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.075, 0.082, 0.11)))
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
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "VORBE — My Very Own Rust Bevy Engine".into(),
                        resolution: WindowResolution::new(1500, 940),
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
                    unapproved_path_mode: UnapprovedPathMode::Deny,
                    ..default()
                }),
        )
        .add_plugins(EguiPlugin::default())
        .add_systems(Startup, setup_viewport)
        .add_systems(
            Update,
            (
                update_editor_cameras,
                viewport_keyboard_controls,
                draw_viewport_gizmos,
            ),
        )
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
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 7.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
