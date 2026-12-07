use bevy::prelude::*;
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
};

#[derive(Resource, Default)]
pub struct Documents {
    children: Vec<Child>,
}

impl Documents {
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
