use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, SyncSender},
};

use bevy_egui::egui;

const MAX_THUMBNAILS: usize = 64;

enum State {
    Pending,
    Ready(egui::TextureHandle, [usize; 2]),
    Unavailable,
}

struct Thumbnail {
    state: State,
    viewed: u64,
}

type Decoded = Option<egui::ColorImage>;

pub struct Thumbnails {
    cache: HashMap<PathBuf, Thumbnail>,
    send: SyncSender<PathBuf>,
    receive: Receiver<(PathBuf, Decoded)>,
    frame: u64,
}

impl Thumbnails {
    pub fn new(context: egui::Context) -> Self {
        let (send, jobs) = mpsc::sync_channel::<PathBuf>(8);
        let (done, receive) = mpsc::sync_channel(8);
        std::thread::spawn(move || {
            while let Ok(path) = jobs.recv() {
                let image = decode(&path);
                if done.send((path, image)).is_err() {
                    break;
                }
                context.request_repaint();
            }
        });
        Self {
            cache: HashMap::new(),
            send,
            receive,
            frame: 0,
        }
    }

    pub fn start_frame(&mut self, context: &egui::Context) {
        self.frame = self.frame.wrapping_add(1);
        for (path, image) in self.receive.try_iter() {
            if let Some(entry) = self.cache.get_mut(&path) {
                entry.state = match image {
                    Some(image) => {
                        let size = image.size;
                        let texture = context.load_texture(
                            path.display().to_string(),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        State::Ready(texture, size)
                    }
                    None => State::Unavailable,
                };
            }
        }
    }

    pub fn get(&mut self, path: &Path) -> Option<(egui::TextureId, [usize; 2])> {
        if let Some(entry) = self.cache.get_mut(path) {
            entry.viewed = self.frame;
            return match &entry.state {
                State::Ready(texture, size) => Some((texture.id(), *size)),
                _ => None,
            };
        }
        if self.cache.len() >= MAX_THUMBNAILS {
            let oldest = self
                .cache
                .iter()
                .filter(|(_, item)| {
                    !matches!(item.state, State::Pending) && item.viewed != self.frame
                })
                .min_by_key(|(_, item)| item.viewed)
                .map(|(path, _)| path.clone());
            if let Some(path) = oldest {
                self.cache.remove(&path);
            } else {
                return None;
            }
        }
        if self.send.try_send(path.to_path_buf()).is_ok() {
            self.cache.insert(
                path.to_path_buf(),
                Thumbnail {
                    state: State::Pending,
                    viewed: self.frame,
                },
            );
        }
        None
    }
}

fn decode(path: &Path) -> Decoded {
    if path.metadata().ok()?.len() > 16 * 1024 * 1024 {
        return None;
    }
    let mut reader = image::ImageReader::open(path).ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(80 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?.thumbnail(112, 80).into_rgba8();
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}
