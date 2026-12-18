use gpui::{Context, Entity, ParentElement, Render, Styled, div, prelude::FluentBuilder, rgb};
use hyprland::{
    data::{Client, Clients, Workspace, Workspaces},
    dispatch::Dispatch,
    shared::{HyprData, HyprDataActive, HyprDataVec},
};

use crate::{
    command_space::get_command_space_global,
    command_view::{CommandKeyEvent, CommandView},
};

pub struct WorkspaceView {
    workspaces: Workspaces,
    selected_workspace: usize,
    clients: Vec<Client>,
}

impl WorkspaceView {
    pub fn new(cx: &mut Context<Self>, cmd_view: Entity<CommandView>) -> Self {
        let workspaces = Workspaces::get().unwrap();

        let active_workspace = Workspace::get_active().unwrap();
        let all_clients = Clients::get().unwrap();
        let mut clients: Vec<Client> = Vec::new();

        for client in all_clients {
            if &client.workspace.id == &active_workspace.id {
                clients.push(client);
            }
        }

        let _subscription = cx
            .subscribe(
                &cmd_view,
                |this, _emitter, event: &CommandKeyEvent, cx| match event {
                    CommandKeyEvent::Character(c) => {
                        if let Some(ws) = this.workspaces.iter().find(|w| w.id.to_string() == *c) {
                            let id = ws.id;
                            let command_space = get_command_space_global(cx);
                            command_space
                                .update(cx, |cmd_space, cx| cmd_space.close_and_switch(id, cx));
                        }
                        match c.as_str() {
                            "h" => {
                                this.select_prev_workspace();
                                this.filter_workspace_clients();
                                cx.notify();
                            }
                            "l" => {
                                this.select_next_workspace();
                                this.filter_workspace_clients();
                                cx.notify();
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                },
            )
            .detach();

        Self {
            workspaces,
            selected_workspace: 0,
            clients,
        }
    }

    pub fn switch_to_workspace(num: i32) -> bool {
        let lua = format!("hl.dsp.focus({{ workspace = {} }})", num);

        if let Err(err) = Dispatch::call(hyprland::dispatch::DispatchType::Custom(&lua, "")) {
            tracing::error!("Failed to switch to workspace {}\n{}", num, err);
            return false;
        }

        true
    }

    pub fn select_next_workspace(&mut self) {
        let len = self.workspaces.iter().len();

        if self.selected_workspace == len - 1 {
            self.selected_workspace = 0;
        } else {
            self.selected_workspace += 1;
        }
    }

    pub fn select_prev_workspace(&mut self) {
        if self.selected_workspace == 0 {
            let len = self.workspaces.iter().len();

            self.selected_workspace = len - 1;
        } else {
            self.selected_workspace -= 1;
        }
    }

    pub fn filter_workspace_clients(&mut self) {
        let clients = Clients::get().unwrap();
        let workspaces = self.workspaces.clone().to_vec();
        let active = &workspaces[self.selected_workspace];

        self.clients = Vec::new();

        for client in clients {
            if active.id == client.workspace.id {
                self.clients.push(client);
            }
        }
    }
}

impl Render for WorkspaceView {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        _cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        div()
            .flex_col()
            .gap_y_2()
            .child(div().flex().w_full().justify_center().gap_x_2().children(
                self.workspaces.iter().enumerate().map(|(i, workspace)| {
                    div()
                        .border_2()
                        .text_color(rgb(0xd3c6aa))
                        .when(self.selected_workspace == i, |div| {
                            div.border_color(rgb(0xd3c6aa)).rounded_md()
                        })
                        .px_2()
                        .child(format!("{}", workspace.id))
                }),
            ))
            .child(
                div().children(
                    self.clients
                        .iter()
                        .enumerate()
                        .map(|(i, client)| div().child(client.title.clone())),
                ),
            )
    }
}
