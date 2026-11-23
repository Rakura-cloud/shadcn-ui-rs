//! The create page (`#/create`), after ui.shadcn.com/create: a dark customizer card on the left, a stage of
//! cards on the right that shows the design on real components, and the Rust theme file as the result.
//!
//! The model is `shadcn_rune::create` (the merging of the registry's variables, the short preset code and the
//! source of the file); this is only the page. Which fields exist follows what a Rune `Theme` can hold: base
//! colour, theme, chart colour, radius and menu accent. The reference's style, fonts and icon library are
//! not part of a Rust theme. A picker opens in place rather than as a side popup: it works the same under a
//! finger, and an open picker cannot end up off screen in a scrolling document.

use rune::{Color, Cursor, El, ScrollSpec, TextEdit, TextStyle, Tx, col, el, icon, oklch, row, text};
use shadcn_rune::components::*;
use shadcn_rune::create::{self, BASE_COLORS, Config, MenuAccent, RADII};
use shadcn_rune::{Theme, icons};

use super::{State, heading};

const SCROLL: ScrollSpec = ScrollSpec { stick_bottom: false };
/// The customizer's width (the reference's `--customizer-width`) and the gap between it and the stage.
const CUSTOMIZER_W: f32 = 224.0;
const GAP: f32 = 24.0;
/// The narrowest a column of the stage is allowed to get before the stage drops to fewer columns.
const MIN_COLUMN: f32 = 300.0;

/// The fields of the customizer that open a list.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Picker {
    Menu,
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
    /// The "Open Preset" dialog, the code typed into it, and whether it was refused.
    preset: bool,
    preset_text: TextEdit,
    preset_refused: bool,
    /// For Shuffle.
    seed: u32,
    on: bool,
    check: bool,
    num: f32,
    amount: f32,
    currency: Option<String>,
    currency_open: bool,
    notes: TextEdit,
}

impl CreateState {
    pub fn new(seed: u32) -> CreateState {
        CreateState {
            config: Config::default(),
            dark: false,
            open: None,
            code: false,
            copied: false,
            preset: false,
            preset_text: TextEdit::new(""),
            preset_refused: false,
            seed: seed | 1,
            on: true,
            check: true,
            num: 60.0,
            amount: 2500.0,
            currency: Some("usd".to_string()),
            currency_open: false,
            notes: TextEdit::new(""),
        }
    }

    /// For the headless scenes: the preview in dark with a made design and a picker open, and the dialogs.
    pub fn show_dark(&mut self) {
        self.dark = true;
        self.config = Config { base_color: "zinc", theme: "blue", chart_color: "amber", radius: "large", menu_accent: MenuAccent::Subtle };
        self.open = Some(Picker::Theme);
    }

    pub fn show_code(&mut self) {
        self.code = true;
    }

