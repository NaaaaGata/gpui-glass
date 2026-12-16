#[cfg(feature = "capture")]
use gpui::AppContext;
use gpui::{
    Bounds, Context, Corners, IntoElement, ParentElement, Render, SharedString, Styled, Window,
    canvas, div, point, px, size,
};
use liquid_glass_engine::{
    GlassMaterial, GlassMorphConfig, GlassMorphPartner, GlassPreset, GlassThemeMode, glass_surface,
    paint_glass_surface,
};
use liquid_glass_ui::{
    CapsuleButton, GlassButton, GlassButtonSize, GlassButtonVariant, GlassIcon, GlassIconButton,
    GlassTheme, Popover, PopoverItem, SegmentedControl, Slider, SurfaceButtonSize,
    SurfaceButtonVariant, TabBar, TabItem, Toggle, Toolbar, ToolbarAction,
};

use crate::background::{BackgroundPattern, render_animated_background};
use crate::components_showcase::{ComponentsShowcaseState, render_components_showcase};
use crate::controls_panel::render_controls_panel;
use crate::geometry_playground::{GeometryPlaygroundState, render_geometry_playground};
use crate::metrics::FrameMetrics;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GalleryTab {
    #[default]
    LiquidGlass,
    GeometryPlayground,
    ComponentsShowcase,
}

pub struct GalleryView {
    pub tab: GalleryTab,
    pub mode: GlassThemeMode,
    pub preset: GlassPreset,
    pub material: GlassMaterial,
    pub pattern: BackgroundPattern,
    pub animate_bg: bool,
    pub morph_auto_orbit: bool,
    pub morph_smoothness: f32,
    pub morph_separation: f32,
    pub phase: f32,
    pub metrics: FrameMetrics,
    pub log_metrics: bool,
    #[cfg(feature = "capture")]
    pub dump_png: Option<std::path::PathBuf>,
    // Geometry & Components tabs
    pub geometry: GeometryPlaygroundState,
    pub components_state: ComponentsShowcaseState,
    // Interactive showcase component state
    pub toggle_a: bool,
    pub toggle_b: bool,
    pub showcase_slider: f32,
    pub segment_idx: usize,
    pub tab_idx: usize,
    pub star_active: bool,
    pub layers_active: bool,
    pub popover_open: bool,
    pub popover_choice: usize,
    pub last_action: SharedString,
}

impl Default for GalleryView {
    fn default() -> Self {
        Self::new()
    }
}

impl GalleryView {
    pub fn new() -> Self {
        let mode = GlassThemeMode::Light;
        let preset = GlassPreset::Regular;
        Self {
            tab: GalleryTab::LiquidGlass,
            mode,
            preset,
            material: GlassMaterial::preset(preset, mode),
            pattern: BackgroundPattern::GridAndOrbs,
            animate_bg: true,
            morph_auto_orbit: true,
            morph_smoothness: 36.0,
            morph_separation: 64.0,
            phase: 0.4,
            metrics: FrameMetrics::new(),
            log_metrics: false,
            #[cfg(feature = "capture")]
            dump_png: None,
            geometry: GeometryPlaygroundState::default(),
            components_state: ComponentsShowcaseState::default(),
            toggle_a: true,
            toggle_b: false,
            showcase_slider: 0.62,
            segment_idx: 1,
            tab_idx: 0,
            star_active: true,
            layers_active: false,
            popover_open: false,
            popover_choice: 0,
            last_action: "Ready — drag sliders or toggle Popover".into(),
        }
    }

    pub fn set_mode(&mut self, mode: GlassThemeMode) {
        self.mode = mode;
        self.material = self.material.adapted_for_mode(mode, self.preset);
    }

    pub fn set_preset(&mut self, preset: GlassPreset) {
        self.preset = preset;
        self.material = GlassMaterial::preset(preset, self.mode);
    }

    pub fn reset_defaults(&mut self) {
        self.preset = GlassPreset::Regular;
        self.material = GlassMaterial::preset(self.preset, self.mode);
        self.morph_smoothness = 36.0;
        self.morph_separation = 64.0;
        self.morph_auto_orbit = true;
    }

    fn theme(&self) -> GlassTheme {
        GlassTheme::new(self.mode, self.material)
    }
}

