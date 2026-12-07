use bevy::{camera::primitives::Aabb, ecs::system::SystemParam, prelude::*};
use bevy_egui::{EguiContexts, egui};
use egui::{Color32, Frame, Id, LayerId, Rect, Sense, Stroke, Vec2};

use crate::{
    camera::{CameraPreset, EditorCamera2d, EditorCamera3d, ray_aabb_hit},
    scene::{
        AxisLock, BottomTab, ContentKind, EditorEntity, EditorTool, PrimitiveKind, RightBottomTab,
        RightTopTab, ViewerState, ViewportDrag, apply_tool_drag, clear_scene, delete_selected,
        focus_selected, load_asset, matches_filter, pick_asset, pick_folder, spawn_primitive,
    },
};

const BG: Color32 = Color32::from_rgb(19, 21, 30);
const PANEL: Color32 = Color32::from_rgb(27, 30, 42);
const PANEL_ALT: Color32 = Color32::from_rgb(34, 37, 52);
const LINE: Color32 = Color32::from_rgb(52, 57, 76);
const TEXT: Color32 = Color32::from_rgb(226, 230, 244);
const MUTED: Color32 = Color32::from_rgb(142, 150, 174);
const BLUE: Color32 = Color32::from_rgb(79, 132, 255);
const PURPLE: Color32 = Color32::from_rgb(157, 91, 255);

#[derive(SystemParam)]
pub struct EditorWorld<'w, 's> {
    commands: Commands<'w, 's>,
    asset_server: Res<'w, AssetServer>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    time: Res<'w, Time>,
    clear_color: ResMut<'w, ClearColor>,
    ambient: ResMut<'w, GlobalAmbientLight>,
    keys: Res<'w, ButtonInput<KeyCode>>,
    documents: ResMut<'w, crate::documents::Documents>,
    preview: ResMut<'w, crate::preview::AnimationPreview>,
    view_settings: ResMut<'w, crate::preview::ViewSettings>,
    app_exit: MessageWriter<'w, AppExit>,
}

#[derive(SystemParam)]
pub struct EditorQueries<'w, 's> {
    transforms:
        Query<'w, 's, &'static mut Transform, (Without<EditorCamera3d>, Without<EditorCamera2d>)>,
    global_transforms: Query<'w, 's, &'static GlobalTransform>,
    visibilities: Query<'w, 's, &'static mut Visibility>,
    material_handles: Query<'w, 's, &'static MeshMaterial3d<StandardMaterial>>,
    model_parts:
        Query<'w, 's, (Entity, Option<&'static Name>), (With<Mesh3d>, Without<EditorEntity>)>,
    hierarchy: Query<
        'w,
        's,
        (
            Entity,
            Option<&'static Name>,
            Option<&'static ChildOf>,
            Option<&'static Children>,
        ),
    >,
    editor_entities: Query<'w, 's, (Entity, Option<&'static Name>), With<EditorEntity>>,
    pickables: Query<
        'w,
        's,
        (Entity, &'static GlobalTransform, Option<&'static Aabb>),
        Or<(With<Mesh3d>, With<EditorEntity>)>,
    >,
    camera_3d: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<EditorCamera3d>>,
}

pub fn editor_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<ViewerState>,
    mut world: EditorWorld,
    mut queries: EditorQueries,
    mut styled: Local<bool>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if !*styled {
        apply_theme(ctx);
        *styled = true;
    }
    state.egui_wants_keyboard = ctx.egui_wants_keyboard_input();

    let mut viewport_ui = egui::Ui::new(
        ctx.clone(),
        Id::new("vorbe_viewport"),
        egui::UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );

    draw_top_bar(&mut viewport_ui, &mut state, &mut world, &mut queries);
    draw_status_bar(&mut viewport_ui, &state, &world);
    draw_bottom_panel(&mut viewport_ui, &mut state, &mut world, &queries);
    draw_right_panel(&mut viewport_ui, &mut state, &mut world, &mut queries);
    draw_scene_panel(&mut viewport_ui, &mut state, &mut world, &mut queries);
    draw_left_toolbar(&mut viewport_ui, &mut state, &queries.global_transforms);
    draw_central_viewport(&mut viewport_ui, &mut state, &mut world, &mut queries);
    for error in world.documents.poll() {
        state.log(error);
    }
    draw_animation_window(ctx, &mut world.preview);
    draw_help_window(ctx, &mut state);

    Ok(())
}

fn apply_theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "phosphor".into(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/phosphor.ttf")).into(),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("phosphor".into());
    ctx.set_fonts(fonts);
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = BG;
    visuals.faint_bg_color = PANEL_ALT;
    visuals.override_text_color = Some(TEXT);
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.inactive.bg_fill = PANEL_ALT;
    visuals.widgets.inactive.fg_stroke.color = TEXT;
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(62, 68, 92);
    visuals.widgets.active.bg_fill = Color32::from_rgb(69, 88, 155);
    visuals.selection.bg_fill = Color32::from_rgb(73, 83, 157);
    visuals.selection.stroke.color = Color32::WHITE;
    ctx.set_visuals(visuals);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = Vec2::new(8.0, 7.0);
        style.visuals.window_corner_radius = egui::CornerRadius::same(4);
        style.visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::same(4);
        style.visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(5);
    });
}

fn collect_editor_ids(queries: &EditorQueries) -> Vec<Entity> {
    queries.editor_entities.iter().map(|(e, _)| e).collect()
}

