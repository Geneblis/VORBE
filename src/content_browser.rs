use std::path::{Path, PathBuf};

use bevy_egui::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::{
    scene::{AssetEntry, ViewerState},
    ui::{BG, LINE, MUTED, PANEL_ALT, TEXT, icon_button, paint_text},
};

#[derive(Default, PartialEq)]
enum Layout {
    #[default]
    Grid,
    List,
}

#[derive(Default)]
pub struct ContentBrowser {
    layout: Layout,
    filter: String,
    selected: Option<PathBuf>,
    directory: PathBuf,
}

impl ContentBrowser {
    pub fn show(&mut self, ui: &mut egui::Ui, state: &ViewerState) -> Option<PathBuf> {
        if self.directory != state.project_dir {
            self.directory.clone_from(&state.project_dir);
            self.selected = None;
            self.filter.clear();
        }

        let mut open = None;
        ui.horizontal_top(|ui| {
            let sidebar_width = 172.0;
            ui.allocate_ui_with_layout(
                Vec2::new(sidebar_width, ui.available_height()),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(sidebar_width);
                    ui.label(egui::RichText::new("Folders").color(MUTED).strong());
                    egui::ScrollArea::vertical()
                        .id_salt(("content_folders", &state.project_dir))
                        .show_rows(
                            ui,
                            23.0,
                            state
                                .scanned_assets
                                .iter()
                                .take_while(|entry| entry.is_directory)
                                .count()
                                + 1,
                            |ui, rows| {
                                for row in rows {
                                    if row == 0 {
                                        let name = folder_name(&state.project_dir);
                                        ui.add(
                                            egui::Button::selectable(
                                                true,
                                                format!("\u{e256}  {name}"),
                                            )
                                            .truncate()
                                            .min_size(Vec2::new(sidebar_width, 23.0)),
                                        )
                                        .on_hover_text(state.project_dir.display().to_string());
                                        continue;
                                    }
                                    let entry = &state.scanned_assets[row - 1];
                                    let style = AssetStyle::for_entry(entry);
                                    let response = ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(format!(
                                                    "{}  {}",
                                                    style.icon, entry.name
                                                ))
                                                .color(style.color),
                                            )
                                            .frame(false)
                                            .truncate()
                                            .min_size(Vec2::new(sidebar_width, 23.0)),
                                        )
                                        .on_hover_text(entry.path.display().to_string());
                                    if response.clicked() {
                                        open = Some(entry.path.clone());
                                    }
                                }
                            },
                        );
                },
            );
            ui.separator();
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let parent = state
                        .project_dir
                        .parent()
                        .filter(|path| !path.as_os_str().is_empty());
                    if icon_button(ui, "\u{e08e}", "Up one folder", parent.is_some(), false)
                        .clicked()
                    {
                        open = parent.map(Path::to_path_buf);
                    }

