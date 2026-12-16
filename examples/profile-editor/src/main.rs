use gpui_glass::prelude::*;

#[derive(Clone, Copy)]
struct AccentPreset {
    name: &'static str,
    color: fn() -> Hsla,
}

const ACCENTS: [AccentPreset; 4] = [
    AccentPreset {
        name: "ブルー",
        color: || hsla(0.59, 0.88, 0.48, 1.0),
    },
    AccentPreset {
        name: "インディゴ",
        color: || hsla(0.68, 0.78, 0.56, 1.0),
    },
    AccentPreset {
        name: "エメラルド",
        color: || hsla(0.42, 0.72, 0.40, 1.0),
    },
    AccentPreset {
        name: "コーラル",
        color: || hsla(0.98, 0.80, 0.56, 1.0),
    },
];

struct ProfileEditorView {
    mode: ThemeMode,
    accent_idx: usize,
    card_radius: f32,
    avatar_shape: AvatarShape,
    is_public: bool,
    show_email: bool,
    saved_banner: Option<SharedString>,
    dirty: bool,
    scroll_handle: ScrollHandle,
    name_input: Entity<TextInputState>,
    kana_input: Entity<TextInputState>,
    company_input: Entity<TextInputState>,
    role_input: Entity<TextInputState>,
    email_input: Entity<TextInputState>,
    bio_input: Entity<TextInputState>,
    frame_count: u64,
    #[cfg(feature = "capture")]
    dump_png: Option<std::path::PathBuf>,
}

impl ProfileEditorView {
    fn new(cx: &mut Context<Self>) -> Self {
        let entity = cx.entity();
        let mark_dirty = |ent: Entity<Self>| {
            move |_: &str, _w: &mut Window, cx: &mut App| {
                ent.update(cx, |view, cx| {
                    view.dirty = true;
                    view.saved_banner = None;
                    cx.notify();
                });
            }
        };

        let name_input = cx.new(|cx| {
            TextInputState::with_value(cx, "山田 太郎").on_change(mark_dirty(entity.clone()))
        });
        let kana_input = cx.new(|cx| {
            TextInputState::with_value(cx, "やまだ たろう").on_change(mark_dirty(entity.clone()))
        });
        let company_input = cx.new(|cx| {
            TextInputState::with_value(cx, "株式会社メイシデザイン")
                .on_change(mark_dirty(entity.clone()))
        });
        let role_input = cx.new(|cx| {
            TextInputState::with_value(cx, "プロダクトデザイナー")
                .on_change(mark_dirty(entity.clone()))
        });
        let email_input = cx.new(|cx| {
            TextInputState::with_value(cx, "taro.yamada@meishi.example.jp")
                .on_change(mark_dirty(entity.clone()))
        });
        let bio_input = cx.new(|cx| {
            TextInputState::with_value(
                cx,
                "Rust と GPUI でネイティブ UI を設計しています。\n連続角丸と同心レイアウトが専門です。",
            )
            .multiline(true)
            .on_change(mark_dirty(entity))
        });

        Self {
            mode: ThemeMode::Light,
            accent_idx: 0,
            card_radius: 22.0,
            avatar_shape: AvatarShape::Squircle,
            is_public: true,
            show_email: false,
            saved_banner: None,
            dirty: false,
            scroll_handle: ScrollHandle::new(),
            name_input,
            kana_input,
            company_input,
            role_input,
            email_input,
            bio_input,
            frame_count: 0,
            #[cfg(feature = "capture")]
            dump_png: None,
        }
    }

    fn palette(&self) -> SurfacePalette {
        SurfacePalette::for_mode(self.mode).with_accent((ACCENTS[self.accent_idx].color)())
    }

