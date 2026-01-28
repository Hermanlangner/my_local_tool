mod config;
mod git;
mod models;
mod views;
mod components;

use config::AppSettings;
use gpui::*;
use views::root_view::RootView;

fn main() {
    // Initialize logging
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    log::info!("Starting Git Repository Browser");

    // Run the application
    App::new().run(|cx: &mut AppContext| {
        // Load settings
        let settings = match AppSettings::load() {
            Ok(s) => {
                log::info!("Loaded settings successfully");
                s
            }
            Err(e) => {
                log::warn!("Failed to load settings, using defaults: {}", e);
                AppSettings::default()
            }
        };

        // Create window options with configured size
        let window_size = settings.window_size;
        let bounds = Bounds::centered(
            None,
            size(px(window_size[0] as f32), px(window_size[1] as f32)),
            cx,
        );

        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Git Repository Browser".into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            window_min_size: Some(size(px(800.0), px(600.0))),
            window_decorations: None,
            focus: true,
            show: true,
            kind: WindowKind::Normal,
            is_movable: true,
            display_id: None,
            window_background: WindowBackgroundAppearance::default(),
            app_id: Some("com.my_local_tool.my_local_tool".to_string()),
        };

        // Open the main window
        cx.open_window(window_options, |cx| {
            log::info!("Creating main window");

            // Create the root view
            cx.new_view(|cx| RootView::new(settings, cx))
        })
        .expect("Failed to open window");
    });
}
