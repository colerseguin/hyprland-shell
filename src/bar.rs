use std::time::Duration;

use gpui::{
    App, Context, Entity, Task, WindowOptions, div,
    layer_shell::{Anchor, Layer, LayerShellOptions},
    prelude::*,
    px, rgb, svg,
};
use hyprland::{data::Client, shared::HyprDataActiveOptional};
use machine_info::Machine;

use crate::hyprland::{HyprMonitor, HyprlandEvent, get_hypr_entity, hypr_monitors};

struct BarDateTime {
    date_time: String,
    _dt_timer: Task<()>,
}

impl BarDateTime {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let _dt_timer = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(1)).await;

                let updated = this.update(cx, |this, cx| {
                    let dt = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

                    this.date_time = dt;
                    cx.notify();
                });

                if updated.is_err() {
                    break;
                }
            }
        });

        Self {
            date_time: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            _dt_timer,
        }
    }
}

impl Render for BarDateTime {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                svg()
                    .path("arch-linux.svg")
                    .size_6()
                    .text_color(rgb(0xd3c6aa)),
            )
            .child(self.date_time.clone())
            .gap_x_2()
            .flex()
    }
}

struct BarStats {
    memory: String,
    cpu: String,
    _usage_timer: Task<()>,
}

impl BarStats {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let _usage_timer = cx.spawn(async move |this, cx| {
            let mut machine = Machine::new();

            let mem_total_kib = machine.system_info().memory as f64 / 1024.0;

            let _ = machine.system_status();

            loop {
                cx.background_executor().timer(Duration::from_secs(3)).await;

                let Ok(stats) = machine.system_status() else {
                    continue;
                };
                let mem_pct = stats.memory as f64 / mem_total_kib * 100.0;

                let updated = this.update(cx, |this, cx| {
                    this.memory = format!("{:.2}%", mem_pct);
                    this.cpu = format!("{}%", stats.cpu);
                    cx.notify();
                });

                if updated.is_err() {
                    break;
                }
            }
        });

        Self {
            memory: "N/A".into(),
            cpu: "N/A".into(),
            _usage_timer,
        }
    }
}

impl Render for BarStats {
    fn render(&mut self, _: &mut gpui::Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex_1()
            .flex()
            .justify_end()
            .child(format!("{} {}", self.memory, self.cpu))
    }
}

pub struct Bar {
    // Date time
    date_time: Entity<BarDateTime>,
    // Memory and CPU usage
    stats: Entity<BarStats>,
    // Active client title
    client_title: String,
}

impl Bar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let date_time = cx.new(|cx| BarDateTime::new(cx));
        let stats = cx.new(|cx| BarStats::new(cx));

        let hypr_entity = get_hypr_entity(cx);

        cx.subscribe(
            &hypr_entity,
            |_this, _emitter, _event: &HyprlandEvent, _cx| {
                let event = _event.clone();

                match event {
                    HyprlandEvent::ActiveClient(ev) => {
                        if let Some(window_ev) = ev {
                            _this.client_title = window_ev.title.clone();
                            _cx.notify();
                        }
                    }
                    _ => {}
                }
            },
        )
        .detach();

        let client_title = match Client::get_active().unwrap() {
            Some(client) => client.title.clone(),
            None => "".into(),
        };

        Self {
            date_time,
            stats,
            client_title,
        }
    }
}

impl Render for Bar {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        window.set_rem_size(16.0);

        div()
            .size_full()
            .flex()
            .items_center()
            .bg(rgb(0x2d353b))
            .p_4()
            .text_color(rgb(0xd3c6aa))
            .font_family("JetBrainsMono Nerd Font")
            .text_sm()
            // Left and right columns share the leftover space equally (flex: 1 1 0),
            // so the middle column is always exactly centered in the bar.
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_start()
                    .child(self.date_time.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .max_w_1_2()
                    .truncate()
                    .child(self.client_title.clone()),
            )
            .child(self.stats.clone())
    }
}

const BAR_HEIGHT: f32 = 32.0;

pub fn open_bar(cx: &mut App) {
    let displays = cx.displays();

    for display in displays {
        let monitors = hypr_monitors().unwrap();
        let width = match monitor_for_display(&*display, &monitors) {
            Some(monitor) => px(monitor.width as f32),
            None => px(1920.0),
        };

        // Define window options for the status bar
        let window_options = WindowOptions {
            titlebar: None,
            window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds {
                origin: gpui::Point {
                    x: px(0.0),
                    y: px(0.0),
                },
                size: gpui::Size {
                    width: width,
                    height: px(BAR_HEIGHT),
                },
            })),
            app_id: Some("gpui-bar".into()),
            window_background: gpui::WindowBackgroundAppearance::Opaque,
            kind: gpui::WindowKind::LayerShell(LayerShellOptions {
                namespace: "bar".into(),
                layer: Layer::Top,
                anchor: Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                exclusive_zone: Some(px(BAR_HEIGHT)),
                keyboard_interactivity: gpui::layer_shell::KeyboardInteractivity::None,
                ..Default::default()
            }),
            display_id: Some(display.id()),
            ..Default::default()
        };

        // Try opening the bar log errors if thrown
        if let Err(err) = cx.open_window(window_options, |_, cx| cx.new(|cx| Bar::new(cx))) {
            tracing::error!("failed to open bar window: {err}");
        }
    }
}

fn monitor_for_display<'a>(
    display: &dyn gpui::PlatformDisplay,
    monitors: &'a [HyprMonitor],
) -> Option<&'a HyprMonitor> {
    let display_uuid = display.uuid().ok()?;

    monitors
        .iter()
        .find(|m| uuid::Uuid::new_v5(&uuid::Uuid::NAMESPACE_DNS, m.name.as_bytes()) == display_uuid)
}