    pub fn show_preset(&mut self) {
        self.preset = true;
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

    /// Shuffle: a random valid design.
    fn shuffle(&mut self) {
        let base = self.pick(BASE_COLORS);
        let themes: Vec<&'static str> = create::themes_for(base).map(|t| t.name).collect();
        self.config = Config {
            base_color: base,
            theme: self.pick(&themes),
            chart_color: self.pick(&themes),
            radius: self.pick(&RADII.map(|r| r.0)),
            menu_accent: self.pick(&[MenuAccent::Subtle, MenuAccent::Bold]),
        };
    }

    /// Open Preset: the design a code names, or the dialog stays open and says no.
    fn apply_preset(&mut self) {
        match Config::from_code(&self.preset_text.text) {
            Some(config) => {
                self.config = config;
                self.preset = false;
                self.preset_refused = false;
            }
            None => self.preset_refused = true,
        }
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

/// The page. `wide` is the designer: the customizer and the stage fill the window, each scrolling by itself.
/// Otherwise (a phone) the preview comes first, so it stays in sight while the fields below are changed.
pub fn page(theme: &Theme, s: &State, wide: bool, width: f32, layer: &mut Vec<El>) -> El {
    let preview_theme = s.create.config.theme(s.create.dark);
    let mut popups = Vec::new();
    dialogs(theme, s, layer);
    if wide {
        let stage_w = width - 2.0 * GAP - CUSTOMIZER_W - GAP;
        let stage = stage(&preview_theme, s, stage_w, true, &mut popups);
        return row()
            .w_full()
            .h_full()
            .gap(GAP)
            .padding(GAP)
            .child(customizer(s, true).w(CUSTOMIZER_W).h_full())
            .child(stage.grow(1.0).min_w(0.0).h_full())
            .children(popups);
    }
    let inner = width - 40.0;
    let intro = text("Customize everything. Pick a base color, an accent theme, chart colors and a radius, see them on the components, then take the Rust theme file for your project.".to_string())
        .font(TextStyle::new(16.0, 400.0).lh(24.0))
        .color(theme.colors.muted_foreground)
        .wrap()
        .w_full()
        .mt(8.0);
    col().w_full().px(20.0).pt(40.0).pb(96.0).child(heading(theme, 1, "Create", 30.0, 600.0, 36.0)).child(intro).child(
        col()
            .w_full()
            .gap(20.0)
            .mt(24.0)
            .child(stage(&preview_theme, s, inner, false, &mut popups))
            .child(customizer(s, false))
            .children(popups),
    )
}

// ---------------------------------------------------------------- the customizer

/// The customizer is dark whatever the page is, as the reference's is.
fn dark() -> Theme {
    Theme::dark()
}

fn card_fill() -> Color {
    oklch(0.269, 0.0, 0.0)
}

fn customizer(s: &State, fixed: bool) -> El {
    let t = dark();
    let state = &s.create;
    let cfg = &state.config;
    let title_of = |name: &str| create::preset(name).map_or(name.to_string(), |p| p.title.to_string());
    // A swatch: a base colour shows its muted tone, an accent theme its primary (as the reference's dots do).
    let dot = |name: &str| create::color_of(name, true, if BASE_COLORS.contains(&name) { "muted-foreground" } else { "primary" });
    let list = |names: Vec<&'static str>, current: &str, press: fn(&mut State, &'static str)| -> Vec<El> {
        names.into_iter().map(|name| option(&t, current == name, &title_of(name), move |s: &mut State| press(s, name))).collect()
    };
    let themes: Vec<&'static str> = create::themes_for(cfg.base_color).map(|p| p.name).collect();
    let base_options = list(BASE_COLORS.to_vec(), cfg.base_color, |s, n| set_base(&mut s.create.config, n));
    let theme_options = list(themes.clone(), cfg.theme, |s, n| s.create.config.theme = n);
    let chart_options = list(themes, cfg.chart_color, |s, n| s.create.config.chart_color = n);
    let radius_options: Vec<El> = RADII
        .iter()
        .map(|&(name, label, _)| option(&t, cfg.radius == name, label, move |s: &mut State| s.create.config.radius = name))
        .collect();
    let accent_options: Vec<El> = [(MenuAccent::Subtle, "Subtle"), (MenuAccent::Bold, "Bold")]
        .into_iter()
        .map(|(accent, label)| option(&t, cfg.menu_accent == accent, label, move |s: &mut State| s.create.config.menu_accent = accent))
        .collect();
    let menu_options = vec![
        option(&t, !state.dark, "Light", |s: &mut State| s.create.dark = false),
        option(&t, state.dark, "Dark", |s: &mut State| s.create.dark = true),
        option(&t, false, "Reset", |s: &mut State| {
            let seed = s.create.seed;
            s.create = CreateState::new(seed);
        }),
    ];
    let radius_label = RADII.iter().find(|r| r.0 == cfg.radius).map_or("", |r| r.1);
    let accent_label = if cfg.menu_accent == MenuAccent::Bold { "Bold" } else { "Subtle" };

    let fields = col()
        .w_full()
        .child(group(&t, vec![field(&t, state, Picker::Menu, "Menu", None, Some(&icons::MENU), None, menu_options)]))
        .child(group(
            &t,
            vec![
                field(&t, state, Picker::Base, "Base Color", Some(&title_of(cfg.base_color)), None, dot(cfg.base_color), base_options),
                field(&t, state, Picker::Theme, "Theme", Some(&title_of(cfg.theme)), None, dot(cfg.theme), theme_options),
                field(&t, state, Picker::Chart, "Chart Color", Some(&title_of(cfg.chart_color)), None, dot(cfg.chart_color), chart_options),
            ],
        ))
        .child(group(
            &t,
            vec![
                field(&t, state, Picker::Radius, "Radius", Some(radius_label), None, None, radius_options),
                field(&t, state, Picker::Accent, "Menu Accent", Some(accent_label), None, None, accent_options),
            ],
        ));
    let fields = if fixed { col().w_full().grow(1.0).min_h(0.0).scroll(SCROLL).child(fields) } else { fields };

    let code = cfg.code();
    let footer = col()
        .w_full()
        .child(
            group(
                &t,
                vec![
                    Button::new(format!("--preset {code}"))
                        .aria_label("Copy preset code")
                        .variant(Variant::Ghost)
                        .class("w-full border border-input")
                        .on_press_tx(move |s: &mut State, tx: &mut Tx| tx.copy(s.create.config.code()))
                        .build(&t),
                    Button::new("Open Preset")
                        .variant(Variant::Ghost)
                        .class("w-full border border-input")
                        .on_press(|s: &mut State| {
                            s.create.preset = true;
                            s.create.preset_refused = false;
                        })
                        .build(&t),
                    Button::new("Shuffle")
                        .variant(Variant::Ghost)
                        .class("w-full border border-input")
                        .on_press(|s: &mut State| s.create.shuffle())
                        .build(&t),
                ],
            )
            .gap(8.0),
        )
        .child(group(
            &t,
            vec![
                Button::new("Get Code")
                    .class("w-full")
                    .on_press(|s: &mut State| {
                        s.create.code = true;
                        s.create.copied = false;
                    })
                    .build(&t),
            ],
        ));

    let mut card = col()
        .key("create-customizer")
        .role("group")
        .label("Customize")
        .w_full()
        .fill(card_fill())
        .radius(t.radius_2xl())
        .clip_rounded(t.radius_2xl());
    card = card.child(fields).child(footer);
    card
}

/// A block of the customizer: its children with 12 pt around them, and a 1 pt line under it.
fn group(t: &Theme, children: Vec<El>) -> El {
    col().w_full().child(col().w_full().padding(12.0).gap(8.0).children(children)).child(el().w_full().h(1.0).fill(t.colors.border))
}

/// One field: its label and current value (and swatch or icon), and below it the list when it is open.
#[allow(clippy::too_many_arguments)]
fn field(
    t: &Theme,
    state: &CreateState,
    picker: Picker,
    label: &str,
    value: Option<&str>,
    glyph: Option<&'static rune::Icon>,
    dot: Option<Color>,
    options: Vec<El>,
) -> El {
    let c = &t.colors;
    let open = state.open == Some(picker);
    let mut text_col = col().grow(1.0).min_w(0.0);
    match value {
        // A row with one line, as "Menu" is in the reference.
        None => {
            text_col = text_col
                .child(text(label.to_string()).font(TextStyle::new(14.0, 500.0).lh(20.0)).color(c.foreground).single_line().a11y_hidden())
        }
        Some(value) => {
            text_col = text_col
                .child(
                    text(label.to_string())
                        .font(TextStyle::new(12.0, 400.0).lh(16.0))
                        .color(c.muted_foreground)
                        .single_line()
                        .a11y_hidden(),
                )
                .child(text(value.to_string()).font(TextStyle::new(14.0, 500.0).lh(20.0)).color(c.foreground).single_line().a11y_hidden());
        }
    }
    let head = row()
        .key(format!("create-field-{label}"))
        .role("button")
        .label(format!("{label}{}", value.map(|v| format!(": {v}")).unwrap_or_default()))
        .expanded(open)
        .cursor(Cursor::Pointer)
        .focusable(true)
        .w_full()
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .radius(t.radius_lg())
        .border(1.0, c.input)
        .border_layout()
        .hover(oklch(0.31, 0.0, 0.0))
        .on_press(move |s: &mut State| s.create.open = if open { None } else { Some(picker) })
        .child(text_col)
        .children(dot.map(|color| el().w(16.0).h(16.0).radius(8.0).fill(color)))
        .children(glyph.map(|g| icon(g, 16.0).color(c.foreground).a11y_hidden()));
    let mut field = col().w_full().gap(4.0).child(head);
    if open {
        field = field.child(col().w_full().padding(4.0).children(options));
    }
    field
}

/// One entry of an open list, as the reference's: the name, and a check on the chosen one.
fn option(t: &Theme, selected: bool, label: &str, press: impl Fn(&mut State) + 'static) -> El {
    let c = &t.colors;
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
        .py(7.0)
        .radius(t.radius_md())
        .hover(oklch(0.31, 0.0, 0.0))
        .on_press(move |s: &mut State| {
            press(s);
            s.create.open = None;
        })
        .child(text(label.to_string()).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(c.foreground).single_line().a11y_hidden().grow(1.0))
        .children(selected.then(|| icon(&icons::CHECK, 14.0).color(c.foreground).a11y_hidden()))
}

// ---------------------------------------------------------------- the dialogs

fn dialogs(theme: &Theme, s: &State, layer: &mut Vec<El>) {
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
                .scroll(SCROLL)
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

    Dialog::new("create-preset")
        .aria_label("Open preset")
        .open(s.create.preset)
        .on_close(|s: &mut State| s.create.preset = false)
        .child(
            DialogHeader::new()
                .child(DialogTitle::new("Open Preset").build(theme))
                .child(
                    DialogDescription::new("Paste a preset code, the characters after --preset on the button, to load that design.")
                        .build(theme),
                )
                .build(theme),
        )
        .child(
            col()
                .w_full()
                .gap(8.0)
                .child(
                    Input::new()
                        .aria_label("Preset code")
                        .value(&s.create.preset_text)
                        .placeholder("0a1b")
                        .on_edit(|s: &mut State| &mut s.create.preset_text)
                        .build(theme),
                )
                .children(s.create.preset_refused.then(|| {
                    text("That code does not name a design.".to_string())
                        .font(TextStyle::new(14.0, 400.0).lh(20.0))
                        .color(c.destructive)
                        .single_line()
                })),
        )
        .child(
            DialogFooter::new()
                .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.create.preset = false).build(theme))
                .child(Button::new("Open").on_press(|s: &mut State| s.create.apply_preset()).build(theme))
                .build(theme),
        )
        .build(theme, layer);
}

