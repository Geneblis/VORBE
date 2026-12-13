use crate::{folder_colors::config_dir, scene::ViewerState};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Deserialize, PartialEq, Serialize)]
struct Layout {
    hierarchy_width: f32,
    inspector_width: f32,
    content_height: f32,
    hierarchy: bool,
    inspector: bool,
    content: bool,
    #[serde(default)]
    content_collapsed: bool,
    #[serde(default)]
    content_floating: bool,
    snap: bool,
}

impl Layout {
    fn capture(state: &ViewerState) -> Self {
        Self {
            hierarchy_width: state.hierarchy_width,
            inspector_width: state.inspector_width,
            content_height: state.content_height,
            hierarchy: state.show_hierarchy,
            inspector: state.show_inspector,
            content: state.show_content,
            content_collapsed: state.content_collapsed,
            content_floating: state.content_floating,
            snap: state.snap,
        }
    }

    fn apply(self, state: &mut ViewerState) {
        state.hierarchy_width = self.hierarchy_width;
        state.inspector_width = self.inspector_width;
        state.content_height = self.content_height;
        state.show_hierarchy = self.hierarchy;
        state.show_inspector = self.inspector;
        state.show_content = self.content;
        state.content_collapsed = self.content_collapsed;
        state.content_floating = self.content_floating;
        state.snap = self.snap;
    }
}

#[derive(Default)]
pub struct LayoutPreferences {
    root: PathBuf,
    current: Option<Layout>,
    defaults: Option<Layout>,
}

type Layouts = BTreeMap<String, Layout>;

impl LayoutPreferences {
    pub fn load_project(&mut self, state: &mut ViewerState) {
        if self.root == state.project_root {
            return;
        }
        self.root.clone_from(&state.project_root);
        let defaults = *self.defaults.get_or_insert_with(|| Layout::capture(state));
        let layout = layout_file()
            .and_then(|path| read_layouts(&path).ok())
            .and_then(|layouts| layouts.get(self.root.to_string_lossy().as_ref()).copied())
            .unwrap_or(defaults);
        layout.apply(state);
        self.current = Some(layout);
    }

    pub fn save_if_changed(&mut self, state: &mut ViewerState) {
        let layout = Layout::capture(state);
        if self.current == Some(layout)
            || self.root != state.project_root
            || self.root.as_os_str().is_empty()
        {
            return;
        }
        self.current = Some(layout);
        if let Some(path) = layout_file()
            && let Err(error) = self.write(&path, layout)
        {
            state.log(format!("Cannot save layout: {error}"));
        }
    }

    fn write(&self, path: &Path, layout: Layout) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))?;
        lock.lock()?;
        let mut layouts = read_layouts(path)?;
        layouts.insert(self.root.to_string_lossy().into_owned(), layout);
        let pending = path.with_extension("tmp");
        fs::write(&pending, serde_json::to_vec(&layouts)?)?;
        fs::rename(pending, path)
    }
}

fn layout_file() -> Option<PathBuf> {
    config_dir().map(|root| root.join("vorbe/layouts.json"))
}

fn read_layouts(path: &Path) -> io::Result<Layouts> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Layouts::new()),
        Err(error) => Err(error),
    }
}
