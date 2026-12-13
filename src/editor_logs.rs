use bevy::{
    log::{
        BoxedLayer, Level,
        tracing::Event,
        tracing_subscriber::{
            Registry,
            fmt::{
                FormatFields,
                format::{DefaultFields, Writer},
            },
            layer::{Context, Layer},
        },
    },
    prelude::*,
};
use std::sync::{
    Mutex,
    mpsc::{Receiver, SyncSender, sync_channel},
};

use crate::scene::ViewerState;

#[derive(Resource)]
pub struct EditorLogs(Mutex<Receiver<String>>);

struct EditorLayer(SyncSender<String>);

impl Layer<Registry> for EditorLayer {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, Registry>) {
        let meta = event.metadata();
        if !matches!(*meta.level(), Level::WARN | Level::ERROR) {
            return;
        }
        let mut fields = String::new();
        let _ = DefaultFields::new().format_fields(Writer::new(&mut fields), event);
        let _ = self.0.try_send(format!(
            "[Editor {}] {}: {fields}",
            meta.level(),
            meta.target()
        ));
    }
}

pub fn layer(app: &mut App) -> Option<BoxedLayer> {
    let (output, input) = sync_channel(128);
    app.insert_resource(EditorLogs(Mutex::new(input)));
    Some(Box::new(EditorLayer(output)))
}

pub fn update_editor_logs(mut logs: ResMut<EditorLogs>, mut state: ResMut<ViewerState>) {
    if let Ok(receiver) = logs.0.get_mut() {
        for line in receiver.try_iter().take(128) {
            state.push_console(line);
        }
    }
}