fn draw_top_bar(
    viewport_ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    egui::Panel::top("vorbe_top")
        .exact_size(76.0)
        .frame(Frame::new().fill(BG).inner_margin(0.0))
        .show(viewport_ui, |ui| {
            let bar = ui.max_rect();
            paint_gradient(
                ui.painter(),
                bar,
                Color32::from_rgb(36, 78, 172),
                Color32::from_rgb(103, 49, 170),
            );
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new("\u{e1da} VORBE").size(19.0).strong().color(Color32::WHITE));
                    ui.add_space(18.0);

                    ui.menu_button("File", |ui| {
                        if ui.button("Open 2D / 3D asset…").clicked() {
                            if let Some(path) = pick_asset() {
                                let ids = collect_editor_ids(queries);
                                load_asset(path, state, &mut world.commands, &world.asset_server, &ids);
                            }
                            ui.close();
                        }
                        if ui
                            .add_enabled(state.source_path.is_some(), egui::Button::new("Reload asset"))
                            .clicked()
                        {
                            if let Some(path) = state.source_path.clone() {
                                let ids = collect_editor_ids(queries);
                                load_asset(path, state, &mut world.commands, &world.asset_server, &ids);
                            }
                            ui.close();
                        }
                        if ui.button("Close scene").clicked() {
                            let ids = collect_editor_ids(queries);
                            clear_scene(state, &mut world.commands, &ids);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Quit").clicked() {
                            world.app_exit.write(AppExit::Success);
                            ui.close();
                        }
                    });

                    ui.menu_button("Edit", |ui| {
                        if ui.button("Focus selected (F)").clicked() {
                            focus_selected(state, &queries.global_transforms);
                            ui.close();
                        }
                        if ui
                            .add_enabled(state.selected.is_some(), egui::Button::new("Reset transform"))
                            .clicked()
                        {
                            if let Some(entity) = state.selected {
                                if let Ok(mut t) = queries.transforms.get_mut(entity) {
                                    *t = Transform::default();
                                    state.log("Reset selected transform");
                                }
                            }
                            ui.close();
                        }
                        if ui
                            .add_enabled(state.selected.is_some(), egui::Button::new("Delete selected (Del)"))
                            .clicked()
                        {
                            let ids = collect_editor_ids(queries);
                            delete_selected(state, &mut world.commands, &ids);
                            ui.close();
                        }
                    });

                    ui.menu_button("View", |ui| {
                        ui.checkbox(&mut state.show_grid, "Grid (G)");
                        ui.checkbox(&mut state.show_axes, "World axes");
                        ui.checkbox(&mut state.show_gizmos, "Transform gizmos");
                        ui.separator();
                        for (label, preset) in [
                            ("Perspective", CameraPreset::Perspective),
                            ("Top", CameraPreset::Top),
                            ("Front", CameraPreset::Front),
                            ("Right", CameraPreset::Right),
                        ] {
                            if ui.button(label).clicked() {
                                state.camera.set_preset(preset);
                                state.log(format!("Camera preset: {label}"));
                                ui.close();
                            }
                        }
                        if ui.button("Reset camera").clicked() {
                            state.camera = Default::default();
                            state.log("Reset camera");
                            ui.close();
                        }
                    });

                    ui.menu_button("Debug", |ui| {
                        ui.checkbox(&mut state.sun_enabled, "Directional light");
                        if ui.button("Log scene stats").clicked() {
                            let meshes = queries.model_parts.iter().count();
                            let editors = queries.editor_entities.iter().count();
                            state.log(format!(
                                "Stats — mode: {:?}, editor entities: {editors}, mesh parts: {meshes}, cam dist: {:.2}",
                                state.kind, state.camera.distance
                            ));
                            ui.close();
                        }
                    });

                    ui.menu_button("\u{e24a} Project", |ui| {
                        if ui.button("Open assets folder…").clicked() {
                            if let Some(folder) = pick_folder() {
                                state.project_dir = folder.clone();
                                state.refresh_project_assets();
                                state.log(format!("Project folder: {}", folder.display()));
                            }
                            ui.close();
                        }
                        if ui.button("Refresh folder").clicked() {
                            state.refresh_project_assets();
                            state.log(format!("Found {} assets", state.scanned_assets.len()));
                            ui.close();
                        }
                        if ui.button("Clear console").clicked() {
                            state.console_logs.clear();
                            ui.close();
                        }
                    });

                    ui.menu_button("Help", |ui| {
                        if ui.button("Controls & shortcuts").clicked() {
                            state.show_help = !state.show_help;
                            ui.close();
                        }
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(14.0);
                        let preview = &mut world.preview;
                        let can_play = !preview.clips.is_empty() && preview.targets > 0;
                        if ui.add_enabled(can_play, egui::Button::new("\u{e3d0}")).on_hover_text("Play animation").clicked() {
                            preview.playing = true;
                        }
                        if ui.add_enabled(can_play, egui::Button::new("\u{e39e}")).on_hover_text("Pause animation").clicked() {
                            preview.playing = false;
                        }
                        if ui.add_enabled(can_play, egui::Button::new("\u{e46c}")).on_hover_text("Stop and return to start").clicked() {
                            preview.playing = false;
                            preview.seek = Some(0.0);
                        }
                        ui.checkbox(&mut state.playing, "Turntable");
                        ui.label(egui::RichText::new("Scene View").color(Color32::WHITE).strong());
                    });
                });

                ui.add_space(7.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new("\u{e1da}").color(Color32::from_rgb(210, 200, 255)));
                    let tab_name = if state.display_name.is_empty() {
                        "Main scene"
                    } else {
                        &state.display_name
                    };
                    ui.label(egui::RichText::new(tab_name).color(Color32::WHITE));
                    if !state.display_name.is_empty() {
                        ui.label(egui::RichText::new("●").color(Color32::from_rgb(176, 206, 255)));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new("Rust · Bevy 0.20")
                                .color(Color32::from_rgb(226, 221, 255))
                                .small(),
                        );
                        ui.add_space(12.0);
                    });
                });
            });
        });
}

