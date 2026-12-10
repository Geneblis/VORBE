use std::{
    fs,
    path::{Component, Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

use bevy_egui::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::{
    folder_colors::{FolderColor, FolderColors},
    scene::{AssetEntry, ViewerState},
    thumbnails::Thumbnails,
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
    color_directory: PathBuf,
    colors: FolderColors,
    new_folder: Option<String>,
    create_type: Option<&'static str>,
    notice: Option<(String, bool)>,
    thumbnails: Option<Thumbnails>,
    next_refresh: Option<Instant>,
    directory_stamp: Option<SystemTime>,
}

impl ContentBrowser {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        state: &mut ViewerState,
        documents: &mut crate::documents::Documents,
    ) -> Option<PathBuf> {
        if self.directory != state.project_dir {
            self.directory.clone_from(&state.project_dir);
            self.color_directory = state
                .project_dir
                .canonicalize()
                .unwrap_or_else(|_| state.project_dir.clone());
            self.new_folder = None;
            self.notice = None;
            self.selected = None;
            self.filter.clear();
            self.next_refresh = None;
        }
        let now = Instant::now();
        if self.next_refresh.is_none_or(|next| now >= next) {
            let stamp = fs::metadata(&state.project_dir)
                .and_then(|metadata| metadata.modified())
                .ok();
            if stamp != self.directory_stamp {
                self.directory_stamp = stamp;
                state.refresh_project_assets();
            }
            self.next_refresh = Some(now + Duration::from_millis(750));
        }
        let dropped = ui.input(|input| {
            if input
                .pointer
                .latest_pos()
                .is_some_and(|position| ui.max_rect().contains(position))
            {
                input
                    .raw
                    .dropped_files
                    .iter()
                    .map(|file| file.path().to_path_buf())
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        });
        if !dropped.is_empty() {
            let report = crate::project::import_items(&dropped, &state.project_dir);
            self.notice = Some((
                format!(
                    "Imported {} items. {}",
                    report.imported,
                    report.errors.join(", ")
                ),
                !report.errors.is_empty(),
            ));
            state.refresh_project_assets();
        }

        if self.layout == Layout::Grid || self.thumbnails.is_some() {
            self.thumbnails
                .get_or_insert_with(|| Thumbnails::new(ui.ctx().clone()))
                .start_frame(ui.ctx());
        }
        let mut open = None;
        let mut created = false;
        let mut focus_new_folder = false;
        ui.horizontal_top(|ui| {
            let sidebar_width = (ui.available_width() * 0.18).clamp(104.0, 172.0);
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
                                        let color = self.folder_tint(&self.color_directory, &name);
                                        let response = ui
                                            .add(
                                                egui::Button::selectable(
                                                    true,
                                                    egui::RichText::new(format!(
                                                        "\u{e256}  {name}"
                                                    ))
                                                    .color(color),
                                                )
                                                .truncate()
                                                .min_size(Vec2::new(sidebar_width, 23.0)),
                                            )
                                            .on_hover_text(state.project_dir.display().to_string());
                                        self.folder_menu(
                                            &response,
                                            self.color_directory.clone(),
                                            &state.project_dir,
                                            &name,
                                            &mut open,
                                        );
                                        continue;
                                    }
                                    let entry = &state.scanned_assets[row - 1];
                                    let key = self.color_key(&entry.path);
                                    let tint = self.folder_tint(&key, &entry.name);
                                    let response = ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new(format!(
                                                    "\u{e24a}  {}",
                                                    entry.name
                                                ))
                                                .color(tint),
                                            )
                                            .frame(false)
                                            .truncate()
                                            .min_size(Vec2::new(sidebar_width, 23.0)),
                                        )
                                        .on_hover_text(entry.path.display().to_string());
                                    if response.clicked() {
                                        open = Some(entry.path.clone());
                                    }
                                    self.folder_menu(
                                        &response,
                                        key,
                                        &entry.path,
                                        &entry.name,
                                        &mut open,
                                    );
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
                        .filter(|path| path.starts_with(&state.project_root));
                    if icon_button(ui, "\u{e08e}", "Up one folder", parent.is_some(), false)
                        .clicked()
                    {
                        open = parent.map(Path::to_path_buf);
                    }

                    let compact = ui.available_width() < 600.0;
                    let visible_crumbs = if compact { 1 } else { 3 };
                    let mut crumbs: Vec<_> = state
                        .project_dir
                        .ancestors()
                        .filter(|path| path.starts_with(&state.project_root))
                        .take(visible_crumbs)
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
                        if !self.filter.is_empty()
                            && icon_button(ui, "\u{e4f8}", "Clear search", true, false).clicked()
                        {
                            self.filter.clear();
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.filter)
                                .hint_text("\u{e30c}  Search this folder")
                                .desired_width(if compact { 105.0 } else { 152.0 }),
                        );
                        let new_folder = if compact {
                            "\u{e258}"
                        } else {
                            "\u{e258}  New folder"
                        };
                        if ui
                            .add_enabled(
                                !state.project_dir.as_os_str().is_empty(),
                                egui::Button::selectable(
                                    self.new_folder.is_some() && self.create_type.is_none(),
                                    new_folder,
                                ),
                            )
                            .on_hover_text("Create a folder here")
                            .clicked()
                        {
                            self.create_type = None;
                            self.new_folder = Some(String::new());
                            self.notice = None;
                            focus_new_folder = true;
                        }
                    });
                });
                if self.new_folder.is_some() {
                    created = self.draw_new_folder(ui, &state.project_dir, focus_new_folder);
                }
                if let Some((text, is_error)) = &self.notice {
                    let color = if *is_error {
                        Color32::from_rgb(255, 162, 161)
                    } else {
                        MUTED
                    };
                    ui.label(egui::RichText::new(text).color(color).small());
                }
                ui.separator();

                let background = ui.interact(
                    ui.available_rect_before_wrap(),
                    ui.id().with("folder background"),
                    Sense::click(),
                );
                background.context_menu(|ui| {
                    for (label, extension) in [
                        ("New folder", None),
                        ("New Bevy scene", Some(".scn.ron")),
                        ("New text file", Some(".txt")),
                    ] {
                        if ui.button(label).clicked() {
                            self.new_folder = Some(String::new());
                            self.create_type = extension;
                            ui.close();
                        }
                    }
                    if ui.button("Import files here").clicked() {
                        if let Some(files) = rfd::FileDialog::new().pick_files() {
                            let report = crate::project::import_items(&files, &state.project_dir);
                            self.notice = Some((
                                format!(
                                    "Imported {} items. {}",
                                    report.imported,
                                    report.errors.join(", ")
                                ),
                                !report.errors.is_empty(),
                            ));
                            created = true;
                        }
                        ui.close();
                    }
                });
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
                                        let key =
                                            entry.is_directory.then(|| self.color_key(&entry.path));
                                        let style = AssetStyle::for_entry(
                                            entry,
                                            key.as_deref()
                                                .map(|key| self.folder_tint(key, &entry.name)),
                                        );
                                        let thumbnail = if grid
                                            && matches!(
                                                crate::scene::classify_asset_path(&entry.path),
                                                Some(crate::scene::ContentKind::Image2d)
                                            ) {
                                            self.thumbnails
                                                .as_mut()
                                                .and_then(|cache| cache.get(&entry.path))
                                        } else {
                                            None
                                        };
                                        let response = draw_entry(
                                            ui,
                                            entry,
                                            &style,
                                            Vec2::new(cell_width, row_height),
                                            grid,
                                            selected,
                                            thumbnail,
                                        );
                                        if let Some(key) = key {
                                            self.folder_menu(
                                                &response,
                                                key,
                                                &entry.path,
                                                &entry.name,
                                                &mut open,
                                            );
                                        }
                                        if !entry.is_directory {
                                            response.context_menu(|ui| {
                                                if ui.button("Open").clicked() {
                                                    open = Some(entry.path.clone());
                                                    ui.close();
                                                }
                                                if crate::documents::Documents::can_preview(
                                                    &entry.path,
                                                ) && ui.button("Preview text").clicked()
                                                {
                                                    if let Err(error) =
                                                        documents.preview(&entry.path)
                                                    {
                                                        self.notice = Some((error, true));
                                                    }
                                                    ui.close();
                                                }
                                                if ui.button("Open externally").clicked() {
                                                    if let Err(error) =
                                                        documents.open(entry.path.clone())
                                                    {
                                                        self.notice = Some((error, true));
                                                    }
                                                    ui.close();
                                                }
                                                if ui.button("Rename…").clicked() {
                                                    if let Some(target) = rfd::FileDialog::new()
                                                        .set_directory(&state.project_dir)
                                                        .set_file_name(&entry.name)
                                                        .save_file()
                                                        && target != entry.path
                                                        && target.parent() == entry.path.parent()
                                                    {
                                                        let result =
                                                            fs::hard_link(&entry.path, &target)
                                                                .and_then(|_| {
                                                                    if let Err(error) =
                                                                        fs::remove_file(&entry.path)
                                                                    {
                                                                        let _ = fs::remove_file(
                                                                            &target,
                                                                        );
                                                                        return Err(error);
                                                                    }
                                                                    Ok(())
                                                                });
                                                        match result {
                                                            Ok(()) => {
                                                                if state.scene_path.as_ref()
                                                                    == Some(&entry.path)
                                                                {
                                                                    state.scene_path =
                                                                        Some(target.clone());
                                                                }
                                                                self.selected = Some(target);
                                                                created = true;
                                                            }
                                                            Err(error) => {
                                                                self.notice =
                                                                    Some((error.to_string(), true))
                                                            }
                                                        }
                                                    }
                                                    ui.close();
                                                }
                                                if ui.button("Copy path").clicked() {
                                                    ui.ctx().copy_text(
                                                        entry.path.display().to_string(),
                                                    );
                                                    ui.close();
                                                }
                                                if ui.button("Duplicate").clicked() {
                                                    let target = entry.path.with_file_name(
                                                        format!("Copy of {}", entry.name),
                                                    );
                                                    let result = fs::File::open(&entry.path)
                                                        .and_then(|mut input| {
                                                            let mut output =
                                                                fs::File::create_new(&target)?;
                                                            let copy = std::io::copy(
                                                                &mut input,
                                                                &mut output,
                                                            );
                                                            drop(output);
                                                            if copy.is_err() {
                                                                let _ = fs::remove_file(&target);
                                                            }
                                                            copy
                                                        });
                                                    match result {
                                                        Ok(_) => created = true,
                                                        Err(error) => {
                                                            self.notice =
                                                                Some((error.to_string(), true))
                                                        }
                                                    }
                                                    ui.close();
                                                }
                                            });
                                        }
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
        if created {
            state.refresh_project_assets();
        }
        open
    }

    fn color_key(&self, path: &Path) -> PathBuf {
        self.color_directory
            .join(path.file_name().unwrap_or(path.as_os_str()))
    }

    fn folder_tint(&self, key: &Path, name: &str) -> Color32 {
        self.colors
            .custom(key)
            .unwrap_or_else(|| FolderColor::automatic(name))
            .tint()
    }

    fn folder_menu(
        &mut self,
        response: &egui::Response,
        key: PathBuf,
        path: &Path,
        name: &str,
        open: &mut Option<PathBuf>,
    ) {
        response.context_menu(|ui| {
            if ui.button("Open folder").clicked() {
                *open = Some(path.to_path_buf());
                ui.close();
            }
            if ui.button("Copy path").clicked() {
                ui.ctx().copy_text(key.display().to_string());
                ui.close();
            }
            ui.separator();
            ui.menu_button("Folder color", |ui| {
                let custom = self.colors.custom(&key);
                let automatic = FolderColor::automatic(name);
                if ui
                    .selectable_label(
                        custom.is_none(),
                        egui::RichText::new(format!("\u{e18a}  Automatic ({})", automatic.label()))
                            .color(automatic.tint()),
                    )
                    .clicked()
                {
                    self.set_folder_color(
                        &key,
                        None,
                        format!("Restored automatic color for {name}"),
                    );
                    ui.close();
                }
                for color in FolderColor::ALL {
                    if ui
                        .selectable_label(
                            custom == Some(color),
                            egui::RichText::new(format!("\u{e18a}  {}", color.label()))
                                .color(color.tint()),
                        )
                        .clicked()
                    {
                        self.set_folder_color(
                            &key,
                            Some(color),
                            format!("Saved {} color for {name}", color.label()),
                        );
                        ui.close();
                    }
                }
            });
        });
    }

    fn set_folder_color(&mut self, key: &Path, color: Option<FolderColor>, message: String) {
        self.notice = Some(match self.colors.set(key, color) {
            Ok(()) => (message, false),
            Err(error) => (format!("Could not save folder color: {error}"), true),
        });
    }

    fn draw_new_folder(&mut self, ui: &mut egui::Ui, directory: &Path, focus: bool) -> bool {
        let Some(name) = self.new_folder.as_mut() else {
            return false;
        };
        let mut create = false;
        let mut cancel = false;
        ui.horizontal(|ui| {
            ui.label(match self.create_type {
                Some(".scn.ron") => "New Bevy scene",
                Some(_) => "New text file",
                None => "New folder",
            });
            let input = ui.add(
                egui::TextEdit::singleline(name)
                    .id(egui::Id::new("new_folder_name"))
                    .hint_text("Name")
                    .desired_width(180.0),
            );
            if focus {
                input.request_focus();
            }
            let valid = valid_folder_name(name.trim());
            create = ui.add_enabled(valid, egui::Button::new("Create")).clicked()
                || valid
                    && input.lost_focus()
                    && ui.input(|input| input.key_pressed(egui::Key::Enter));
            cancel = ui.button("Cancel").clicked()
                || ui.input(|input| input.key_pressed(egui::Key::Escape));
            if !valid && !name.trim().is_empty() {
                ui.label(egui::RichText::new("Enter a single name").color(MUTED));
            }
        });
        if cancel {
            self.new_folder = None;
            self.notice = None;
        } else if create {
            let name = name.trim();
            let result = create_item(directory, name, self.create_type);
            match result {
                Ok(()) => {
                    self.notice = Some((format!("Created {name}"), false));
                    self.new_folder = None;
                    return true;
                }
                Err(error) => self.notice = Some((format!("Could not create item: {error}"), true)),
            }
        }
        false
    }
}

