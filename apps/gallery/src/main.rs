mod background;
mod components_showcase;
mod controls_panel;
mod gallery_view;
mod geometry_playground;
mod metrics;

use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use liquid_glass_engine::GlassThemeMode;

use crate::gallery_view::{GalleryTab, GalleryView};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start_dark = args.iter().any(|a| a == "--dark");
    let start_popover = args.iter().any(|a| a == "--popover");
    let log_metrics = args.iter().any(|a| a == "--log-metrics");
    let start_tab = args
        .windows(2)
        .find(|w| w[0] == "--tab")
        .map(|w| match w[1].as_str() {
            "geometry" => GalleryTab::GeometryPlayground,
            "components" => GalleryTab::ComponentsShowcase,
            _ => GalleryTab::LiquidGlass,
        })
        .unwrap_or(GalleryTab::LiquidGlass);
    #[cfg(feature = "capture")]
    let dump_png = args
        .windows(2)
        .find(|w| w[0] == "--dump-png")
        .map(|w| std::path::PathBuf::from(&w[1]));

    application().run(move |cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1320.0), px(860.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|_| {
                    let mut view = GalleryView::new();
                    view.tab = start_tab;
                    if start_dark {
                        view.set_mode(GlassThemeMode::Dark);
                    }
                    if start_popover {
                        view.popover_open = true;
                    }
                    view.log_metrics = log_metrics;
                    #[cfg(feature = "capture")]
                    {
                        view.dump_png = dump_png.clone();
                    }
                    view
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
