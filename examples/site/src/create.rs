//! The create page (`#/create`), after ui.shadcn.com/create: pick a base colour, an accent theme, chart
//! colours, a radius and a menu accent, see them on real components, and take the Rust theme file.
//!
//! The model is `shadcn_rune::create` (the merging of the registry's variables, and the source of the
//! file); this is only the page. A picker opens in place rather than as a side popup: it works the same
//! under a finger, and an open picker cannot end up off screen in a scrolling document.

use rune::{Color, Cursor, El, TextEdit, TextStyle, Tx, col, el, icon, row, text};
use shadcn_rune::components::*;
use shadcn_rune::create::{self, BASE_COLORS, Config, MenuAccent, RADII};
use shadcn_rune::{Theme, icons};

use super::{State, heading};

/// The fields of the customizer that open a list.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Picker {
    Base,
    Theme,
    Chart,
    Radius,
    Accent,
}

/// What the page holds: the design, the preview's appearance, and the values of the preview's controls.
pub struct CreateState {
    config: Config,
    /// The preview's appearance (the page around it keeps the site's).
    dark: bool,
    open: Option<Picker>,
    code: bool,
    copied: bool,
    /// For Random.
    seed: u32,
    text: TextEdit,
    tab: String,
    on: bool,
    check: bool,
    num: f32,
}

impl CreateState {
    pub fn new(seed: u32) -> CreateState {
        CreateState {
            config: Config::default(),
            dark: false,
            open: None,
            code: false,
            copied: false,
            seed: seed | 1,
            text: TextEdit::new(""),
            tab: String::new(),
            on: true,
            check: true,
            num: 60.0,
        }
    }

    /// For the headless scenes: the preview in dark, and the code dialog open.
    pub fn show_dark(&mut self) {
        self.dark = true;
        self.config = Config { base_color: "zinc", theme: "blue", chart_color: "amber", radius: "large", menu_accent: MenuAccent::Subtle };
        self.open = Some(Picker::Theme);
    }

    pub fn show_code(&mut self) {
        self.code = true;
    }

    fn next(&mut self) -> u32 {
        // xorshift32: enough to shuffle a few choices.
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        x
    }

    fn pick<T: Copy>(&mut self, from: &[T]) -> T {
        from[self.next() as usize % from.len()]
    }
}

/// Another base colour keeps the theme and the chart colour only if they still go with it.
fn set_base(config: &mut Config, base: &'static str) {
    config.base_color = base;
    for field in [&mut config.theme, &mut config.chart_color] {
        if !create::themes_for(base).any(|t| t.name == *field) {
            *field = base;
        }
    }
}

fn randomize(state: &mut CreateState) {
    let base = state.pick(BASE_COLORS);
    let themes: Vec<&'static str> = create::themes_for(base).map(|t| t.name).collect();
    let config = Config {
        base_color: base,
        theme: state.pick(&themes),
        chart_color: state.pick(&themes),
        radius: state.pick(&RADII.map(|r| r.0)),
        menu_accent: state.pick(&[MenuAccent::Subtle, MenuAccent::Bold]),
    };
    state.config = config;
}

pub fn page(theme: &Theme, s: &State, wide: bool, layer: &mut Vec<El>) -> El {
    let c = &s.create;
    let preview_theme = c.config.theme(c.dark);
    code_dialog(theme, s, layer);
    let intro = text("Customize everything. Pick a base color, an accent theme, chart colors and a radius, see them on the components, then take the Rust theme file for your project.".to_string())
        .font(TextStyle::new(16.0, 400.0).lh(24.0))
        .color(theme.colors.muted_foreground)
        .wrap()
        .w_full()
        .mt(8.0);
    let body = if wide {
        row()
            .w_full()
            .gap(24.0)
            .items_start()
            .mt(32.0)
            .child(customizer(theme, s).w(256.0))
            .child(preview(&preview_theme, s, wide).grow(1.0).min_w(0.0))
    } else {
        // The result first, so it is in sight while the fields below are changed.
        col().w_full().gap(20.0).mt(24.0).child(preview(&preview_theme, s, wide)).child(customizer(theme, s))
    };
    let pad = if wide { 48.0 } else { 20.0 };
    row().w_full().justify_center().child(
        col()
            .w_full()
            .max_w(1180.0 + pad * 2.0)
            .px(pad)
            .pt(40.0)
            .pb(96.0)
            .child(heading(theme, 1, "Create", 30.0, 600.0, 36.0))
            .child(intro)
            .child(body),
    )
}

// ---------------------------------------------------------------- the customizer