fn draw_status_bar(viewport_ui: &mut egui::Ui, state: &ViewerState, world: &EditorWorld) {
    egui::Panel::bottom("vorbe_status")
        .exact_size(25.0)
        .frame(
            Frame::new()
                .fill(Color32::from_rgb(23, 26, 37))
                .inner_margin(egui::Margin::symmetric(10, 3)),
        )
        .show(viewport_ui, |ui| {
            let dt = world.time.delta_secs();
            let fps = if dt > 0.0 { 1.0 / dt } else { 0.0 };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("\u{e1da}").color(BLUE));
                ui.label(egui::RichText::new(&state.status).color(MUTED).small());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Tool: {}  ·  {:.0} FPS  ·  RMB+WASD Fly · MMB Orbit · Shift+MMB Pan",
                            state.tool.label(),
                            fps
                        ))
                        .color(MUTED)
                        .small(),
                    );
                });
            });
        });
}

fn draw_bottom_panel(
    viewport_ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &EditorQueries,
) {
    egui::Panel::bottom("vorbe_assets")
        .exact_size(190.0)
        .frame(
            Frame::new()
                .fill(PANEL)
                .stroke(Stroke::new(1.0, LINE))
                .inner_margin(8.0),
        )
        .show(viewport_ui, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(state.bottom_tab == BottomTab::Project, "\u{e24a} Project")
                    .clicked()
                {
                    state.bottom_tab = BottomTab::Project;
                }
                if ui
                    .selectable_label(state.bottom_tab == BottomTab::Assets, "Assets")
                    .clicked()
                {
                    state.bottom_tab = BottomTab::Assets;
                }
                if ui
                    .selectable_label(state.bottom_tab == BottomTab::Console, "Console")
                    .clicked()
                {
                    state.bottom_tab = BottomTab::Console;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Open asset…").clicked() {
                        if let Some(path) = pick_asset() {
                            let ids = collect_editor_ids(queries);
                            load_asset(path, state, &mut world.commands, &world.asset_server, &ids);
                        }
                    }
                    if ui.button("Refresh").clicked() {
                        state.refresh_project_assets();
                        state.log(format!("Refreshed: {} assets", state.scanned_assets.len()));
                    }
                    if ui.button("Folder…").clicked() {
                        if let Some(folder) = pick_folder() {
                            state.project_dir = folder.clone();
                            state.refresh_project_assets();
                            state.log(format!("Folder: {}", folder.display()));
                        }
                    }
                    ui.label(
                        egui::RichText::new(state.project_dir.display().to_string())
                            .color(MUTED)
                            .small(),
                    );
                });
            });
            ui.separator();

            match state.bottom_tab {
                BottomTab::Project => {
                    let mut open_target = None;
                    if ui.button("\u{e24a} Parent folder").clicked() {
                        if let Some(parent) = state.project_dir.parent() {
                            state.project_dir = parent.to_path_buf();
                            state.refresh_project_assets();
                        }
                    }
                    egui::ScrollArea::vertical()
                        .id_salt("asset_browser_scroll")
                        .show_rows(ui, 24.0, state.scanned_assets.len(), |ui, rows| {
                            for index in rows {
                                let entry = &state.scanned_assets[index];
                                let icon = if entry.is_directory {
                                    "\u{e24a}"
                                } else if entry.kind == ContentKind::Model3d {
                                    "\u{e1da}"
                                } else {
                                    "\u{e230}"
                                };
                                let selected = state.source_path.as_ref() == Some(&entry.path);
                                if ui
                                    .selectable_label(selected, format!("{icon} {}", entry.name))
                                    .on_hover_text(entry.path.display().to_string())
                                    .double_clicked()
                                {
                                    open_target = Some(entry.path.clone());
                                }
                            }
                        });
                    if let Some(path) = open_target {
                        if path.is_dir() {
                            state.project_dir = path;
                            state.refresh_project_assets();
                        } else if matches!(
                            crate::scene::classify_asset_path(&path),
                            Some(ContentKind::Model3d | ContentKind::Image2d)
                        ) {
                            let ids = collect_editor_ids(queries);
                            load_asset(path, state, &mut world.commands, &world.asset_server, &ids);
                        } else if let Err(error) = world.documents.open(path) {
                            state.log(format!("Cannot open external editor: {error}"));
                        }
                    }
                }

                BottomTab::Assets => {
                    egui::ScrollArea::horizontal()
                        .id_salt("active_assets_scroll")
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                if queries.editor_entities.is_empty() {
                                    ui.label(
                                        egui::RichText::new("No active scene entities")
                                            .color(MUTED),
                                    );
                                } else {
                                    for (entity, name) in &queries.editor_entities {
                                        let label = name.map(|n| n.as_str()).unwrap_or("Entity");
                                        let icon = if state.root == Some(entity)
                                            && state.kind == ContentKind::Image2d
                                        {
                                            "\u{e2ca}"
                                        } else {
                                            "\u{e1da}"
                                        };
                                        if asset_tile(
                                            ui,
                                            label,
                                            icon,
                                            state.selected == Some(entity),
                                        )
                                        .clicked()
                                        {
                                            state.selected = Some(entity);
                                        }
                                    }
                                }
                            });
                        });
                }
                BottomTab::Console => {
                    ui.horizontal(|ui| {
                        if ui.small_button("Clear").clicked() {
                            state.console_logs.clear();
                        }
                        ui.label(
                            egui::RichText::new(format!("{} entries", state.console_logs.len()))
                                .color(MUTED)
                                .small(),
                        );
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("console_scroll")
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            for line in &state.console_logs {
                                ui.label(egui::RichText::new(line).monospace().small().color(TEXT));
                            }
                        });
                }
            }
        });
}

