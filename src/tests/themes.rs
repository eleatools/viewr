//! Themes, fonts and sizes.

use super::*;

const FONT: &[u8] = include_bytes!("../../assets/fonts/PlexMono.ttf");

/// Something that can be set, and one way to set it.
type Change<T> = (&'static str, fn(&mut T));

#[test]
fn a_theme_is_whole_from_the_first_frame() {
    let ctx = with(Theme::new(Style::TECHNICAL, Palette::TEAL_LIGHT));
    let mut seen = false;
    frame(&ctx, vec![], |ui| {
        seen = true;
        let t = theme(ui);
        assert_eq!((&t.style, &t.palette, &t.fonts), (&Style::TECHNICAL, &Palette::TEAL_LIGHT, &Fonts::default()));
        assert_eq!(ui.style().spacing.button_padding, Style::TECHNICAL.padding, "egui's own widgets follow");
        assert!(!ui.visuals().dark_mode);
        everything(ui);
    });
    assert!(seen);
}

#[test]
fn a_change_waits_for_the_next_frame() {
    let ctx = Context::default();
    frame(&ctx, vec![], |ui| {
        assert_eq!(theme(ui).fonts, Fonts::EGUI, "components work without a theme installed");
        everything(ui);
        // In the middle of a frame, with text already drawn and the bundled fonts not loaded yet.
        install(ui.ctx(), Theme::new(Style::PLAIN, Palette::BRICK_DARK));
        assert_eq!(theme(ui).style, Style::SOFT);
        everything(ui);
    });
    frame(&ctx, vec![], |ui| {
        assert_eq!((&theme(ui).style, &theme(ui).fonts), (&Style::PLAIN, &Fonts::default()));
        everything(ui);
    });
}

#[test]
fn the_nearest_setting_wins_and_the_rest_follows_the_app() {
    let ctx = with(Theme::new(Style::SOFT, Palette::MONO_LIGHT));
    frame(&ctx, vec![], |ui| {
        theme_scope(
            ui,
            |t| t.accent(Color32::RED),
            |ui| {
                let t = theme(ui);
                assert_eq!((&t.style, t.palette.bg, t.palette.accent), (&Style::SOFT, Palette::MONO_LIGHT.bg, Color32::RED));
                theme_scope(
                    ui,
                    |t| t.style(Style::TECHNICAL),
                    |ui| {
                        ui.horizontal(|ui| {
                            let t = theme(ui);
                            assert_eq!(
                                (&t.style, t.palette.accent),
                                (&Style::TECHNICAL, Color32::RED),
                                "through a layout and two sections"
                            );
                            assert_eq!(ui.style().spacing.button_padding, Style::TECHNICAL.padding);
                        });
                    },
                );
                assert_eq!(theme(ui).style, Style::SOFT, "a section ends with its contents");
            },
        );
        assert_eq!(theme(ui).palette, Palette::MONO_LIGHT);
    });
}

#[test]
fn one_component_differs_without_touching_its_neighbours() {
    let ctx = with(Theme::new(Style::PLAIN, Palette::MONO_DARK));
    let shapes = frame(&ctx, vec![], |ui| {
        Button::new("a").show(ui);
        Button::new("b").style(Style::TECHNICAL).show(ui);
        Button::new("c").show(ui);
    });
    assert_eq!(cuts(&shapes), 1);
}

#[test]
fn every_component_draws_in_every_theme_and_with_every_bundled_font() {
    for style in Style::ALL {
        for (i, palette) in Palette::ALL.into_iter().enumerate() {
            let density = if i % 2 == 0 { Density::Compact } else { Density::Comfortable };
            let ctx = with(Theme::new(style.clone(), palette).density(density).text_size(20.0));
            assert!(frame(&ctx, vec![], everything).len() > 20, "{}", style.name);
        }
    }
    #[cfg(feature = "fonts")]
    frame(&with(Theme::default().fonts(Fonts::atkinson())), vec![], everything);
}

#[test]
fn contrast_is_what_wcag_defines() {
    let (black, white) = (Color32::BLACK, Color32::WHITE);
    // The lightest grey that is readable on white, and the next one.
    for (a, b, expected) in [
        (black, white, 21.0),
        (white, white, 1.0),
        (black, black, 1.0),
        (Color32::from_gray(118), white, 4.54),
        (Color32::from_gray(119), white, 4.48),
    ] {
        for found in [contrast(a, b), contrast(b, a)] {
            assert!((found - expected).abs() < 0.01, "{a:?} and {b:?}: {found}");
        }
    }
}

#[test]
fn text_is_readable_in_every_theme() {
    let mut bad = Vec::new();
    let mut check = |what: String, text: Color32, ground: Color32| {
        let c = contrast(text, ground);
        if c < 4.5 {
            bad.push(format!("{what}: {c:.2}"));
        }
    };
    let own = Palette::new("Own", Color32::from_rgb(20, 16, 30), Color32::from_rgb(235, 230, 245), Color32::from_rgb(167, 139, 250));
    let own_light =
        Palette::new("Own light", Color32::from_rgb(235, 232, 240), Color32::from_rgb(25, 20, 35), Color32::from_rgb(90, 60, 180));
    for palette in Palette::ALL.into_iter().chain([own, own_light]) {
        for style in Style::ALL {
            let t = Theme::new(style, palette.clone());
            let (p, card) = (&t.palette, t.card_fill());
            let name = format!("{} {}", t.style.name, p.name);
            for (what, c) in
                [("text", p.text), ("muted", p.muted), ("accent", p.accent), ("ok", p.ok), ("warn", p.warn), ("error", p.error)]
            {
                check(format!("{name} {what}"), c, card);
            }
            check(format!("{name} text on background"), p.text, p.bg);
            check(format!("{name} muted on background"), p.muted, p.bg);
            for (what, color, wash) in
                [("item", p.text, p.accent.gamma_multiply(0.22)), ("danger item", p.error, p.error.gamma_multiply(0.12))]
            {
                check(format!("{name} {what} in a list"), color, p.raised);
                check(format!("{name} {what} in a list, under the pointer"), color, p.raised.blend(wash));
            }
            check(format!("{name} text of a notice"), p.text, p.raised);
            check(format!("{name} shortcut in a list"), p.muted, p.raised);
            check(format!("{name} hint in a field"), p.muted, card.blend(p.text.gamma_multiply(0.07)));
            for (what, ground) in [("card", card), ("window", p.bg)] {
                check(
                    format!("{name} selected row on the {what}"),
                    p.text,
                    ground.blend(p.text.gamma_multiply(0.04)).blend(t.highlight(t.palette.accent)),
                );
            }
            for status in [None, Some(Status::Info), Some(Status::Ok), Some(Status::Warn), Some(Status::Error)] {
                for (what, ground) in [("card", card), ("chosen row", card.blend(t.highlight(p.accent)))] {
                    let (fill, text) = badge_colors(&t, status, ground);
                    check(format!("{name} badge {status:?} on a {what}"), text, fill);
                }
            }
            // One wash is the row of a list, another the part of its text that is marked.
            for (what, ground) in [("card", card), ("window", p.bg), ("list", p.raised)] {
                let wash = t.highlight(p.accent);
                check(format!("{name} marked text on the {what}"), p.text, ground.blend(wash));
                check(format!("{name} marked text in a chosen row on the {what}"), p.text, ground.blend(wash).blend(wash));
                check(format!("{name} marked text in a danger row on the {what}"), p.text, ground.blend(t.faint(p.error)).blend(wash));
            }
            for lit in [0.0, 1.0] {
                let (fill, _, text) = held_colors(&t, lit);
                check(format!("{name} pressed button at {lit}"), text, card.blend(fill));
            }
            for kind in [ButtonKind::Primary, ButtonKind::Secondary, ButtonKind::Quiet, ButtonKind::Danger] {
                for lit in [0.0, 1.0, 1.6] {
                    let (fill, _, text) = button_colors(&t, kind, lit);
                    check(format!("{name} {kind:?} at {lit}"), text, card.blend(fill));
                }
            }
        }
    }
    assert!(bad.is_empty(), "below 4.5:\n{}", bad.join("\n"));
}

#[test]
fn compact_takes_less_room_in_every_style_and_only_where_it_is_set() {
    for style in Style::ALL {
        let ctx = with(Theme::new(style, Palette::MONO_DARK));
        frame(&ctx, vec![], |ui| {
            let size = |ui: &mut Ui| Button::new("A button").show(ui).rect.size();
            let comfortable = size(ui);
            let compact = theme_scope(
                ui,
                |t| t.density(Density::Compact),
                |ui| {
                    assert_eq!(ui.spacing().item_spacing.y, theme(ui).gap(), "egui's own spacing follows");
                    size(ui)
                },
            );
            assert!(compact.x < comfortable.x && compact.y < comfortable.y, "{comfortable} {compact}");
            assert_eq!(size(ui), comfortable);
        });
    }
}

/// What components look like in this theme, also with the pointer on them, with the keyboard and while open.
fn looks(theme: &Theme) -> String {
    let long = "A text that is long enough to need more than one line. ".repeat(12);
    let run = |events: Vec<Vec<Event>>, scene: &dyn Fn(&mut Ui)| {
        let ctx = with(theme.clone());
        let mut time = 0.0;
        let mut shapes = vec![];
        for events in [vec![], vec![], vec![]].into_iter().chain(events).chain((0..4).map(|_| vec![])) {
            time += 1.0;
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 800.0));
            let mut out = ctx.run_ui(RawInput { screen_rect: Some(screen), time: Some(time), events, ..Default::default() }, scene);
            out.textures_delta.clear();
            shapes = out.shapes;
        }
        format!("{shapes:?}")
    };
    let card = |ui: &mut Ui| {
        Card::new("Title").show(ui, |ui| {
            Button::new("Button").tooltip(&long).show(ui);
            TextInput::new(&mut String::new()).hint("Hint").show(ui);
            Progress::new(0.5).show(ui);
            Slider::new(&mut 3, 0..=9).show(ui);
            Tabs::new(&mut 1, &[1, 2], |n| n.to_string()).show(ui);
            Checkbox::new(&mut true, "Checkbox").show(ui);
            Switch::new(&mut true, "Switch").show(ui);
            let columns = [Column::new("Own").width(500.0), Column::new("Shared")];
            Table::new(&columns).select(&mut Some(1)).show(ui, 3, |row| row.text("Text"));
        });
    };
    let list = |ui: &mut Ui| _ = Dropdown::new(&mut 1, &(0..99).collect::<Vec<_>>(), |n| n.to_string()).show(ui);
    let menu = |ui: &mut Ui| _ = Menu::new("Menu").show(ui, |ui| MenuItem::new("Item").show(ui));
    let parts = |ui: &mut Ui| {
        Sidebar::left("side").show(ui, |ui| ui.label("Side"));
        Grid::new().show(ui, |grid| (0..3).for_each(|n| _ = grid.cell(|ui| Button::new(n.to_string()).show(ui))));
        notify(ui.ctx(), Status::Info, "Notice");
        show_notices(ui);
    };
    let page = |ui: &mut Ui| _ = Page::new().pattern(Pattern::Grid).show(ui, |ui| Progress::new(0.5).ring().show(ui));
    let popover = |ui: &mut Ui| {
        let r = Button::new("Button").show(ui);
        popover(ui, &r, |ui| ui.set_width(ui.available_width()));
    };
    let dialog = |ui: &mut Ui| _ = Dialog::new("Dialog").detail("line\n".repeat(99)).show(ui);
    let palette = |ui: &mut Ui| {
        let actions = Actions::new(ui, (0..99).map(|n| Action::new(n, n.to_string()).group("Group")));
        actions.open(ui);
        actions.show(ui);
    };
    // Where the first component is in every style.
    let at = pos2(40.0, 50.0);
    let first = pos2(20.0, 15.0);
    let click = || vec![[button(first, true), button(first, false)].concat()];
    [
        run(vec![vec![Event::PointerMoved(at)]], &card),
        run(vec![key(Key::Tab)], &card),
        run(click(), &list),
        run(click(), &menu),
        run(click(), &popover),
        run(vec![], &page),
        run(vec![], &parts),
        run(vec![], &dialog),
        run(vec![], &palette),
    ]
    .concat()
}

