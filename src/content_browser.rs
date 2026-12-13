use std::{
    fs,
    path::{Component, Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

use bevy_egui::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::{
    folder_colors::{FolderColor, FolderColors},
    scene::{AssetEntry, ContentKind, ViewerState, classify_asset_path},
    thumbnails::Thumbnails,
    ui::{BG, BLUE, LINE, MUTED, PANEL_ALT, TEXT, icon_button, paint_text},
};

#[derive(Default, PartialEq)]
enum Layout {
    #[default]
    Grid,
    List,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum FileCategory {
    #[default]
    All,
    Sprites,
    Scripts,
    Models,
    Scenes,
}

impl FileCategory {
    const OPTIONS: [(Self, &'static str); 5] = [
        (Self::All, "Todos"),
        (Self::Sprites, "Sprites"),
        (Self::Scripts, "Scripts"),
        (Self::Models, "Modelos"),
        (Self::Scenes, "Cenas"),
    ];

    fn matches(self, entry: &AssetEntry) -> bool {
        if entry.is_directory {
            return true;
        }
        let kind = classify_asset_path(&entry.path);
        let name = entry.name.to_ascii_lowercase();
        let extension = entry
            .path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("");
        match self {
            Self::All => true,
            Self::Sprites => kind == Some(ContentKind::Image2d),
            Self::Scripts => matches!(
                extension.to_ascii_lowercase().as_str(),
                "rs" | "wgsl" | "glsl" | "lua" | "py" | "js" | "ts"
            ),
            Self::Models => {
                kind == Some(ContentKind::Model3d)
                    && !name.ends_with(".scn.ron")
                    && !name.ends_with(".scn")
            }
            Self::Scenes => name.ends_with(".scn.ron") || name.ends_with(".scn"),
        }
    }
}

#[derive(Default)]
pub struct ContentBrowser {
    layout: Layout,
    category: FileCategory,
    preview_fraction: Option<f32>,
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

        self.thumbnails
            .get_or_insert_with(|| Thumbnails::new(ui.ctx().clone()))
            .start_frame(ui.ctx());
        let mut open = None;
        let mut created = false;
        let mut focus_new_folder = false;
        let dock = ui.available_rect_before_wrap();
        let (_, dock) = ui.allocate_space(dock.size());
        let fraction = self.preview_fraction.unwrap_or(0.58);
        let split_x = dock.left() + dock.width() * fraction;
        let divider = Rect::from_min_max(
            egui::pos2(split_x - 3.0, dock.top()),
            egui::pos2(split_x + 3.0, dock.bottom()),
        );
        let splitter = ui
            .interact(divider, ui.id().with("asset_preview_split"), Sense::drag())
            .on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
        if splitter.dragged()
            && let Some(pos) = splitter.interact_pointer_pos()
        {
            self.preview_fraction = Some(((pos.x - dock.left()) / dock.width()).clamp(0.40, 0.75));
        }
        ui.painter().rect_filled(
            divider,
            0.0,
            if splitter.hovered() || splitter.dragged() {
                BLUE
            } else {
                LINE
            },
        );
        let files = Rect::from_min_max(dock.min, egui::pos2(divider.left() - 6.0, dock.bottom()));
        let preview = Rect::from_min_max(egui::pos2(divider.right() + 6.0, dock.top()), dock.max);

        ui.scope_builder(
            egui::UiBuilder::new().id_salt("files").max_rect(files),
            |ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(files));
                ui.set_max_width(files.width());
                ui.horizontal_wrapped(|ui| {
                    let parent = state
                        .project_dir
                        .parent()
                        .filter(|path| path.starts_with(&state.project_root));
                    if icon_button(ui, "\u{e08e}", "Pasta acima", parent.is_some(), false).clicked()
                    {
                        open = parent.map(Path::to_path_buf);
                    }
                    let displayed_folder = if state.project_dir == state.project_root {
                        "Projeto (res://)".into()
                    } else {
                        folder_name(&state.project_dir)
                    };
                    egui::ComboBox::from_id_salt("project_directory")
                        .selected_text(egui::RichText::new(displayed_folder).monospace())
                        .truncate()
                        .width(127.0)
                        .show_ui(ui, |ui| {
                            for directory in state
                                .project_dir
                                .ancestors()
                                .take_while(|path| path.starts_with(&state.project_root))
                            {
                                let label = if directory == state.project_root {
                                    "Projeto (res://)".into()
                                } else {
                                    folder_name(directory)
                                };
                                if ui
                                    .selectable_label(directory == state.project_dir, label)
                                    .clicked()
                                {
                                    open = Some(directory.to_path_buf());
                                    ui.close();
                                }
                            }
                        });
                    for (category, label) in FileCategory::OPTIONS {
                        if ui
                            .add(
                                egui::Button::selectable(
                                    self.category == category,
                                    egui::RichText::new(label).small(),
                                )
                                .fill(
                                    if self.category == category {
                                        BLUE
                                    } else {
                                        Color32::TRANSPARENT
                                    },
                                ),
                            )
                            .clicked()
                        {
                            self.category = category;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    if icon_button(
                        ui,
                        "\u{e464}",
                        "Grade de arquivos",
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
                        "Lista de arquivos",
                        true,
                        self.layout == Layout::List,
                    )
                    .clicked()
                    {
                        self.layout = Layout::List;
                    }
                    if icon_button(
                        ui,
                        "\u{e258}",
                        "Nova pasta",
                        true,
                        self.new_folder.is_some(),
                    )
                    .clicked()
                    {
                        self.create_type = None;
                        self.new_folder = Some(String::new());
                        self.notice = None;
                        focus_new_folder = true;
                    }
                    if !self.filter.is_empty()
                        && icon_button(ui, "\u{e4f8}", "Limpar busca", true, false).clicked()
                    {
                        self.filter.clear();
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut self.filter)
                            .hint_text("\u{e30c}  Buscar arquivos…")
                            .desired_width(ui.available_width().min(153.0)),
                    );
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
                        self.category.matches(entry)
                            && (filter.is_empty() || entry.name.to_lowercase().contains(&filter))
                    })
                    .collect();
                if entries.is_empty() {
                    ui.label(
                        egui::RichText::new(if state.scanned_assets.is_empty() {
                            "Pasta vazia"
                        } else {
                            "Nenhum arquivo encontrado"
                        })
                        .color(MUTED),
                    );
                    return;
                }

                let grid = self.layout == Layout::Grid;
                let width = (ui.available_width() - 15.0).max(1.0);
                let gap = ui.spacing().item_spacing.x;
                let columns = if grid {
                    ((width + gap) / (80.0 + gap)).floor().max(1.0) as usize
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
            },
        );
        if preview.width() > 0.0 {
            ui.scope_builder(
                egui::UiBuilder::new()
                    .id_salt("asset_preview")
                    .max_rect(preview),
                |ui| {
                    ui.set_clip_rect(ui.clip_rect().intersect(preview));
                    ui.set_max_width(preview.width());
                    self.draw_preview(ui, state, &mut open);
                },
            );
        }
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

    fn draw_preview(&mut self, ui: &mut egui::Ui, state: &ViewerState, open: &mut Option<PathBuf>) {
        ui.label(egui::RichText::new("Visualizador de Assets").strong());
        ui.separator();
        let Some(entry) = self
            .selected
            .as_ref()
            .or(state.source_path.as_ref())
            .and_then(|path| {
                state
                    .scanned_assets
                    .iter()
                    .find(|entry| &entry.path == path)
            })
        else {
            ui.label(egui::RichText::new("Selecione um arquivo para visualizar.").color(MUTED));
            return;
        };
        let style = AssetStyle::for_entry(entry, None);
        ui.horizontal_top(|ui| {
            let size = Vec2::splat((ui.available_width() * 0.30).clamp(48.0, 110.0));
            let (_, rect) = ui.allocate_space(size);
            let painter = ui.painter_at(rect);
            painter.rect(rect, 4.0, BG, Stroke::new(1.0, LINE), StrokeKind::Inside);
            let thumbnail = (classify_asset_path(&entry.path) == Some(ContentKind::Image2d))
                .then(|| {
                    self.thumbnails
                        .as_mut()
                        .and_then(|cache| cache.get(&entry.path))
                })
                .flatten();
            if let Some((texture, [width, height])) = thumbnail {
                let size = Vec2::new(width as f32, height as f32);
                let scale = ((rect.width() - 8.0) / size.x).min((rect.height() - 8.0) / size.y);
                painter.image(
                    texture,
                    Rect::from_center_size(rect.center(), size * scale),
                    Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            } else {
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    style.icon,
                    FontId::proportional(28.0),
                    style.color,
                );
            }
            ui.vertical(|ui| {
                ui.add(egui::Label::new(egui::RichText::new(&entry.name).strong()).truncate());
                let relative = entry
                    .path
                    .strip_prefix(&state.project_root)
                    .unwrap_or(&entry.path);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(relative.display().to_string())
                            .monospace()
                            .small()
                            .color(MUTED),
                    )
                    .truncate(),
                )
                .on_hover_text(entry.path.display().to_string());
                ui.label(egui::RichText::new(style.label).small().color(style.color));
                let action = if entry.is_directory {
                    "Abrir pasta"
                } else if matches!(
                    classify_asset_path(&entry.path),
                    Some(ContentKind::Image2d | ContentKind::Model3d)
                ) || crate::scene_store::is_scene(&entry.path)
                {
                    "Abrir na cena"
                } else {
                    "Abrir no editor externo"
                };
                if ui.button(action).clicked() {
                    *open = Some(entry.path.clone());
                }
            });
        });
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
                icon: "\u{eb78}",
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
                "glb" | "gltf" | "fbx" | "obj" | "rvg" => ("\u{eb7b}", (252, 127, 127), "Modelo"),
                "png" | "jpg" | "jpeg" | "webp" | "svg" | "dds" | "ktx2" | "hdr" => {
                    ("\u{eb7a}", (141, 165, 243), "Sprite")
                }
                "material" => ("\u{eb79}", (195, 156, 246), "Material"),
                "wgsl" | "wesl" | "glsl" | "vert" | "frag" => {
                    ("\u{e612}", (220, 120, 255), "Shader")
                }
                "rs" => ("\u{eb77}", (240, 149, 104), "Rust"),
                "lua" | "py" | "js" | "ts" => ("\u{e1bc}", (120, 170, 255), "Script"),
                "scene" | "bsn" | "scn" => ("\u{eb78}", (94, 194, 183), "Cena"),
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
            (Color32::from_rgb(39, 55, 71), BLUE)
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