fn draw_scene_panel(
    viewport_ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    egui::Panel::left("scene_hierarchy")
        .default_size(270.0)
        .min_size(220.0)
        .frame(Frame::new().fill(PANEL).inner_margin(8.0))
        .show(viewport_ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                if ui
                    .selectable_label(state.right_top_tab == RightTopTab::SceneTree, "Scene Tree")
                    .clicked()
                {
                    state.right_top_tab = RightTopTab::SceneTree;
                }
                if ui
                    .selectable_label(state.right_top_tab == RightTopTab::Import, "Import")
                    .clicked()
                {
                    state.right_top_tab = RightTopTab::Import;
                }
                ui.menu_button("\u{e3d4}", |ui| {
                    draw_spawn_menu(ui, state, world);
                });
            });
            ui.separator();

            match state.right_top_tab {
                RightTopTab::SceneTree => {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut state.scene_filter)
                                .hint_text("Filter scene…")
                                .desired_width(210.0),
                        );
                        if !state.scene_filter.is_empty() && ui.small_button("×").clicked() {
                            state.scene_filter.clear();
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.menu_button("\u{e3d4}  Add Entity", |ui| {
                            draw_spawn_menu(ui, state, world);
                        });
                    });
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .id_salt("scene_tree_scroll")
                        .max_height(ui.available_height() - 10.0)
                        .show(ui, |ui| {
                            let roots: Vec<Entity> = queries
                                .editor_entities
                                .iter()
                                .map(|(entity, _)| entity)
                                .filter(|entity| {
                                    queries
                                        .hierarchy
                                        .get(*entity)
                                        .is_ok_and(|(_, _, parent, _)| parent.is_none())
                                })
                                .collect();
                            for root in roots {
                                draw_hierarchy_node(ui, root, state, queries);
                            }
                        });
                }
                RightTopTab::Import => {
                    ui.add_space(6.0);
                    egui::Frame::new().inner_margin(8.0).show(ui, |ui| {
                        ui.label(egui::RichText::new("Viewport & Import Settings").strong());
                        ui.add_space(4.0);
                        ui.add(
                            egui::Slider::new(&mut state.camera.fly_speed, 0.5..=60.0)
                                .text("Fly speed"),
                        );
                        ui.add(
                            egui::Slider::new(&mut state.camera.sensitivity, 0.001..=0.02)
                                .text("Sensitivity"),
                        );
                        ui.add(
                            egui::Slider::new(&mut state.default_spawn_scale, 0.05..=10.0)
                                .text("Spawn scale"),
                        );
                        ui.separator();
                        ui.label("\u{e472} Global Sun · viewport override");
                        ui.checkbox(&mut state.sun_enabled, "Enabled");
                        ui.add(
                            egui::Slider::new(&mut state.sun_illuminance, 0.0..=100_000.0)
                                .text("Lux"),
                        );
                        ui.add(
                            egui::Slider::new(&mut world.view_settings.azimuth, -180.0..=180.0)
                                .text("Azimuth"),
                        );
                        ui.add(
                            egui::Slider::new(&mut world.view_settings.elevation, -90.0..=90.0)
                                .text("Elevation"),
                        );
                        ui.color_edit_button_rgb(&mut world.view_settings.sun_color);
                        ui.checkbox(&mut world.view_settings.shadows, "Sun shadows");
                        ui.add(
                            egui::Slider::new(&mut world.view_settings.far, 10.0..=5000.0)
                                .text("Draw distance"),
                        );
                        if ui.button("Reset preview lighting").clicked() {
                            *world.view_settings = Default::default();
                            state.sun_enabled = true;
                            state.sun_illuminance = 10_000.0;
                        }
                        ui.checkbox(&mut state.show_grid, "Show grid");
                        ui.checkbox(&mut state.show_axes, "Show world axes");
                        ui.checkbox(&mut state.show_gizmos, "Show transform gizmos");
                    });
                }
            }
        });
}

fn draw_right_panel(
    viewport_ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    egui::Panel::right("vorbe_inspector")
        .default_size(312.0)
        .min_size(270.0)
        .frame(
            Frame::new()
                .fill(PANEL)
                .stroke(Stroke::new(1.0, LINE))
                .inner_margin(0.0),
        )
        .show(viewport_ui, |ui| {
            ui.add_space(7.0);
            ui.separator();
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                if ui
                    .selectable_label(
                        state.right_bottom_tab == RightBottomTab::Components,
                        "Components",
                    )
                    .clicked()
                {
                    state.right_bottom_tab = RightBottomTab::Components;
                }
                if ui
                    .selectable_label(
                        state.right_bottom_tab == RightBottomTab::Resources,
                        "Resources",
                    )
                    .clicked()
                {
                    state.right_bottom_tab = RightBottomTab::Resources;
                }
                if ui
                    .selectable_label(state.right_bottom_tab == RightBottomTab::Systems, "Systems")
                    .clicked()
                {
                    state.right_bottom_tab = RightBottomTab::Systems;
                }
            });
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("inspector_scroll")
                .show(ui, |ui| match state.right_bottom_tab {
                    RightBottomTab::Components => draw_components_tab(ui, state, world, queries),
                    RightBottomTab::Resources => draw_resources_tab(ui, state, world),
                    RightBottomTab::Systems => draw_systems_tab(ui, state, world, queries),
                });
        });
}

fn draw_spawn_menu(ui: &mut egui::Ui, state: &mut ViewerState, world: &mut EditorWorld) {
    for (label, kind) in [
        ("Cube", PrimitiveKind::Cube),
        ("Sphere", PrimitiveKind::Sphere),
        ("Plane", PrimitiveKind::Plane),
        ("Point Light", PrimitiveKind::PointLight),
        ("Empty", PrimitiveKind::Empty),
    ] {
        if ui.button(label).clicked() {
            spawn_primitive(
                kind,
                state,
                &mut world.commands,
                &mut world.meshes,
                &mut world.materials,
            );
            ui.close();
        }
    }
}

