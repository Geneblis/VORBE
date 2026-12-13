use bevy::prelude::*;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

#[derive(Resource, Default)]
pub struct Documents {
    children: Vec<Child>,
    preview: Option<(PathBuf, String)>,
}

impl Documents {
    pub fn can_preview(path: &Path) -> bool {
        path.extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                matches!(
                    extension.to_ascii_lowercase().as_str(),
                    "rs" | "wgsl" | "wesl" | "bsn" | "ron" | "toml" | "json" | "txt" | "md"
                )
            })
    }

    pub fn preview(&mut self, path: &Path) -> Result<(), String> {
        let limit = 256 * 1024;
        let file = File::open(path).map_err(|error| error.to_string())?;
        let mut bytes = Vec::new();
        file.take(limit + 1)
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        if bytes.len() as u64 > limit {
            return Err(
                "Text preview is limited to 256 KiB. Open this file in the external editor.".into(),
            );
        }
        let text = String::from_utf8(bytes).map_err(|_| "Preview requires UTF-8 text")?;
        self.preview = Some((path.to_path_buf(), text));
        Ok(())
    }

    pub fn show_preview(&mut self, ctx: &bevy_egui::egui::Context) -> Result<(), String> {
        use bevy_egui::egui;
        let Some((path, text)) = &self.preview else {
            return Ok(());
        };
        let mut open = true;
        let mut external = false;
        egui::Window::new(
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy(),
        )
        .id(egui::Id::new("document_preview"))
        .open(&mut open)
        .default_size([620.0, 400.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Read-only");
                external = ui.button("Open externally").clicked();
            });
            egui::ScrollArea::both().show_rows(ui, 17.0, text.lines().count(), |ui, rows| {
                for (index, line) in text.lines().enumerate().skip(rows.start).take(rows.len()) {
                    ui.label(
                        egui::RichText::new(format!("{:4}  {line}", index + 1))
                            .monospace()
                            .size(12.0),
                    );
                }
            });
        });
        let external = external.then(|| path.clone());
        if !open {
            self.preview = None;
        }
        if let Some(path) = external {
            self.open(path)?;
        }
        Ok(())
    }

    pub fn open(&mut self, path: PathBuf) -> Result<(), String> {
        let path = path.canonicalize().map_err(|error| error.to_string())?;
        let executable = std::env::var_os("VORBE_EDITOR").unwrap_or_else(|| {
            if cfg!(target_os = "windows") {
                "explorer".into()
            } else if cfg!(target_os = "macos") {
                "open".into()
            } else {
                "xdg-open".into()
            }
        });
        let child = Command::new(executable)
            .arg(path)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|error| error.to_string())?;
        self.children.push(child);
        Ok(())
    }

    pub fn poll(&mut self) -> Vec<String> {
        let mut errors = Vec::new();
        self.children.retain_mut(|child| match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    errors.push(format!("External editor exited with {status}"));
                }
                false
            }
            Ok(None) => true,
            Err(error) => {
                errors.push(error.to_string());
                false
            }
        });
        errors
    }
}