#[test]
fn every_size_and_every_part_of_a_style_makes_a_difference() {
    // Taken apart, so that this does not compile until a new one is added below.
    let Sizes {
        menu_width: _,
        list_height: _,
        tooltip_width: _,
        dialog_width: _,
        palette_width: _,
        detail_height: _,
        sidebar_width: _,
        notice_width: _,
        column_width: _,
        cell_width: _,
        mark: _,
        switch: _,
        handle: _,
        progress: _,
        ring: _,
        popover_width: _,
        pattern: _,
    } = Sizes::DEFAULT;
    let sizes: [Change<Sizes>; 17] = [
        ("menu_width", |s| s.menu_width = 250.0),
        ("list_height", |s| s.list_height = 200.0),
        ("tooltip_width", |s| s.tooltip_width = 200.0),
        ("dialog_width", |s| s.dialog_width = 300.0),
        ("palette_width", |s| s.palette_width = 300.0),
        ("detail_height", |s| s.detail_height = 90.0),
        ("sidebar_width", |s| s.sidebar_width = 130.0),
        ("notice_width", |s| s.notice_width = 200.0),
        ("column_width", |s| s.column_width = 300.0),
        ("cell_width", |s| s.cell_width = 150.0),
        ("mark", |s| s.mark = 24.0),
        ("switch", |s| s.switch = vec2(50.0, 24.0)),
        ("handle", |s| s.handle = 12.0),
        ("progress", |s| s.progress = 20.0),
        ("ring", |s| s.ring = 80.0),
        ("popover_width", |s| s.popover_width = 200.0),
        ("pattern", |s| s.pattern = 40.0),
    ];
    let Style {
        name: _,
        corner: _,
        cut: _,
        flat: _,
        border: _,
        fill: _,
        field: _,
        bar: _,
        tabs: _,
        rows: _,
        shadow: _,
        shadow_strength: _,
        highlight: _,
        hover: _,
        pattern_strength: _,
        focus: _,
        ornaments: _,
        caps: _,
        padding: _,
        height: _,
        gap: _,
        card_padding: _,
    } = Style::SOFT;
    let styles: [Change<Style>; 21] = [
        ("corner", |s| s.corner = 2.0),
        ("cut", |s| s.cut = 6.0),
        ("flat", |s| s.flat = true),
        ("border", |s| s.border = 2.0),
        ("fill", |s| s.fill = Fill::Solid),
        ("field", |s| s.field = Field::Boxed),
        ("bar", |s| s.bar = Bar::Blocks),
        ("tabs", |s| s.tabs = TabBar::Line),
        ("rows", |s| s.rows = Rows::Stripes),
        ("shadow", |s| s.shadow = 40),
        ("shadow_strength", |s| s.shadow_strength = 0.5),
        ("highlight", |s| s.highlight = 0.5),
        ("hover", |s| s.hover = 0.5),
        ("pattern_strength", |s| s.pattern_strength = 2.0),
        ("focus", |s| s.focus = 4.0),
        ("ornaments", |s| s.ornaments = true),
        ("caps", |s| s.caps = true),
        ("padding", |s| s.padding = vec2(20.0, 6.0)),
        ("height", |s| s.height = 44.0),
        ("gap", |s| s.gap = 20.0),
        ("card_padding", |s| s.card_padding = 30.0),
    ];
    let usual = looks(&Theme::default());
    assert!(usual == looks(&Theme::default()), "the same theme always looks the same");
    for (name, change) in sizes {
        assert!(usual != looks(&Theme::default().sizes(change)), "{name}");
    }
    for (name, change) in styles {
        assert!(usual != looks(&Theme::default().style(Style::SOFT.with(change))), "{name}");
    }
}