// ---------------------------------------------------------------- the stage

/// The stage: the design's cards in columns on a muted surface, in the design's own theme.
fn stage(t: &Theme, s: &State, width: f32, scrolls: bool, popups: &mut Vec<El>) -> El {
    let c = &t.colors;
    let pad = if scrolls { 24.0 } else { 16.0 };
    let inner = (width - 2.0 * pad).max(200.0);
    let columns = ((inner / MIN_COLUMN) as usize).clamp(1, 3);
    let gap = 16.0;
    let column_w = (inner - gap * (columns as f32 - 1.0)) / columns as f32;
    // A card's content is 24 pt in from each side.
    let w = (column_w - 48.0).max(120.0);
    let mut cards = vec![
        contribution_history(t, w),
        payout_threshold(t, s, popups),
        savings_targets(t),
        empty_distribute(t),
        claimable_balance(t),
        recent_transactions(t),
        preferences(t, s),
    ];
    // Deal the cards out one column at a time, as the reference's masonry reads.
    let mut lists: Vec<Vec<El>> = (0..columns).map(|_| Vec::new()).collect();
    for (i, card) in cards.drain(..).enumerate() {
        lists[i % columns].push(card);
    }
    let grid =
        row().w_full().gap(gap).items_start().children(lists.into_iter().map(|cards| col().grow(1.0).w(0.0).gap(gap).children(cards)));
    let mut stage = col()
        .key("create-preview")
        .w_full()
        .padding(pad)
        .fill(if s.create.dark { c.background } else { c.muted })
        .radius(t.radius_3xl())
        .clip_rounded(t.radius_3xl())
        .child(grid);
    if scrolls {
        stage = stage.scroll(SCROLL);
    }
    stage
}

