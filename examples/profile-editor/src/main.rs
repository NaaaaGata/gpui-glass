use gpui_glass::prelude::*;

struct ProfileEditorView {
    mode: ThemeMode,
    is_public: bool,
    show_email: bool,
    status_note: Option<SharedString>,
    dirty: bool,
    scroll_handle: ScrollHandle,
    name_input: Entity<TextInputState>,
    kana_input: Entity<TextInputState>,
    company_input: Entity<TextInputState>,
    role_input: Entity<TextInputState>,
    bio_input: Entity<TextInputState>,
    email_input: Entity<TextInputState>,
    website_input: Entity<TextInputState>,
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
                    view.status_note = None;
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
        let bio_input = cx.new(|cx| {
            TextInputState::with_value(
                cx,
                "名刺とプロフィールのネイティブ UI を設計しています。\n静かな情報階層と余白のリズムを大切にしています。",
            )
            .multiline(true)
            .on_change(mark_dirty(entity.clone()))
        });
        let email_input = cx.new(|cx| {
            TextInputState::with_value(cx, "taro.yamada@meishi.example.jp")
                .on_change(mark_dirty(entity.clone()))
        });
        let website_input = cx.new(|cx| {
            TextInputState::with_value(cx, "https://meishi.example.jp/taro")
                .on_change(mark_dirty(entity))
        });