    fn initials(&self, cx: &App) -> SharedString {
        let name = self.name_input.read(cx).value().trim();
        let chars: Vec<char> = name.chars().filter(|c| !c.is_whitespace()).take(2).collect();
        if chars.is_empty() {
            "名".into()
        } else {
            chars.into_iter().collect::<String>().into()
        }
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let name = self.name_input.read(cx).value().to_string();
        self.dirty = false;
        self.saved_banner = Some(format!("「{name}」のプロフィールをローカル状態に反映しました").into());
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.name_input.update(cx, |s, cx| s.set_value("山田 太郎", cx));
        self.kana_input
            .update(cx, |s, cx| s.set_value("やまだ たろう", cx));
        self.company_input
            .update(cx, |s, cx| s.set_value("株式会社メイシデザイン", cx));
        self.role_input
            .update(cx, |s, cx| s.set_value("プロダクトデザイナー", cx));
        self.email_input
            .update(cx, |s, cx| s.set_value("taro.yamada@meishi.example.jp", cx));
        self.bio_input.update(cx, |s, cx| {
            s.set_value(
                "Rust と GPUI でネイティブ UI を設計しています。\n連続角丸と同心レイアウトが専門です。",
                cx,
            )
        });
        self.accent_idx = 0;
        self.card_radius = 22.0;
        self.avatar_shape = AvatarShape::Squircle;
        self.is_public = true;
        self.show_email = false;
        self.dirty = false;
        self.saved_banner = Some("初期値にリセットしました".into());
        cx.notify();
    }
}