                    let mut crumbs: Vec<_> = state
                        .project_dir
                        .ancestors()
                        .filter(|path| !path.as_os_str().is_empty())
                        .take(3)
                        .collect();
                    crumbs.reverse();
                    for path in crumbs {
                        if path == state.project_dir {
                            ui.add(
                                egui::Label::new(egui::RichText::new(folder_name(path)).strong())
                                    .truncate(),
                            )
                            .on_hover_text(path.display().to_string());
                        } else {
                            if ui
                                .add(egui::Button::new(folder_name(path)).frame(false).truncate())
                                .on_hover_text(path.display().to_string())
                                .clicked()
                            {
                                open = Some(path.to_path_buf());
                            }
                            ui.label(egui::RichText::new("\u{e13a}").color(MUTED));
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(
                            ui,
                            "\u{e464}",
                            "Icon grid",
                            true,
                            self.layout == Layout::Grid,
                        )
                        .clicked()
                        {
                            self.layout = Layout::Grid;
                        }
                        if icon_button(
                            ui,
                            "\u{e2f2}",
                            "File list",
                            true,
                            self.layout == Layout::List,
                        )
                        .clicked()
                        {
                            self.layout = Layout::List;
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.filter)
                                .hint_text("\u{e30c}  Search this folder")
                                .desired_width(158.0),
                        );
                    });
                });
                ui.separator();

                let filter = self.filter.trim().to_lowercase();
                let entries: Vec<_> = state
                    .scanned_assets
                    .iter()
                    .filter(|entry| {
                        filter.is_empty() || entry.name.to_lowercase().contains(&filter)
                    })
                    .collect();
                if entries.is_empty() {
                    ui.label(
                        egui::RichText::new(if filter.is_empty() {
                            "This folder is empty"
                        } else {
                            "No matching files"
                        })
                        .color(MUTED),
                    );
                    return;
                }

                let grid = self.layout == Layout::Grid;
                let width = (ui.available_width() - 15.0).max(1.0);
                let gap = ui.spacing().item_spacing.x;
                let columns = if grid {
                    ((width + gap) / (117.0 + gap)).floor().max(1.0) as usize
                } else {
                    1
                };
                let cell_width = (width - gap * (columns - 1) as f32) / columns as f32;
                let row_height = if grid { 87.0 } else { 25.0 };
                egui::ScrollArea::vertical()
                    .id_salt(("content_items", grid, &state.project_dir, &filter))
                    .auto_shrink([false, false])
                    .show_rows(
                        ui,
                        row_height,
                        entries.len().div_ceil(columns),
                        |ui, rows| {
                            for row in rows {
                                let start = row * columns;
                                let end = (start + columns).min(entries.len());
                                ui.horizontal(|ui| {
                                    for entry in &entries[start..end] {
                                        let selected =
                                            self.selected.as_ref().or(state.source_path.as_ref())
                                                == Some(&entry.path);
                                        let response = draw_entry(
                                            ui,
                                            entry,
                                            Vec2::new(cell_width, row_height),
                                            grid,
                                            selected,
                                        );
                                        if response.clicked() {
                                            self.selected = Some(entry.path.clone());
                                        }
                                        if response.double_clicked()
                                            || response.has_focus()
                                                && ui.input(|input| {
                                                    input.key_pressed(egui::Key::Enter)
                                                })
                                        {
                                            open = Some(entry.path.clone());
                                        }
                                    }
                                });
                            }
                        },
                    );
            });
        });
        open
    }
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

struct AssetStyle {
    icon: &'static str,
    color: Color32,
    label: &'static str,
}

