use bevy::{
    camera::{Viewport, primitives::Aabb},
    ecs::system::SystemParam,
    prelude::*,
    window::PrimaryWindow,
};
use bevy_egui::{EguiContexts, egui};
use egui::{Color32, Frame, Id, LayerId, Rect, Sense, Stroke, Vec2};

use crate::{
    bridge::{AgentSession, Connection},
    camera::{CameraPreset, EditorCamera2d, EditorCamera3d, ray_aabb_hit},
    content_browser::ContentBrowser,
    layout::LayoutPreferences,
    scene::{
        AxisLock, BottomTab, ContentKind, EditorEntity, EditorTool, PrimitiveKind, RightBottomTab,
        RightTopTab, ViewerState, ViewportDrag, apply_tool_drag, clear_scene, delete_selected,
        focus_selected, load_asset, matches_filter, pick_asset, pick_folder, spawn_primitive,
    },
    scene_store,
    world_tools::{self, WorldPreview},
};

pub(crate) const BG: Color32 = Color32::from_rgb(19, 21, 30);
const PANEL: Color32 = Color32::from_rgb(27, 30, 42);
pub(crate) const PANEL_ALT: Color32 = Color32::from_rgb(34, 37, 52);
pub(crate) const LINE: Color32 = Color32::from_rgb(52, 57, 76);
pub(crate) const TEXT: Color32 = Color32::from_rgb(226, 230, 244);
pub(crate) const MUTED: Color32 = Color32::from_rgb(142, 150, 174);
const BLUE: Color32 = Color32::from_rgb(79, 132, 255);
const PURPLE: Color32 = Color32::from_rgb(157, 91, 255);

type EntityComponentFlags<'w, 's> = Query<
    'w,
    's,
    (
        Has<Mesh3d>,
        Has<Sprite>,
        Has<PointLight>,
        Has<DirectionalLight>,
        Has<SpotLight>,
        Has<Camera>,
    ),
>;
type ModelParts<'w, 's> =
    Query<'w, 's, (Entity, Option<&'static Name>), (With<Mesh3d>, Without<EditorEntity>)>;
type SceneHierarchy<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static Name>,
        Option<&'static ChildOf>,
        Option<&'static Children>,
    ),
>;
type PickableEntities<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static GlobalTransform, Option<&'static Aabb>),
    Or<(With<Mesh3d>, With<EditorEntity>)>,
>;
type ViewportCamera<'w, 's> = Query<
    'w,
    's,
    (&'static mut Camera, &'static GlobalTransform),
    (With<EditorCamera3d>, Without<EditorCamera2d>),
>;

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
    agent: ResMut<'w, AgentSession>,
    documents: ResMut<'w, crate::documents::Documents>,
    game: ResMut<'w, crate::game_runner::GameRunner>,
    project: ResMut<'w, crate::project::ProjectSession>,
    preview: ResMut<'w, crate::preview::AnimationPreview>,
    atlas: ResMut<'w, crate::preview::AtlasPreview>,
    view_settings: ResMut<'w, crate::preview::ViewSettings>,
    world_preview: ResMut<'w, WorldPreview>,
    app_exit: MessageWriter<'w, AppExit>,
}

#[derive(SystemParam)]
pub struct EditorQueries<'w, 's> {
    transforms:
        Query<'w, 's, &'static mut Transform, (Without<EditorCamera3d>, Without<EditorCamera2d>)>,
    global_transforms: Query<'w, 's, &'static GlobalTransform>,
    inherited_visibility: Query<'w, 's, &'static InheritedVisibility>,
    visibilities: Query<'w, 's, &'static mut Visibility>,
    hierarchy_links: EntityComponentFlags<'w, 's>,
    suns: Query<
        'w,
        's,
        (Entity, Option<&'static Name>, &'static mut DirectionalLight),
        Without<crate::preview::PreviewSun>,
    >,
    primitives: Query<'w, 's, &'static PrimitiveKind>,
    material_handles: Query<'w, 's, &'static MeshMaterial3d<StandardMaterial>>,
    model_parts: ModelParts<'w, 's>,
    hierarchy: SceneHierarchy<'w, 's>,
    editor_entities: Query<'w, 's, (Entity, Option<&'static Name>), With<EditorEntity>>,
    pickables: PickableEntities<'w, 's>,
    camera_3d: ViewportCamera<'w, 's>,
    camera_2d: Query<'w, 's, &'static mut Camera, (With<EditorCamera2d>, Without<EditorCamera3d>)>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

pub fn editor_ui(
    mut contexts: EguiContexts,
    mut state: ResMut<ViewerState>,
    mut world: EditorWorld,
    mut queries: EditorQueries,
    mut styled: Local<bool>,
    mut browser: Local<ContentBrowser>,
    mut layout: Local<LayoutPreferences>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if !*styled {
        apply_theme(ctx);
        *styled = true;
    }
    state.egui_wants_keyboard = ctx.egui_wants_keyboard_input();

    if world.project.root().is_none() {
        draw_project_start_screen(ctx, &mut state, &mut world, &mut queries);
        return Ok(());
    }
    layout.load_project(&mut state);
    if let Some(path) = world.project.pending_open.take() {
        open_project_item(path, &mut state, &mut world, &queries);
    }

    let save_as = ctx.input_mut(|input| {
        input.consume_key(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::S,
        )
    });
    if save_as || ctx.input_mut(|input| input.consume_key(egui::Modifiers::COMMAND, egui::Key::S)) {
        save_from_editor(&state, &mut world, save_as);
    }
    let mut viewport_ui = egui::Ui::new(
        ctx.clone(),
        Id::new("vorbe_viewport"),
        egui::UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );

    draw_top_bar(&mut viewport_ui, &mut state, &mut world, &mut queries);
    draw_scene_tabs(&mut viewport_ui, &mut state, &mut world);
    draw_status_bar(&mut viewport_ui, &state, &world);
    let content_bottom = viewport_ui.available_rect_before_wrap().bottom();
    let max_content_height = (ctx.viewport_rect().height() * 0.53).clamp(184.0, 440.0);
    let content_divider = state.show_content.then(|| {
        let height = state.content_height.clamp(184.0, max_content_height);
        draw_bottom_panel(
            &mut viewport_ui,
            &mut state,
            &mut world,
            &queries,
            &mut browser,
            height,
        );
        reserve_divider(&mut viewport_ui, egui::Panel::bottom("content_divider"))
    });
    let max_inspector_width = (viewport_ui.available_width() * 0.4).clamp(215.0, 425.0);
    let inspector_divider = state.show_inspector.then(|| {
        let width = state.inspector_width.clamp(215.0, max_inspector_width);
        draw_right_panel(
            &mut viewport_ui,
            &mut state,
            &mut world,
            &mut queries,
            width,
        );
        reserve_divider(&mut viewport_ui, egui::Panel::right("inspector_divider"))
    });
    let max_hierarchy_width = (viewport_ui.available_width() * 0.41).clamp(190.0, 390.0);
    let hierarchy_divider = state.show_hierarchy.then(|| {
        let width = state.hierarchy_width.clamp(190.0, max_hierarchy_width);
        draw_scene_panel(
            &mut viewport_ui,
            &mut state,
            &mut world,
            &mut queries,
            width,
        );
        reserve_divider(&mut viewport_ui, egui::Panel::left("hierarchy_divider"))
    });
    draw_left_toolbar(&mut viewport_ui, &mut state, &queries.global_transforms);
    draw_central_viewport(&mut viewport_ui, &mut state, &mut world, &mut queries);
    let screen = ctx.viewport_rect();
    if let Some(pointer) = divider_pointer(&viewport_ui, content_divider, "content_resize", false) {
        state.content_height =
            (content_bottom - DIVIDER_SIZE / 2.0 - pointer.y).clamp(184.0, max_content_height);
    }
    if let Some(pointer) =
        divider_pointer(&viewport_ui, inspector_divider, "inspector_resize", true)
    {
        state.inspector_width =
            (screen.right() - DIVIDER_SIZE / 2.0 - pointer.x).clamp(215.0, max_inspector_width);
    }
    if let Some(pointer) =
        divider_pointer(&viewport_ui, hierarchy_divider, "hierarchy_resize", true)
    {
        state.hierarchy_width =
            (pointer.x - screen.left() - DIVIDER_SIZE / 2.0).clamp(190.0, max_hierarchy_width);
    }
    if let Err(error) = world.documents.show_preview(ctx) {
        state.log(error);
    }
    for error in world.documents.poll() {
        state.log(error);
    }
    if state.show_game_settings {
        draw_game_settings(ctx, &mut state, &mut world);
    }
    if state.show_animation {
        if state.kind == ContentKind::Image2d {
            draw_atlas_window(ctx, &mut world.atlas, &mut state.show_animation);
        } else {
            draw_animation_window(ctx, &mut world.preview, &mut state.show_animation);
        }
    }
    state.egui_wants_keyboard = ctx.egui_wants_keyboard_input();
    draw_help_window(ctx, &mut state);
    if !ctx.input(|input| input.pointer.any_down()) {
        layout.save_if_changed(&mut state);
    }

    Ok(())
}

fn draw_project_start_screen(
    ctx: &egui::Context,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    let mut root = egui::Ui::new(
        ctx.clone(),
        Id::new("vorbe_start"),
        egui::UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(ctx.viewport_rect()),
    );
    egui::CentralPanel::default()
        .frame(Frame::new().fill(BG))
        .show(&mut root, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space((ui.available_height() * 0.2).max(28.0));
                ui.label(
                    egui::RichText::new(crate::APP_NAME)
                        .size(34.0)
                        .strong()
                        .color(TEXT),
                );
                ui.label(egui::RichText::new(format!("v{}", crate::APP_VERSION)).color(MUTED));
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new("Create or open a Bevy project to begin.").color(MUTED),
                );
                ui.add_space(28.0);
                if ui
                    .add_sized([220.0, 40.0], egui::Button::new("Create project…"))
                    .clicked()
                    && let Some(folder) = crate::scene::pick_folder()
                {
                    select_project(folder, true, state, world, queries);
                }
                ui.add_space(8.0);
                if ui
                    .add_sized([220.0, 40.0], egui::Button::new("Open project…"))
                    .clicked()
                    && let Some(folder) = crate::scene::pick_folder()
                {
                    select_project(folder, false, state, world, queries);
                }
                ui.add_space(18.0);
                if state.unsaved_edits {
                    ui.label("Unsaved edits");
                }
                ui.label(egui::RichText::new(&state.status).color(MUTED));
            });
        });
}

