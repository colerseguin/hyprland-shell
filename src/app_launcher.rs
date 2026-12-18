use freedesktop_desktop_entry::{DesktopEntry, Iter, default_paths, get_languages_from_env};
use gpui::{Context, Entity, ParentElement, Render, Styled, div, prelude::FluentBuilder, rgb};
use hyprland::dispatch::{Dispatch, DispatchType};

use crate::{
    command_space::get_command_space_global,
    command_view::{CommandKeyEvent, CommandView},
};

const VISIBLE_APPS: usize = 14;

enum LauncherFocus {
    List,
    Search,
}

pub struct AppLauncher {
    selected: usize,
    apps: Vec<DesktopEntry>,
    filtered_apps: Vec<DesktopEntry>,
    locales: Vec<String>,
    scroll_offset: usize,
    focus: LauncherFocus,
    search_val: String,
}

impl AppLauncher {
    pub fn new(cx: &mut Context<Self>, cmd_view: Entity<CommandView>) -> Self {
        let locales = get_languages_from_env();
        let apps: Vec<DesktopEntry> = Iter::new(default_paths())
            .entries(Some(&locales))
            .filter(|e| e.type_() == Some("Application") && !e.no_display() && !e.hidden())
            .collect();
        let filtered_apps = apps.clone();

        let _subscription = cx
            .subscribe(
                &cmd_view,
                |this, _emitter, event: &CommandKeyEvent, cx| match this.focus {
                    LauncherFocus::List => match event {
                        CommandKeyEvent::Character(c) => match c.as_str() {
                            "j" => {
                                this.select_next();
                                cx.notify();
                            }
                            "k" => {
                                this.select_prev();
                                cx.notify();
                            }
                            "/" => this.focus = LauncherFocus::Search,
                            _ => {}
                        },
                        CommandKeyEvent::Enter => {
                            if this.launched_selected() {
                                get_command_space_global(cx)
                                    .update(cx, |cmd_space, cx| cmd_space.close(cx));
                            }
                        }
                        _ => {}
                    },
                    LauncherFocus::Search => match event {
                        CommandKeyEvent::Character(c) => {
                            this.search_val.push_str(c);
                            this.filter_applications();
                            this.selected = 0;
                            this.scroll_offset = 0;
                            cx.notify();
                        }
                        CommandKeyEvent::Backspace => {
                            this.search_val.pop();
                            this.filter_applications();
                            this.selected = 0;
                            this.scroll_offset = 0;
                            cx.notify();
                        }
                        CommandKeyEvent::Space => {
                            this.search_val.push(' ');
                            this.filter_applications();
                            this.selected = 0;
                            this.scroll_offset = 0;
                            cx.notify();
                        }
                        CommandKeyEvent::Escape => {
                            this.focus = LauncherFocus::List;
                        }
                        _ => {}
                    },
                },
            )
            .detach();

        Self {
            selected: 0,
            apps,
            filtered_apps,
            locales,
            scroll_offset: 0,
            focus: LauncherFocus::List,
            search_val: "".to_string(),
        }
    }

    pub fn select_next(&mut self) {
        if self.filtered_apps.is_empty() {
            return;
        }
        self.selected = (self.selected + 1) % self.filtered_apps.len();
        self.ensure_selected_visible();
    }

    pub fn select_prev(&mut self) {
        if self.filtered_apps.is_empty() {
            return;
        }
        self.selected = self
            .selected
            .checked_sub(1)
            .unwrap_or(self.filtered_apps.len() - 1);
        self.ensure_selected_visible();
    }

    fn ensure_selected_visible(&mut self) {
        if self.selected < self.scroll_offset {
            self.scroll_offset = self.selected;
        } else if self.selected >= self.scroll_offset + VISIBLE_APPS {
            self.scroll_offset = self.selected + 1 - VISIBLE_APPS;
        }
    }

    pub fn filter_applications(&mut self) {
        self.filtered_apps = Vec::new();

        for app in &self.apps {
            let name = app
                .name(&self.locales)
                .map(|n| n.into_owned())
                .unwrap_or_else(|| app.appid.clone());

            if name
                .to_uppercase()
                .contains(&self.search_val.to_uppercase())
            {
                self.filtered_apps.push(app.clone());
            }
        }
    }

    pub fn launched_selected(&self) -> bool {
        let Some(app) = self.filtered_apps.get(self.selected) else {
            return false;
        };
        let Some(raw) = app.exec() else {
            tracing::error!("Application didn't have an exec command");
            return false;
        };

        let cmd = AppLauncher::strip_code_fields(raw);
        let lua = format!("hl.dsp.exec_cmd(\"{}\")", AppLauncher::lua_escape(&cmd));

        if let Err(err) = Dispatch::call(DispatchType::Custom(&lua, "")) {
            tracing::error!("Failed to launch {cmd:?}: {err}");
            return false;
        }

        true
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
        _window: &mut gpui::Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        div()
            .flex()
            .gap_y_2()
            .flex_col()
            .justify_center()
            .child(
                div()
                    .child(format!(" : {}", self.search_val))
                    .border_2()
                    .text_color(rgb(0xd3c6aa))
                    .border_color(rgb(0xd3c6aa)),
            )
            .children(
                self.filtered_apps
                    .iter()
                    .enumerate()
                    .skip(self.scroll_offset)
                    .take(VISIBLE_APPS)
                    .map(|(i, app)| {
                        let name = app
                            .name(&self.locales)
                            .map(|n| n.into_owned())
                            .unwrap_or_else(|| app.appid.clone());

                        div()
                            .text_color(rgb(0xd3c6aa))
                            .px_2()
                            .when(i == self.selected, |d| d.bg(rgb(0x475258)))
                            .child(name)
                    }),
            )
    }
}