fn label(t: &Theme, content: &str) -> El {
    text(content.to_string()).font(TextStyle::new(14.0, 500.0).lh(20.0)).color(t.colors.foreground).single_line()
}

fn caption(t: &Theme, content: &str) -> El {
    text(content.to_string()).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(t.colors.muted_foreground).wrap().w_full()
}

/// A one-line muted note.
fn note(t: &Theme, content: &str) -> El {
    text(content.to_string()).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(t.colors.muted_foreground).single_line()
}

/// `UPCOMING`: the small spaced caps over a figure.
fn eyebrow(t: &Theme, content: &str) -> El {
    text(content.to_uppercase()).font(TextStyle::new(12.0, 500.0).lh(16.0)).color(t.colors.muted_foreground).single_line()
}

fn figure(t: &Theme, content: &str, size: f32) -> El {
    text(content.to_string()).font(TextStyle::new(size, 600.0).lh(size * 1.2)).color(t.colors.foreground).single_line()
}

/// A muted item with these lines in it.
fn muted_item(t: &Theme, lines: Vec<El>) -> El {
    Item::new().variant(ItemVariant::Muted).class("w-full").child(ItemContent::new().children(lines).build(t)).build(t)
}

fn contribution_history(t: &Theme, w: f32) -> El {
    let data = [("Dec", 800.0), ("Jan", 1100.0), ("Feb", 900.0), ("Mar", 1300.0), ("Apr", 750.0), ("May", 1400.0)]
        .into_iter()
        .map(|(month, amount)| (month.to_string(), vec![amount]))
        .collect();
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Contribution History").build(t))
                .child(CardDescription::new("Last 6 months of activity").build(t))
                .build(t),
        )
        .child(
            CardContent::new()
                .child(Chart::new(ChartKind::Bar, vec![ChartSeries::new("Contribution", t.colors.chart[1])], data).size(w, 200.0).build(t))
                .build(t),
        )
        .child(
            CardContent::new()
                .child(
                    col()
                        .w_full()
                        .gap(12.0)
                        .child(muted_item(t, vec![eyebrow(t, "Upcoming"), figure(t, "May 25, 2024", 18.0), caption(t, "$1,000 scheduled")]))
                        .child(muted_item(
                            t,
                            vec![eyebrow(t, "Auto-Save Plan"), figure(t, "Accelerated", 18.0), caption(t, "Recurring weekly")],
                        )),
                )
                .build(t),
        )
        .child(CardFooter::new().child(Button::new("View Full Report").class("w-full").build(t)).build(t))
        .build(t)
}