fn draw_components_tab(
    ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    let Some(entity) = state.selected else {
        ui.label(egui::RichText::new("Select an item in the scene tree or viewport").color(MUTED));
        return;
    };

    if let Ok(material_handle) = queries.material_handles.get(entity) {
        if let Some(mut material) = world.materials.get_mut(&material_handle.0) {
            egui::CollapsingHeader::new("Material")
                .default_open(true)
                .show(ui, |ui| {
                    let color = material.base_color.to_srgba();
                    let mut rgba = [color.red, color.green, color.blue, color.alpha];
                    if ui.color_edit_button_rgba_unmultiplied(&mut rgba).changed() {
                        material.base_color = Color::srgba(rgba[0], rgba[1], rgba[2], rgba[3]);
                    }
                    ui.add(egui::Slider::new(&mut material.metallic, 0.0..=1.0).text("Metallic"));
                    ui.add(
                        egui::Slider::new(&mut material.perceptual_roughness, 0.0..=1.0)
                            .text("Roughness"),
                    );
                    ui.label("Session override · shared material");
                });
        }
    }
    if let Ok(mut transform) = queries.transforms.get_mut(entity) {
        egui::CollapsingHeader::new("\u{e0a4}  Transform")
            .default_open(true)
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Translation").color(MUTED).small());
                vector3_fields(ui, &mut transform.translation, 0.05);

                ui.label(egui::RichText::new("Rotation (deg)").color(MUTED).small());
                let (rx, ry, rz) = transform.rotation.to_euler(EulerRot::XYZ);
                let (mut dx, mut dy, mut dz) = (rx.to_degrees(), ry.to_degrees(), rz.to_degrees());
                let mut rot_changed = false;
                ui.horizontal(|ui| {
                    rot_changed |= ui
                        .add(egui::DragValue::new(&mut dx).speed(0.5).prefix("X "))
                        .changed();
                    rot_changed |= ui
                        .add(egui::DragValue::new(&mut dy).speed(0.5).prefix("Y "))
                        .changed();
                    rot_changed |= ui
                        .add(egui::DragValue::new(&mut dz).speed(0.5).prefix("Z "))
                        .changed();
                });
                if rot_changed {
                    transform.rotation = Quat::from_euler(
                        EulerRot::XYZ,
                        dx.to_radians(),
                        dy.to_radians(),
                        dz.to_radians(),
                    );
                }

                ui.label(egui::RichText::new("Scale").color(MUTED).small());
                vector3_fields(ui, &mut transform.scale, 0.05);

                if ui.small_button("Reset Transform").clicked() {
                    *transform = Transform::default();
                }
            });
    } else {
        ui.label(egui::RichText::new("This item has no editable Transform.").color(MUTED));
    }

    if let Ok(mut vis) = queries.visibilities.get_mut(entity) {
        egui::CollapsingHeader::new("\u{e220}  Visibility")
            .default_open(true)
            .show(ui, |ui| {
                let mut visible = *vis != Visibility::Hidden;
                if ui.checkbox(&mut visible, "Visible").changed() {
                    *vis = if visible {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            });
    }

    egui::CollapsingHeader::new("\u{e1da}  Entity")
        .default_open(true)
        .show(ui, |ui| {
            let source_label = if state.root == Some(entity) {
                state
                    .source_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "Scene root".into())
            } else {
                "Scene / Editor entity".into()
            };
            ui.label(source_label);
            ui.label(
                egui::RichText::new(format!("Entity {}", entity.index()))
                    .color(MUTED)
                    .small(),
            );
            ui.horizontal(|ui| {
                if ui.small_button("Focus (F)").clicked() {
                    focus_selected(state, &queries.global_transforms);
                }
                if ui.small_button("Delete (Del)").clicked() {
                    let ids = collect_editor_ids(queries);
                    delete_selected(state, &mut world.commands, &ids);
                }
            });
        });
}

fn draw_resources_tab(ui: &mut egui::Ui, state: &mut ViewerState, world: &mut EditorWorld) {
    egui::CollapsingHeader::new("ClearColor")
        .default_open(true)
        .show(ui, |ui| {
            let srgba = world.clear_color.0.to_srgba();
            let mut rgb = [srgba.red, srgba.green, srgba.blue];
            if ui.color_edit_button_rgb(&mut rgb).changed() {
                world.clear_color.0 = Color::srgb(rgb[0], rgb[1], rgb[2]);
            }
        });

    egui::CollapsingHeader::new("GlobalAmbientLight")
        .default_open(true)
        .show(ui, |ui| {
            ui.add(
                egui::Slider::new(&mut world.ambient.brightness, 0.0..=2000.0).text("Brightness"),
            );
            let srgba = world.ambient.color.to_srgba();
            let mut rgb = [srgba.red, srgba.green, srgba.blue];
            if ui.color_edit_button_rgb(&mut rgb).changed() {
                world.ambient.color = Color::srgb(rgb[0], rgb[1], rgb[2]);
            }
        });

    egui::CollapsingHeader::new("CameraRig")
        .default_open(true)
        .show(ui, |ui| {
            vector3_fields(ui, &mut state.camera.target, 0.05);
            ui.add(egui::Slider::new(&mut state.camera.distance, 0.25..=200.0).text("Distance"));
            ui.add(egui::Slider::new(&mut state.camera.fly_speed, 0.5..=60.0).text("Fly speed"));
            if ui.small_button("Reset Camera").clicked() {
                state.camera = Default::default();
            }
        });
}

fn draw_systems_tab(
    ui: &mut egui::Ui,
    state: &ViewerState,
    world: &EditorWorld,
    queries: &EditorQueries,
) {
    let dt = world.time.delta_secs();
    let fps = if dt > 0.0 { 1.0 / dt } else { 0.0 };
    ui.label(format!("FPS: {:.1} ({:.2} ms)", fps, dt * 1000.0));
    ui.label(format!("Viewport mode: {:?}", state.kind));
    ui.label(format!("Active tool: {}", state.tool.label()));
    ui.label(format!(
        "Turntable play: {}",
        if state.playing { "Playing" } else { "Paused" }
    ));
    ui.label(format!(
        "Editor entities: {}",
        queries.editor_entities.iter().count()
    ));
    ui.label(format!(
        "Mesh3d parts: {}",
        queries.model_parts.iter().count()
    ));
}