        Self {
            mode: ThemeMode::Light,
            is_public: true,
            show_email: false,
            status_note: None,
            dirty: false,
            scroll_handle: ScrollHandle::new(),
            name_input,
            kana_input,
            company_input,
            role_input,
            bio_input,
            email_input,
            website_input,
            frame_count: 0,
            #[cfg(feature = "capture")]
            dump_png: None,
        }
    }

    fn palette(&self) -> SurfacePalette {
        SurfacePalette::for_mode(self.mode)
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
        self.dirty = false;
        self.status_note = Some("プロフィールを保存しました".into());
        cx.notify();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.name_input
            .update(cx, |s, cx| s.set_value("山田 太郎", cx));
        self.kana_input
            .update(cx, |s, cx| s.set_value("やまだ たろう", cx));
        self.company_input
            .update(cx, |s, cx| s.set_value("株式会社メイシデザイン", cx));
        self.role_input
            .update(cx, |s, cx| s.set_value("プロダクトデザイナー", cx));
        self.bio_input.update(cx, |s, cx| {
            s.set_value(
                "名刺とプロフィールのネイティブ UI を設計しています。\n静かな情報階層と余白のリズムを大切にしています。",
                cx,
            )
        });
        self.email_input
            .update(cx, |s, cx| s.set_value("taro.yamada@meishi.example.jp", cx));
        self.website_input
            .update(cx, |s, cx| s.set_value("https://meishi.example.jp/taro", cx));
        self.is_public = true;
        self.show_email = false;
        self.dirty = false;
        self.status_note = None;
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
        let is_mobile = f32::from(window.viewport_size().width) < 640.0;

        let name = self.name_input.read(cx).value().trim().to_owned();
        let company = self.company_input.read(cx).value().trim().to_owned();
        let role = self.role_input.read(cx).value().trim().to_owned();
        let initials = self.initials(cx);
        let subtitle_line = match (company.is_empty(), role.is_empty()) {
            (false, false) => format!("{company} · {role}"),
            (false, true) => company,
            (true, false) => role,
            (true, true) => "プロフィールを設定".to_owned(),
        };

        let header = if is_mobile {
            let e_cancel = entity.clone();
            let e_save = entity.clone();
            NavigationHeader::new("profile-nav", "プロフィール編集", palette)
                .centered_title(true)
                .padding(InsetEdges::xy(16.0, 11.0))
                .leading(
                    CapsuleButton::new("nav-cancel-btn", "キャンセル", palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(SurfaceButtonVariant::Plain)
                        .padding(InsetEdges::xy(4.0, 0.0))
                        .on_click(move |_, _, cx| {
                            e_cancel.update(cx, |v, cx| v.reset(cx));
                        }),
                )
                .trailing(
                    CapsuleButton::new("nav-save-btn", "保存", palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(SurfaceButtonVariant::Filled)
                        .on_click(move |_, _, cx| {
                            e_save.update(cx, |v, cx| v.save(cx));
                        }),
                )
        } else {
            let e_reset = entity.clone();
            let e_mode = entity.clone();
            let e_save = entity.clone();
            NavigationHeader::new("profile-nav", "プロフィール編集", palette)
                .height(48.0)
                .padding(InsetEdges::xy(24.0, 8.0))
                .leading(
                    CircularButton::new("nav-reset-btn", GlassIcon::Back, palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(SurfaceButtonVariant::Secondary)
                        .on_click(move |_, _, cx| {
                            e_reset.update(cx, |v, cx| v.reset(cx));
                        }),
                )
                .trailing(
                    CircularButton::new(
                        "nav-theme-btn",
                        if self.mode.is_dark() {
                            GlassIcon::Sun
                        } else {
                            GlassIcon::Moon
                        },
                        palette,
                    )
                    .size(SurfaceButtonSize::Small)
                    .variant(SurfaceButtonVariant::Secondary)
                    .on_click(move |_, _, cx| {
                        e_mode.update(cx, |v, cx| {
                            v.mode = v.mode.toggled();
                            cx.notify();
                        });
                    }),
                )
                .trailing(
                    CapsuleButton::new("nav-save-btn", "保存", palette)
                        .size(SurfaceButtonSize::Small)
                        .variant(SurfaceButtonVariant::Filled)
                        .on_click(move |_, _, cx| {
                            e_save.update(cx, |v, cx| v.save(cx));
                        }),
                )
        };

        let e_photo = entity.clone();
        let avatar_size = if is_mobile { 72.0 } else { 64.0 };
        let avatar_hero = div()
            .id("profile-avatar-hero")
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(if is_mobile { 6.0 } else { 5.0 }))
            .child(
                Avatar::new("profile-avatar", initials, palette)
                    .size_px(avatar_size)
                    .shape(AvatarShape::Circle),
            )
            .child(
                CapsuleButton::new("btn-change-photo", "写真を変更", palette)
                    .size(SurfaceButtonSize::Small)
                    .variant(SurfaceButtonVariant::Tinted)
                    .on_click(move |_, _, cx| {
                        e_photo.update(cx, |v, cx| {
                            v.status_note = Some("プロフィール写真を選択できます".into());
                            cx.notify();
                        });
                    }),
            )
            .child(
                div()
                    .pt(px(2.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_size(px(21.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(palette.text_primary)
                            .child(if name.is_empty() {
                                "氏名を入力".to_owned()
                            } else {
                                name
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .font_weight(FontWeight::NORMAL)
                            .text_color(palette.text_secondary)
                            .child(subtitle_line),
                    )
                    .children(self.status_note.clone().map(|note| {
                        div()
                            .pt(px(2.0))
                            .text_size(px(12.0))
                            .text_color(palette.accent)
                            .child(note)
                    })),
            );

        let form_layout = if is_mobile {
            FormLayout::Stacked
        } else {
            FormLayout::Horizontal
        };

        let basic_section = FormSection::new("profile-basic-form", palette)
            .title("基本情報")
            .layout(form_layout)
            .input_row(
                "row-name",
                "氏名",
                TextInput::new("ti-name", self.name_input.clone(), palette)
                    .placeholder("氏名を入力"),
            )
            .input_row(
                "row-kana",
                "ふりがな",
                TextInput::new("ti-kana", self.kana_input.clone(), palette)
                    .placeholder("ふりがなを入力"),
            )
            .input_row(
                "row-company",
                "会社・組織",
                TextInput::new("ti-company", self.company_input.clone(), palette)
                    .placeholder("所属を入力"),
            )
            .input_row(
                "row-role",
                "役職",
                TextInput::new("ti-role", self.role_input.clone(), palette)
                    .placeholder("役職を入力"),
            );

        let bio_section = FormSection::new("profile-bio-form", palette)
            .title("自己紹介")
            .full_width_row(
                "row-bio",
                TextInput::new("ti-bio", self.bio_input.clone(), palette)
                    .placeholder("自己紹介を入力")
                    .min_height(38.0),
            );

        let contact_section = FormSection::new("profile-contact-form", palette)
            .title("連絡先")
            .layout(form_layout)
            .input_row(
                "row-email",
                "メール",
                TextInput::new("ti-email", self.email_input.clone(), palette)
                    .placeholder("name@example.jp"),
            )
            .input_row(
                "row-website",
                "Web",
                TextInput::new("ti-website", self.website_input.clone(), palette)
                    .placeholder("https://"),
            );

        let e_pub = entity.clone();
        let e_email_tog = entity;
        let privacy_section = SettingsSection::new("profile-privacy", palette)
            .header("公開設定")
            .footer("公開設定を有効にすると、共有リンクから名刺を閲覧できます。")
            .row(
                SettingsRow::new("sr-public", "プロフィールを公開", palette).toggle(
                    self.is_public,
                    move |on, _, cx| {
                        e_pub.update(cx, |v, cx| {
                            v.is_public = on;
                            v.dirty = true;
                            cx.notify();
                        });
                    },
                ),
            )
            .row(
                SettingsRow::new("sr-email", "メールアドレスを表示", palette).toggle(
                    self.show_email,
                    move |on, _, cx| {
                        e_email_tog.update(cx, |v, cx| {
                            v.show_email = on;
                            v.dirty = true;
                            cx.notify();
                        });
                    },
                ),
            );

        let mut body = ScrollContainer::new("profile-scroll")
            .scroll_handle(self.scroll_handle.clone())
            .padding(if is_mobile {
                InsetEdges::new(14.0, 16.0, 24.0, 16.0)
            } else {
                InsetEdges::new(14.0, 24.0, 18.0, 24.0)
            })
            .gap(if is_mobile { 15.0 } else { 12.0 })
            .child(avatar_hero)
            .child(basic_section)
            .child(bio_section)
            .child(contact_section)
            .child(privacy_section);

        if !is_mobile {
            body = body.max_content_width(640.0);
        }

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
    let win_w = parse_arg_f32(&args, "--width", 1024.0);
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
