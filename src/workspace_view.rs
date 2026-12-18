use gpui::{Context, Entity, ParentElement, Render, Styled, div, prelude::FluentBuilder, rgb};
use hyprland::{
    data::{Client, Clients, Workspace, Workspaces},
    dispatch::Dispatch,
    shared::{HyprData, HyprDataActive, HyprDataActiveOptional, HyprDataVec},
};

use crate::{
    command_space::get_command_space_global,
    command_view::{CommandKeyEvent, CommandView},
};

pub struct WorkspaceView {
    workspaces: Workspaces,
    selected_workspace: usize,
    clients: Vec<Client>,
    selected_client: usize,
    selected_clients: Vec<Client>,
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

        let selected_clients = Vec::<Client>::new();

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
                            "j" => {
                                this.select_next_client();
                                cx.notify();
                            }
                            "k" => {
                                this.select_prev_client();
                                cx.notify();
                            }
                            _ => {}
                        }
                    }
                    CommandKeyEvent::Enter => {
                        let workspace_id = Workspace::get_active().unwrap().id;

                        for client in &this.selected_clients {
                            this.move_selected_to_workspace(client.pid, workspace_id);
                        }

                        let cmd_space_entity = get_command_space_global(cx);
                        cmd_space_entity.update(cx, |cmd_space, cx| cmd_space.close(cx));
                    }
                    CommandKeyEvent::Space => {
                        let active = &this.clients[this.selected_client];
                        let client = this.selected_clients.iter().find(|c| c.pid == active.pid);

                        if client.is_some() {
                            this.remove_selected_client();
                        } else {
                            this.add_selected_client();
                        }
                        cx.notify();
                    }
                    _ => {}
                },
            )
            .detach();

        Self {
            workspaces,
            selected_workspace: 0,
            clients,
            selected_client: 0,
            selected_clients,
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

    pub fn select_next_client(&mut self) {
        let len = self.clients.len();

        if len == 0 {
            return;
        }

        if self.selected_client == len - 1 {
            self.selected_client = 0;
        } else {
            self.selected_client += 1;
        }
    }

    pub fn select_prev_client(&mut self) {
        let len = self.clients.len();

        if len == 0 {
            return;
        }

        if self.selected_client == 0 {
            self.selected_client = len - 1;
        } else {
            self.selected_client -= 1;
        }
    }

    pub fn add_selected_client(&mut self) {
        let client = self.clients[self.selected_client].clone();

        self.selected_clients.push(client);
    }

    pub fn remove_selected_client(&mut self) {
        let original = self.selected_clients.clone();
        let selected_client = &self.clients[self.selected_client];
        self.selected_clients = original
            .into_iter()
            .filter(|c| c.pid != selected_client.pid)
            .collect();
    }

    pub fn move_selected_to_workspace(&self, client_pid: i32, workspace_id: i32) {
        let lua = format!(
            "hl.dsp.window.move({{ workspace = {}, window = \"pid:\" .. {} }})",
            workspace_id, client_pid
        );

        if let Err(err) = Dispatch::call(hyprland::dispatch::DispatchType::Custom(&lua, "")) {
            tracing::error!(
                "Failed to move client wiht pid: {} to workspace {}\n{}",
                client_pid,
                workspace_id,
                err
            );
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
                div().children(self.clients.iter().enumerate().map(|(i, client)| {
                    let is_selected = self
                        .selected_clients
                        .iter()
                        .find(|c| c.pid == client.pid)
                        .is_some();
                    let title = match is_selected {
                        true => format!("[x] {}", client.title.clone()),
                        false => format!("[ ] {}", client.title.clone()),
                    };

                    div()
                        .text_color(rgb(0xd3c6aa))
                        .when(self.selected_client == i, |div| div.bg(rgb(0x475258)))
                        .child(title)
                })),
            )
    }
}