fn draw_left_toolbar(
    viewport_ui: &mut egui::Ui,
    state: &mut ViewerState,
    global_transforms: &Query<&GlobalTransform>,
) {
    egui::Panel::left("vorbe_tools")
        .exact_size(46.0)
        .frame(
            Frame::new()
                .fill(Color32::from_rgb(24, 27, 39))
                .stroke(Stroke::new(1.0, LINE))
                .inner_margin(4.0),
        )
        .show(viewport_ui, |ui| {
            ui.vertical_centered(|ui| {
                for (symbol, tip, tool) in [
                    ("\u{e1dc}", "Select (Q)", EditorTool::Select),
                    ("\u{e0a4}", "Move (W)", EditorTool::Move),
                    ("\u{e036}", "Rotate (E)", EditorTool::Rotate),
                    ("\u{e1d0}", "Scale (R)", EditorTool::Scale),
                ] {
                    ui.add_space(4.0);
                    let active = state.tool == tool;
                    let btn = egui::Button::new(egui::RichText::new(symbol).size(18.0))
                        .fill(if active { BLUE } else { PANEL_ALT });
                    if ui.add_sized([34.0, 34.0], btn).on_hover_text(tip).clicked() {
                        state.tool = tool;
                    }
                }
                ui.add_space(4.0);
                let focus_btn =
                    egui::Button::new(egui::RichText::new("\u{e1e2}").size(18.0)).fill(PANEL_ALT);
                if ui
                    .add_sized([34.0, 34.0], focus_btn)
                    .on_hover_text("Focus Selected (F)")
                    .clicked()
                {
                    focus_selected(state, global_transforms);
                }
            });
        });
}

fn draw_central_viewport(
    viewport_ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    egui::CentralPanel::default()
        .frame(Frame::new().fill(Color32::TRANSPARENT).inner_margin(0.0))
        .show(viewport_ui, |ui| {
            let rect = ui.max_rect();
            let response = ui.allocate_rect(rect, Sense::click_and_drag());

            if state.kind == ContentKind::Empty {
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 0.0, Color32::from_rgb(31, 34, 46));
                paint_2d_grid(&painter, rect);
                let center = rect.center();
                painter.text(
                    center - Vec2::new(0.0, 42.0),
                    egui::Align2::CENTER_CENTER,
                    "VORBE",
                    egui::FontId::proportional(34.0),
                    TEXT,
                );
                painter.text(
                    center - Vec2::new(0.0, 4.0),
                    egui::Align2::CENTER_CENTER,
                    "Open a GLTF / GLB scene, 2D image, or spawn a primitive to begin",
                    egui::FontId::proportional(15.0),
                    MUTED,
                );
                if ui
                    .put(
                        Rect::from_center_size(
                            center + Vec2::new(-96.0, 46.0),
                            Vec2::new(172.0, 34.0),
                        ),
                        egui::Button::new("Open asset…"),
                    )
                    .clicked()
                {
                    if let Some(path) = pick_asset() {
                        let ids = collect_editor_ids(queries);
                        load_asset(path, state, &mut world.commands, &world.asset_server, &ids);
                    }
                }
                if ui
                    .put(
                        Rect::from_center_size(
                            center + Vec2::new(96.0, 46.0),
                            Vec2::new(172.0, 34.0),
                        ),
                        egui::Button::new("\u{e3d4}  Spawn Cube"),
                    )
                    .clicked()
                {
                    spawn_primitive(
                        PrimitiveKind::Cube,
                        state,
                        &mut world.commands,
                        &mut world.meshes,
                        &mut world.materials,
                    );
                }
                return;
            }

            let axis_lock = active_axis_lock(&world.keys);
            let painter = ui.painter_at(rect);
            painter.rect_stroke(rect, 0.0, Stroke::new(1.0, LINE), egui::StrokeKind::Inside);
            let mode_label = if state.kind == ContentKind::Image2d {
                "2D · IMAGE VIEW".to_string()
            } else if let Some(axis) = axis_lock {
                format!(
                    "3D · {} [{}]",
                    state.tool.label().to_uppercase(),
                    axis.label()
                )
            } else {
                format!("3D · {}", state.tool.label().to_uppercase())
            };
            painter.text(
                rect.left_top() + Vec2::new(15.0, 14.0),
                egui::Align2::LEFT_TOP,
                mode_label,
                egui::FontId::proportional(12.0),
                Color32::from_rgb(197, 205, 227),
            );
            if !state.display_name.is_empty() {
                painter.text(
                    rect.right_top() + Vec2::new(-15.0, 14.0),
                    egui::Align2::RIGHT_TOP,
                    &state.display_name,
                    egui::FontId::proportional(12.0),
                    MUTED,
                );
            }

            handle_viewport_pointer(ui, &response, state, world, queries, axis_lock);
        });
}

fn active_axis_lock(keys: &ButtonInput<KeyCode>) -> Option<AxisLock> {
    if keys.pressed(KeyCode::KeyX) {
        Some(AxisLock::X)
    } else if keys.pressed(KeyCode::KeyY) {
        Some(AxisLock::Y)
    } else if keys.pressed(KeyCode::KeyZ) {
        Some(AxisLock::Z)
    } else {
        None
    }
}

