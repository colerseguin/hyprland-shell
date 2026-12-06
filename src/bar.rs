use super::state::State;
use gpui::{Context, Window, div, prelude::*, rgb};

pub struct Bar {
    center: &'static str,
}

impl Bar {
    pub fn new(cx: &mut Context<Self>, state: State) -> Self {
        Self { center: state.date }
    }
}

impl Render for Bar {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut Context<Self>,
    ) -> impl gpui::IntoElement {
        window.set_rem_size(16.0);

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(rgb(0x1e1e2e))
            .text_color(rgb(0xcdd6f4))
            .child(self.center)
    }
}