fn section_title(title: &'static str, subtitle: &'static str, theme: GlassTheme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(1.0))
        .child(
            div()
                .text_size(px(13.5))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(theme.palette.text_primary)
                .child(title),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme.palette.text_secondary)
                .child(subtitle),
        )
}

impl Render for GalleryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let dt = self.metrics.record_frame();
        #[cfg(feature = "capture")]
        if self.metrics.frame_count() == 6 {
            if let Some(path) = self.dump_png.take() {
                let handle = window.window_handle();
                cx.spawn(async move |_, cx| {
                    let _ = cx.update_window(handle, |_, window, cx| {
                        match window.render_to_image() {
                            Ok(img) => {
                                if let Err(err) = img.save(&path) {
                                    eprintln!("FAILED saving screenshot {}: {err:#}", path.display());
                                } else {
                                    eprintln!("SAVED_PNG {}", path.display());
                                }
                            }
                            Err(err) => eprintln!("FAILED render_to_image: {err:#}"),
                        }
                        cx.quit();
                    });
                })
                .detach();
            }
        }
        if self.log_metrics && self.metrics.frame_count().is_multiple_of(30) {
            eprintln!(
                "METRIC frame={} fps={:.1} avg_ms={:.2} p95_ms={:.2}",
                self.metrics.frame_count(),
                self.metrics.fps(),
                self.metrics.avg_ms(),
                self.metrics.p95_ms()
            );
        }
        let capturing = {
            #[cfg(feature = "capture")]
            {
                self.dump_png.is_some()
            }
            #[cfg(not(feature = "capture"))]
            {
                false
            }
        };
        if (self.tab == GalleryTab::LiquidGlass && (self.animate_bg || self.morph_auto_orbit))
            || capturing
            || self.log_metrics
        {
            if self.animate_bg {
                self.phase += dt;
            }
            window.request_animation_frame();
        }

        let theme = self.theme();
        let surfaces = theme.surfaces();
        let entity = cx.entity();

        let e_tab_glass = entity.clone();
        let e_tab_geo = entity.clone();
        let e_tab_comp = entity.clone();
        let e_top_mode = entity.clone();

        let switcher_bar = div()
            .w_full()
            .h(px(44.0))
            .px(px(16.0))
            .bg(surfaces.nav_bar_bg)
            .border_b(px(1.0))
            .border_color(surfaces.divider)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        CapsuleButton::new("tab-btn-glass", "Liquid Glass", surfaces)
                            .icon(GlassIcon::Sparkle)
                            .size(SurfaceButtonSize::Small)
                            .variant(if self.tab == GalleryTab::LiquidGlass {
                                SurfaceButtonVariant::Filled
                            } else {
                                SurfaceButtonVariant::Secondary
                            })
                            .on_click(move |_, _, cx| {
                                e_tab_glass.update(cx, |s, cx| {
                                    s.tab = GalleryTab::LiquidGlass;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        CapsuleButton::new("tab-btn-geo", "Geometry Playground", surfaces)
                            .icon(GlassIcon::Shapes)
                            .size(SurfaceButtonSize::Small)
                            .variant(if self.tab == GalleryTab::GeometryPlayground {
                                SurfaceButtonVariant::Filled
                            } else {
                                SurfaceButtonVariant::Secondary
                            })
                            .on_click(move |_, _, cx| {
                                e_tab_geo.update(cx, |s, cx| {
                                    s.tab = GalleryTab::GeometryPlayground;
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        CapsuleButton::new("tab-btn-comp", "Components & Lists", surfaces)
                            .icon(GlassIcon::Layers)
                            .size(SurfaceButtonSize::Small)
                            .variant(if self.tab == GalleryTab::ComponentsShowcase {
                                SurfaceButtonVariant::Filled
                            } else {
                                SurfaceButtonVariant::Secondary
                            })
                            .on_click(move |_, _, cx| {
                                e_tab_comp.update(cx, |s, cx| {
                                    s.tab = GalleryTab::ComponentsShowcase;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .px(px(10.0))
                            .py(px(4.0))
                            .rounded_full()
                            .bg(surfaces.secondary_fill)
                            .text_size(px(11.0))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(surfaces.text_secondary)
                            .child(SharedString::from(format!(
                                "{:.1} FPS · {:.1}x DPI",
                                self.metrics.fps(),
                                window.scale_factor()
                            ))),
                    )
                    .child(
                        CapsuleButton::new(
                            "top-mode-toggle",
                            if self.mode.is_dark() { "Dark" } else { "Light" },
                            surfaces,
                        )
                        .icon(if self.mode.is_dark() {
                            GlassIcon::Moon
                        } else {
                            GlassIcon::Sun
                        })
                        .size(SurfaceButtonSize::Small)
                        .variant(SurfaceButtonVariant::Tinted)
                        .on_click(move |_, _, cx| {
                            e_top_mode.update(cx, |s, cx| {
                                s.set_mode(s.mode.toggled());
                                cx.notify();
                            });
                        }),
                    ),
            );

        if self.tab == GalleryTab::GeometryPlayground {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(switcher_bar)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .child(render_geometry_playground(self, entity, theme, window, cx)),
                );
        }

        if self.tab == GalleryTab::ComponentsShowcase {
            return div()
                .size_full()
                .flex()
                .flex_col()
                .child(switcher_bar)
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .child(render_components_showcase(self, entity, theme, window, cx)),
                );
        }

        let e_mode_btn = entity.clone();
        let e_play_btn = entity.clone();
        let e_morph_btn = entity.clone();

        // Top Metrics + Quick Controls HUD
        let top_hud = glass_surface("top-hud", theme.material.with_corner_radius(22.0), theme.mode)
            .w_full()
            .px(px(16.0))
            .py(px(10.0))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .text_size(px(16.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(theme.palette.text_primary)
                            .child("GPUI Liquid Glass Component Gallery"),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme.palette.text_secondary)
                            .child(self.last_action.clone()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .px(px(10.0))
                            .py(px(5.0))
                            .rounded(px(99.0))
                            .bg(theme.palette.divider)
                            .text_size(px(11.5))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.palette.text_primary)
                            .child(SharedString::from(format!(
                                "{:.1} FPS  •  {:.2} ms avg  (p95 {:.2} ms)  •  Metal",
                                self.metrics.fps(),
                                self.metrics.avg_ms(),
                                self.metrics.p95_ms(),
                            ))),
                    )
                    .child(
                        GlassIconButton::new(
                            "hud-motion",
                            if self.animate_bg {
                                GlassIcon::Pause
                            } else {
                                GlassIcon::Play
                            },
                            theme,
                        )
                        .size(GlassButtonSize::Small)
                        .active(self.animate_bg)
                        .on_click(move |_, _, cx| {
                            e_play_btn.update(cx, |s, cx| {
                                s.animate_bg = !s.animate_bg;
                                s.last_action = if s.animate_bg {
                                    "Background motion resumed".into()
                                } else {
                                    "Background motion paused".into()
                                };
                                cx.notify();
                            });
                        }),
                    )
                    .child(
                        GlassIconButton::new(
                            "hud-theme",
                            if self.mode.is_dark() {
                                GlassIcon::Sun
                            } else {
                                GlassIcon::Moon
                            },
                            theme,
                        )
                        .size(GlassButtonSize::Small)
                        .on_click(move |_, _, cx| {
                            e_mode_btn.update(cx, |s, cx| {
                                s.set_mode(s.mode.toggled());
                                s.last_action = if s.mode.is_dark() {
                                    "Switched to Dark Mode".into()
                                } else {
                                    "Switched to Light Mode".into()
                                };
                                cx.notify();
                            });
                        }),
                    ),
            );

        // 1. Live Morph & Fusion Playground (GPU smooth-min SDF)
        let morph_phase = self.phase;
        let morph_orbit = self.morph_auto_orbit;
        let morph_sep = self.morph_separation;
        let morph_k = self.morph_smoothness;
        let morph_mat = theme.material;

        let morph_stage = canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let cx_pt = bounds.origin.x + bounds.size.width * 0.5;
                let cy_pt = bounds.origin.y + bounds.size.height * 0.5;

                let sep = if morph_orbit {
                    58.0 + 48.0 * (morph_phase * 1.45).sin()
                } else {
                    morph_sep
                };

                let a_bounds = Bounds::new(
                    point(cx_pt - px(sep * 0.5 + 64.0), cy_pt - px(38.0)),
                    size(px(128.0), px(76.0)),
                );
                let b_bounds = Bounds::new(
                    point(cx_pt + px(sep * 0.5 - 38.0), cy_pt - px(32.0)),
                    size(px(82.0), px(64.0)),
                );

                let rad_a = Corners::all(px(morph_mat.corner_radius.min(38.0)));
                let rad_b = Corners::all(px(32.0));

                let morph_cfg = GlassMorphConfig::new(
                    GlassMorphPartner {
                        bounds: b_bounds,
                        corner_radii: rad_b,
                    },
                    morph_k,
                    1.0,
                );
                paint_glass_surface(
                    window,
                    a_bounds,
                    rad_a,
                    morph_mat,
                    Some(morph_cfg),
                    theme.mode,
                );
            },
        )
        .w_full()
        .h(px(110.0));

        let morph_section = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .child(section_title(
                        "Liquid Morph & Fusion (Smooth-Min GPU SDF)",
                        "Continuous refraction & rim across fused bridge",
                        theme,
                    ))
                    .child(
                        Toggle::new("morph-orbit-toggle", self.morph_auto_orbit, theme)
                            .label("Auto Orbit")
                            .on_change(move |on, _, cx| {
                                e_morph_btn.update(cx, |s, cx| {
                                    s.morph_auto_orbit = on;
                                    cx.notify();
                                });
                            }),
                    ),
            )
            .child(morph_stage);

        // 2. Buttons & Icon Buttons Section
        let e_btn1 = entity.clone();
        let e_btn2 = entity.clone();
        let e_btn3 = entity.clone();
        let e_btn4 = entity.clone();
        let e_ibtn1 = entity.clone();
        let e_ibtn2 = entity.clone();

        let buttons_section = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(section_title(
                "GlassButton & GlassIconButton",
                "Hover / Press optical response",
                theme,
            ))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        GlassButton::new("btn-regular", "Regular", theme)
                            .icon(GlassIcon::Sparkle)
                            .on_click(move |_, _, cx| {
                                e_btn1.update(cx, |s, cx| {
                                    s.last_action = "Clicked Regular GlassButton".into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        GlassButton::new("btn-prominent", "Prominent", theme)
                            .icon(GlassIcon::Check)
                            .variant(GlassButtonVariant::Prominent)
                            .on_click(move |_, _, cx| {
                                e_btn2.update(cx, |s, cx| {
                                    s.last_action = "Clicked Prominent GlassButton".into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        GlassButton::new("btn-clear", "Clear Lens", theme)
                            .icon(GlassIcon::Compass)
                            .variant(GlassButtonVariant::Clear)
                            .on_click(move |_, _, cx| {
                                e_btn3.update(cx, |s, cx| {
                                    s.last_action = "Clicked Clear Lens GlassButton".into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        GlassButton::new("btn-destructive", "Delete", theme)
                            .icon(GlassIcon::Close)
                            .variant(GlassButtonVariant::Destructive)
                            .size(GlassButtonSize::Small)
                            .on_click(move |_, _, cx| {
                                e_btn4.update(cx, |s, cx| {
                                    s.last_action = "Clicked Destructive GlassButton".into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        GlassButton::new("btn-disabled", "Disabled", theme)
                            .disabled(true)
                            .size(GlassButtonSize::Small),
                    )
                    .child(
                        GlassIconButton::new("ibtn-star", GlassIcon::Star, theme)
                            .active(self.star_active)
                            .on_click(move |_, _, cx| {
                                e_ibtn1.update(cx, |s, cx| {
                                    s.star_active = !s.star_active;
                                    s.last_action = format!("Star active: {}", s.star_active).into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(
                        GlassIconButton::new("ibtn-layers", GlassIcon::Layers, theme)
                            .squircle(true)
                            .active(self.layers_active)
                            .on_click(move |_, _, cx| {
                                e_ibtn2.update(cx, |s, cx| {
                                    s.layers_active = !s.layers_active;
                                    s.last_action =
                                        format!("Squircle layers active: {}", s.layers_active).into();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(GlassIconButton::new("ibtn-search", GlassIcon::Search, theme))
                    .child(GlassIconButton::new("ibtn-share", GlassIcon::Share, theme)),
            );

        // 3. Toggle & Slider Section
        let e_tog_a = entity.clone();
        let e_tog_b = entity.clone();
        let e_slider = entity.clone();

        let controls_row = div()
            .w_full()
            .flex()
            .flex_row()
            .gap(px(16.0))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(section_title("Toggle", "Spring-stretching glass thumb", theme))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(18.0))
                            .child(
                                Toggle::new("showcase-tog-a", self.toggle_a, theme)
                                    .label(if self.toggle_a { "Enabled" } else { "Off" })
                                    .on_change(move |on, _, cx| {
                                        e_tog_a.update(cx, |s, cx| {
                                            s.toggle_a = on;
                                            s.last_action = format!("Toggle A -> {on}").into();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Toggle::new("showcase-tog-b", self.toggle_b, theme)
                                    .label("Chromatic")
                                    .on_change(move |on, _, cx| {
                                        e_tog_b.update(cx, |s, cx| {
                                            s.toggle_b = on;
                                            s.last_action = format!("Toggle B -> {on}").into();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(section_title("Slider", "Drag refracting lens thumb", theme))
                    .child(
                        Slider::new("showcase-slider", self.showcase_slider, 0.0, 1.0, theme)
                            .label("Lens Exposure")
                            .value_text(SharedString::from(format!(
                                "{:.0}%",
                                self.showcase_slider * 100.0
                            )))
                            .on_change(move |v, _, cx| {
                                e_slider.update(cx, |s, cx| {
                                    s.showcase_slider = v;
                                    cx.notify();
                                });
                            }),
                    ),
            );

        // 4. SegmentedControl & Toolbar (+ Popover anchor)
        let e_seg = entity.clone();
        let e_pop_toggle = entity.clone();
        let e_tb_plus = entity.clone();
        let e_tb_palette = entity.clone();

        let seg_and_toolbar = div()
            .w_full()
            .flex()
            .flex_row()
            .items_end()
            .gap(px(16.0))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(section_title(
                        "SegmentedControl",
                        "Gliding active glass pill",
                        theme,
                    ))
                    .child(
                        SegmentedControl::new(
                            "showcase-seg",
                            vec!["Day".into(), "Week".into(), "Month".into(), "Year".into()],
                            self.segment_idx,
                            theme,
                        )
                        .on_change(move |idx, _, cx| {
                            e_seg.update(cx, |s, cx| {
                                s.segment_idx = idx;
                                s.last_action = format!("Selected segment #{idx}").into();
                                cx.notify();
                            });
                        }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(section_title(
                        "Toolbar & Popover",
                        "Grouped glass actions",
                        theme,
                    ))
                    .child(
                        Toolbar::new("showcase-toolbar", theme)
                            .leading(vec![
                                ToolbarAction::icon("tb-plus", GlassIcon::Plus).on_click(
                                    move |_, _, cx| {
                                        e_tb_plus.update(cx, |s, cx| {
                                            s.last_action = "Toolbar: Add action".into();
                                            cx.notify();
                                        });
                                    },
                                ),
                                ToolbarAction::icon("tb-palette", GlassIcon::Palette).on_click(
                                    move |_, _, cx| {
                                        e_tb_palette.update(cx, |s, cx| {
                                            s.set_preset(match s.preset {
                                                GlassPreset::Regular => GlassPreset::Clear,
                                                GlassPreset::Clear => GlassPreset::Frosted,
                                                GlassPreset::Frosted => GlassPreset::Prominent,
                                                GlassPreset::Prominent => GlassPreset::Regular,
                                            });
                                            s.last_action = format!(
                                                "Toolbar cycled preset -> {:?}",
                                                s.preset
                                            )
                                            .into();
                                            cx.notify();
                                        });
                                    },
                                ),
                            ])
                            .trailing(vec![
                                ToolbarAction::labeled(
                                    "tb-popover",
                                    GlassIcon::Sliders,
                                    if self.popover_open {
                                        "Hide Popover"
                                    } else {
                                        "Open Popover"
                                    },
                                )
                                .prominent(self.popover_open)
                                .on_click(move |_, _, cx| {
                                    e_pop_toggle.update(cx, |s, cx| {
                                        s.popover_open = !s.popover_open;
                                        s.last_action = if s.popover_open {
                                            "Opened multi-layer Liquid Glass Popover".into()
                                        } else {
                                            "Closed Popover".into()
                                        };
                                        cx.notify();
                                    });
                                }),
                            ]),
                    ),
            );

        // 5. TabBar Section
        let e_tab = entity.clone();
        let tab_section = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(section_title(
                "TabBar",
                "Floating glass capsule with animated lens & badges",
                theme,
            ))
            .child(
                TabBar::new(
                    "showcase-tabbar",
                    vec![
                        TabItem::new("Home", GlassIcon::Home),
                        TabItem::new("Explore", GlassIcon::Compass).badge("3"),
                        TabItem::new("Optics", GlassIcon::Sparkle),
                        TabItem::new("Info", GlassIcon::Info),
                    ],
                    self.tab_idx,
                    theme,
                )
                .on_select(move |idx, _, cx| {
                    e_tab.update(cx, |s, cx| {
                        s.tab_idx = idx;
                        s.last_action = format!("Switched TabBar -> tab #{idx}").into();
                        cx.notify();
                    });
                }),
            );

        // Showcase column
        let showcase_col = div()
            .relative()
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(12.0))
            .child(top_hud)
            .child(morph_section)
            .child(buttons_section)
            .child(controls_row)
            .child(seg_and_toolbar)
            .child(tab_section);

        let mut main_area = div()
            .relative()
            .size_full()
            .p(px(18.0))
            .flex()
            .flex_row()
            .gap(px(18.0))
            .child(showcase_col)
            .child(render_controls_panel(self, entity.clone(), theme, window, cx));

        // Elevated multi-layer Popover layered directly over other Liquid Glass components
        if self.popover_open {
            let e_pop_close = entity.clone();
            let e_p0 = entity.clone();
            let e_p1 = entity.clone();
            let e_p2 = entity.clone();
            let e_p3 = entity.clone();

            let popover = Popover::new("gallery-popover", "Glass Surface Inspector", theme)
                .subtitle("Layered over live glass & animated grid")
                .items(vec![
                    PopoverItem::new("pop-opt-0", "Regular Optical Lens", GlassIcon::Sparkle)
                        .selected(self.popover_choice == 0)
                        .on_click(move |_, _, cx| {
                            e_p0.update(cx, |s, cx| {
                                s.popover_choice = 0;
                                s.set_preset(GlassPreset::Regular);
                                cx.notify();
                            });
                        }),
                    PopoverItem::new("pop-opt-1", "Crystal Clear Refraction", GlassIcon::Compass)
                        .selected(self.popover_choice == 1)
                        .on_click(move |_, _, cx| {
                            e_p1.update(cx, |s, cx| {
                                s.popover_choice = 1;
                                s.set_preset(GlassPreset::Clear);
                                cx.notify();
                            });
                        }),
                    PopoverItem::new("pop-opt-2", "Deep Frosted Material", GlassIcon::Layers)
                        .selected(self.popover_choice == 2)
                        .on_click(move |_, _, cx| {
                            e_p2.update(cx, |s, cx| {
                                s.popover_choice = 2;
                                s.set_preset(GlassPreset::Frosted);
                                cx.notify();
                            });
                        }),
                    PopoverItem::new("pop-opt-3", "Reset Parameters", GlassIcon::Close)
                        .destructive(true)
                        .on_click(move |_, _, cx| {
                            e_p3.update(cx, |s, cx| {
                                s.reset_defaults();
                                s.popover_open = false;
                                cx.notify();
                            });
                        }),
                ])
                .extra_content(
                    div()
                        .text_size(px(11.0))
                        .text_color(theme.palette.text_secondary)
                        .child("Notice how this Popover refracts both the Toolbar underneath and the moving grid behind it."),
                )
                .on_close(move |_, cx| {
                    e_pop_close.update(cx, |s, cx| {
                        s.popover_open = false;
                        cx.notify();
                    });
                });

            main_area = main_area.child(
                div()
                    .absolute()
                    .right(px(372.0))
                    .bottom(px(188.0))
                    .child(popover),
            );
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .child(switcher_bar)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .overflow_hidden()
                    .child(render_animated_background(self.phase, self.pattern, self.mode))
                    .child(main_area),
            )
    }
}