fn handle_viewport_pointer(
    ui: &egui::Ui,
    response: &egui::Response,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
    axis_lock: Option<AxisLock>,
) {
    let hovered = response.hovered();
    let (
        scroll_y,
        delta,
        rmb_down,
        mmb_down,
        lmb_down,
        rmb_pressed,
        mmb_pressed,
        lmb_pressed,
        shift,
        ctrl,
    ) = ui.input(|i| {
        (
            i.smooth_scroll_delta.y,
            i.pointer.delta(),
            i.pointer.secondary_down(),
            i.pointer.middle_down(),
            i.pointer.primary_down(),
            i.pointer.secondary_pressed(),
            i.pointer.button_pressed(egui::PointerButton::Middle),
            i.pointer.primary_pressed(),
            i.modifiers.shift,
            i.modifiers.ctrl,
        )
    });

    if hovered {
        if rmb_pressed {
            state.drag = if state.kind == ContentKind::Image2d {
                ViewportDrag::Pan
            } else {
                ViewportDrag::Freelook
            };
        } else if mmb_pressed {
            state.drag = if state.kind == ContentKind::Image2d || shift {
                ViewportDrag::Pan
            } else if ctrl {
                ViewportDrag::Zoom
            } else {
                ViewportDrag::Orbit
            };
        } else if lmb_pressed
            && state.kind != ContentKind::Image2d
            && state.tool != EditorTool::Select
            && state.selected.is_some()
        {
            state.drag = ViewportDrag::Gizmo;
        }
    }

    let drag_ended = match state.drag {
        ViewportDrag::None => false,
        ViewportDrag::Freelook => !rmb_down,
        ViewportDrag::Orbit | ViewportDrag::Zoom => !mmb_down,
        ViewportDrag::Pan => {
            if state.kind == ContentKind::Image2d {
                !mmb_down && !rmb_down
            } else {
                !mmb_down
            }
        }
        ViewportDrag::Gizmo => !lmb_down,
    };
    if drag_ended {
        state.drag = ViewportDrag::None;
    }

    if delta != Vec2::ZERO {
        let d = bevy::prelude::Vec2::new(delta.x, delta.y);
        match state.drag {
            ViewportDrag::None => {}
            ViewportDrag::Freelook => state.camera.freelook_rotate(d),
            ViewportDrag::Orbit => state.camera.orbit_3d(d),
            ViewportDrag::Pan => {
                if state.kind == ContentKind::Image2d {
                    state.camera.pan_2d_by(d);
                } else {
                    state.camera.pan_3d(d);
                }
            }
            ViewportDrag::Zoom => state.camera.zoom_3d(-d.y * 4.0),
            ViewportDrag::Gizmo => {
                if let Some(entity) = state.selected {
                    if let Ok(mut transform) = queries.transforms.get_mut(entity) {
                        apply_tool_drag(
                            state.tool,
                            &mut transform,
                            d,
                            state.camera.right(),
                            state.camera.up(),
                            state.camera.distance,
                            axis_lock,
                        );
                    }
                }
            }
        }
    }

    if hovered && scroll_y != 0.0 {
        if state.kind == ContentKind::Image2d {
            state.camera.zoom_2d_by(scroll_y);
        } else if state.drag == ViewportDrag::Freelook {
            state.camera.adjust_fly_speed(scroll_y);
        } else {
            state.camera.zoom_3d(scroll_y);
        }
    }

    if response.clicked_by(egui::PointerButton::Primary) && state.kind != ContentKind::Image2d {
        if let Some(pos) = response.interact_pointer_pos() {
            pick_entity_at_cursor(pos, state, queries);
        }
    }

    let _ = world;
}

fn pick_entity_at_cursor(cursor: egui::Pos2, state: &mut ViewerState, queries: &EditorQueries) {
    let Ok((camera, cam_gt)) = queries.camera_3d.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_gt, bevy::prelude::Vec2::new(cursor.x, cursor.y))
    else {
        return;
    };

    let mut best_hit: Option<(Entity, f32)> = None;
    for (entity, gt, maybe_aabb) in &queries.pickables {
        let (min, max) = world_aabb(gt, maybe_aabb);
        if let Some(t) = ray_aabb_hit(ray.origin, *ray.direction, min, max) {
            if best_hit.is_none_or(|(_, best_t)| t < best_t) {
                best_hit = Some((entity, t));
            }
        }
    }

    if let Some((entity, _)) = best_hit {
        state.selected = Some(entity);
        state.log(format!("Selected entity {}", entity.index()));
    } else if state.tool == EditorTool::Select {
        state.selected = None;
    }
}

fn world_aabb(gt: &GlobalTransform, maybe_aabb: Option<&Aabb>) -> (Vec3, Vec3) {
    let center = maybe_aabb
        .map(|a| Vec3::from(a.center))
        .unwrap_or(Vec3::ZERO);
    let half = maybe_aabb
        .map(|a| Vec3::from(a.half_extents).max(Vec3::splat(0.1)))
        .unwrap_or(Vec3::splat(0.5));
    let mat = gt.to_matrix();
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for sx in [-1.0, 1.0] {
        for sy in [-1.0, 1.0] {
            for sz in [-1.0, 1.0] {
                let local = center + Vec3::new(sx * half.x, sy * half.y, sz * half.z);
                let world = mat.transform_point3(local);
                min = min.min(world);
                max = max.max(world);
            }
        }
    }
    (min, max)
}

fn draw_help_window(ctx: &egui::Context, state: &mut ViewerState) {
    if !state.show_help {
        return;
    }
    let mut open = state.show_help;
    egui::Window::new("VORBE — Controls & Shortcuts")
        .open(&mut open)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(egui::RichText::new("3D Viewport (Godot-style)").strong());
            ui.label("RMB + Drag : Freelook (look in place)");
            ui.label("RMB + W/A/S/D : Fly forward/back/strafe");
            ui.label("RMB + E/Q : Fly up / down");
            ui.label("RMB + Shift / Alt : Fast / Slow fly");
            ui.label("RMB + Scroll : Adjust fly speed");
            ui.label("MMB + Drag : Orbit around target");
            ui.label("Shift + MMB : Pan camera");
            ui.label("Ctrl + MMB / Scroll : Zoom");
            ui.label("LMB Click : Pick entity");
            ui.label("LMB Drag (Move/Rotate/Scale) : Transform (+ X/Y/Z axis lock)");
            ui.separator();
            ui.label(egui::RichText::new("Tools & Actions").strong());
            ui.label("Q / W / E / R : Select / Move / Rotate / Scale");
            ui.label("F : Focus selected (or reset 2D view)");
            ui.label("G : Toggle grid");
            ui.label("Space : Play / Pause turntable");
            ui.label("Delete : Delete selected entity");
            ui.separator();
            ui.label(egui::RichText::new("2D Viewport").strong());
            ui.label("MMB / RMB + Drag or WASD / Arrows : Pan");
            ui.label("Scroll : Zoom");
        });
    state.show_help = open;
}