fn select_project(
    folder: std::path::PathBuf,
    creating: bool,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &EditorQueries,
) {
    let had_project = world.project.root().is_some();
    match world.project.open_folder(&folder) {
        Ok(root) => {
            if had_project {
                let ids = collect_editor_ids(queries);
                clear_scene(state, &mut world.commands, &ids);
            }
            state.show_game_settings = false;
            state.scene_tabs.clear();
            state.project_root = root.clone();
            state.project_dir = root.clone();
            state.refresh_project_assets();
            let action = if creating {
                "Created project"
            } else {
                "Opened project"
            };
            state.log(format!("{action}: {}", root.display()));
        }
        Err(error) => state.log(format!("Cannot open project: {error}")),
    }
}

const DIVIDER_SIZE: f32 = 8.0;

fn reserve_divider(ui: &mut egui::Ui, panel: egui::Panel) -> Rect {
    panel
        .exact_size(DIVIDER_SIZE)
        .resizable(false)
        .show_separator_line(false)
        .frame(Frame::new().fill(BG))
        .show(ui, |ui| ui.max_rect())
        .inner
}

fn divider_pointer(
    ui: &egui::Ui,
    rect: Option<Rect>,
    id: &str,
    horizontal_resize: bool,
) -> Option<egui::Pos2> {
    let rect = rect?;
    let cursor = if horizontal_resize {
        egui::CursorIcon::ResizeHorizontal
    } else {
        egui::CursorIcon::ResizeVertical
    };
    let id = Id::new(id);
    let mut dragging = ui.data_mut(|data| data.get_temp::<bool>(id).unwrap_or(false));
    let (events, cursor_position) =
        ui.input(|input| (input.events.clone(), input.pointer.hover_pos()));
    let mut position = None;
    for event in events {
        match event {
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                ..
            } if rect.contains(pos) && ui.ctx().layer_id_at(pos) == Some(ui.layer_id()) => {
                dragging = true;
            }
            egui::Event::PointerMoved(pos) if dragging => {
                position = Some(pos);
            }
            egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: false,
                ..
            } if dragging => {
                dragging = false;
                position = Some(pos);
            }
            egui::Event::PointerGone => {
                dragging = false;
            }
            _ => {}
        }
    }
    ui.data_mut(|data| data.insert_temp(id, dragging));
    let hovered = cursor_position
        .is_some_and(|pos| rect.contains(pos) && ui.ctx().layer_id_at(pos) == Some(ui.layer_id()));
    let color = if dragging || hovered {
        ui.ctx().set_cursor_icon(cursor);
        BLUE
    } else {
        LINE
    };
    if horizontal_resize {
        ui.painter().vline(
            rect.center().x,
            rect.center().y - 16.0..=rect.center().y + 16.0,
            Stroke::new(2.0, color),
        );
    } else {
        ui.painter().hline(
            rect.center().x - 23.0..=rect.center().x + 23.0,
            rect.center().y,
            Stroke::new(2.0, color),
        );
    }
    position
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

pub(crate) fn icon_button(
    ui: &mut egui::Ui,
    glyph: &str,
    label: &str,
    enabled: bool,
    selected: bool,
) -> egui::Response {
    let button = egui::Button::new(egui::RichText::new(glyph).size(17.0))
        .min_size(Vec2::new(28.0, 26.0))
        .frame(selected)
        .selected(selected)
        .corner_radius(5.0);
    let response = ui.add_enabled(enabled, button);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, selected, label)
    });
    response.on_hover_text(label).on_disabled_hover_text(label)
}

pub(crate) fn paint_text(
    painter: &egui::Painter,
    anchor: egui::Pos2,
    align: egui::Align2,
    text: &str,
    size: f32,
    color: Color32,
    width: f32,
) {
    let mut job = egui::text::LayoutJob::simple_singleline(
        text.to_owned(),
        egui::FontId::proportional(size),
        color,
    );
    job.wrap.max_width = width.max(0.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = painter.layout_job(job);
    let rect = align.anchor_size(anchor, galley.size());
    painter.galley(rect.min, galley, color);
}

fn collect_editor_ids(queries: &EditorQueries) -> Vec<Entity> {
    queries
        .editor_entities
        .iter()
        .map(|(e, _)| e)
        .filter(|&entity| {
            queries
                .hierarchy
                .get(entity)
                .is_ok_and(|(_, _, parent, _)| parent.is_none())
        })
        .collect()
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
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(egui::RichText::new(format!("\u{e1da} {}", crate::APP_NAME)).size(19.0).strong().color(Color32::WHITE));
                    ui.label(egui::RichText::new(format!("v{}", crate::APP_VERSION)).small().color(Color32::from_rgb(220, 225, 246)));
                    ui.add_space(12.0);

                    ui.menu_button("File", |ui| {
                        if ui.button("New scene").clicked() {
                            world.commands.queue(|world: &mut World| scene_store::new_scene(world, "Untitled scene"));
                            ui.close();
                        }
                        if ui.button("Open scene or asset…").clicked() {
                            if let Some(path) = pick_asset(world.project.root()) {
                                open_project_item(path, state, world, queries);
                            }
                            ui.close();
                        }
                        if ui.button("Create project…").clicked() {
                            if let Some(folder) = pick_folder() {
                                select_project(folder, true, state, world, queries);
                            }
                            ui.close();
                        }
                        if ui.button("Open project…").clicked() {
                            if let Some(folder) = pick_folder() {
                                select_project(folder, false, state, world, queries);
                            }
                            ui.close();
                        }
                        if ui.button("Save scene    Ctrl+S").clicked() {
                            save_from_editor(state, world, false);
                            ui.close();
                        }
                        if ui.button("Save scene as…    Ctrl+Shift+S").clicked() {
                            save_from_editor(state, world, true);
                            ui.close();
                        }
                        ui.separator();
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
                        if ui.button("Undo    Ctrl+Z").clicked() {
                            world.commands.queue(crate::history::undo);
                            ui.close();
                        }
                        if ui.button("Redo    Ctrl+Y").clicked() {
                            world.commands.queue(crate::history::redo);
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Focus selected (F)").clicked() {
                            focus_selected(state, &queries.global_transforms);
                            ui.close();
                        }
                        if ui
                            .add_enabled(state.selected.is_some(), egui::Button::new("Reset transform"))
                            .clicked()
                        {
                            if let Some(entity) = state.selected
                                && let Ok(mut t) = queries.transforms.get_mut(entity) {
                                    *t = Transform::default();
                                    state.log("Reset selected transform");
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
                        ui.checkbox(&mut state.snap, "Snap gizmos");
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

                    ui.menu_button("\u{e24a} Content", |ui| {
                        if ui.button("Open project…").clicked() {
                            if let Some(folder) = pick_folder() {
                                select_project(folder, false, state, world, queries);
                            }
                            ui.close();
                        }
                        if ui.button("Import files…").clicked() {
                            import_project_assets(state, world, false);
                            ui.close();
                        }
                        if ui.button("Import folder…").clicked() {
                            import_project_assets(state, world, true);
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

                    ui.menu_button("Window", |ui| {
                        ui.checkbox(&mut state.show_hierarchy, "Hierarchy");
                        ui.checkbox(&mut state.show_inspector, "Inspector");
                        ui.checkbox(&mut state.show_content, "Content browser");
                        if ui.button("Agent connection").clicked() {
                            state.show_content = true;
                            state.bottom_tab = BottomTab::Agents;
                            ui.close();
                        }
                    });
                });

                ui.painter().hline(bar.x_range(), ui.cursor().min.y, Stroke::new(1.0, Color32::from_white_alpha(29)));
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    let controls = [
                        ("\u{e67c}", "Toggle hierarchy", &mut state.show_hierarchy),
                        ("\u{e228}", "Toggle inspector", &mut state.show_inspector),
                        ("\u{e24a}", "Toggle content browser", &mut state.show_content),
                    ];
                    for (glyph, label, open) in controls {
                        if icon_button(ui, glyph, label, true, *open).clicked() {
                            *open = !*open;
                        }
                    }
                    ui.separator();
                    let scene = if state.display_name.is_empty() { "Main scene" } else { &state.display_name };
                    let (_, title) = ui.allocate_space(Vec2::new(160.0, 26.0));
                    paint_text(ui.painter(), title.left_center(), egui::Align2::LEFT_CENTER, scene, 12.0, TEXT, title.width());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(10.0);
                        draw_game_controls(ui, state, world);
                    });
                });
            });
        });
}