fn create_item(directory: &Path, name: &str, extension: Option<&str>) -> std::io::Result<()> {
    if !valid_folder_name(name) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Enter a single file or folder name",
        ));
    }
    match extension {
        None => fs::create_dir(directory.join(name)),
        Some(extension) => {
            let file_name = if name.ends_with(extension) {
                name.to_owned()
            } else {
                format!("{name}{extension}")
            };
            let path = directory.join(file_name);
            fs::File::create_new(&path).and_then(|mut file| {
                if extension == ".scn.ron" {
                    use std::io::Write;
                    if let Err(error) = file.write_all(b"(resources: {}, entities: {})") {
                        drop(file);
                        let _ = fs::remove_file(path);
                        return Err(error);
                    }
                }
                Ok(())
            })
        }
    }
}

fn valid_folder_name(name: &str) -> bool {
    !name.contains(['/', '\\'])
        && matches!(
            Path::new(name).components().next(),
            Some(Component::Normal(_))
        )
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
    fn for_entry(entry: &AssetEntry, folder_tint: Option<Color32>) -> Self {
        if let Some(color) = folder_tint {
            return Self {
                icon: "\u{e24a}",
                color,
                label: "Folder",
            };
        }
        if crate::scene_store::is_scene(&entry.path) {
            return Self {
                icon: "\u{e8c2}",
                color: Color32::from_rgb(115, 191, 242),
                label: "Bevy scene",
            };
        }
        let (icon, color, label) = {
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
                "scene" | "bsn" | "scn" => ("\u{e8c2}", (115, 191, 242), "Scene"),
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
    style: &AssetStyle,
    size: Vec2,
    grid: bool,
    selected: bool,
    thumbnail: Option<(egui::TextureId, [usize; 2])>,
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
    let painter = ui.painter_at(rect);
    if selected || response.hovered() || response.has_focus() || grid {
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
            if response.has_focus() {
                Stroke::new(2.0, TEXT)
            } else {
                Stroke::new(1.0, stroke)
            },
            StrokeKind::Inside,
        );
    }

    if grid {
        let preview = Rect::from_min_max(
            rect.min + Vec2::splat(5.0),
            rect.right_top() + Vec2::new(-5.0, 49.0),
        );
        painter.rect_filled(preview, 4.0, BG);
        if let Some((texture, size)) = thumbnail {
            let original = Vec2::new(size[0] as f32, size[1] as f32);
            let scale = (preview.width() / original.x).min(preview.height() / original.y);
            painter.image(
                texture,
                Rect::from_center_size(preview.center(), original * scale),
                Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            painter.text(
                preview.center(),
                Align2::CENTER_CENTER,
                style.icon,
                FontId::proportional(29.0),
                style.color,
            );
        }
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

#[cfg(test)]
mod creation_tests {
    use super::*;

    #[test]
    fn creates_native_scene_and_preserves_existing_files() {
        let dir = std::env::temp_dir().join(format!("vorbe-library-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        create_item(&dir, "Level", Some(".scn.ron")).unwrap();
        let path = dir.join("Level.scn.ron");
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "(resources: {}, entities: {})"
        );
        fs::write(&path, "saved edits").unwrap();
        assert_eq!(
            create_item(&dir, "Level.scn.ron", Some(".scn.ron"))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), "saved edits");
        assert!(create_item(&dir, "../escape", Some(".txt")).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
