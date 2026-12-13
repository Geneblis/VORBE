use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    path::{Path, PathBuf},
};

use bevy_egui::egui::Color32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FolderColor {
    Gray,
    Blue,
    Green,
    Teal,
    Purple,
    Pink,
    Orange,
    Gold,
}

impl FolderColor {
    pub const ALL: [Self; 8] = [
        Self::Gray,
        Self::Blue,
        Self::Green,
        Self::Teal,
        Self::Purple,
        Self::Pink,
        Self::Orange,
        Self::Gold,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Gray => "Gray",
            Self::Blue => "Blue",
            Self::Green => "Green",
            Self::Teal => "Teal",
            Self::Purple => "Purple",
            Self::Pink => "Pink",
            Self::Orange => "Orange",
            Self::Gold => "Gold",
        }
    }

    pub fn tint(self) -> Color32 {
        let (red, green, blue) = match self {
            Self::Gray => (165, 174, 194),
            Self::Blue => (111, 187, 255),
            Self::Green => (156, 224, 138),
            Self::Teal => (108, 221, 196),
            Self::Purple => (190, 150, 255),
            Self::Pink => (255, 149, 207),
            Self::Orange => (255, 170, 115),
            Self::Gold => (245, 208, 129),
        };
        Color32::from_rgb(red, green, blue)
    }

    pub fn automatic(folder_name: &str) -> Self {
        match folder_name.to_ascii_lowercase().as_str() {
            "assets" => Self::Gold,
            "scenes" => Self::Blue,
            "scripts" | "src" => Self::Green,
            "textures" | "images" => Self::Teal,
            "shaders" => Self::Purple,
            "materials" => Self::Pink,
            "models" | "meshes" => Self::Orange,
            "animations" | "anims" => Self::Teal,
            _ => Self::Gray,
        }
    }
}

type ColorEntries = BTreeMap<String, String>;

pub struct FolderColors {
    file: Option<PathBuf>,
    entries: ColorEntries,
}

impl Default for FolderColors {
    fn default() -> Self {
        let file = config_dir().map(|dir| dir.join("vorbe").join("folder-colors.json"));
        let entries = file
            .as_deref()
            .and_then(|path| read_entries(path).ok())
            .unwrap_or_default();
        Self { file, entries }
    }
}

impl FolderColors {
    pub fn custom(&self, folder: &Path) -> Option<FolderColor> {
        let label = self.entries.get(&folder_key(folder))?;
        FolderColor::ALL
            .into_iter()
            .find(|color| color.label() == label)
    }

    pub fn set(&mut self, folder: &Path, color: Option<FolderColor>) -> io::Result<()> {
        let file = self
            .file
            .as_deref()
            .ok_or_else(|| io::Error::other("User configuration directory is unavailable"))?;
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir)?;
        }
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(file.with_extension("lock"))?;
        lock.lock()?;
        let mut entries = read_entries(file)?;
        let key = folder_key(folder);
        if let Some(color) = color {
            entries.insert(key, color.label().to_owned());
        } else {
            entries.remove(&key);
        }

        let pending = file.with_extension("tmp");
        let result = (|| {
            let mut output = File::create(&pending)?;
            serde_json::to_writer_pretty(&mut output, &entries)?;
            output.write_all(b"\n")?;
            output.sync_all()?;
            drop(output);
            fs::rename(&pending, file)
        })();
        if result.is_err() {
            let _ = fs::remove_file(&pending);
        }
        result?;
        self.entries = entries;
        Ok(())
    }
}

fn folder_key(path: &Path) -> String {
    path.to_str().map_or_else(
        || format!("bytes:{:02x?}", path.as_os_str().as_encoded_bytes()),
        |path| format!("path:{path}"),
    )
}

fn read_entries(path: &Path) -> io::Result<ColorEntries> {
    match File::open(path) {
        Ok(file) => serde_json::from_reader(io::BufReader::new(file)).map_err(io::Error::from),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error),
    }
}

pub(crate) fn config_dir() -> Option<PathBuf> {
    let env_path = |name| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
    };
    if cfg!(windows) {
        return env_path("LOCALAPPDATA").or_else(|| env_path("APPDATA"));
    }
    let home = env_path("HOME");
    if cfg!(target_os = "macos") {
        return home.map(|path| path.join("Library").join("Application Support"));
    }
    env_path("XDG_CONFIG_HOME").or_else(|| home.map(|path| path.join(".config")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_colors_use_known_names_and_a_neutral_fallback() {
        assert_eq!(FolderColor::automatic("sHaDeRs"), FolderColor::Purple);
        assert_eq!(FolderColor::automatic("Untitled folder"), FolderColor::Gray);
    }

    #[test]
    fn folder_color_changes_merge_and_reset_in_user_preferences() -> io::Result<()> {
        let root = std::env::temp_dir().join(format!("vorbe-folder-colors-{}", std::process::id()));
        let file = root.join("folder-colors.json");
        let project = root.join("game");
        let first = project.join("Scenes");
        let second = project.join("notes");
        let mut left = FolderColors {
            file: Some(file.clone()),
            entries: BTreeMap::new(),
        };
        let mut right = FolderColors {
            file: Some(file.clone()),
            entries: BTreeMap::new(),
        };

        left.set(&first, Some(FolderColor::Green))?;
        right.set(&second, Some(FolderColor::Purple))?;
        assert_eq!(right.custom(&first), Some(FolderColor::Green));
        left.set(&first, None)?;
        assert_eq!(left.custom(&first), None);
        assert_eq!(left.custom(&second), Some(FolderColor::Purple));
        assert_eq!(read_entries(&file)?.len(), 1);
        assert!(!project.exists());
        fs::remove_dir_all(root)
    }
}
