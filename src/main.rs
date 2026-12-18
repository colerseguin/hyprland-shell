use gpui::{App, AppContext};
use gpui_platform::application;
use tracing_subscriber::EnvFilter;

use crate::{
    assets::Assets,
    bar::open_bar,
    command_space::{CommandSpace, CommandSpaceGlobal},
    hyprland::{HyprEntity, HyprlandGlobal},
};

mod app_launcher;
mod assets;
mod bar;
mod command_space;
mod command_view;
mod hyprland;
mod state;
mod workspace_view;

fn main() {
    // Make sure application is running on Linux with Wayland
    #[cfg(not(target_os = "linux"))]
    compile_error!("This application requires a Linux distro with Wayland.");

    // Initialize log tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::builder().parse_lossy(format!(
            "error,gpui::window=off,{}",
            std::env::var("RUST_LOG").unwrap_or_default()
        )))
        .init();

    application()
        .with_assets(Assets::new())
        .run(|cx: &mut App| {
            // Set global hyprland event listener
            let hypr_emitter = cx.new(HyprEntity::new);
            cx.set_global(HyprlandGlobal(hypr_emitter));

            // Wayland outputs are not known when application initally runs
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(100))
                    .await;

                cx.update(open_bar);
                cx.update(|cx| {
                    let command_space = cx.new(CommandSpace::new);
                    cx.set_global(CommandSpaceGlobal(command_space));
                });
            })
            .detach();
        });
}