fn payout_threshold(t: &Theme, s: &State, popups: &mut Vec<El>) -> El {
    let c = &s.create;
    let close = Button::icon_only(&icons::X).variant(Variant::Ghost).size(Size::Icon).aria_label("Close").class("bg-muted").build(t);
    let currency = Select::new("create-currency")
        .class("w-full")
        .value(c.currency.as_deref())
        .open(c.currency_open)
        .item("usd", "USD — United States Dollar")
        .item("eur", "EUR — Euro")
        .item("gbp", "GBP — British Pound")
        .on_change(
            |s: &mut State, v: &str| s.create.currency = Some(v.to_string()),
            |s: &mut State, open: bool| s.create.currency_open = open,
        )
        .build(t, popups);
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Payout Threshold").build(t))
                .child(CardDescription::new("Set the minimum balance required before a payout is triggered.").build(t))
                .action(close)
                .build(t),
        )
        .child(
            CardContent::new()
                .child(
                    col()
                        .w_full()
                        .gap(24.0)
                        .child(col().w_full().gap(8.0).child(label(t, "Preferred Currency")).child(currency))
                        .child(
                            col()
                                .w_full()
                                .gap(8.0)
                                .child(
                                    row()
                                        .w_full()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            text("Minimum Payout Amount".to_string())
                                                .font(TextStyle::new(14.0, 500.0).lh(20.0))
                                                .color(t.colors.foreground)
                                                .wrap()
                                                .grow(1.0)
                                                .w(0.0),
                                        )
                                        .child(figure(t, &format!("${:.2}", c.amount), 24.0)),
                                )
                                .child(
                                    Slider::new()
                                        .aria_label("Minimum payout amount")
                                        .min(50.0)
                                        .max(10000.0)
                                        .step(50.0)
                                        .value(c.amount)
                                        .class("w-full")
                                        .on_change(|s: &mut State, v: f32| s.create.amount = v)
                                        .build(t),
                                )
                                .child(row().w_full().justify_between().child(note(t, "$50 (MIN)")).child(note(t, "$10,000 (MAX)"))),
                        )
                        .child(
                            col().w_full().gap(8.0).child(label(t, "Notes")).child(
                                Textarea::new()
                                    .aria_label("Notes")
                                    .value(&c.notes)
                                    .placeholder("Add any notes for this payout configuration...")
                                    .class("min-h-[100px]")
                                    .on_edit(|s: &mut State| &mut s.create.notes)
                                    .build(t),
                            ),
                        ),
                )
                .build(t),
        )
        .child(CardFooter::new().child(Button::new("Save Threshold").class("w-full").build(t)).build(t))
        .build(t)
}

