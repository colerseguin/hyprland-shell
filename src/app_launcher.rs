use freedesktop_desktop_entry::{DesktopEntry, Iter, default_paths, get_languages_from_env};
use gpui::{
    AnyView, AppContext, Context, Entity, EventEmitter, FocusHandle, Global, InteractiveElement,
    KeyDownEvent, ParentElement, Render, Styled, Window, div, prelude::FluentBuilder, rgb,
};
use hyprland::dispatch::{Dispatch, DispatchType};

use crate::command_view::{CommandKeyEvent, CommandView};

pub struct AppLauncher {
    selected: usize,
    apps: Vec<DesktopEntry>,
    locales: Vec<String>,
}

impl AppLauncher {
    pub fn new(cx: &mut Context<Self>, cmd_view: Entity<CommandView>) -> Self {
        let locales = get_languages_from_env();
        let apps: Vec<DesktopEntry> = Iter::new(default_paths())
            .entries(Some(&locales))
            .filter(|e| e.type_() == Some("Application") && !e.no_display() && !e.hidden())
            .collect();

        let _subscription = cx
            .subscribe(&cmd_view, |this, _emitter, event: &CommandKeyEvent, cx| {
                if let CommandKeyEvent::Character(c) = event {
                    match c.as_str() {
                        "j" => {
                            if this.apps.len() == 0 {
                                return;
                            }
                            if this.selected == this.apps.len() - 1 {
                                this.selected = 0;
                            } else {
                                this.selected += 1;
                            }
                            cx.notify();
                        }
                        "k" => {
                            if this.apps.len() == 0 {
                                return;
                            }
                            if this.selected == 0 {
                                this.selected = this.apps.len() - 1;
                                cx.notify();
                            } else {
                                this.selected -= 1;
                                cx.notify();
                            }
                        }
                        "enter" => {
                            this.launched_selected();
                        }
                        _ => {}
                    }
                }
            })
            .detach();

        Self {
            selected: 0,
            apps,
            locales,
        }
    }

    pub fn launched_selected(&self) {
        let Some(app) = self.apps.get(self.selected) else {
            return;
        };
        let Some(raw) = app.exec() else {
            tracing::error!("Application didn't have an exec command");
            return;
        };

        let cmd = AppLauncher::strip_code_fields(raw);
        let lua = format!("hl.dsp.exec_cmd(\"{}\")", AppLauncher::lua_escape(&cmd));

        if let Err(err) = Dispatch::call(DispatchType::Custom(&lua, "")) {
            tracing::error!("Failed to launch {cmd:?}: {err}");
        }
    }

    fn lua_escape(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for c in s.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '"' => out.push_str("\\\""),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                _ => out.push(c),
            }
        }
        out
    }

    fn strip_code_fields(raw: &str) -> String {
        let mut out = String::with_capacity(raw.len());
        let mut chars = raw.chars();

        while let Some(c) = chars.next() {
            if c != '%' {
                out.push(c);
                continue;
            }

            match chars.next() {
                Some('%') => out.push('%'),
                Some(_) => {}
                None => {}
            }
        }

        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }
}

impl Render for AppLauncher {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        div().flex().gap_y_2().flex_col().justify_center().children(
            self.apps.iter().enumerate().map(|(i, app)| {
                let name = app
                    .name(&self.locales)
                    .map(|n| n.into_owned())
                    .unwrap_or_else(|| app.appid.clone());

                div()
                    .px_2()
                    .when(i == self.selected, |d| d.bg(rgb(0x475258)))
                    .child(name)
            }),
        )
    }
}