fn draw_scene_tabs(viewport_ui: &mut egui::Ui, state: &mut ViewerState, world: &mut EditorWorld) {
    if state.scene_tabs.is_empty() {
        return;
    }
    let mut requested = None;
    let mut closed = None;
    egui::Panel::top("scene_tabs")
        .exact_size(28.0)
        .frame(
            Frame::new()
                .fill(PANEL)
                .inner_margin(egui::Margin::symmetric(8, 4)),
        )
        .show(viewport_ui, |ui| {
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| {
                    for path in &state.scene_tabs {
                        let active = state.scene_path.as_ref() == Some(path);
                        let file = path
                            .file_name()
                            .unwrap_or(path.as_os_str())
                            .to_string_lossy();
                        let label = if active && state.unsaved_edits {
                            format!("{file} *")
                        } else {
                            file.into_owned()
                        };
                        if ui
                            .selectable_label(active, label)
                            .on_hover_text(path.display().to_string())
                            .clicked()
                            && !active
                        {
                            requested = Some(path.clone());
                        }
                        if !active
                            && ui
                                .small_button("×")
                                .on_hover_text("Close inactive tab")
                                .clicked()
                        {
                            closed = Some(path.clone());
                        }
                    }
                });
            });
        });
    if let Some(path) = closed {
        state.scene_tabs.retain(|tab| tab != &path);
    }
    if let Some(path) = requested {
        if state.unsaved_edits {
            state.log("Save the current scene before switching tabs");
        } else {
            world.commands.queue(move |world: &mut World| {
                if let Err(error) = scene_store::open_scene(world, &path) {
                    world.resource_mut::<ViewerState>().log(error);
                }
            });
        }
    }
}

fn draw_game_controls(ui: &mut egui::Ui, state: &mut ViewerState, world: &mut EditorWorld) {
    let running = world.game.running();
    let label = if running {
        "\u{e46c} Stop game"
    } else {
        "\u{e3d0} Play game"
    };
    let tint = if running {
        Color32::from_rgb(245, 153, 166)
    } else {
        Color32::from_rgb(148, 240, 194)
    };
    if ui
        .button(egui::RichText::new(label).strong().color(tint))
        .clicked()
    {
        if running {
            if let Err(error) = world.game.stop() {
                state.log(error);
            }
        } else if let Some(root) = world.project.root() {
            if world.game.executable(root).is_some() {
                start_game(root, state, &mut world.game);
            } else {
                open_game_settings(root, state, &world.game);
            }
        }
    }
    if icon_button(
        ui,
        "\u{e228}",
        "Game launch settings",
        !running,
        state.show_game_settings,
    )
    .clicked()
        && let Some(root) = world.project.root()
    {
        open_game_settings(root, state, &world.game);
    }
    if icon_button(
        ui,
        "\u{e792}",
        "Animation preview",
        true,
        state.show_animation,
    )
    .clicked()
    {
        state.show_animation = !state.show_animation;
    }
    if icon_button(
        ui,
        "\u{e036}",
        "Orbit camera automatically (Space)",
        state.kind == ContentKind::Model3d,
        state.playing,
    )
    .clicked()
    {
        state.playing = !state.playing;
    }
}

fn open_game_settings(
    root: &std::path::Path,
    state: &mut ViewerState,
    game: &crate::game_runner::GameRunner,
) {
    state.game_path_input = game
        .executable(root)
        .map_or_else(String::new, |path| path.to_string_lossy().into_owned());
    state.show_game_settings = true;
}

fn start_game(
    root: &std::path::Path,
    state: &mut ViewerState,
    game: &mut crate::game_runner::GameRunner,
) -> bool {
    let scene = state.scene_path.as_deref().filter(|_| !state.unsaved_edits);
    match game.start(root, scene) {
        Ok(message) => {
            state.log(message);
            true
        }
        Err(error) => {
            state.log(error);
            state.show_content = true;
            state.bottom_tab = BottomTab::Console;
            false
        }
    }
}

