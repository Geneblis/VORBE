use bevy::prelude::*;
use bevy_egui::egui;
use std::path::PathBuf;

pub struct Document {
    path: PathBuf,
    original: String,
    text: String,
}

#[derive(Resource, Default)]
pub struct Documents {
    files: Vec<Document>,
    selected: usize,
    pub status: String,
}

impl Documents {
    pub fn open(&mut self, path: PathBuf) {
        if let Some(index) = self.files.iter().position(|file| file.path == path) {
            self.selected = index;
            return;
        }
        match std::fs::metadata(&path).and_then(|metadata| {
            if metadata.len() > 2 * 1024 * 1024 {
                return Err(std::io::Error::other("Text preview limited to 2 MiB"));
            }
            std::fs::read_to_string(&path)
        }) {
            Ok(text) => {
                self.files.push(Document {
                    path,
                    original: text.clone(),
                    text,
                });
                self.selected = self.files.len() - 1;
                self.status.clear();
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    pub fn ui(&mut self, ctx: &egui::Context) {
        if self.files.is_empty() {
            return;
        }
        egui::Window::new("Asset editor")
            .default_size([620.0, 420.0])
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (index, document) in self.files.iter().enumerate() {
                        let name = document
                            .path
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy();
                        let label = format!(
                            "{}{}",
                            name,
                            if document.text != document.original {
                                " *"
                            } else {
                                ""
                            }
                        );
                        ui.selectable_value(&mut self.selected, index, label);
                    }
                });
                let document = &mut self.files[self.selected];
                ui.label(document.path.display().to_string());
                ui.label(
                    "Text editing · shader compilation and material graph authoring are pending",
                );
                if ui
                    .add_enabled(
                        document.text != document.original,
                        egui::Button::new("Save"),
                    )
                    .clicked()
                {
                    match std::fs::read_to_string(&document.path) {
                        Ok(current) if current == document.original => {
                            match std::fs::write(&document.path, &document.text) {
                                Ok(()) => {
                                    document.original = document.text.clone();
                                    self.status = "Saved".into();
                                }
                                Err(error) => self.status = error.to_string(),
                            }
                        }
                        Ok(_) => {
                            self.status = "File changed outside VORBE. Reopen before saving.".into()
                        }
                        Err(error) => self.status = error.to_string(),
                    }
                }
                ui.label(&self.status);
                egui::ScrollArea::both().show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut document.text)
                            .code_editor()
                            .desired_width(f32::INFINITY),
                    );
                });
            });
    }
}