fn customizer(theme: &Theme, s: &State) -> El {
    let c = &theme.colors;
    let state = &s.create;
    let cfg = &state.config;
    let title_of = |name: &str| create::preset(name).map_or(name.to_string(), |p| p.title.to_string());
    // A swatch: a base colour shows its muted tone, an accent theme its primary (as the reference's dots do).
    let dot = |name: &str| create::color_of(name, true, if BASE_COLORS.contains(&name) { "muted-foreground" } else { "primary" });
    let base_options: Vec<El> = BASE_COLORS
        .iter()
        .map(|&name| {
            option(theme, cfg.base_color == name, &title_of(name), dot(name), move |s: &mut State| set_base(&mut s.create.config, name))
        })
        .collect();
    let theme_options: Vec<El> = create::themes_for(cfg.base_color)
        .map(|t| t.name)
        .map(|name| option(theme, cfg.theme == name, &title_of(name), dot(name), move |s: &mut State| s.create.config.theme = name))
        .collect();
    let chart_options: Vec<El> = create::themes_for(cfg.base_color)
        .map(|t| t.name)
        .map(|name| {
            option(theme, cfg.chart_color == name, &title_of(name), dot(name), move |s: &mut State| s.create.config.chart_color = name)
        })
        .collect();
    let radius_label = |name: &str| RADII.iter().find(|r| r.0 == name).map_or("", |r| r.1);
    let radius_options: Vec<El> = RADII
        .iter()
        .map(|&(name, label, _)| option(theme, cfg.radius == name, label, None, move |s: &mut State| s.create.config.radius = name))
        .collect();
    let accent_options: Vec<El> = [(MenuAccent::Subtle, "Subtle"), (MenuAccent::Bold, "Bold")]
        .into_iter()
        .map(|(accent, label)| {
            option(theme, cfg.menu_accent == accent, label, None, move |s: &mut State| s.create.config.menu_accent = accent)
        })
        .collect();
    let accent_label = if cfg.menu_accent == MenuAccent::Bold { "Bold" } else { "Subtle" };

    let fields = col()
        .w_full()
        .gap(8.0)
        .child(field(theme, state, Picker::Base, "Base Color", &title_of(cfg.base_color), dot(cfg.base_color), base_options))
        .child(field(theme, state, Picker::Theme, "Theme", &title_of(cfg.theme), dot(cfg.theme), theme_options))
        .child(field(theme, state, Picker::Chart, "Chart Color", &title_of(cfg.chart_color), dot(cfg.chart_color), chart_options))
        .child(field(theme, state, Picker::Radius, "Radius", radius_label(cfg.radius), None, radius_options))
        .child(field(theme, state, Picker::Accent, "Menu Accent", accent_label, None, accent_options));

    let mode = |label: &'static str, dark: bool| {
        Button::new(label)
            .variant(if state.dark == dark { Variant::Secondary } else { Variant::Ghost })
            .size(Size::Sm)
            .class("flex-1")
            .on_press(move |s: &mut State| s.create.dark = dark)
            .build(theme)
    };
    let actions = col()
        .w_full()
        .gap(8.0)
        .child(row().w_full().gap(4.0).child(mode("Light", false)).child(mode("Dark", true)))
        .child(
            row()
                .w_full()
                .gap(8.0)
                .child(
                    Button::new("Random")
                        .variant(Variant::Outline)
                        .class("flex-1")
                        .on_press(|s: &mut State| randomize(&mut s.create))
                        .build(theme),
                )
                .child(
                    Button::new("Reset")
                        .variant(Variant::Outline)
                        .class("flex-1")
                        .on_press(|s: &mut State| s.create = CreateState::new(s.create.seed))
                        .build(theme),
                ),
        )
        .child(
            Button::new("Get Code")
                .class("w-full")
                .on_press(|s: &mut State| {
                    s.create.code = true;
                    s.create.copied = false;
                })
                .build(theme),
        );

    col()
        .key("create-customizer")
        .role("group")
        .label("Customize")
        .w_full()
        .gap(16.0)
        .padding(16.0)
        .fill(c.card)
        .border(1.0, c.border)
        .border_layout()
        .radius(theme.radius_xl())
        .child(fields)
        .child(rule_line(theme))
        .child(actions)
}

fn rule_line(theme: &Theme) -> El {
    el().w_full().h(1.0).fill(theme.colors.border)
}

