use gpui::{
    App, AppContext, WindowOptions,
    layer_shell::{Anchor, Layer, LayerShellOptions},
    px,
};
use gpui_platform::application;
use state::State;
use tracing_subscriber::EnvFilter;

mod bar;
mod state;

const BAR_HEIGHT: f32 = 32.0;

#[tokio::main]
async fn main() {
    // Make sure application is running on Linux with Wayland
    #[cfg(not(target_os = "linux"))]
    compile_error!("This application requires a Linux distro with Wayland.");

    // Initialize log tracing
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::builder().parse_lossy(format!(
            "error,gpui::window=off, {}",
            std::env::var("RUST_LOG").unwrap_or_default()
        )))
        .init();

    application().run(|cx: &mut App| {
        // Wayland outputs are not known when application initally runs
        cx.spawn(async move |cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(100))
                .await;
            cx.update(open_bar)
        })
        .detach();
    });
}

fn open_bar(cx: &mut App) {
    // Width is defined here by grabbing the primary display off the context.
    // Then maps through those primary displays getting the width off the x and y bounds
    // Defaults to 1920.0 pixels
    // let width = cx
    //     .primary_display()
    //     .map(|d| d.bounds().size.width)
    //     .unwrap_or(px(1920.0));
    let width = px(2560.0);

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
        ..Default::default()
    };

    // Try opening the bar log errors if thrown
    if let Err(err) = cx.open_window(window_options, |_, cx| {
        let state = State::new();
        cx.new(|cx| bar::Bar::new(cx, state))
    }) {
        tracing::error!("failed to open bar window: {err}");
    }
}
