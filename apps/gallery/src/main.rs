mod background;
mod catalog_view;
mod components_showcase;
mod controls_panel;
mod gallery_view;
mod geometry_playground;
mod metrics;

use gpui::{App, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;
use liquid_glass_engine::GlassThemeMode;

use crate::gallery_view::{GalleryTab, GalleryView};

fn parse_arg_f32(args: &[String], flag: &str, default: f32) -> f32 {
    args.windows(2)
        .find(|w| w[0] == flag)
        .and_then(|w| w[1].parse::<f32>().ok())
        .unwrap_or(default)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start_dark = args.iter().any(|a| a == "--dark");
    let start_popover = args.iter().any(|a| a == "--popover");
    let log_metrics = args.iter().any(|a| a == "--log-metrics");
    let win_w = parse_arg_f32(&args, "--width", 1360.0);
    let win_h = parse_arg_f32(&args, "--height", 840.0);
    let start_tab = args
        .windows(2)
        .find(|w| w[0] == "--tab")
        .map(|w| match w[1].as_str() {
            "geometry" => GalleryTab::GeometryPlayground,
            "components" => GalleryTab::ComponentsShowcase,
            "catalog-structural" => GalleryTab::CatalogStructural,
            "catalog-glass" => GalleryTab::CatalogGlass,
            "catalog-inputs" => GalleryTab::CatalogInputs,
            _ => GalleryTab::LiquidGlass,
        })
        .unwrap_or(GalleryTab::LiquidGlass);
    #[cfg(feature = "capture")]
    let dump_png = args
        .windows(2)
        .find(|w| w[0] == "--dump-png")
        .map(|w| std::path::PathBuf::from(&w[1]));

    application().run(move |cx: &mut App| {
        liquid_glass_ui::bind_text_input_keys(cx);
        let bounds = Bounds::centered(None, size(px(win_w), px(win_h)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx| {
                    let mut view = GalleryView::new(cx);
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
                        if dump_png.is_some() {
                            view.capture_mode = true;
                            view.animate_bg = false;
                            view.morph_auto_orbit = false;
                        }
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
