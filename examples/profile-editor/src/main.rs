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
    #[cfg(feature = "capture")]
    capture_mode: bool,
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
            #[cfg(feature = "capture")]
            capture_mode: false,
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
        let env = resolve_ui_environment(window, cx);
        let is_compact = env.is_compact_viewport();
        let is_touch = env.requires_touch_target();
        let is_mobile_chrome = env.uses_mobile_chrome();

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

        let header = if is_mobile_chrome {
            let e_cancel = entity.clone();
            let e_save = entity.clone();
            NavigationHeader::new("profile-nav", "プロフィール編集", palette)
                .centered_title(true)
                .padding(InsetEdges::xy(16.0, 11.0))
                .leading(
                    CapsuleButton::new("nav-cancel-btn", "キャンセル", palette)
                        .height(44.0)
                        .variant(SurfaceButtonVariant::Plain)
                        .padding(InsetEdges::xy(8.0, 0.0))
                        .on_click(move |_, _, cx| {
                            e_cancel.update(cx, |v, cx| v.reset(cx));
                        }),
                )
                .trailing(
                    CapsuleButton::new("nav-save-btn", "保存", palette)
                        .height(44.0)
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
                .height(if is_touch { 56.0 } else { 48.0 })
                .padding(InsetEdges::xy(24.0, 8.0))
                .leading(
                    CircularButton::new("nav-reset-btn", GlassIcon::Back, palette)
                        .size(if is_touch {
                            SurfaceButtonSize::Large
                        } else {
                            SurfaceButtonSize::Small
                        })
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
                    .size(if is_touch {
                        SurfaceButtonSize::Large
                    } else {
                        SurfaceButtonSize::Small
                    })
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
                        .size(if is_touch {
                            SurfaceButtonSize::Large
                        } else {
                            SurfaceButtonSize::Small
                        })
                        .variant(SurfaceButtonVariant::Filled)
                        .on_click(move |_, _, cx| {
                            e_save.update(cx, |v, cx| v.save(cx));
                        }),
                )
        };

        let e_photo = entity.clone();
        let avatar_size = if is_compact { 72.0 } else { 64.0 };
        let avatar_hero = div()
            .id("profile-avatar-hero")
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(if is_compact { 6.0 } else { 5.0 }))
            .child(
                Avatar::new("profile-avatar", initials, palette)
                    .size_px(avatar_size)
                    .shape(AvatarShape::Circle),
            )
            .child(
                if is_touch {
                    CapsuleButton::new("btn-change-photo", "写真を変更", palette).height(44.0)
                } else {
                    CapsuleButton::new("btn-change-photo", "写真を変更", palette)
                        .size(SurfaceButtonSize::Small)
                }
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

        let form_layout = if is_compact {
            FormLayout::Stacked
        } else {
            FormLayout::Horizontal
        };

        let basic_section = FormSection::new("profile-basic-form", palette)
            .title("基本情報")
            .layout(form_layout)
            .inline_input("row-name", "氏名", self.name_input.clone(), "氏名を入力")
            .inline_input("row-kana", "ふりがな", self.kana_input.clone(), "ふりがなを入力")
            .inline_input(
                "row-company",
                "会社・組織",
                self.company_input.clone(),
                "所属を入力",
            )
            .inline_input("row-role", "役職", self.role_input.clone(), "役職を入力");

        let bio_section = FormSection::new("profile-bio-form", palette)
            .title("自己紹介")
            .row(
                MultilineInput::new("ti-bio", self.bio_input.clone(), palette)
                    .placeholder("自己紹介を入力")
                    .min_height(44.0),
            );

        let contact_section = FormSection::new("profile-contact-form", palette)
            .title("連絡先")
            .layout(form_layout)
            .inline_input("row-email", "メール", self.email_input.clone(), "name@example.jp")
            .inline_input("row-website", "Web", self.website_input.clone(), "https://");

        let e_pub = entity.clone();
        let e_email_tog = entity;
        let row_min_h = if is_touch { 44.0 } else { 42.0 };
        let privacy_section = SettingsSection::new("profile-privacy", palette)
            .header("公開設定")
            .footer("公開設定を有効にすると、共有リンクから名刺を閲覧できます。")
            .row(
                SettingsRow::new("sr-public", "プロフィールを公開", palette)
                    .min_height(row_min_h)
                    .toggle(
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
                SettingsRow::new("sr-email", "メールアドレスを表示", palette)
                    .min_height(row_min_h)
                    .toggle(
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
            .padding(if is_compact {
                InsetEdges::new(14.0, 16.0, 24.0, 16.0)
            } else {
                InsetEdges::new(14.0, 24.0, 18.0, 24.0)
            })
            .gap(if is_compact { 15.0 } else { 12.0 })
            .child(avatar_hero)
            .child(basic_section)
            .child(bio_section)
            .child(contact_section)
            .child(privacy_section);

        if !is_compact {
            body = body.max_content_width(640.0);
        }

        #[cfg(feature = "capture")]
        let capture_mode = self.capture_mode;
        #[cfg(not(feature = "capture"))]
        let capture_mode = false;

        let mut root = div()
            .relative()
            .size_full()
            .bg(palette.grouped_canvas_bg)
            .font_family(default_cjk_font_family())
            .flex()
            .flex_col()
            .child(header)
            .child(body);

        if capture_mode {
            root = root.child(div().absolute().inset_0().occlude());
        }

        root
    }
}

fn parse_arg_f32(args: &[String], flag: &str, default: f32) -> f32 {
    args.windows(2)
        .find(|w| w[0] == flag)
        .and_then(|w| w[1].parse::<f32>().ok())
        .unwrap_or(default)
}

fn parse_platform_arg(args: &[String]) -> Option<TargetPlatform> {
    args.windows(2)
        .find(|w| w[0] == "--platform")
        .and_then(|w| match w[1].to_ascii_lowercase().as_str() {
            "macos" | "mac" | "desktop" => Some(TargetPlatform::MacOS),
            "ios" | "iphone" => Some(TargetPlatform::IOs),
            "ipados" | "ipad" => Some(TargetPlatform::IpadOS),
            _ => None,
        })
}

fn parse_modality_arg(args: &[String]) -> Option<InputModality> {
    args.windows(2)
        .find(|w| w[0] == "--modality")
        .and_then(|w| match w[1].to_ascii_lowercase().as_str() {
            "pointer" | "mouse" | "trackpad" => Some(InputModality::Pointer),
            "touch" => Some(InputModality::Touch),
            "hybrid" => Some(InputModality::Hybrid),
            _ => None,
        })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let start_dark = args.iter().any(|a| a == "--dark");
    let win_w = parse_arg_f32(&args, "--width", 1024.0);
    let win_h = parse_arg_f32(&args, "--height", 820.0);
    let platform = parse_platform_arg(&args).unwrap_or_else(detect_target_platform);
    let modality = parse_modality_arg(&args).unwrap_or(match platform {
        TargetPlatform::MacOS => InputModality::Pointer,
        TargetPlatform::IOs => InputModality::Touch,
        TargetPlatform::IpadOS => InputModality::Hybrid,
    });
    #[cfg(feature = "capture")]
    let dump_png = args
        .windows(2)
        .find(|w| w[0] == "--dump-png")
        .map(|w| std::path::PathBuf::from(&w[1]));

    gpui_glass::application().run(move |cx: &mut App| {
        gpui_glass::init(cx);
        set_ui_environment(
            cx,
            UiEnvironment::new(platform, modality, viewport_from_width(win_w)),
        );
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
                        view.capture_mode = dump_png.is_some();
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