#[test]
fn sizes_that_are_no_use_do_not_stop_the_program() {
    for bad in [f32::NAN, -5.0, 0.0, f32::INFINITY, f32::MAX] {
        let sizes = |s: &mut Sizes| {
            *s = Sizes {
                menu_width: bad,
                list_height: bad,
                tooltip_width: bad,
                dialog_width: bad,
                palette_width: bad,
                detail_height: bad,
                sidebar_width: bad,
                notice_width: bad,
                column_width: bad,
                cell_width: bad,
                mark: bad,
                switch: vec2(bad, bad),
                handle: bad,
                progress: bad,
                ring: bad,
                popover_width: bad,
                pattern: bad,
            };
        };
        for style in Style::ALL {
            let style = style.with(|s| (s.shadow_strength, s.highlight, s.hover, s.focus, s.pattern_strength) = (bad, bad, bad, bad, bad));
            looks(&Theme::default().style(style).sizes(sizes));
        }
    }
    let (usual, bad) = (Theme::default(), Theme::default().sizes(|s| (s.mark, s.handle, s.menu_width) = (f32::NAN, -1.0, -1.0)));
    assert!(looks(&usual) == looks(&bad), "they count as the default");
}

#[test]
fn marks_and_sizes_grow_with_the_text() {
    let width = |text_size: f32| {
        let ctx = with(Theme::default().text_size(text_size));
        let mut widths = [0.0; 3];
        window(&ctx, |ui| {
            Sidebar::left("side").show(ui, |ui| widths[0] = ui.max_rect().width());
            widths[1] = Checkbox::new(&mut true, "").show(ui).rect.width();
            widths[2] = Switch::new(&mut true, "").show(ui).rect.width();
        });
        widths
    };
    let (usual, double) = (width(13.5), width(27.0));
    assert_eq!((usual[1], usual[2], double[1], double[2]), (18.0, 36.0, 36.0, 72.0));
    assert!(double[0] > usual[0] + 200.0, "{usual:?} {double:?}");
}