fn draw_game_settings(ctx: &egui::Context, state: &mut ViewerState, world: &mut EditorWorld) {
    let Some(root) = world.project.root() else {
        return;
    };
    let mut open = state.show_game_settings;
    let mut play = false;
    let mut apply = false;
    egui::Window::new("Bevy game")
        .open(&mut open)
        .collapsible(false)
        .default_width(430.0)
        .anchor(egui::Align2::RIGHT_TOP, [-12.0, 80.0])
        .show(ctx, |ui| {
            ui.label("Executable built for this project");
            ui.add(
                egui::TextEdit::singleline(&mut state.game_path_input)
                    .hint_text("Executable path relative to the project or absolute")
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal(|ui| {
                if ui.button("Browse…").clicked()
                    && let Some(executable) = rfd::FileDialog::new()
                        .set_title("Choose the built Bevy game")
                        .set_directory(root)
                        .pick_file()
                {
                    state.game_path_input = executable.to_string_lossy().into_owned();
                }
                let ready = !state.game_path_input.trim().is_empty() && !world.game.running();
                apply = ui
                    .add_enabled(ready, egui::Button::new("Use executable"))
                    .clicked();
                play = ui
                    .add_enabled(ready, egui::Button::new("Play game"))
                    .clicked();
            });
        });
    if apply || play {
        if let Err(error) = world.game.choose(root, state.game_path_input.trim().into()) {
            state.log(format!(
                "Cannot save the game executable preference: {error}"
            ));
        }
        if apply || start_game(root, state, &mut world.game) {
            open = false;
        }
    }
    state.show_game_settings = open;
}

fn draw_animation_transport(ui: &mut egui::Ui, preview: &mut crate::preview::AnimationPreview) {
    ui.horizontal(|ui| {
        let enabled = preview.targets > 0;
        if icon_button(ui, "\u{e3d0}", "Play clip", enabled, preview.playing).clicked() {
            preview.playing = true;
        }
        if icon_button(ui, "\u{e39e}", "Pause clip", enabled, false).clicked() {
            preview.playing = false;
        }
        if icon_button(ui, "\u{e46c}", "Stop clip", enabled, false).clicked() {
            preview.playing = false;
            preview.restart = true;
            preview.seek = Some(0.0);
        }
        if icon_button(ui, "\u{e038}", "Restart clip", enabled, false).clicked() {
            preview.playing = true;
            preview.restart = true;
            preview.seek = Some(0.0);
        }
    });
}

fn agent_appearance(connection: Connection) -> (&'static str, Color32) {
    match connection {
        Connection::Connected => ("\u{eb5a}", Color32::from_rgb(143, 239, 188)),
        Connection::Waiting | Connection::Initializing => {
            ("\u{eb56}", Color32::from_rgb(248, 217, 144))
        }
        _ => ("\u{eb56}", Color32::from_rgb(206, 212, 239)),
    }
}

fn draw_agent_panel(
    ui: &mut egui::Ui,
    session: &mut AgentSession,
    source_path: Option<&std::path::Path>,
) {
    egui::ScrollArea::vertical().id_salt("agent_connection").show(ui, |ui| {
        ui.checkbox(&mut session.read_only, "Read-only MCP");
        ui.horizontal(|ui| {
            ui.heading("Agent connection");
            let now = ui.input(|input| input.time);
            let copied_id = egui::Id::new("agent_config_copied_at");
            let copied = ui.data(|data| data.get_temp::<f64>(copied_id))
                .is_some_and(|at| now - at < 2.0);
            if let Ok(executable) = std::env::current_exe()
                && ui.button(if copied { "Configuration copied" } else { "Copy MCP configuration" }).clicked()
            {
                let mut args = vec!["--mcp".to_owned()];
                if let Some(path) = source_path.and_then(|path| path.canonicalize().ok()) {
                    args.push("--open".to_owned());
                    args.push(path.to_string_lossy().into_owned());
                }
                let config = serde_json::json!({
                    "mcpServers": {
                        "vorbe": {"command": executable.to_string_lossy(), "args": args}
                    }
                });
                ui.ctx().copy_text(serde_json::to_string_pretty(&config).unwrap_or_default());
                ui.data_mut(|data| data.insert_temp(copied_id, now));
                ui.ctx().request_repaint_after(std::time::Duration::from_secs(2));
            }
        });
        ui.separator();

        let (glyph, color) = agent_appearance(session.connection);
        ui.label(egui::RichText::new(format!("{glyph}  {}", session.label())).strong().color(color));
        match session.connection {
            Connection::Connected => {
                let version = if session.client_version.is_empty() { "Unspecified" } else { &session.client_version };
                egui::Grid::new("agent_details").num_columns(2).spacing([18.0, 4.0]).show(ui, |ui| {
                    ui.label("Status");
                    ui.label("Connected");
                    ui.end_row();
                    ui.label("Client version");
                    ui.label(version);
                    ui.end_row();
                    ui.label("Transport");
                    ui.label("MCP via standard input/output");
                    ui.end_row();
                    ui.label("Last tool");
                    if let Some((tool, success)) = &session.last_tool {
                        ui.label(format!("{tool} · {}", if *success { "Succeeded" } else { "Returned an error" }));
                    } else {
                        ui.label("No tool calls yet");
                    }
                    ui.end_row();
                });
            }
            Connection::Initializing | Connection::Waiting => {
                ui.label("Waiting for the MCP handshake on standard input/output.");
            }
            Connection::Disabled | Connection::Disconnected => {
                ui.label("Launch VORBE from an MCP client with --mcp to connect. The client keeps the conversation.");
            }
        }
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
                if state.unsaved_edits {
                    ui.label("Unsaved edits");
                }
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
    browser: &mut ContentBrowser,
    height: f32,
) {
    egui::Panel::bottom("content_browser")
        .exact_size(height)
        .frame(
            Frame::new()
                .fill(PANEL)
                .stroke(Stroke::new(1.0, LINE))
                .inner_margin(8.0),
        )
        .show(viewport_ui, |ui| {
            ui.set_min_height(ui.available_height());
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (BottomTab::Project, "\u{e24a} Content"),
                    (BottomTab::Assets, "\u{e466} Scene assets"),
                    (BottomTab::Console, "\u{eae8} Console"),
                ] {
                    if ui
                        .selectable_label(state.bottom_tab == tab, label)
                        .clicked()
                    {
                        state.bottom_tab = tab;
                    }
                }
                let (glyph, color) = agent_appearance(world.agent.connection);
                let agent_label = world.agent.label();
                let label = match world.agent.connection {
                    Connection::Disabled => "Agents · Offline".to_owned(),
                    Connection::Waiting => "Agents · Waiting".to_owned(),
                    Connection::Initializing => "Agents · Connecting".to_owned(),
                    Connection::Disconnected => "Agents · Disconnected".to_owned(),
                    Connection::Connected => {
                        let mut short: String = agent_label.chars().take(20).collect();
                        if short.len() < agent_label.len() {
                            short.push('…');
                        }
                        format!("Agents · {short}")
                    }
                };
                if ui
                    .add(
                        egui::Button::selectable(
                            state.bottom_tab == BottomTab::Agents,
                            egui::RichText::new(format!("{glyph}  {label}")).color(color),
                        )
                        .truncate(),
                    )
                    .on_hover_text(format!("Agent connection · {agent_label}"))
                    .clicked()
                {
                    state.bottom_tab = BottomTab::Agents;
                }
                if state.bottom_tab != BottomTab::Project {
                    return;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Open asset…").clicked()
                        && let Some(path) = pick_asset(world.project.root())
                    {
                        open_project_item(path, state, world, queries);
                    }
                    ui.menu_button("Import…", |ui| {
                        if ui.button("Files…").clicked() {
                            import_project_assets(state, world, false);
                            ui.close();
                        }
                        if ui.button("Folder…").clicked() {
                            import_project_assets(state, world, true);
                            ui.close();
                        }
                    });
                    if ui.button("Refresh").clicked() {
                        state.refresh_project_assets();
                        state.log(format!("Refreshed: {} assets", state.scanned_assets.len()));
                    }
                });
            });
            ui.separator();

            match state.bottom_tab {
                BottomTab::Project => {
                    if let Some(path) = browser.show(ui, state, &mut world.documents) {
                        if path.is_dir() {
                            if path.starts_with(&state.project_root) {
                                state.project_dir = path;
                                state.refresh_project_assets();
                            }
                        } else {
                            open_project_item(path, state, world, queries);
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
                                            state.select(Some(entity));
                                        }
                                    }
                                }
                            });
                        });
                }
                BottomTab::Agents => {
                    draw_agent_panel(ui, &mut world.agent, state.source_path.as_deref())
                }
                BottomTab::Console => {
                    ui.horizontal(|ui| {
                        if ui.small_button("Clear").clicked() {
                            state.console_logs.clear();
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut state.console_filter)
                                .hint_text("Filter messages…")
                                .desired_width(175.0),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} entries", state.console_logs.len()))
                                .color(MUTED)
                                .small(),
                        );
                    });
                    ui.horizontal(|ui| {
                        let input = ui.add(
                            egui::TextEdit::singleline(&mut state.console_command)
                                .hint_text("Local commands · type help")
                                .desired_width(300.0),
                        );
                        let submitted = input.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter));
                        if (submitted || ui.button("Run").clicked())
                            && !state.console_command.trim().is_empty()
                        {
                            let command = std::mem::take(&mut state.console_command);
                            state.log(format!("> {command}"));
                            world.commands.queue(move |world: &mut World| {
                                let output = run_local_command(world, &command);
                                world.resource_mut::<ViewerState>().log(output);
                            });
                            if submitted {
                                input.request_focus();
                            }
                        }
                    });
                    egui::ScrollArea::vertical()
                        .id_salt("console_scroll")
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            let filter = state.console_filter.trim().to_lowercase();
                            for line in state.console_logs.iter().filter(|line| {
                                filter.is_empty() || line.to_lowercase().contains(&filter)
                            }) {
                                let color = if line.starts_with("[Game stderr]")
                                    || line.starts_with("[Editor ERROR]")
                                {
                                    Color32::from_rgb(245, 153, 166)
                                } else if line.starts_with("[Editor WARN]") {
                                    Color32::from_rgb(246, 197, 139)
                                } else {
                                    TEXT
                                };
                                ui.label(
                                    egui::RichText::new(line).monospace().small().color(color),
                                );
                            }
                        });
                }
            }
        });
}

fn save_from_editor(state: &ViewerState, world: &mut EditorWorld, save_as: bool) {
    let path = if save_as {
        None
    } else {
        state.scene_path.clone()
    };
    let scenes_dir = world.project.scenes_dir().filter(|path| path.is_dir());
    let start_dir = scenes_dir.as_deref().or_else(|| world.project.root());
    if let Some(path) = path.or_else(|| pick_scene_destination(start_dir)) {
        queue_scene_save(&mut world.commands, path);
    }
}

fn pick_scene_destination(start_dir: Option<&std::path::Path>) -> Option<std::path::PathBuf> {
    let mut path = rfd::FileDialog::new()
        .set_file_name("Untitled.scn.ron")
        .add_filter("Bevy scene", &["scn", "scn.ron"]);
    if let Some(start_dir) = start_dir {
        path = path.set_directory(start_dir);
    }
    let mut path = path.save_file()?;
    if !scene_store::is_scene(&path) {
        path.set_file_name(format!("{}.scn.ron", path.file_stem()?.to_string_lossy()));
    }
    Some(path)
}

fn import_project_assets(state: &mut ViewerState, world: &mut EditorWorld, folders: bool) {
    let Some(root) = world.project.root() else {
        state.log("Open a project before importing assets");
        return;
    };
    let dialog = rfd::FileDialog::new();
    let picked = if folders {
        dialog.pick_folders()
    } else {
        dialog.pick_files()
    };
    let Some(items) = picked else {
        return;
    };
    let directory = if state.project_dir.starts_with(root) {
        state.project_dir.as_path()
    } else {
        root
    };
    let report = crate::project::import_items(&items, directory);
    state.refresh_project_assets();
    if report.imported > 0 {
        state.log(format!("Imported {} asset item(s)", report.imported));
    }
    for error in report.errors {
        state.log(format!("Asset import failed: {error}"));
    }
}

fn queue_scene_save(commands: &mut Commands, path: std::path::PathBuf) {
    commands.queue(move |world: &mut World| {
        if let Err(error) = scene_store::save_scene(world, &path) {
            world.resource_mut::<ViewerState>().log(error);
        }
    });
}

