use futures_lite::StreamExt;
use gpui::{Context, Entity, EventEmitter, Global, Task};
use hyprland::event_listener::{Event, EventStream, WindowEventData, WorkspaceEventData};
use serde::Deserialize;
use std::{
    io::{Read, Write},
    os::unix::net::UnixStream,
    path::PathBuf,
};

// Struct to that json from socket maps to
#[derive(Debug, Deserialize)]
pub struct HyprMonitor {
    pub id: i128,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub scale: f32,
}

// Connect to hyprland socket and query for monitors
pub fn hypr_monitors() -> anyhow::Result<Vec<HyprMonitor>> {
    let path = PathBuf::from(std::env::var("XDG_RUNTIME_DIR")?)
        .join("hypr")
        .join(std::env::var("HYPRLAND_INSTANCE_SIGNATURE")?)
        .join(".socket.sock");

    let mut stream = UnixStream::connect(path)?;
    stream.write_all(b"j/monitors all")?;

    let mut reply = String::new();
    stream.read_to_string(&mut reply)?;

    Ok(serde_json::from_str(&reply)?)
}

// Custom events to represent hyprland events
#[derive(Clone)]
pub enum HyprlandEvent {
    ActiveWorkspace(WorkspaceEventData),
    ActiveClient(Option<WindowEventData>),
    LeaderToggle,
    LayerClosed(String),
    None,
}

// Entity to store the thread handle that reads hyprland's event stream
pub struct HyprEntity {
    _hypr_channel_task: Task<()>,
}

impl HyprEntity {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let _hypr_channel_task = open_hyprland_channel(cx);

        Self { _hypr_channel_task }
    }
}

impl EventEmitter<HyprlandEvent> for HyprEntity {}

// Spawn a thread to read hyprland's event stream and emit those events to subscribed entities
pub fn open_hyprland_channel<T>(cx: &mut Context<T>) -> Task<()>
where
    T: EventEmitter<HyprlandEvent> + 'static,
{
    cx.spawn(async move |this, cx| {
        let mut stream = EventStream::new();

        while let Some(ev) = stream.next().await {
            if let Ok(event) = ev {
                let mapped_event = match event {
                    Event::WorkspaceChanged(data) => HyprlandEvent::ActiveWorkspace(data),
                    Event::ActiveWindowChanged(data) => HyprlandEvent::ActiveClient(data),
                    Event::LayerClosed(namespace) => HyprlandEvent::LayerClosed(namespace),
                    Event::Unknown(data) => {
                        if data.args == "toggle-shell-menu".to_string() {
                            HyprlandEvent::LeaderToggle
                        } else {
                            HyprlandEvent::None
                        }
                    }
                    _ => HyprlandEvent::None,
                };

                let updated = this.update(cx, |_this, cx| {
                    cx.emit(mapped_event);
                });

                if updated.is_err() {
                    break;
                }
            }
        }
    })
}

// Struct to store the HyprEntity as global
#[derive(Clone)]
pub struct HyprlandGlobal(pub Entity<HyprEntity>);

impl Global for HyprlandGlobal {}

// Return the global entity
pub fn get_hypr_entity<T>(cx: &mut Context<T>) -> Entity<HyprEntity> {
    cx.global::<HyprlandGlobal>().0.clone()
}