/// The width of a word in these fonts, once drawn with egui's symbols beside it.
fn word(ctx: &Context, fonts: Fonts) -> f32 {
    install(ctx, Theme::default().fonts(fonts));
    let shown = window(ctx, |ui| {
        ui.label("Il1 minimum");
        ui.monospace("mono ⏵");
        ui.label("☺ ⏵");
    });
    find(&shown, "Il1 minimum").unwrap().width()
}

#[test]
fn a_font_of_your_own_is_used_also_when_the_app_already_runs() {
    let ctx = with(Theme::default());
    let before = word(&ctx, Fonts::default());
    let fonts = Fonts::load(&ctx, "Own", FONT).unwrap();
    assert_eq!((&*fonts.name, &fonts.mono), ("Own", &Fonts::default().mono));
    let own = word(&ctx, fonts.clone());
    assert!((own - before).abs() > 5.0, "{own} {before}");
    let both = fonts.load_mono(&ctx, FONT.to_vec()).unwrap();
    assert_ne!(both.mono, Fonts::default().mono);
    assert_eq!(word(&ctx, both), own);
    // Before anything is drawn, and before the theme is set.
    let ctx = Context::default();
    let fonts = Fonts::load(&ctx, "Own", FONT.to_vec()).unwrap();
    assert_eq!(word(&ctx, fonts), own);
}