fn open_project_item(
    path: std::path::PathBuf,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &EditorQueries,
) {
    if scene_store::is_scene(&path) {
        world.commands.queue(move |world: &mut World| {
            if let Err(error) = scene_store::open_scene(world, &path) {
                world.resource_mut::<ViewerState>().log(error);
            }
        });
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

fn run_local_command(world: &mut World, line: &str) -> String {
    use serde_json::json;
    let line = line.trim();
    let (command, rest) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
    let params = match command {
        "help" => return "Commands: world, fit, drop, restore, keep, status, new NAME, save NAME, open NAME".into(),
        "world" | "fit" => json!({"name":"inspect_world","arguments":{"fit":command == "fit"}}),
        "drop" | "restore" | "keep" | "status" => {
            let action = if command == "drop" { "start" } else { command };
            json!({"name":"gravity_preview","arguments":{"action":action}})
        }
        "new" | "save" | "open" => json!({"name":"scene_file","arguments":{"action":command,"name":rest.trim()}}),
        _ => return "Unknown command. Type help to see local commands.".into(),
    };
    crate::bridge::call(world, &params)
        .map(|value| value.to_string())
        .unwrap_or_else(|error| error)
}

fn draw_studio_lighting(
    ui: &mut egui::Ui,
    state: &mut ViewerState,
    settings: &mut crate::preview::ViewSettings,
) {
    ui.checkbox(&mut state.sun_enabled, "Enable studio sun");
    ui.checkbox(&mut settings.prefer_scene_sun, "Prefer scene sun");
    ui.checkbox(&mut settings.shadows, "Studio shadows");
    ui.add(egui::Slider::new(&mut state.sun_illuminance, 0.0..=100_000.0).text("Lux"));
    ui.add(egui::Slider::new(&mut settings.azimuth, -180.0..=180.0).text("Azimuth"));
    ui.add(egui::Slider::new(&mut settings.elevation, -90.0..=90.0).text("Elevation"));
    ui.horizontal(|ui| {
        ui.label("Sun color");
        ui.color_edit_button_rgb(&mut settings.sun_color);
    });
    ui.horizontal_wrapped(|ui| {
        for (label, (lux, azimuth, elevation, color)) in [
            ("Daylight", (10_000.0, 35.0, 50.0, [1.0, 0.95, 0.88])),
            ("Golden hour", (16_000.0, -55.0, 15.0, [1.0, 0.72, 0.45])),
            ("Overcast", (4_000.0, 35.0, 70.0, [0.78, 0.86, 1.0])),
        ] {
            if ui.button(label).clicked() {
                state.sun_enabled = true;
                state.sun_illuminance = lux;
                settings.azimuth = azimuth;
                settings.elevation = elevation;
                settings.sun_color = color;
                state.log(format!("Lighting preset: {label}"));
            }
        }
    });
}

fn draw_scene_sun_controls(ui: &mut egui::Ui, light: &mut DirectionalLight) -> bool {
    let intensity = ui
        .add(egui::Slider::new(&mut light.illuminance, 0.0..=100_000.0).text("Lux"))
        .changed();
    let shadows = ui
        .checkbox(&mut light.shadow_maps_enabled, "Cast shadows")
        .changed();
    let color = light.color.to_srgba();
    let mut rgb = [color.red, color.green, color.blue];
    let color_changed = ui
        .horizontal(|ui| {
            ui.label("Sun color");
            ui.color_edit_button_rgb(&mut rgb).changed()
        })
        .inner;
    if color_changed {
        light.color = Color::srgb(rgb[0], rgb[1], rgb[2]);
    }
    intensity || shadows || color_changed
}

fn draw_world_controls(ui: &mut egui::Ui, world: &mut EditorWorld) {
    ui.add(egui::Slider::new(&mut world.view_settings.far, 10.0..=5000.0).text("Draw distance"))
        .on_hover_text("Maximum camera distance in world units");
    ui.add(
        egui::Slider::new(&mut world.world_preview.max_size, 1.0..=50_000.0)
            .logarithmic(true)
            .text("Size warning"),
    )
    .on_hover_text("Maximum reference dimension in world units");
    ui.horizontal_wrapped(|ui| {
        let measure = ui.button("Measure").clicked();
        let fit = ui.button("Frame world").clicked();
        if measure || fit {
            world.commands.queue(move |world: &mut World| {
                world_tools::inspect_world(world, fit);
            });
        }
    });
    if let Some(bounds) = world.world_preview.last_bounds {
        let size = bounds.size();
        ui.label(format!(
            "{:.2} × {:.2} × {:.2} units",
            size.x, size.y, size.z
        ));
        if bounds.exceeds(world.world_preview.max_size) {
            ui.colored_label(
                Color32::from_rgb(249, 184, 134),
                "Exceeds the size warning threshold",
            );
        }
    }
}

fn draw_gravity_controls(ui: &mut egui::Ui, state: &ViewerState, world: &mut EditorWorld) {
    ui.label(world.world_preview.gravity_status());
    let testing = world.world_preview.testing();
    ui.add_enabled(
        !testing,
        egui::Slider::new(&mut world.world_preview.gravity, 0.1..=100.0).text("Acceleration"),
    );
    ui.add_enabled(
        !testing,
        egui::DragValue::new(&mut world.world_preview.floor)
            .speed(0.05)
            .range(-5_000.0..=5_000.0)
            .prefix("Floor Y "),
    );
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !testing && state.selected.is_some(),
                egui::Button::new("Drop selected"),
            )
            .clicked()
            && let Some(entity) = state.selected
        {
            world.commands.queue(move |world: &mut World| {
                if let Err(error) = world_tools::start_gravity(world, entity, None, None) {
                    world.resource_mut::<ViewerState>().log(error);
                }
            });
        }
        let restore = ui
            .add_enabled(testing, egui::Button::new("Restore"))
            .clicked();
        let keep = ui
            .add_enabled(testing, egui::Button::new("Keep position"))
            .clicked();
        if restore || keep {
            world.commands.queue(move |world: &mut World| {
                world_tools::finish_gravity(world, keep);
            });
        }
    });
    ui.label(
        egui::RichText::new("Raise the selection above the test floor.")
            .color(MUTED)
            .small(),
    );
}

fn draw_scene_panel(
    viewport_ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
    width: f32,
) {
    egui::Panel::left("scene_hierarchy")
        .exact_size(width)
        .resizable(false)
        .frame(Frame::new().fill(PANEL).inner_margin(8.0))
        .show(viewport_ui, |ui| {
            ui.set_min_width(ui.available_width());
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
                                .desired_width((ui.available_width() - 29.0).max(80.0)),
                        );
                        if !state.scene_filter.is_empty() && ui.small_button("×").clicked() {
                            state.scene_filter.clear();
                        }
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.menu_button("\u{e3d4}  Add Entity", |ui| {
                            draw_spawn_menu(ui, state, world, None);
                        });
                        ui.toggle_value(&mut state.selection_mode, "Multi")
                            .on_hover_text("Toggle entities in the selection");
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
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Entity").small().color(MUTED));
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new("\u{e220}").size(14.0).color(MUTED),
                                        );
                                    },
                                );
                            });
                            for root in roots {
                                draw_hierarchy_node(ui, root, 0, state, queries, world);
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
                        ui.add(
                            egui::Slider::new(&mut world.view_settings.far, 10.0..=5000.0)
                                .text("Draw distance"),
                        );
                        if ui.button("Lighting resources").clicked() {
                            state.show_inspector = true;
                            state.right_bottom_tab = RightBottomTab::Resources;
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
    width: f32,
) {
    egui::Panel::right("vorbe_inspector")
        .exact_size(width)
        .resizable(false)
        .frame(
            Frame::new()
                .fill(PANEL)
                .stroke(Stroke::new(1.0, LINE))
                .inner_margin(0.0),
        )
        .show(viewport_ui, |ui| {
            ui.set_min_width(ui.available_width());
            egui::Frame::new()
                .fill(BG)
                .inner_margin(egui::Margin::symmetric(7, 7))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let width = ((ui.available_width() - 8.0) / 3.0).max(1.0);
                        for (tab, icon, name, color) in [
                            (
                                RightBottomTab::Components,
                                "\u{e466}",
                                "Components",
                                Color32::from_rgb(138, 176, 255),
                            ),
                            (
                                RightBottomTab::Resources,
                                "\u{e1de}",
                                "Resources",
                                Color32::from_rgb(107, 219, 183),
                            ),
                            (
                                RightBottomTab::Systems,
                                "\u{e610}",
                                "Systems",
                                Color32::from_rgb(213, 166, 255),
                            ),
                        ] {
                            let active = state.right_bottom_tab == tab;
                            let (_, rect) = ui.allocate_space(Vec2::new(width, 47.0));
                            let response =
                                ui.interact(rect, ui.make_persistent_id(name), Sense::click());
                            response.widget_info(|| {
                                egui::WidgetInfo::selected(
                                    egui::WidgetType::SelectableLabel,
                                    true,
                                    active,
                                    name,
                                )
                            });
                            if response.clicked() {
                                state.right_bottom_tab = tab;
                            }
                            let painter = ui.painter_at(rect);
                            let fill = if active {
                                color.gamma_multiply(0.18)
                            } else if response.hovered() {
                                PANEL_ALT
                            } else {
                                BG
                            };
                            painter.rect_filled(rect, 5.0, fill);
                            if active {
                                painter.hline(
                                    rect.left() + 7.0..=rect.right() - 7.0,
                                    rect.bottom() - 2.0,
                                    Stroke::new(2.0, color),
                                );
                            }
                            painter.text(
                                rect.center_top() + Vec2::new(0.0, 4.0),
                                egui::Align2::CENTER_TOP,
                                icon,
                                egui::FontId::proportional(17.0),
                                color,
                            );
                            paint_text(
                                &painter,
                                rect.center_top() + Vec2::new(0.0, 25.0),
                                egui::Align2::CENTER_TOP,
                                name,
                                11.0,
                                color,
                                width - 4.0,
                            );
                        }
                    });
                });
            ui.separator();

            egui::ScrollArea::vertical()
                .id_salt("inspector_scroll")
                .show(ui, |ui| match state.right_bottom_tab {
                    RightBottomTab::Components => draw_components_tab(ui, state, world, queries),
                    RightBottomTab::Resources => draw_resources_tab(ui, state, world, queries),
                    RightBottomTab::Systems => draw_systems_tab(ui, state, world, queries),
                });
        });
}