fn savings_targets(t: &Theme) -> El {
    let goal = |name: &str, total: &str, percent: f32, saved: &str| {
        Item::new()
            .variant(ItemVariant::Muted)
            .class("w-full")
            .child(
                ItemContent::new()
                    .child(
                        col()
                            .w_full()
                            .gap(12.0)
                            .child(eyebrow(t, name))
                            .child(figure(t, total, 30.0))
                            .child(Progress::new().value(percent).class("w-full").build(t))
                            .child(
                                row()
                                    .w_full()
                                    .justify_between()
                                    .child(caption(t, &format!("{percent}% achieved")).w(0.0).grow(1.0))
                                    .child(label(t, saved)),
                            ),
                    )
                    .build(t),
            )
            .build(t)
    };
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Savings Targets").build(t))
                .child(CardDescription::new("Active milestones for 2024").build(t))
                .action(Button::new("New Goal").variant(Variant::Outline).size(Size::Sm).build(t))
                .build(t),
        )
        .child(
            CardContent::new()
                .child(col().w_full().gap(12.0).child(goal("Retirement", "$420,000", 65.0, "$273,000")).child(goal(
                    "Real Estate",
                    "$85,000",
                    32.0,
                    "$27,200",
                )))
                .build(t),
        )
        .child(CardFooter::new().child(CardDescription::new("You have not met your targets for this year.").build(t)).build(t))
        .build(t)
}