/// One field: its label and current value (and swatch), and below it the list when it is open.
fn field(theme: &Theme, state: &CreateState, picker: Picker, label: &str, value: &str, dot: Option<Color>, options: Vec<El>) -> El {
    let c = &theme.colors;
    let open = state.open == Some(picker);
    let head = row()
        .key(format!("create-field-{label}"))
        .role("button")
        .label(format!("{label}: {value}"))
        .expanded(open)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .w_full()
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .radius(theme.radius_md())
        .border(1.0, c.border)
        .border_layout()
        .hover(c.accent)
        .on_press(move |s: &mut State| s.create.open = if open { None } else { Some(picker) })
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .child(
                    text(label.to_string())
                        .font(TextStyle::new(12.0, 400.0).lh(16.0))
                        .color(c.muted_foreground)
                        .single_line()
                        .a11y_hidden(),
                )
                .child(text(value.to_string()).font(TextStyle::new(14.0, 500.0).lh(20.0)).color(c.foreground).single_line().a11y_hidden()),
        )
        .children(dot.map(|color| el().w(16.0).h(16.0).radius(8.0).fill(color)))
        .child(icon(if open { &icons::CHEVRON_UP } else { &icons::CHEVRON_DOWN }, 14.0).color(c.muted_foreground).a11y_hidden());
    let mut field = col().w_full().gap(4.0).child(head);
    if open {
        field = field.child(col().w_full().gap(1.0).padding(4.0).children(options));
    }
    field
}

/// One entry of an open list.
fn option(theme: &Theme, selected: bool, label: &str, dot: Option<Color>, press: impl Fn(&mut State) + 'static) -> El {
    let c = &theme.colors;
    row()
        .key(format!("create-option-{label}"))
        .role("button")
        .label(label.to_string())
        .cursor(Cursor::Pointer)
        .focusable(true)
        .w_full()
        .items_center()
        .gap(8.0)
        .px(8.0)
        .py(6.0)
        .radius(theme.radius_sm())
        .fill(if selected { c.accent } else { Color::TRANSPARENT })
        .hover(c.accent)
        .on_press(move |s: &mut State| {
            press(s);
            s.create.open = None;
        })
        .children(dot.map(|color| el().w(12.0).h(12.0).radius(6.0).fill(color)))
        .child(
            text(label.to_string())
                .font(TextStyle::new(14.0, 400.0).lh(20.0))
                .color(if selected { c.accent_foreground } else { c.foreground })
                .single_line()
                .a11y_hidden()
                .grow(1.0),
        )
        .children(selected.then(|| icon(&icons::CHECK, 14.0).color(c.accent_foreground).a11y_hidden()))
}

// ---------------------------------------------------------------- the code

fn code_dialog(theme: &Theme, s: &State, layer: &mut Vec<El>) {
    let c = &theme.colors;
    let source = s.create.config.rust_source();
    let copied = s.create.copied;
    let copy_source = source.clone();
    Dialog::new("create-code")
        .aria_label("Rust theme")
        .open(s.create.code)
        .class("max-w-2xl")
        .on_close(|s: &mut State| s.create.code = false)
        .child(
            DialogHeader::new()
                .child(DialogTitle::new("Get Code").build(theme))
                .child(
                    DialogDescription::new(
                        "Save this as src/theme.rs in your project, then build components with theme::light() or theme::dark().",
                    )
                    .build(theme),
                )
                .build(theme),
        )
        .child(
            col()
                .w_full()
                .max_h(360.0)
                .fill(c.muted)
                .radius(theme.radius_md())
                .padding(12.0)
                .scroll(rune::ScrollSpec { stick_bottom: false })
                .child(text(source).font(TextStyle::new(12.0, 400.0).lh(18.0).mono()).color(c.foreground).wrap().w_full().selectable(true)),
        )
        .child(
            DialogFooter::new()
                .child(Button::new("Close").variant(Variant::Outline).on_press(|s: &mut State| s.create.code = false).build(theme))
                .child(
                    Button::new(if copied { "Copied" } else { "Copy" })
                        .on_press_tx(move |s: &mut State, tx: &mut Tx| {
                            tx.copy(copy_source.clone());
                            s.create.copied = true;
                        })
                        .build(theme),
                )
                .build(theme),
        )
        .build(theme, layer);
}

// ---------------------------------------------------------------- the preview

/// The components, built with the design's own theme. The container paints that theme's background.
fn preview(t: &Theme, s: &State, wide: bool) -> El {
    let c = &t.colors;
    let items_left = vec![project_card(t, s), settings_card(t, s)];
    let items_right = vec![buttons_card(t), chart_card(t), tabs_card(t, s)];
    let mut inner = if wide {
        row()
            .w_full()
            .gap(16.0)
            .items_start()
            .child(col().grow(1.0).w(0.0).gap(16.0).children(items_left))
            .child(col().grow(1.0).w(0.0).gap(16.0).children(items_right))
    } else {
        col().w_full().gap(16.0).children(items_left.into_iter().chain(items_right))
    };
    inner = inner.key("create-preview");
    col()
        .w_full()
        .padding(if wide { 24.0 } else { 16.0 })
        .fill(c.background)
        .border(1.0, c.border)
        .border_layout()
        .radius(t.radius_xl())
        .child(inner)
}

fn label(t: &Theme, content: &str) -> El {
    text(content.to_string()).font(TextStyle::new(14.0, 500.0).lh(20.0)).color(t.colors.foreground).single_line()
}