fn draw_spawn_menu(
    ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    parent: Option<Entity>,
) {
    for (label, kind) in [
        ("Cube", PrimitiveKind::Cube),
        ("Sphere", PrimitiveKind::Sphere),
        ("Plane", PrimitiveKind::Plane),
        ("Point Light", PrimitiveKind::PointLight),
        ("Scene Sun", PrimitiveKind::DirectionalLight),
        ("Empty", PrimitiveKind::Empty),
    ] {
        if ui.button(label).clicked() {
            let child = spawn_primitive(
                kind,
                state,
                &mut world.commands,
                &mut world.meshes,
                &mut world.materials,
            );
            if let Some(parent) = parent {
                world.commands.entity(child).insert(ChildOf(parent));
                world
                    .commands
                    .entity(child)
                    .entry::<Transform>()
                    .and_modify(|mut transform| {
                        transform.translation = Vec3::Y * 1.25;
                    });
            }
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

    if !state.additional_selection.is_empty() {
        ui.label(format!(
            "{} selected · editing active entity",
            state.additional_selection.len() + 1
        ));
        ui.separator();
    }

    if let Ok((_, _, mut light)) = queries.suns.get_mut(entity) {
        ui.heading("Scene sun");
        state.unsaved_edits |= draw_scene_sun_controls(ui, &mut light);
    }
    if let Ok(material_handle) = queries.material_handles.get(entity)
        && let Some(mut material) = world.materials.get_mut(&material_handle.0)
    {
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
                ui.label("Emission (linear RGB)");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut material.emissive.red)
                            .range(0.0..=1000.0)
                            .speed(0.05)
                            .prefix("R "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut material.emissive.green)
                            .range(0.0..=1000.0)
                            .speed(0.05)
                            .prefix("G "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut material.emissive.blue)
                            .range(0.0..=1000.0)
                            .speed(0.05)
                            .prefix("B "),
                    );
                });
                let label = if queries.primitives.contains(entity) {
                    "Saved with the Bevy scene"
                } else {
                    "Session override · shared material"
                };
                ui.label(egui::RichText::new(label).color(MUTED));
            });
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

    if let Ok(mut visibility) = queries.visibilities.get_mut(entity) {
        egui::CollapsingHeader::new("\u{e220}  Visibility")
            .default_open(true)
            .show(ui, |ui| {
                let (glyph, label, color) = visibility_appearance(
                    *visibility,
                    queries.inherited_visibility.get(entity).ok(),
                );
                ui.label(
                    egui::RichText::new(format!("{glyph}  {label}"))
                        .color(color)
                        .strong(),
                );
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut *visibility, Visibility::Inherited, "Inherit");
                    ui.selectable_value(&mut *visibility, Visibility::Visible, "Visible");
                    ui.selectable_value(&mut *visibility, Visibility::Hidden, "Hidden");
                });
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

fn draw_resources_tab(
    ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    ui.spacing_mut().slider_width = (ui.available_width() - 148.0).clamp(48.0, 124.0);
    egui::CollapsingHeader::new("Lighting")
        .default_open(true)
        .show(ui, |ui| draw_lighting_resources(ui, state, world, queries));
    egui::CollapsingHeader::new("World rendering").show(ui, |ui| draw_world_controls(ui, world));
    egui::CollapsingHeader::new("Gravity preview")
        .show(ui, |ui| draw_gravity_controls(ui, state, world));
    egui::CollapsingHeader::new("Viewport background").show(ui, |ui| {
        let color = world.clear_color.0.to_srgba();
        let mut rgb = [color.red, color.green, color.blue];
        if ui.color_edit_button_rgb(&mut rgb).changed() {
            world.clear_color.0 = Color::srgb(rgb[0], rgb[1], rgb[2]);
        }
    });
    egui::CollapsingHeader::new("Viewport camera").show(ui, |ui| {
        vector3_fields(ui, &mut state.camera.target, 0.05);
        ui.add(egui::Slider::new(&mut state.camera.distance, 0.25..=200.0).text("Distance"));
        ui.add(egui::Slider::new(&mut state.camera.fly_speed, 0.5..=60.0).text("Fly speed"));
        if ui.small_button("Reset Camera").clicked() {
            state.camera = Default::default();
        }
    });
}