fn empty_distribute(t: &Theme) -> El {
    Card::new()
        .class("w-full")
        .child(
            CardContent::new()
                .child(
                    col()
                        .w_full()
                        .items_center()
                        .gap(16.0)
                        .padding(16.0)
                        .child(
                            EmptyHeader::new()
                                .child(EmptyMedia::new().variant(EmptyMediaVariant::Icon).icon(&icons::PLUS).build(t))
                                .child(EmptyTitle::new("Distribute Track").build(t))
                                .child(
                                    EmptyDescription::new(
                                        "Upload your first master to start reaching listeners on Spotify, Apple Music, and more.",
                                    )
                                    .build(t),
                                )
                                .build(t),
                        )
                        .child(Button::new("Create Release").build(t)),
                )
                .build(t),
        )
        .build(t)
}

fn claimable_balance(t: &Theme) -> El {
    let line = |name: &str, value: &str, strong: bool| {
        row().w_full().items_center().justify_between().child(caption(t, name).w(0.0).grow(1.0)).child(
            text(value.to_string())
                .font(TextStyle::new(14.0, if strong { 600.0 } else { 500.0 }).lh(20.0))
                .color(t.colors.foreground)
                .single_line(),
        )
    };
    let pending = row()
        .items_center()
        .gap(6.0)
        .child(el().w(8.0).h(8.0).radius(4.0).fill(oklch(0.795, 0.184, 86.047)))
        .child(text("Pending Setup".to_string()).font(TextStyle::new(12.0, 500.0).lh(16.0)).color(t.colors.foreground).single_line());
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardDescription::new("Claimable Balance").build(t))
                .child(figure(t, "$0.00", 48.0))
                .child(Badge::new("").variant(BadgeVariant::Outline).child(pending).build(t))
                .build(t),
        )
        .child(
            CardContent::new()
                .child(muted_item(
                    t,
                    vec![col()
                        .w_full()
                        .gap(12.0)
                        .child(line("Net Royalties", "$0.00", false))
                        .child(line("Processing Fee", "-$0.00", false))
                        .child(Separator::new().build(t))
                        .child(line("Total Ready to Claim", "$0.00 USD", true))],
                ))
                .build(t),
        )
        .child(CardFooter::new().child(CardDescription::new("Once your bank is connected, balances over $10.00 are automatically eligible for monthly distribution on the 15th of each month.").build(t)).build(t))
        .build(t)
}

fn recent_transactions(t: &Theme) -> El {
    let rows = [
        (&icons::CREDIT_CARD, "Blue Bottle Coffee", "Food & Drink", "-$6.50"),
        (&icons::HOUSE, "Whole Foods Market", "Groceries", "-$84.12"),
        (&icons::USER, "Stripe Payout", "Income", "+$1,250.00"),
    ];
    let list = rows.into_iter().map(|(glyph, name, kind, amount)| {
        row()
            .w_full()
            .items_center()
            .gap(12.0)
            .py(10.0)
            .child(
                el().w(40.0)
                    .h(40.0)
                    .radius(t.radius_lg())
                    .fill(t.colors.muted)
                    .center()
                    .child(icon(glyph, 16.0).color(t.colors.foreground)),
            )
            .child(col().grow(1.0).w(0.0).child(label(t, name)).child(caption(t, kind)))
            .child(text(amount.to_string()).font(TextStyle::new(14.0, 600.0).lh(20.0)).color(t.colors.foreground).single_line())
    });
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Recent Transactions").build(t))
                .child(CardDescription::new("Your latest account activity.").build(t))
                .action(Button::new("View All").variant(Variant::Outline).size(Size::Sm).build(t))
                .build(t),
        )
        .child(CardContent::new().child(col().w_full().children(list)).build(t))
        .build(t)
}

fn preferences(t: &Theme, s: &State) -> El {
    let c = &s.create;
    let line = |name: &str, control: El| row().w_full().items_center().justify_between().child(label(t, name)).child(control);
    Card::new()
        .class("w-full")
        .child(
            CardHeader::new()
                .child(CardTitle::new("Preferences").build(t))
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