impl AssetStyle {
    fn for_entry(entry: &AssetEntry) -> Self {
        let (icon, color, label) = if entry.is_directory {
            let color = match entry.name.to_ascii_lowercase().as_str() {
                "assets" => (255, 210, 100),
                "scenes" => (100, 180, 255),
                "scripts" => (130, 230, 180),
                "materials" => (255, 130, 200),
                "textures" | "images" => (150, 230, 130),
                "models" | "meshes" => (255, 170, 100),
                "animations" | "anims" => (90, 215, 205),
                "src" => (255, 130, 80),
                "shaders" => (180, 130, 255),
                _ => (220, 186, 118),
            };
            ("\u{e24a}", color, "Folder")
        } else {
            let extension = entry
                .path
                .extension()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_ascii_lowercase();
            match extension.as_str() {
                "glb" | "gltf" | "fbx" | "obj" | "rvg" => ("\u{e1da}", (255, 170, 100), "Model"),
                "png" | "jpg" | "jpeg" | "webp" | "svg" | "dds" | "ktx2" | "hdr" => {
                    ("\u{e2ca}", (150, 210, 120), "Texture")
                }
                "material" => ("\u{e6c8}", (65, 217, 161), "Material"),
                "wgsl" | "wesl" | "glsl" | "vert" | "frag" => {
                    ("\u{e612}", (220, 120, 255), "Shader")
                }
                "rs" => ("\u{e1bc}", (230, 140, 90), "Rust"),
                "lua" | "py" | "js" | "ts" => ("\u{e1bc}", (120, 170, 255), "Script"),
                "scene" | "scn" | "bsn" | "ron" => ("\u{e8c2}", (115, 191, 242), "Scene"),
                "anim" => ("\u{e730}", (90, 215, 205), "Animation"),
                "animsm" => ("\u{e67c}", (90, 215, 205), "State machine"),
                "particle" => ("\u{e6a2}", (230, 160, 90), "Particle"),
                "vfx" => ("\u{e6b6}", (255, 140, 70), "Effect"),
                "wav" | "ogg" | "mp3" | "flac" => ("\u{e44a}", (200, 130, 230), "Audio"),
                "ttf" | "otf" | "woff" | "woff2" => ("\u{e6ee}", (140, 200, 255), "Font"),
                "toml" | "json" | "yaml" | "yml" => ("\u{e860}", (140, 170, 230), "Config"),
                "md" | "txt" => ("\u{e23a}", (175, 185, 212), "Document"),
                _ => ("\u{e230}", (150, 155, 170), "File"),
            }
        };
        Self {
            icon,
            color: Color32::from_rgb(color.0, color.1, color.2),
            label,
        }
    }
}

fn draw_entry(
    ui: &mut egui::Ui,
    entry: &AssetEntry,
    size: Vec2,
    grid: bool,
    selected: bool,
) -> egui::Response {
    let (_, rect) = ui.allocate_space(size);
    let response = ui.interact(rect, ui.make_persistent_id(&entry.path), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            true,
            selected,
            &entry.name,
        )
    });
    let style = AssetStyle::for_entry(entry);
    let painter = ui.painter_at(rect);
    if selected || response.hovered() || grid {
        let (fill, stroke) = if selected {
            (
                Color32::from_rgb(44, 49, 81),
                Color32::from_rgb(125, 143, 242),
            )
        } else if response.hovered() {
            (Color32::from_rgb(42, 46, 64), MUTED)
        } else {
            (PANEL_ALT, LINE)
        };
        painter.rect(
            rect,
            6.0,
            fill,
            Stroke::new(1.0, stroke),
            StrokeKind::Inside,
        );
    }

    if grid {
        let preview = Rect::from_min_max(
            rect.min + Vec2::splat(5.0),
            rect.right_top() + Vec2::new(-5.0, 49.0),
        );
        painter.rect_filled(preview, 4.0, BG);
        painter.text(
            preview.center(),
            Align2::CENTER_CENTER,
            style.icon,
            FontId::proportional(29.0),
            style.color,
        );
        paint_text(
            &painter,
            rect.center_top() + Vec2::new(0.0, 54.0),
            Align2::CENTER_TOP,
            &entry.name,
            12.0,
            TEXT,
            size.x - 14.0,
        );
        paint_text(
            &painter,
            rect.center_top() + Vec2::new(0.0, 70.0),
            Align2::CENTER_TOP,
            style.label,
            10.0,
            style.color,
            size.x - 14.0,
        );
    } else {
        let left = rect.left_center();
        painter.text(
            left + Vec2::new(10.0, 0.0),
            Align2::LEFT_CENTER,
            style.icon,
            FontId::proportional(17.0),
            style.color,
        );
        paint_text(
            &painter,
            left + Vec2::new(35.0, 0.0),
            Align2::LEFT_CENTER,
            &entry.name,
            13.0,
            TEXT,
            size.x - 157.0,
        );
        paint_text(
            &painter,
            rect.right_center() - Vec2::new(13.0, 0.0),
            Align2::RIGHT_CENTER,
            style.label,
            11.0,
            style.color,
            100.0,
        );
    }
    response.on_hover_text(entry.path.display().to_string())
}