fn vector3_fields(ui: &mut egui::Ui, value: &mut Vec3, speed: f32) {
    ui.horizontal(|ui| {
        ui.add(egui::DragValue::new(&mut value.x).speed(speed).prefix("X "));
        ui.add(egui::DragValue::new(&mut value.y).speed(speed).prefix("Y "));
        ui.add(egui::DragValue::new(&mut value.z).speed(speed).prefix("Z "));
    });
}

fn asset_tile(ui: &mut egui::Ui, label: &str, icon: &str, selected: bool) -> egui::Response {
    let fill = if selected {
        Color32::from_rgb(53, 55, 91)
    } else {
        PANEL
    };
    let frame = Frame::new()
        .fill(fill)
        .stroke(Stroke::new(
            1.0,
            if selected {
                PURPLE
            } else {
                Color32::TRANSPARENT
            },
        ))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(12, 7))
        .show(ui, |ui| {
            ui.set_min_width(74.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new(icon).size(25.0).color(if selected {
                    Color32::from_rgb(190, 170, 255)
                } else {
                    Color32::from_rgb(136, 150, 197)
                }));
                ui.label(egui::RichText::new(label).color(TEXT).small());
            });
        });
    frame.response.interact(Sense::click())
}

fn paint_gradient(painter: &egui::Painter, rect: Rect, start: Color32, end: Color32) {
    let steps = 96;
    let width = rect.width() / steps as f32;
    for index in 0..steps {
        let amount = index as f32 / (steps - 1) as f32;
        let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * amount).round() as u8;
        let color = Color32::from_rgb(
            mix(start.r(), end.r()),
            mix(start.g(), end.g()),
            mix(start.b(), end.b()),
        );
        let strip = Rect::from_min_size(
            rect.min + Vec2::new(width * index as f32, 0.0),
            Vec2::new(width + 1.0, rect.height()),
        );
        painter.rect_filled(strip, 0.0, color);
    }
}

fn paint_2d_grid(painter: &egui::Painter, rect: Rect) {
    let spacing = 48.0;
    let center = rect.center();
    let color = Color32::from_rgba_unmultiplied(115, 128, 160, 30);
    let mut x = center.x.rem_euclid(spacing);
    while x < rect.right() {
        painter.line_segment(
            [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
            Stroke::new(1.0, color),
        );
        x += spacing;
    }
    let mut y = center.y.rem_euclid(spacing);
    while y < rect.bottom() {
        painter.line_segment(
            [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
            Stroke::new(1.0, color),
        );
        y += spacing;
    }
}

fn draw_animation_window(ctx: &egui::Context, preview: &mut crate::preview::AnimationPreview) {
    egui::Window::new("\u{e792} Animation preview")
        .default_pos([340.0, 115.0])
        .default_width(300.0)
        .show(ctx, |ui| {
            if preview.clips.is_empty() {
                ui.label("Open a GLTF/GLB containing animation clips.");
                return;
            }
            let previous = preview.selected;
            egui::ComboBox::from_id_salt("animation_clip")
                .selected_text(&preview.clips[preview.selected].0)
                .show_ui(ui, |ui| {
                    for (index, (name, _)) in preview.clips.iter().enumerate() {
                        ui.selectable_value(&mut preview.selected, index, name);
                    }
                });
            if previous != preview.selected {
                preview.restart = true;
                preview.seek = Some(0.0);
            }
            ui.label(format!(
                "{} animation players in loaded scene",
                preview.targets
            ));
            let duration = preview.clips[preview.selected].1;
            let mut position = preview.position;
            if ui
                .add(egui::Slider::new(&mut position, 0.0..=duration).text("Seconds"))
                .changed()
            {
                preview.seek = Some(position);
            }
            ui.add(egui::Slider::new(&mut preview.speed, 0.05..=3.0).text("Speed"));
            ui.checkbox(&mut preview.looping, "Loop");
        });
}

fn hierarchy_matches(entity: Entity, filter: &str, queries: &EditorQueries) -> bool {
    let Ok((_, name, _, children)) = queries.hierarchy.get(entity) else {
        return false;
    };
    matches_filter(name.map_or("Entity", Name::as_str), filter)
        || children.is_some_and(|children| {
            children
                .iter()
                .any(|child| hierarchy_matches(child, filter, queries))
        })
}

fn draw_hierarchy_node(
    ui: &mut egui::Ui,
    entity: Entity,
    state: &mut ViewerState,
    queries: &mut EditorQueries,
) {
    if !hierarchy_matches(entity, &state.scene_filter, queries) {
        return;
    }
    let Ok((_, name, _, children)) = queries.hierarchy.get(entity) else {
        return;
    };
    let label = name.map_or_else(|| format!("Entity {}", entity.index()), ToString::to_string);
    let children: Vec<Entity> = children
        .map(|children| children.iter().collect())
        .unwrap_or_default();
    let header = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        Id::new(("scene", entity)),
        true,
    );
    header
        .show_header(ui, |ui| {
            let response =
                ui.selectable_label(state.selected == Some(entity), format!("\u{e1da} {label}"));
            if response.clicked() {
                state.selected = Some(entity);
            }
            if response.double_clicked() {
                state.selected = Some(entity);
                focus_selected(state, &queries.global_transforms);
            }
            if let Ok(mut visibility) = queries.visibilities.get_mut(entity) {
                let mut visible = *visibility != Visibility::Hidden;
                if ui
                    .small_button(if visible { "\u{e220}" } else { "\u{e224}" })
                    .on_hover_text("Toggle local visibility")
                    .clicked()
                {
                    visible = !visible;
                    *visibility = if visible {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    };
                }
            }
        })
        .body(|ui| {
            for child in children {
                draw_hierarchy_node(ui, child, state, queries);
            }
        });
}