impl Render for ProfileEditorView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.frame_count += 1;
        #[cfg(feature = "capture")]
        if let Some(path) = self.dump_png.as_ref().cloned() {
            if self.frame_count < 4 {
                window.request_animation_frame();
            } else {
                self.dump_png = None;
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

        let palette = self.palette();
        let entity = cx.entity();
        let bounds = window.viewport_size();

        let name = self.name_input.read(cx).value().to_owned();
        let kana = self.kana_input.read(cx).value().to_owned();
        let company = self.company_input.read(cx).value().to_owned();
        let role = self.role_input.read(cx).value().to_owned();
        let email = self.email_input.read(cx).value().to_owned();
        let bio = self.bio_input.read(cx).value().to_owned();
        let initials = self.initials(cx);

        let status_subtitle: SharedString = if let Some(msg) = &self.saved_banner {
            msg.clone()
        } else if self.dirty {
            "未保存の変更があります".into()
        } else {
            format!(
                "Geometry-Only UI · ウィンドウ {:.0}×{:.0} px",
                f32::from(bounds.width),
                f32::from(bounds.height)
            )
            .into()
        };

        let e_mode = entity.clone();
        let e_save_top = entity.clone();
        let e_reset_top = entity.clone();

        let header = NavigationHeader::new("profile-nav", "プロフィール編集", palette)
            .subtitle(status_subtitle)
            .leading(
                CircularButton::new("nav-reset-btn", GlassIcon::Back, palette)
                    .size(SurfaceButtonSize::Small)
                    .variant(SurfaceButtonVariant::Secondary)
                    .on_click(move |_, _, cx| {
                        e_reset_top.update(cx, |v, cx| v.reset(cx));
                    }),
            )
            .trailing(
                CapsuleButton::new(
                    "nav-theme-btn",
                    if self.mode.is_dark() {
                        "ライト"
                    } else {
                        "ダーク"
                    },
                    palette,
                )
                .icon(if self.mode.is_dark() {
                    GlassIcon::Sun
                } else {
                    GlassIcon::Moon
                })
                .size(SurfaceButtonSize::Small)
                .variant(SurfaceButtonVariant::Tinted)
                .on_click(move |_, _, cx| {
                    e_mode.update(cx, |v, cx| {
                        v.mode = v.mode.toggled();
                        cx.notify();
                    });
                }),
            )
            .trailing(
                CapsuleButton::new("nav-save-btn", "保存", palette)
                    .icon(GlassIcon::Check)
                    .size(SurfaceButtonSize::Small)
                    .variant(SurfaceButtonVariant::Filled)
                    .on_click(move |_, _, cx| {
                        e_save_top.update(cx, |v, cx| v.save(cx));
                    }),
            );

        // 1. Live Meishi Card Preview using ContinuousCard + ConcentricContainer + Avatar
        let card_pad = 14.0_f32;
        let preview_card = ContinuousCard::new("meishi-preview-card", palette)
            .title("ライブ名刺プレビュー")
            .subtitle("入力内容・角丸・配色・アバター形状をリアルタイムに反映")
            .radius(self.card_radius)
            .padding(card_pad)
            .child(
                ConcentricContainer::new("preview-outer", self.card_radius, card_pad)
                    .background(palette.secondary_fill)
                    .child_with_concentric({
                        let is_public = self.is_public;
                        let show_email = self.show_email;
                        let avatar_shape = self.avatar_shape;
                        move |inner_ctx| {
                            div()
                                .w_full()
                                .p(px(14.0))
                                .bg(palette.grouped_surface_bg)
                                .concentric_corners(&inner_ctx)
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .w_full()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(12.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(14.0))
                                                .child(
                                                    Avatar::new("preview-av", initials, palette)
                                                        .size_px(56.0)
                                                        .shape(avatar_shape)
                                                        .ring(palette.accent)
                                                        .status(if is_public {
                                                            AvatarStatus::Online
                                                        } else {
                                                            AvatarStatus::Offline
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .gap(px(2.0))
                                                        .child(
                                                            div()
                                                                .text_size(px(11.0))
                                                                .text_color(palette.text_secondary)
                                                                .child(kana),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(18.0))
                                                                .font_weight(FontWeight::BOLD)
                                                                .text_color(palette.text_primary)
                                                                .child(if name.is_empty() {
                                                                    "氏名未入力".to_owned()
                                                                } else {
                                                                    name
                                                                }),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(12.5))
                                                                .text_color(palette.text_secondary)
                                                                .child(format!("{company} · {role}")),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .px(px(10.0))
                                                .py(px(4.0))
                                                .rounded_full()
                                                .bg(palette.accent_tint)
                                                .text_size(px(11.5))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(palette.accent)
                                                .child(if is_public { "公開中" } else { "非公開" }),
                                        ),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(palette.text_secondary)
                                        .child(bio),
                                )
                                .children(show_email.then(|| {
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(palette.accent)
                                        .child(format!("連絡先: {email}"))
                                }))
                                .into_any_element()
                        }
                    }),
            );

        // 2. Basic Info Form using FormSection + IME-enabled TextInput
        let form_radius = 18.0_f32;
        let input_concentric = ConcentricContext::uniform(form_radius, CornerSmoothing::APPLE_CONTINUOUS)
            .inset(InsetEdges::all(8.0));

        let basic_form = FormSection::new("profile-basic-form", palette)
            .title("基本情報（日本語 IME 入力対応）")
            .helper_text("各入力欄は GPUI の EntityInputHandler により日本語かな漢字変換・選択・クリップボードに対応しています。")
            .radius(form_radius)
            .input_row(
                "row-name",
                "氏名",
                TextInput::new("ti-name", self.name_input.clone(), palette)
                    .placeholder("例: 山田 太郎")
                    .concentric(&input_concentric),
            )
            .input_row(
                "row-kana",
                "ふりがな",
                TextInput::new("ti-kana", self.kana_input.clone(), palette)
                    .placeholder("例: やまだ たろう")
                    .concentric(&input_concentric),
            )
            .input_row(
                "row-company",
                "会社・組織",
                TextInput::new("ti-company", self.company_input.clone(), palette)
                    .placeholder("会社名または所属")
                    .concentric(&input_concentric),
            )
            .input_row(
                "row-role",
                "役職・肩書",
                TextInput::new("ti-role", self.role_input.clone(), palette)
                    .placeholder("例: エンジニア")
                    .concentric(&input_concentric),
            )
            .input_row(
                "row-email",
                "メールアドレス",
                TextInput::new("ti-email", self.email_input.clone(), palette)
                    .placeholder("name@example.jp")
                    .concentric(&input_concentric),
            )
            .input_row(
                "row-bio",
                "自己紹介",
                TextInput::new("ti-bio", self.bio_input.clone(), palette)
                    .placeholder("複数行の自己紹介文を入力...")
                    .concentric(&input_concentric)
                    .min_height(88.0),
            );

        // 3. Appearance & Visibility Settings using SettingsSection + InsetGroupedList + SettingsRow
        let e_pub = entity.clone();
        let e_email_tog = entity.clone();
        let e_av_circle = entity.clone();
        let e_av_squircle = entity.clone();
        let e_rad_s = entity.clone();
        let e_rad_m = entity.clone();
        let e_rad_l = entity.clone();

        let mut accent_chips = div().flex().flex_row().flex_wrap().gap(px(6.0));
        for (idx, preset) in ACCENTS.iter().enumerate() {
            let e_acc = entity.clone();
            let active = self.accent_idx == idx;
            let col = (preset.color)();
            accent_chips = accent_chips.child(
                CapsuleButton::new(("acc-btn", idx), preset.name, palette)
                    .size(SurfaceButtonSize::Small)
                    .background(if active { col } else { palette.secondary_fill })
                    .text_color(if active {
                        palette.on_accent
                    } else {
                        palette.text_primary
                    })
                    .on_click(move |_, _, cx| {
                        e_acc.update(cx, |v, cx| {
                            v.accent_idx = idx;
                            cx.notify();
                        });
                    }),
            );
        }

        let settings_section = SettingsSection::new("profile-settings", palette)
            .header("公開・デザインカスタマイズ")
            .footer("ガラス効果を使用せず、Continuous Geometry の角丸・余白・配色のみで表現しています。")
            .radius(18.0)
            .divider_inset_left(56.0)
            .row(
                SettingsRow::new("sr-public", "名刺を公開する", palette)
                    .subtitle("共有 URL からのプロフィール閲覧を許可")
                    .icon(GlassIcon::User, palette.accent)
                    .toggle(self.is_public, move |on, _, cx| {
                        e_pub.update(cx, |v, cx| {
                            v.is_public = on;
                            v.dirty = true;
                            cx.notify();
                        });
                    }),
            )
            .row(
                SettingsRow::new("sr-email", "メールアドレスを表示", palette)
                    .subtitle("プレビューカードと名刺に連絡先を表示")
                    .icon(GlassIcon::Bell, palette.green)
                    .toggle(self.show_email, move |on, _, cx| {
                        e_email_tog.update(cx, |v, cx| {
                            v.show_email = on;
                            v.dirty = true;
                            cx.notify();
                        });
                    }),
            )
            .row(
                SettingsRow::new("sr-av-shape", "アバター形状", palette)
                    .icon(GlassIcon::Shapes, palette.purple)
                    .accessory(SettingsAccessory::Custom(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .child(
                                CapsuleButton::new("av-cir", "Circle", palette)
                                    .size(SurfaceButtonSize::Small)
                                    .variant(if self.avatar_shape == AvatarShape::Circle {
                                        SurfaceButtonVariant::Filled
                                    } else {
                                        SurfaceButtonVariant::Secondary
                                    })
                                    .on_click(move |_, _, cx| {
                                        e_av_circle.update(cx, |v, cx| {
                                            v.avatar_shape = AvatarShape::Circle;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                CapsuleButton::new("av-sq", "Squircle", palette)
                                    .size(SurfaceButtonSize::Small)
                                    .variant(if self.avatar_shape == AvatarShape::Squircle {
                                        SurfaceButtonVariant::Filled
                                    } else {
                                        SurfaceButtonVariant::Secondary
                                    })
                                    .on_click(move |_, _, cx| {
                                        e_av_squircle.update(cx, |v, cx| {
                                            v.avatar_shape = AvatarShape::Squircle;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .into_any_element(),
                    )),
            )
            .row(
                SettingsRow::new("sr-radius", "カード角丸半径", palette)
                    .icon(GlassIcon::Layers, palette.orange)
                    .accessory(SettingsAccessory::Custom(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(6.0))
                            .child(
                                CapsuleButton::new("rad-12", "12px", palette)
                                    .size(SurfaceButtonSize::Small)
                                    .variant(if (self.card_radius - 12.0).abs() < 0.5 {
                                        SurfaceButtonVariant::Filled
                                    } else {
                                        SurfaceButtonVariant::Secondary
                                    })
                                    .on_click(move |_, _, cx| {
                                        e_rad_s.update(cx, |v, cx| {
                                            v.card_radius = 12.0;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                CapsuleButton::new("rad-22", "22px", palette)
                                    .size(SurfaceButtonSize::Small)
                                    .variant(if (self.card_radius - 22.0).abs() < 0.5 {
                                        SurfaceButtonVariant::Filled
                                    } else {
                                        SurfaceButtonVariant::Secondary
                                    })
                                    .on_click(move |_, _, cx| {
                                        e_rad_m.update(cx, |v, cx| {
                                            v.card_radius = 22.0;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                CapsuleButton::new("rad-32", "32px", palette)
                                    .size(SurfaceButtonSize::Small)
                                    .variant(if (self.card_radius - 32.0).abs() < 0.5 {
                                        SurfaceButtonVariant::Filled
                                    } else {
                                        SurfaceButtonVariant::Secondary
                                    })
                                    .on_click(move |_, _, cx| {
                                        e_rad_l.update(cx, |v, cx| {
                                            v.card_radius = 32.0;
                                            cx.notify();
                                        });
                                    }),
                            )
                            .into_any_element(),
                    )),
            )
            .row(
                SettingsRow::new("sr-accent", "テーマ配色", palette)
                    .icon(GlassIcon::Palette, palette.accent)
                    .accessory(SettingsAccessory::Custom(accent_chips.into_any_element())),
            );

        // 4. Bottom Action Bar
        let e_reset_btm = entity.clone();
        let e_save_btm = entity;
        let actions_row = div()
            .w_full()
            .pt(px(4.0))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_end()
            .gap(px(10.0))
            .child(
                CapsuleButton::new("btn-reset-bottom", "初期値に戻す", palette)
                    .size(SurfaceButtonSize::Medium)
                    .variant(SurfaceButtonVariant::Secondary)
                    .on_click(move |_, _, cx| {
                        e_reset_btm.update(cx, |v, cx| v.reset(cx));
                    }),
            )
            .child(
                CapsuleButton::new("btn-save-bottom", "変更を保存する", palette)
                    .icon(GlassIcon::Check)
                    .size(SurfaceButtonSize::Medium)
                    .variant(SurfaceButtonVariant::Filled)
                    .on_click(move |_, _, cx| {
                        e_save_btm.update(cx, |v, cx| v.save(cx));
                    }),
            );

        let body = ScrollContainer::new("profile-scroll")
            .scroll_handle(self.scroll_handle.clone())
            .max_content_width(780.0)
            .padding(InsetEdges::xy(20.0, 18.0))
            .gap(16.0)
            .child(preview_card)
            .child(basic_form)
            .child(settings_section)
            .child(actions_row);

        div()
            .size_full()
            .bg(palette.grouped_canvas_bg)
            .font_family(default_cjk_font_family())
            .flex()
            .flex_col()
            .child(header)
            .child(body)
    }
}

fn parse_arg_f32(args: &[String], flag: &str, default: f32) -> f32 {
    args.windows(2)
        .find(|w| w[0] == flag)
        .and_then(|w| w[1].parse::<f32>().ok())
        .unwrap_or(default)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start_dark = args.iter().any(|a| a == "--dark");
    let win_w = parse_arg_f32(&args, "--width", 960.0);
    let win_h = parse_arg_f32(&args, "--height", 820.0);
    #[cfg(feature = "capture")]
    let dump_png = args
        .windows(2)
        .find(|w| w[0] == "--dump-png")
        .map(|w| std::path::PathBuf::from(&w[1]));

    gpui_glass::application().run(move |cx: &mut App| {
        gpui_glass::init(cx);
        let bounds = Bounds::centered(None, size(px(win_w), px(win_h)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            move |_, cx| {
                cx.new(|cx| {
                    let mut view = ProfileEditorView::new(cx);
                    if start_dark {
                        view.mode = ThemeMode::Dark;
                    }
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