#[test]
fn what_is_not_a_font_is_refused_and_never_stops_the_program() {
    let ctx = with(Theme::default());
    let mut cut = 0;
    for length in (0..400).chain((400..FONT.len()).step_by(997)) {
        cut += usize::from(Fonts::load(&ctx, format!("cut {length}"), FONT[..length].to_vec()).is_none());
    }
    assert_eq!(cut, 400 + (400..FONT.len()).step_by(997).count(), "a file that is not whole");
    for bad in [
        &b"wOF2 and more than that"[..],
        b"ttcf",
        b"ttcf\0\x01\0\0\0\0\0\x01\xff\xff\xff\xff",
        b"\0\x01\0\0\xff\xff\xff\xff\xff\xff\xff\xff",
    ] {
        assert!(Fonts::load(&ctx, "bad", bad).is_none());
    }
    // Whatever passes is drawn, also with its first tables damaged.
    for at in (0..600).step_by(7) {
        let mut damaged = FONT.to_vec();
        damaged[at] ^= 0x55;
        let ctx = with(Theme::default());
        if let Some(fonts) = Fonts::load(&ctx, "damaged", damaged) {
            install(&ctx, Theme::default().fonts(fonts));
            (0..2).for_each(|_| _ = frame(&ctx, vec![], |ui| _ = ui.label("text")));
        }
    }
}

#[test]
fn two_themes_follow_the_system() {
    use egui::{Theme as System, ThemePreference};
    let ctx = Context::default();
    let run = |system: Option<System>| {
        let mut name = String::new();
        let input = RawInput { system_theme: system, ..Default::default() };
        let mut out = ctx.run_ui(input, |ui| {
            name = theme(ui).palette.name.to_string();
            assert_eq!(ui.visuals().dark_mode, theme(ui).palette.dark);
        });
        out.textures_delta.clear();
        name
    };
    let [light, dark] = [Palette::TEAL_LIGHT, Palette::BRICK_DARK].map(|p| Theme::new(Style::PLAIN, p));
    follow_system(&ctx, light.clone(), dark.clone());
    assert_eq!(ctx.options(|o| o.theme_preference), ThemePreference::System);
    // In the same frame as the system.
    for (system, name) in [(System::Light, "Teal light"), (System::Dark, "Brick dark"), (System::Light, "Teal light")] {
        assert_eq!(run(Some(system)), name);
        assert_eq!(run(Some(system)), name);
        assert_eq!(ctx.options(|o| o.theme_preference), ThemePreference::System);
    }
    // Where the system does not tell.
    assert_eq!(run(None), "Brick dark");
    ctx.options_mut(|o| o.fallback_theme = System::Light);
    assert_eq!(run(None), "Teal light");
    // One theme stays, whatever the system does, until both are wanted again.
    install(&ctx, dark.clone());
    assert_eq!((run(Some(System::Light)), run(Some(System::Dark))), ("Brick dark".into(), "Brick dark".into()));
    assert_eq!(ctx.options(|o| o.theme_preference), ThemePreference::Dark);
    follow_system(&ctx, light, dark);
    assert_eq!(run(Some(System::Light)), "Teal light");
}
