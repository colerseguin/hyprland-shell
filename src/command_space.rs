use anyhow::Error;
use gpui::{
    AppContext, Context, Entity, Global, Render, Styled, WindowHandle, WindowOptions, div,
    layer_shell::{Anchor, Layer, LayerShellOptions},
    point, px, rgb,
};

use crate::{
    command_view::{CommandView, CommandViewGlobal},
    hyprland::{HyprlandEvent, get_hypr_entity},
    workspace_view::WorkspaceView,
};

pub struct CommandSpaceGlobal(pub Entity<CommandSpace>);

impl Global for CommandSpaceGlobal {}

pub struct CommandSpace {
    pub window_handle: Option<WindowHandle<CommandView>>,
    pub pending_workspace: Option<i32>,
}

impl CommandSpace {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let hypr_entity = get_hypr_entity(cx);

        cx.subscribe(
            &hypr_entity,
            |this, _emitter, event: &HyprlandEvent, cx| match event {
                HyprlandEvent::LeaderToggle => {
                    if this.window_handle.is_some() {
                        this.close(cx);
                    } else {
                        match open_command_view(cx) {
                            Ok(window_handle) => {
                                this.window_handle = Some(window_handle);
                            }
                            Err(err) => {
                                tracing::error!("Failed to open command view window: {}", err);
                            }
                        }
                    }
                }
                HyprlandEvent::LayerClosed(ns) if ns == "command_space" => {
                    if let Some(id) = this.pending_workspace.take() {
                        WorkspaceView::switch_to_workspace(id);
                    }
                }
                _ => {}
            },
        )
        .detach();

        Self {
            window_handle: None,
            pending_workspace: None,
        }
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if let Some(window_handle) = self.window_handle.take() {
            if let Err(err) = window_handle.update(cx, |_view, window, _cx| {
                window.remove_window();
            }) {
                tracing::error!("Failed to close command space window: {}", err)
            }
        }
    }

    pub fn close_and_switch(&mut self, workspace: i32, cx: &mut Context<Self>) {
        self.pending_workspace = Some(workspace);
        self.close(cx);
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

    cx.open_window(window_options, |window, cx| {
        let command_view_entity = cx.new(|cx| CommandView::new(cx, window));

        cx.set_global(CommandViewGlobal(command_view_entity.clone()));

        command_view_entity
    })
}

pub fn get_command_space_global<T>(cx: &mut Context<T>) -> Entity<CommandSpace> {
    cx.global::<CommandSpaceGlobal>().0.clone()
}
