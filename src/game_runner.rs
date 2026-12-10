use bevy::prelude::*;
use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufRead, BufReader, Read},
    path::{Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{
        Mutex,
        mpsc::{Receiver, SyncSender, TryRecvError, sync_channel},
    },
    thread,
    time::{Duration, Instant},
};

use crate::scene::{BottomTab, ViewerState};

const OUTPUT_LIMIT: usize = 128;
const PIPE_DRAIN_TIMEOUT: Duration = Duration::from_millis(500);

#[derive(Resource)]
pub struct GameRunner {
    executables: BTreeMap<PathBuf, PathBuf>,
    config: Option<PathBuf>,
    session: Option<GameSession>,
}

impl Default for GameRunner {
    fn default() -> Self {
        let config =
            crate::folder_colors::config_dir().map(|dir| dir.join("vorbe/game-launch.json"));
        let executables = config
            .as_deref()
            .and_then(|path| fs::read(path).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        Self {
            executables,
            config,
            session: None,
        }
    }
}

struct GameSession {
    child: Child,
    output: Mutex<Receiver<String>>,
    exit: Option<(ExitStatus, Instant)>,
}

impl Drop for GameSession {
    fn drop(&mut self) {
        if self.exit.is_none() {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

impl GameRunner {
    pub fn executable(&self, project: &Path) -> Option<&Path> {
        self.executables.get(project).map(PathBuf::as_path)
    }

    pub fn choose(&mut self, project: &Path, executable: PathBuf) -> io::Result<()> {
        self.executables
            .insert(project.to_path_buf(), executable.clone());
        let Some(config) = &self.config else {
            return Ok(());
        };
        if let Some(parent) = config.parent() {
            fs::create_dir_all(parent)?;
        }
        let lock = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(config.with_extension("lock"))?;
        lock.lock()?;
        let mut executables: BTreeMap<PathBuf, PathBuf> = match fs::read(config) {
            Ok(bytes) => serde_json::from_slice(&bytes)?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
            Err(error) => return Err(error),
        };
        executables.insert(project.to_path_buf(), executable);
        let temporary = config.with_extension("tmp");
        fs::write(&temporary, serde_json::to_vec_pretty(&executables)?)?;
        fs::rename(temporary, config)?;
        self.executables = executables;
        Ok(())
    }

    pub fn running(&self) -> bool {
        self.session.is_some()
    }

    pub fn start(&mut self, project: &Path, scene: Option<&Path>) -> Result<String, String> {
        if self.running() {
            return Err("The game is already running".into());
        }
        let selection = self
            .executable(project)
            .ok_or("Choose the executable built for this Bevy project")?;
        let executable = project
            .join(selection)
            .canonicalize()
            .map_err(|error| format!("Cannot open {}: {error}", selection.display()))?;
        if std::env::current_exe()
            .ok()
            .and_then(|path| path.canonicalize().ok())
            .as_ref()
            == Some(&executable)
        {
            return Err("Choose the game's executable".into());
        }
        let mut command = Command::new(&executable);
        command
            .current_dir(project)
            .env("NO_COLOR", "1")
            .env_remove("VORBE_SCENE_PATH");
        if let Some(scene) = scene {
            command.env("VORBE_SCENE_PATH", scene);
        }
        let mut child = command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| format!("Cannot start {}: {error}", executable.display()))?;
        let (sender, output) = sync_channel(OUTPUT_LIMIT * 2);
        if let Some(stdout) = child.stdout.take() {
            capture(stdout, sender.clone(), "[Game]");
        }
        if let Some(stderr) = child.stderr.take() {
            capture(stderr, sender, "[Game stderr]");
        }
        self.session = Some(GameSession {
            child,
            output: Mutex::new(output),
            exit: None,
        });
        Ok(format!("Game started: {}", executable.display()))
    }

    pub fn stop(&mut self) -> Result<(), String> {
        if let Some(session) = &mut self.session
            && session.exit.is_none()
            && session
                .child
                .try_wait()
                .map_err(|error| error.to_string())?
                .is_none()
        {
            session.child.kill().map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    fn poll(
        &mut self,
        mut record: impl FnMut(String),
    ) -> Option<Result<ExitStatus, std::io::Error>> {
        let session = self.session.as_mut()?;
        let mut drained = false;
        let output = session.output.get_mut().ok()?;
        for _ in 0..OUTPUT_LIMIT {
            match output.try_recv() {
                Ok(line) => record(line),
                Err(TryRecvError::Disconnected) => {
                    drained = true;
                    break;
                }
                Err(TryRecvError::Empty) => break,
            }
        }
        if session.exit.is_none() {
            match session.child.try_wait() {
                Ok(Some(status)) => session.exit = Some((status, Instant::now())),
                Ok(None) => {}
                Err(error) => {
                    self.session = None;
                    return Some(Err(error));
                }
            }
        }
        let (status, observed) = session.exit?;
        if drained || observed.elapsed() >= PIPE_DRAIN_TIMEOUT {
            self.session = None;
            return Some(Ok(status));
        }
        None
    }
}

fn capture(input: impl Read + Send + 'static, output: SyncSender<String>, prefix: &'static str) {
    thread::spawn(move || {
        let mut reader = BufReader::new(input);
        let mut buffer = Vec::with_capacity(256);
        loop {
            buffer.clear();
            match Read::by_ref(&mut reader)
                .take(4096)
                .read_until(b'\n', &mut buffer)
            {
                Ok(0) => break,
                Ok(_) => {
                    let text = String::from_utf8_lossy(&buffer);
                    let line = text.trim_end_matches(['\r', '\n']);
                    if output.send(format!("{prefix} {line}")).is_err() {
                        break;
                    }
                }
                Err(error) => {
                    let _ = output.send(format!("{prefix} Cannot read game output: {error}"));
                    break;
                }
            }
        }
    });
}

pub fn update_game(mut runner: ResMut<GameRunner>, mut state: ResMut<ViewerState>) {
    if let Some(result) = runner.poll(|line| state.push_console(line)) {
        state.show_content = true;
        state.bottom_tab = BottomTab::Console;
        match result {
            Ok(status) if status.success() => state.log("Game exited successfully"),
            Ok(status) => state.log(format!("Game exited with {status}")),
            Err(error) => state.log(format!("Cannot check game status: {error}")),
        }
    }
}
