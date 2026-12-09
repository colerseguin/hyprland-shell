use anyhow::Error;
use gpui::{
    App, AppContext, Context, Entity, Global, Point, Render, Styled, WindowHandle, WindowOptions,
    div,
    layer_shell::{Anchor, Layer, LayerShellOptions},
    point, px, rgb,
};

use crate::hyprland::{HyprlandEvent, get_hypr_entity};

pub struct CommandSpaceGlobal(pub Entity<CommandSpace>);

impl Global for CommandSpaceGlobal {}

pub struct CommandSpace {
    open: bool,
    window_handle: Option<WindowHandle<CommandView>>,
}

impl CommandSpace {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let hypr_entity = get_hypr_entity(cx);

        cx.subscribe(
            &hypr_entity,
            |this, _emitter, event: &HyprlandEvent, cx| match event {
                HyprlandEvent::LeaderToggle => {
                    if this.open {
                        match this.window_handle {
                            Some(window_handle) => {
                                if let Err(err) = window_handle.update(cx, |_view, window, _cx| {
                                    window.remove_window();
                                }) {
                                    tracing::error!(
                                        "Failed to close command space window: {}",
                                        err
                                    );
                                };
                            }
                            None => {
                                tracing::error!("Window should not be None if open is true");
                            }
                        }
                        this.open = false;
                    } else {
                        match open_command_view(cx) {
                            Ok(window_handle) => {
                                this.open = true;
                                this.window_handle = Some(window_handle);
                            }
                            Err(err) => {
                                tracing::error!("Failed to open command view window: {}", err);
                            }
                        }
                    }
                }
                _ => {}
            },
        )
        .detach();

        Self {
            open: false,
            window_handle: None,
        }
    }
}

struct CommandView {}

trait CommandMap<T> {
    fn map_command(cx: &mut Context<T>) -> Option<CommandView>;
}

impl CommandView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {}
    }
}

impl Render for CommandView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        div().bg(rgb(0x2d353b))
    }
}

fn open_command_view(cx: &mut Context<CommandSpace>) -> Result<WindowHandle<CommandView>, Error> {
    let window_options = WindowOptions {
        titlebar: None,
        window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds {
            origin: point(px(0.0), px(0.0)),
            size: gpui::size(px(500.0), px(500.0)),
        })),
        window_background: gpui::WindowBackgroundAppearance::Opaque,
        kind: gpui::WindowKind::LayerShell(LayerShellOptions {
            namespace: "command_space".into(),
            layer: Layer::Top,
            anchor: Anchor::BOTTOM,
            exclusive_zone: None,
            keyboard_interactivity: gpui::layer_shell::KeyboardInteractivity::Exclusive,
            ..Default::default()
        }),
        display_id: None,
        ..Default::default()
    };

    cx.open_window(window_options, |_, cx| cx.new(|cx| CommandView::new(cx)))
}
