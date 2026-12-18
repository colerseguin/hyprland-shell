use gpui::{
    AnyView, AppContext, Context, Entity, EventEmitter, FocusHandle, Global, InteractiveElement,
    KeyDownEvent, ParentElement, Render, Styled, Window, div, rgb,
};

use crate::{app_launcher::AppLauncher, workspace_view::WorkspaceView};

pub struct CommandMenu {
    options: Vec<(&'static str, &'static str)>,
}

impl CommandMenu {
    pub fn new(cx: &mut Context<Self>, command_view: &Entity<CommandView>) -> Self {
        let options = vec![("w", "workspaces"), ("a", "applications"), ("q", "quit")];
        let _subscription = cx
            .subscribe(
                command_view,
                |_this, emitter, event: &CommandKeyEvent, cx| {
                    if let CommandKeyEvent::Character(c) = event {
                        match c.as_str() {
                            "w" => emitter.update(cx, |view, cx| {
                                let cmd_entity = cx.entity();
                                let workspace_entity =
                                    cx.new(|cx| WorkspaceView::new(cx, cmd_entity));
                                view.view_entity = workspace_entity.into();
                                cx.notify();
                            }),
                            "a" => emitter.update(cx, |view, cx| {
                                let cmd_entity = cx.entity();
                                let launcher = cx.new(|cx| AppLauncher::new(cx, cmd_entity));
                                view.view_entity = launcher.into();
                                cx.notify();
                            }),
                            _ => {}
                        }
                    }
                },
            )
            .detach();

        Self { options }
    }
}

impl Render for CommandMenu {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        div()
            .flex()
            .gap_y_2()
            .flex_col()
            .justify_center()
            .items_center()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_y_2()
                    .children(self.options.iter().map(|(key, label)| {
                        div()
                            .flex()
                            .text_color(rgb(0xd3c6aa))
                            .flex_row()
                            .child(div().w_8().child(*key))
                            .child(div().child(*label))
                    })),
            )
    }
}

pub enum CommandKeyEvent {
    Character(String),
    Exit,
    Backspace,
    Enter,
    Escape,
    Space,
}

pub struct CommandView {
    view_entity: AnyView,
    focus_handle: FocusHandle,
}

impl EventEmitter<CommandKeyEvent> for CommandView {}

pub struct CommandViewGlobal(pub Entity<CommandView>);

impl Global for CommandViewGlobal {}

impl CommandView {
    pub fn new(cx: &mut Context<Self>, window: &mut Window) -> Self {
        let this = cx.entity();
        let command_menu = cx.new(|cx| CommandMenu::new(cx, &this));
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);

        Self {
            view_entity: command_menu.into(),
            focus_handle,
        }
    }

    pub fn map_key_event(key_event: &KeyDownEvent) -> CommandKeyEvent {
        let modifiers = key_event.keystroke.modifiers;
        let key = key_event.keystroke.key.clone();

        println!("{}", &key);

        let event = if key.len() > 1 {
            match key.as_str() {
                "backspace" => CommandKeyEvent::Backspace,
                "enter" => CommandKeyEvent::Enter,
                "escape" => CommandKeyEvent::Escape,
                "space" => CommandKeyEvent::Space,
                _ => CommandKeyEvent::Character(key),
            }
        } else {
            if modifiers.shift {
                CommandKeyEvent::Character(key.to_uppercase())
            } else {
                CommandKeyEvent::Character(key)
            }
        };

        event
    }
}

impl Render for CommandView {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|_this, event: &KeyDownEvent, _window, cx| {
                let event = CommandView::map_key_event(event);

                cx.emit(event);
            }))
            .bg(rgb(0x2d353b))
            .child(self.view_entity.clone())
    }
}