fn draw_lighting_resources(
    ui: &mut egui::Ui,
    state: &mut ViewerState,
    world: &mut EditorWorld,
    queries: &mut EditorQueries,
) {
    egui::CollapsingHeader::new("Ambient light")
        .default_open(true)
        .show(ui, |ui| {
            let brightness_changed = ui
                .add(
                    egui::Slider::new(&mut world.ambient.brightness, 0.0..=2_000.0)
                        .text("Brightness"),
                )
                .changed();
            let color = world.ambient.color.to_srgba();
            let mut rgb = [color.red, color.green, color.blue];
            let color_changed = ui
                .horizontal(|ui| {
                    ui.label("Ambient color");
                    ui.color_edit_button_rgb(&mut rgb).changed()
                })
                .inner;
            if color_changed {
                world.ambient.color = Color::srgb(rgb[0], rgb[1], rgb[2]);
            }
            if (brightness_changed || color_changed) && state.kind == ContentKind::Model3d {
                state.ambient_edited = true;
                state.unsaved_edits = true;
            }
        });

    if queries.suns.is_empty() {
        if ui.button("Add scene sun").clicked() {
            spawn_primitive(
                PrimitiveKind::DirectionalLight,
                state,
                &mut world.commands,
                &mut world.meshes,
                &mut world.materials,
            );
        }
    } else {
        for (entity, name, mut light) in &mut queries.suns {
            egui::CollapsingHeader::new(name.map_or("Scene sun", Name::as_str))
                .id_salt(entity)
                .show(ui, |ui| {
                    state.unsaved_edits |= draw_scene_sun_controls(ui, &mut light);
                });
        }
    }
    egui::CollapsingHeader::new("Studio preview")
        .default_open(true)
        .show(ui, |ui| {
            draw_studio_lighting(ui, state, &mut world.view_settings)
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
        .resizable(false)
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
                    egui::Button::new(egui::RichText::new("\u{e1d6}").size(18.0)).fill(PANEL_ALT);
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
            size_scene_cameras(rect, ui.ctx().pixels_per_point(), queries);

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
                    "Open a Bevy scene, GLTF / GLB model, 2D image, or spawn an entity",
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
                    && let Some(path) = pick_asset(world.project.root())
                {
                    let ids = collect_editor_ids(queries);
                    load_asset(path, state, &mut world.commands, &world.asset_server, &ids);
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
            } else if let Some(axis) = state.gizmo_axis.or(axis_lock) {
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
            let over_gizmo =
                state.kind == ContentKind::Model3d && draw_orientation(ui, rect, state);
            if !over_gizmo || state.drag != ViewportDrag::None {
                handle_viewport_pointer(ui, &response, state, world, queries, axis_lock);
            }
        });
}

fn draw_orientation(ui: &mut egui::Ui, viewport: Rect, state: &mut ViewerState) -> bool {
    let center = viewport.right_top() + Vec2::new(-56.0, 78.0);
    let area = Rect::from_center_size(center, Vec2::splat(93.0));
    if !viewport.contains_rect(area) {
        return false;
    }
    let painter = ui.painter_at(area);
    painter.circle_filled(center, 43.0, Color32::from_black_alpha(145));
    let inverse = state.camera.rotation().inverse();
    let mut axes = [
        (
            inverse * Vec3::X,
            "X",
            CameraPreset::Right,
            Color32::from_rgb(255, 122, 129),
        ),
        (
            inverse * Vec3::Y,
            "Y",
            CameraPreset::Top,
            Color32::from_rgb(130, 224, 155),
        ),
        (
            inverse * Vec3::Z,
            "Z",
            CameraPreset::Front,
            Color32::from_rgb(122, 170, 255),
        ),
    ];
    axes.sort_by(|a, b| a.0.z.total_cmp(&b.0.z));
    for (direction, axis, preset, color) in axes {
        let endpoint = center + Vec2::new(direction.x, -direction.y) * 30.0;
        painter.line_segment([center, endpoint], Stroke::new(2.0, color));
        let response = ui
            .interact(
                Rect::from_center_size(endpoint, Vec2::splat(24.0)),
                Id::new(("view_axis", axis)),
                Sense::click(),
            )
            .on_hover_text(format!("{preset:?} view"));
        painter.circle_filled(
            endpoint,
            if response.hovered() { 12.0 } else { 10.0 },
            color,
        );
        painter.text(
            endpoint,
            egui::Align2::CENTER_CENTER,
            axis,
            egui::FontId::proportional(12.0),
            BG,
        );
        if response.clicked() {
            state.playing = false;
            state.camera.set_preset(preset);
        }
    }
    let reset = Rect::from_center_size(center + Vec2::new(0.0, 38.0), Vec2::new(58.0, 16.0));
    if ui
        .put(
            reset,
            egui::Button::new(egui::RichText::new("Perspective").size(9.0)),
        )
        .clicked()
    {
        state.playing = false;
        state.camera.set_preset(CameraPreset::Perspective);
    }
    ui.input(|input| input.pointer.hover_pos())
        .is_some_and(|pointer| area.contains(pointer))
}

fn size_scene_cameras(rect: Rect, pixels_per_point: f32, queries: &mut EditorQueries) {
    let Ok(window) = queries.window.single() else {
        return;
    };
    let screen = window.resolution.physical_size();
    let min = UVec2::new(
        (rect.left() * pixels_per_point).round() as u32,
        (rect.top() * pixels_per_point).round() as u32,
    )
    .min(screen);
    let max = UVec2::new(
        (rect.right() * pixels_per_point).round() as u32,
        (rect.bottom() * pixels_per_point).round() as u32,
    )
    .min(screen);
    let size = max.saturating_sub(min);
    if size.x == 0 || size.y == 0 {
        return;
    }
    let viewport = Viewport {
        physical_position: min,
        physical_size: size,
        ..default()
    };
    if let Ok((mut camera, _)) = queries.camera_3d.single_mut()
        && camera
            .viewport
            .as_ref()
            .is_none_or(|current| current.physical_position != min || current.physical_size != size)
    {
        camera.viewport = Some(viewport.clone());
    }
    if let Ok(mut camera) = queries.camera_2d.single_mut()
        && camera
            .viewport
            .as_ref()
            .is_none_or(|current| current.physical_position != min || current.physical_size != size)
    {
        camera.viewport = Some(viewport);
    }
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

    if state.drag == ViewportDrag::None {
        state.gizmo_axis = if hovered {
            gizmo_handle_under_cursor(ui, response, state, queries)
        } else {
            None
        };
    }
    let on_gizmo = state.gizmo_axis.is_some();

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
            && (on_gizmo || axis_lock.is_some())
        {
            state.gizmo_axis = state.gizmo_axis.or(axis_lock);
            state.drag = ViewportDrag::Gizmo;
            state.drag_delta = bevy::prelude::Vec2::ZERO;
            state.drag_origins = state
                .selected_entities()
                .filter_map(|entity| {
                    let mut parent = entity;
                    while let Ok((_, _, Some(link), _)) = queries.hierarchy.get(parent) {
                        parent = link.parent();
                        if state.selected_entities().any(|selected| selected == parent) {
                            return None;
                        }
                    }
                    queries
                        .transforms
                        .get(entity)
                        .ok()
                        .copied()
                        .map(|origin| (entity, origin))
                })
                .collect();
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
        state.drag_origins.clear();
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
                state.drag_delta += d;
                for &(entity, original) in &state.drag_origins {
                    let Ok(mut transform) = queries.transforms.get_mut(entity) else {
                        continue;
                    };
                    let mut next = original;
                    apply_tool_drag(
                        state.tool,
                        &mut next,
                        state.drag_delta,
                        state.camera.right(),
                        state.camera.up(),
                        state.camera.distance,
                        state.gizmo_axis,
                    );
                    if state.snap {
                        crate::scene::snap_transform(state.tool, &original, &mut next);
                    }
                    if *transform != next {
                        *transform = next;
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

    if response.clicked_by(egui::PointerButton::Primary)
        && state.kind != ContentKind::Image2d
        && !on_gizmo
        && let Some(pos) = response.interact_pointer_pos()
        && let Ok(window) = queries.window.single()
    {
        let scale = ui.ctx().pixels_per_point() / window.resolution.scale_factor();
        pick_entity_at_cursor(
            bevy::prelude::Vec2::new(pos.x, pos.y) * scale,
            state,
            queries,
        );
    }

    let _ = world;
}

fn gizmo_handle_under_cursor(
    ui: &egui::Ui,
    response: &egui::Response,
    state: &ViewerState,
    queries: &EditorQueries,
) -> Option<AxisLock> {
    if state.kind != ContentKind::Model3d || !state.show_gizmos {
        return None;
    }
    let origin = queries
        .global_transforms
        .get(state.selected?)
        .ok()?
        .translation();
    let pointer = response.hover_pos()?;
    let window = queries.window.single().ok()?;
    let (camera, camera_transform) = queries.camera_3d.single().ok()?;
    let scale = ui.ctx().pixels_per_point() / window.resolution.scale_factor();
    crate::scene::gizmo_axis_at(
        state.tool,
        origin,
        crate::scene::gizmo_length(state.camera.distance),
        bevy::prelude::Vec2::new(pointer.x, pointer.y) * scale,
        8.0 * scale,
        |point| camera.world_to_viewport(camera_transform, point).ok(),
    )
}

fn pick_entity_at_cursor(
    cursor: bevy::prelude::Vec2,
    state: &mut ViewerState,
    queries: &EditorQueries,
) {
    let Ok((camera, cam_gt)) = queries.camera_3d.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(cam_gt, cursor) else {
        return;
    };

    let mut best_hit: Option<(Entity, f32)> = None;
    for (entity, gt, maybe_aabb) in &queries.pickables {
        if queries
            .inherited_visibility
            .get(entity)
            .is_ok_and(|visibility| !visibility.get())
        {
            continue;
        }
        let (min, max) = world_aabb(gt, maybe_aabb);
        if let Some(t) = ray_aabb_hit(ray.origin, *ray.direction, min, max)
            && best_hit.is_none_or(|(_, best_t)| t < best_t)
        {
            best_hit = Some((entity, t));
        }
    }

    if let Some((entity, _)) = best_hit {
        state.select(Some(entity));
        state.log(format!("Selected entity {}", entity.index()));
    } else if state.tool == EditorTool::Select {
        state.select(None);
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
    egui::Window::new("Controls & Shortcuts")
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
            ui.label("LMB Drag on a gizmo arrow/ring : Transform along that axis only");
            ui.label("Hold X/Y/Z + LMB Drag : Same, without aiming at the handle");
            ui.separator();
            ui.label(egui::RichText::new("Tools & Actions").strong());
            ui.label("Q / W / E / R : Select / Move / Rotate / Scale");
            ui.label("F : Focus selected (or reset 2D view)");
            ui.label("G : Toggle grid");
            ui.label("Space : Play / Pause turntable");
            ui.label("Delete : Delete selected entity");
            ui.label("Ctrl+Z : Undo (move, rotate, scale, create, delete)");
            ui.label("Ctrl+Y / Ctrl+Shift+Z : Redo");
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

fn draw_atlas_window(
    ctx: &egui::Context,
    preview: &mut crate::preview::AtlasPreview,
    open: &mut bool,
) {
    egui::Window::new("Spritesheet preview")
        .open(open)
        .default_pos([340.0, 115.0])
        .show(ctx, |ui| {
            ui.checkbox(&mut preview.enabled, "Preview a cell");
            ui.add_enabled_ui(preview.enabled, |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut preview.columns)
                            .range(1..=64)
                            .prefix("Columns "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut preview.rows)
                            .range(1..=64)
                            .prefix("Rows "),
                    );
                });
                let end = preview.columns * preview.rows - 1;
                ui.add(egui::Slider::new(&mut preview.frame, 0..=end).text("Cell index"));
                ui.add(egui::Slider::new(&mut preview.fps, 1.0..=60.0).text("FPS"));
                ui.horizontal(|ui| {
                    let label = if preview.playing { "Pause" } else { "Play" };
                    if ui.button(label).clicked() {
                        if !preview.playing && preview.frame == end {
                            preview.frame = 0;
                        }
                        preview.playing = !preview.playing;
                    }
                    ui.checkbox(&mut preview.looping, "Loop");
                });
            });
        });
}

fn draw_animation_window(
    ctx: &egui::Context,
    preview: &mut crate::preview::AnimationPreview,
    open: &mut bool,
) {
    egui::Window::new("\u{e792} Animation preview")
        .open(open)
        .default_pos([340.0, 115.0])
        .default_width(300.0)
        .show(ctx, |ui| {
            if preview.clips.is_empty() {
                ui.label("Open a GLTF/GLB containing animation clips.");
                return;
            }
            draw_animation_transport(ui, preview);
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
            ui.horizontal(|ui| {
                ui.checkbox(&mut preview.looping, "Loop");
                if ui.checkbox(&mut preview.reverse, "Reverse").changed()
                    && preview.reverse
                    && preview.position <= 0.0
                {
                    preview.seek = Some(duration);
                }
            });
            ui.horizontal(|ui| {
                let previous = ui.small_button("−1/30 s").clicked();
                let next = ui.small_button("+1/30 s").clicked();
                if previous || next {
                    preview.playing = false;
                    let delta = if next { 1.0 / 30.0 } else { -1.0 / 30.0 };
                    preview.seek = Some((preview.position + delta).clamp(0.0, duration));
                }
            });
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

fn visibility_appearance(
    visibility: Visibility,
    inherited: Option<&InheritedVisibility>,
) -> (&'static str, &'static str, Color32) {
    match visibility {
        Visibility::Hidden => ("\u{e224}", "Hidden", Color32::from_rgb(245, 153, 166)),
        Visibility::Inherited if inherited.is_some_and(|value| !value.get()) => (
            "\u{e224}",
            "Hidden by parent",
            Color32::from_rgb(225, 184, 123),
        ),
        _ => ("\u{e220}", "Visible", Color32::from_rgb(169, 196, 235)),
    }
}

fn draw_hierarchy_node(
    ui: &mut egui::Ui,
    entity: Entity,
    depth: usize,
    state: &mut ViewerState,
    queries: &mut EditorQueries,
    world: &mut EditorWorld,
) {
    if !hierarchy_matches(entity, &state.scene_filter, queries) {
        return;
    }
    let Ok((_, name, _, children)) = queries.hierarchy.get(entity) else {
        return;
    };

    let label = name.map_or_else(|| format!("Entity {}", entity.index()), ToString::to_string);
    let context = ui.ctx().clone();
    let id = ui.make_persistent_id(entity);
    let has_children = children.is_some_and(|children| !children.is_empty());
    let (mesh, sprite, point, sun, spot, camera) =
        queries.hierarchy_links.get(entity).unwrap_or_default();
    let attachments = [
        (mesh, "Mesh"),
        (sprite, "Image"),
        (queries.material_handles.contains(entity), "Material"),
        (point, "Point light"),
        (sun, "Directional light"),
        (spot, "Spot light"),
        (camera, "Camera"),
        (queries.transforms.contains(entity), "Transform"),
    ];
    let can_expand = has_children || attachments.iter().any(|(present, _)| *present);
    let filtering = !state.scene_filter.trim().is_empty();
    let mut expanded = filtering || context.data(|data| data.get_temp(id).unwrap_or(has_children));
    let selected = state.selected_entities().any(|selected| selected == entity);
    let (_, row) = ui.allocate_space(Vec2::new(ui.available_width().max(1.0), 27.0));
    let eye_strip = Rect::from_min_max(row.right_top() - Vec2::new(31.0, 0.0), row.max);
    let row_body = Rect::from_min_max(row.min, egui::pos2(eye_strip.left(), row.bottom()));
    let indent = ((depth as f32) * 14.0 + 4.0).min((row.width() - 90.0).max(4.0));
    let arrow = Rect::from_min_size(
        row.min + Vec2::new(indent, 0.0),
        Vec2::new(18.0, row.height()),
    );
    let label_rect = Rect::from_min_max(row.min + Vec2::new(indent + 18.0, 0.0), row_body.max);
    let response = ui.interact(label_rect, id.with("select"), Sense::click_and_drag());
    if state.root != Some(entity) {
        response.dnd_set_drag_payload(entity);
    }
    let drop_hovered = response
        .dnd_hover_payload::<Entity>()
        .is_some_and(|child| *child != entity);
    if let Some(child) = response.dnd_release_payload::<Entity>()
        && *child != entity
    {
        let child = *child;
        world.commands.queue(move |world: &mut World| {
            if let Err(error) = crate::history::reparent(world, child, Some(entity)) {
                world.resource_mut::<ViewerState>().log(error);
            }
        });
        context.data_mut(|data| data.insert_temp(id, true));
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, &label)
    });
    let response = response.on_hover_text(&label);
    if response.clicked() {
        let additive = ui.input(|input| {
            input.modifiers.command
                || input.events.iter().any(|event| {
                    matches!(event, egui::Event::PointerButton {
                    pos, button: egui::PointerButton::Primary, pressed: false, modifiers
                } if label_rect.contains(*pos) && modifiers.command)
                })
        });
        if state.selection_mode || additive {
            state.toggle_selection(entity);
        } else {
            state.select(Some(entity));
        }
    }
    if response.double_clicked() {
        focus_selected(state, &queries.global_transforms);
    }

    if queries.editor_entities.contains(entity) {
        response.context_menu(|ui| {
            ui.menu_button("Add child", |ui| {
                let previous_selection = state.selected;
                draw_spawn_menu(ui, state, world, Some(entity));
                if state.selected != previous_selection {
                    context.data_mut(|data| data.insert_temp(id, true));
                }
            });
        });
    }

    let painter = ui.painter_at(row);
    if drop_hovered {
        painter.rect_stroke(row, 4.0, Stroke::new(1.5, BLUE), egui::StrokeKind::Inside);
    }
    if selected || response.hovered() {
        let background = if selected {
            Color32::from_rgb(43, 52, 88)
        } else {
            PANEL_ALT
        };
        painter.rect_filled(row, 4.0, background);
    }
    if selected {
        painter.rect_filled(
            Rect::from_min_size(row.min, Vec2::new(2.0, row.height())),
            0.0,
            BLUE,
        );
    }
    if depth > 0 {
        let x = arrow.left() - 5.0;
        painter.vline(x, row.y_range(), Stroke::new(1.0, LINE));
        painter.hline(x..=arrow.left(), row.center().y, Stroke::new(1.0, LINE));
    }

    if can_expand {
        let control = ui.interact(arrow, id.with("expand"), Sense::click());
        let action = if expanded {
            "Collapse branch"
        } else {
            "Expand branch"
        };
        control.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, !filtering, action)
        });
        if control.on_hover_text(action).clicked() && !filtering {
            expanded = !expanded;
            context.data_mut(|data| data.insert_temp(id, expanded));
        }
        painter.text(
            arrow.center(),
            egui::Align2::CENTER_CENTER,
            if expanded { "\u{e136}" } else { "\u{e13a}" },
            egui::FontId::proportional(11.0),
            MUTED,
        );
    }

    let mut name_color = TEXT;
    if let Ok(mut visibility) = queries.visibilities.get_mut(entity) {
        let (glyph, status, color) =
            visibility_appearance(*visibility, queries.inherited_visibility.get(entity).ok());
        let hidden = glyph == "\u{e224}";
        let background = if hidden {
            color.gamma_multiply(0.16)
        } else {
            BG
        };
        painter.rect_filled(eye_strip.shrink(2.0), 4.0, background);
        if hidden {
            name_color = MUTED;
        }
        let action = if *visibility == Visibility::Hidden {
            "Restore inherited visibility"
        } else {
            "Hide entity"
        };
        let tooltip = format!("{status} · {action}");
        let control = ui.interact(eye_strip, id.with("visibility"), Sense::click());
        control.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &tooltip));
        let control = control.on_hover_text(tooltip);
        if control.hovered() {
            painter.rect_stroke(
                eye_strip.shrink(2.0),
                4.0,
                Stroke::new(1.0, color),
                egui::StrokeKind::Inside,
            );
        }
        painter.text(
            eye_strip.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(16.0),
            color,
        );
        if control.clicked() {
            *visibility = if *visibility == Visibility::Hidden {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            };
        }
    }
    let (glyph, color) = if state.root == Some(entity) {
        ("\u{e8c2}", PURPLE)
    } else if queries.material_handles.contains(entity) {
        ("\u{e1da}", Color32::from_rgb(255, 174, 113))
    } else if has_children {
        ("\u{e67c}", Color32::from_rgb(136, 171, 245))
    } else {
        ("\u{e1da}", MUTED)
    };
    let left = label_rect.left_center();
    painter.text(
        left + Vec2::new(3.0, 0.0),
        egui::Align2::LEFT_CENTER,
        glyph,
        egui::FontId::proportional(14.0),
        color,
    );
    paint_text(
        &painter,
        left + Vec2::new(23.0, 0.0),
        egui::Align2::LEFT_CENTER,
        &label,
        12.0,
        name_color,
        label_rect.width() - 27.0,
    );

    if expanded {
        let child_ids: Vec<_> = children
            .into_iter()
            .flat_map(|children| children.iter())
            .collect();
        for child in child_ids {
            draw_hierarchy_node(ui, child, depth + 1, state, queries, world);
        }
        if !filtering {
            for (_, attachment) in attachments.into_iter().filter(|(present, _)| *present) {
                ui.horizontal(|ui| {
                    ui.add_space((indent + 18.0).min((row.width() - 75.0).max(0.0)));
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(format!("\u{e466}  {attachment}"))
                                    .small()
                                    .color(MUTED),
                            )
                            .frame(false)
                            .truncate(),
                        )
                        .clicked()
                    {
                        state.select(Some(entity));
                        state.show_inspector = true;
                        state.right_bottom_tab = RightBottomTab::Components;
                    }
                });
            }
        }
    }
}
