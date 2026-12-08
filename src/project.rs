use bevy::prelude::*;
use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
};

#[derive(Resource, Default)]
pub struct ProjectSession {
    root: Option<PathBuf>,
    pub pending_open: Option<PathBuf>,
}

impl ProjectSession {
    pub fn root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    pub fn assets_dir(&self) -> Option<PathBuf> {
        self.root.as_ref().map(|root| root.join("assets"))
    }

    pub fn scenes_dir(&self) -> Option<PathBuf> {
        self.root.as_ref().map(|root| root.join("scenes"))
    }

    pub fn open_folder(&mut self, path: &Path) -> Result<PathBuf, String> {
        let root = path.canonicalize().map_err(|error| error.to_string())?;
        if !root.is_dir() {
            return Err("Choose a project folder".into());
        }
        let assets = root.join("assets");
        fs::create_dir_all(&assets).map_err(|error| error.to_string())?;
        fs::create_dir_all(root.join("scenes")).map_err(|error| error.to_string())?;
        self.root = Some(root);
        Ok(assets)
    }
}

#[derive(Default)]
pub struct ImportReport {
    pub imported: usize,
    pub errors: Vec<String>,
}

pub fn import_items(items: &[PathBuf], assets_dir: &Path) -> ImportReport {
    let mut report = ImportReport::default();
    for source in items {
        let result = import_one(source, assets_dir);
        match result {
            Ok(()) => report.imported += 1,
            Err(error) => report.errors.push(format!("{}: {error}", source.display())),
        }
    }
    report
}

fn import_one(source: &Path, assets_dir: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(source)?;
    if metadata.file_type().is_symlink() {
        return Err(io::Error::other("symbolic links are not imported"));
    }
    let source = source.canonicalize()?;
    let assets_dir = assets_dir.canonicalize()?;
    if source.starts_with(&assets_dir) || assets_dir.starts_with(&source) {
        return Err(io::Error::other(
            "cannot import the project assets folder or one of its parent folders",
        ));
    }
    let name = source
        .file_name()
        .ok_or_else(|| io::Error::other("source has no file name"))?;
    let destination = assets_dir.join(name);

    if metadata.is_dir() {
        copy_directory(&source, &destination)
    } else if metadata.is_file() {
        copy_file(&source, &destination)
    } else {
        Err(io::Error::other("unsupported file system entry"))
    }
}

fn copy_directory(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir(destination)?;
    let result = (|| {
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let source_path = entry.path();
            let destination_path = destination.join(entry.file_name());
            let metadata = fs::symlink_metadata(&source_path)?;
            if metadata.file_type().is_symlink() {
                return Err(io::Error::other(format!(
                    "symbolic links are not imported: {}",
                    source_path.display()
                )));
            }
            if metadata.is_dir() {
                copy_directory(&source_path, &destination_path)?;
            } else if metadata.is_file() {
                copy_file(&source_path, &destination_path)?;
            } else {
                return Err(io::Error::other(format!(
                    "unsupported file system entry: {}",
                    source_path.display()
                )));
            }
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(destination);
    }
    result
}

fn copy_file(source: &Path, destination: &Path) -> io::Result<()> {
    let mut created = false;
    let result = (|| {
        let mut input = File::open(source)?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)?;
        created = true;
        io::copy(&mut input, &mut output)?;
        output.sync_all()
    })();
    if result.is_err() && created {
        let _ = fs::remove_file(destination);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_TEMP: AtomicUsize = AtomicUsize::new(0);

    fn temp_dir() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "vorbe-project-test-{}-{}",
            std::process::id(),
            NEXT_TEMP.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn opening_a_project_creates_standard_folders() {
        let root = temp_dir();
        let assets = ProjectSession::default().open_folder(&root).unwrap();
        assert_eq!(assets, root.canonicalize().unwrap().join("assets"));
        assert!(assets.is_dir());
        assert!(root.join("scenes").is_dir());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn import_copies_files_and_rejects_overwrites() {
        let root = temp_dir();
        let source_dir = root.join("source");
        let assets = root.join("assets");
        fs::create_dir_all(&source_dir).unwrap();
        fs::create_dir_all(&assets).unwrap();
        fs::write(source_dir.join("shader.wgsl"), "shader").unwrap();

        let report = import_items(&[source_dir.join("shader.wgsl")], &assets);
        assert_eq!(report.imported, 1);
        assert!(report.errors.is_empty());
        assert_eq!(
            fs::read_to_string(assets.join("shader.wgsl")).unwrap(),
            "shader"
        );

        let report = import_items(&[source_dir.join("shader.wgsl")], &assets);
        assert_eq!(report.imported, 0);
        assert_eq!(report.errors.len(), 1);
        assert_eq!(
            fs::read_to_string(assets.join("shader.wgsl")).unwrap(),
            "shader"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn import_preserves_folder_structure() {
        let root = temp_dir();
        let source = root.join("model");
        let assets = root.join("assets");
        fs::create_dir_all(source.join("textures")).unwrap();
        fs::create_dir_all(&assets).unwrap();
        fs::write(source.join("model.gltf"), "{}").unwrap();
        fs::write(source.join("textures").join("color.png"), "image").unwrap();

        let report = import_items(&[source], &assets);
        assert_eq!(report.imported, 1);
        assert_eq!(
            fs::read_to_string(assets.join("model").join("textures").join("color.png")).unwrap(),
            "image"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