fn project_card(t: &Theme, s: &State) -> El {
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Create project").build(t))
                .child(CardDescription::new("Deploy your new project in one click.").build(t))
                .build(t),
        )
        .child(
            CardContent::new()
                .child(
                    col().w_full().gap(12.0).child(label(t, "Name")).child(
                        Input::new()
                            .aria_label("Name")
                            .value(&s.create.text)
                            .placeholder("My project")
                            .on_edit(|s: &mut State| &mut s.create.text)
                            .build(t),
                    ),
                )
                .build(t),
        )
        .child(
            CardFooter::new()
                .class("gap-2")
                .child(Button::new("Cancel").variant(Variant::Outline).build(t))
                .child(Button::new("Deploy").build(t))
                .build(t),
        )
        .build(t)
}

fn settings_card(t: &Theme, s: &State) -> El {
    let c = &s.create;
    let line = |name: &str, control: El| row().w_full().items_center().justify_between().child(label(t, name)).child(control);
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Settings").build(t))
                .child(CardDescription::new("Controls in this theme.").build(t))
                .build(t),
        )
        .child(
            CardContent::new()
                .child(
                    col()
                        .w_full()
                        .gap(16.0)
                        .child(line(
                            "Airplane mode",
                            Switch::new()
                                .aria_label("Airplane mode")
                                .checked(c.on)
                                .on_toggle(|s: &mut State, on: bool| s.create.on = on)
                                .build(t),
                        ))
                        .child(line(
                            "Accept terms",
                            Checkbox::new()
                                .aria_label("Accept terms")
                                .checked(c.check)
                                .on_toggle(|s: &mut State, v: bool| s.create.check = v)
                                .build(t),
                        ))
                        .child(
                            Slider::new()
                                .aria_label("Volume")
                                .value(c.num)
                                .class("w-full")
                                .on_change(|s: &mut State, v: f32| s.create.num = v)
                                .build(t),
                        )
                        .child(Progress::new().value(c.num).class("w-full").build(t)),
                )
                .build(t),
        )
        .build(t)
}

fn buttons_card(t: &Theme) -> El {
    let buttons = |variants: &[(&str, Variant)]| {
        row().w_full().gap(8.0).children(variants.iter().map(|&(label, v)| Button::new(label).variant(v).size(Size::Sm).build(t)))
    };
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Buttons").build(t))
                .child(CardDescription::new("Variants and badges.").build(t))
                .build(t),
        )
        .child(
            CardContent::new()
                .child(
                    col()
                        .w_full()
                        .gap(12.0)
                        .child(buttons(&[("Default", Variant::Default), ("Secondary", Variant::Secondary)]))
                        .child(buttons(&[("Outline", Variant::Outline), ("Ghost", Variant::Ghost), ("Destructive", Variant::Destructive)]))
                        .child(
                            row()
                                .w_full()
                                .gap(8.0)
                                .child(Badge::new("Badge").build(t))
                                .child(Badge::new("Secondary").variant(BadgeVariant::Secondary).build(t))
                                .child(Badge::new("Outline").variant(BadgeVariant::Outline).build(t)),
                        )
                        .child(
                            Alert::new()
                                .icon(&icons::INFO)
                                .child(AlertTitle::new("Heads up!").build(t))
                                .child(AlertDescription::new("This is the theme you picked.").build(t))
                                .build(t),
                        ),
                )
                .build(t),
        )
        .build(t)
}

fn chart_card(t: &Theme) -> El {
    let c = &t.colors;
    let series = ["Desktop", "Mobile", "Tablet"].into_iter().enumerate().map(|(i, name)| ChartSeries::new(name, c.chart[i])).collect();
    let data = [("Jan", [186.0, 80.0, 40.0]), ("Feb", [305.0, 200.0, 90.0]), ("Mar", [237.0, 120.0, 60.0]), ("Apr", [73.0, 190.0, 120.0])]
        .into_iter()
        .map(|(month, values)| (month.to_string(), values.to_vec()))
        .collect();
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Chart").build(t))
                .child(CardDescription::new("The five chart colors, three shown.").build(t))
                .build(t),
        )
        .child(CardContent::new().child(Chart::new(ChartKind::Bar, series, data).size(240.0, 200.0).legend(true).build(t)).build(t))
        .build(t)
}

fn tabs_card(t: &Theme, s: &State) -> El {
    let body =
        |content: &str| text(content.to_string()).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(t.colors.foreground).wrap().w_full();
    Tabs::new(if s.create.tab.is_empty() { "account" } else { s.create.tab.as_str() })
        .class("w-full")
        .trigger("account", "Account")
        .trigger("password", "Password")
        .content("account", body("Make changes to your account here."))
        .content("password", body("Change your password here."))
        .on_change(|s: &mut State, value: &str, _tx: &mut Tx| s.create.tab = value.to_string())
        .build(t)
}
