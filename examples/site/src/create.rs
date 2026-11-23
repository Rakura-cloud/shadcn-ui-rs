//! The create page (`#/create`), after ui.shadcn.com/create: a dark customizer card on the left, a stage of
//! cards on the right that shows the design on real components, and the Rust theme file as the result.
//!
//! The model is `shadcn_ui_rs::create` (the merging of the registry's variables and the
//! source of the file); this is only the page. Which fields exist follows what a Rune `Theme` can hold: base
//! colour, theme, chart colour, radius and menu accent. The reference's style, fonts and icon library are
//! not part of a Rust theme. A picker opens in place rather than as a side popup: it works the same under a
//! finger, and an open picker cannot end up off screen in a scrolling document.

use rune::{Align, Color, Cursor, El, ScrollSpec, Side, TextEdit, TextStyle, Tx, col, el, icon, oklch, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::create::{self, BASE_COLORS, Config, MenuAccent, RADII};
use shadcn_ui_rs::{Theme, icons};

use super::State;

const SCROLL: ScrollSpec = ScrollSpec { stick_bottom: false };
/// The customizer's width (the reference's `--customizer-width`) and the gap between it and the stage.
const CUSTOMIZER_W: f32 = 224.0;
const GAP: f32 = 24.0;
/// The phone layout's margin and gap, and the width of a field in its sideways row (the reference's).
const PHONE_GAP: f32 = 16.0;
const FIELD_W: f32 = 144.0;
const FIELD_H: f32 = 56.0;
/// The width of a column of the stage's board (the reference's cards).
const COLUMN: f32 = 376.0;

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
    open: Option<Picker>,
    code: bool,
    copied: bool,
    /// The "Open Preset" dialog, the code typed into it, and whether it was refused.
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
            open: None,
            code: false,
            copied: false,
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

    /// For the headless scenes: a made design with a picker open (the scene sets the site dark), and the dialogs.
    pub fn show_dark(&mut self) {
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

/// The page. `wide`: the customizer card on the left and the stage on the right, each scrolling by itself.
/// Otherwise (a phone), as the reference's phone layout: the page is one screen tall (`height`), the stage
/// fills it and scrolls inside (`None`: the window's height), and the customizer is a bar docked under it, its fields in one row that
/// swipes sideways and its list, when one is open, on top of the bar.
pub fn page(theme: &Theme, s: &State, wide: bool, width: f32, height: Option<f32>, layer: &mut Vec<El>) -> El {
    let preview_theme = s.create.config.theme(s.dark_seen.get());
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
            .child(customizer(s, &mut popups).w(CUSTOMIZER_W).h_full())
            .child(stage.grow(1.0).min_w(0.0).h_full())
            .children(popups);
    }
    let stage = stage(&preview_theme, s, width - 2.0 * PHONE_GAP, false, &mut popups);
    let page = col().w_full();
    let page = match height {
        Some(h) => page.h(h),
        None => page.h_full(),
    };
    let bar = bar(s, &mut popups);
    page.gap(PHONE_GAP).px(PHONE_GAP).pt(8.0).pb(PHONE_GAP).child(stage.grow(1.0).min_h(0.0)).child(bar).children(popups)
}

// ---------------------------------------------------------------- the customizer

/// The customizer is dark whatever the page is, as the reference's is.
fn dark() -> Theme {
    Theme::dark()
}

/// On a light page the customizer is a dark card; on a dark page it is the page's own colour, outlined.
fn card_fill(dark_page: bool) -> Color {
    if dark_page { Theme::dark().colors.background } else { oklch(0.269, 0.0, 0.0) }
}

/// The customizer's frame: dark, rounded, outlined on a dark page.
fn panel(s: &State, t: &Theme) -> El {
    col()
        .key("create-customizer")
        .role("group")
        .label("Customize")
        .w_full()
        .fill(card_fill(s.dark_seen.get()))
        .border(1.0, if s.dark_seen.get() { t.colors.border } else { Color::TRANSPARENT })
        .radius(t.radius_2xl())
        .clip_rounded(t.radius_2xl())
}

/// One field of the customizer: what it picks, its label, its current value with a swatch or an icon, and its list.
struct Entry {
    picker: Picker,
    label: &'static str,
    value: Option<String>,
    glyph: Option<&'static rune::Icon>,
    dot: Option<Color>,
    options: Menu,
}

/// The fields, in the reference's order: Menu, then the colours, then radius and menu accent.
fn entries(s: &State) -> Vec<Entry> {
    let cfg = &s.create.config;
    let title_of = |name: &str| create::preset(name).map_or(name.to_string(), |p| p.title.to_string());
    // A swatch: a base colour shows its muted tone, an accent theme its primary (as the reference's dots do).
    let dot = |name: &str| create::color_of(name, true, if BASE_COLORS.contains(&name) { "muted-foreground" } else { "primary" });
    let list = |names: Vec<&'static str>, current: &str, press: fn(&mut State, &'static str)| -> Menu {
        names
            .into_iter()
            .fold(Menu::new(), |menu, name| menu.radio(option(current == name, &title_of(name), move |s: &mut State| press(s, name))))
    };
    let themes: Vec<&'static str> = create::themes_for(cfg.base_color).map(|p| p.name).collect();
    let radius_options = RADII.iter().fold(Menu::new(), |menu, &(name, label, _)| {
        menu.radio(option(cfg.radius == name, label, move |s: &mut State| s.create.config.radius = name))
    });
    let accent_options =
        [(MenuAccent::Subtle, "Subtle"), (MenuAccent::Bold, "Bold")].into_iter().fold(Menu::new(), |menu, (accent, label)| {
            menu.radio(option(cfg.menu_accent == accent, label, move |s: &mut State| s.create.config.menu_accent = accent))
        });
    let menu_options = Menu::new()
        .label("Appearance")
        .radio(option(!s.dark_seen.get(), "Light", |s: &mut State| s.dark = Some(false)))
        .radio(option(s.dark_seen.get(), "Dark", |s: &mut State| s.dark = Some(true)))
        .separator()
        .item(MenuItem::new("Reset").on_press(|s: &mut State| {
            let seed = s.create.seed;
            s.create = CreateState::new(seed);
        }));
    let entry = |picker, label, value: Option<String>, glyph, dot, options| Entry { picker, label, value, glyph, dot, options };
    vec![
        entry(Picker::Menu, "Menu", None, Some(&icons::MENU), None, menu_options),
        entry(
            Picker::Base,
            "Base Color",
            Some(title_of(cfg.base_color)),
            None,
            dot(cfg.base_color),
            list(BASE_COLORS.to_vec(), cfg.base_color, |s, n| set_base(&mut s.create.config, n)),
        ),
        entry(
            Picker::Theme,
            "Theme",
            Some(title_of(cfg.theme)),
            None,
            dot(cfg.theme),
            list(themes.clone(), cfg.theme, |s, n| s.create.config.theme = n),
        ),
        entry(
            Picker::Chart,
            "Chart Color",
            Some(title_of(cfg.chart_color)),
            None,
            dot(cfg.chart_color),
            list(themes, cfg.chart_color, |s, n| s.create.config.chart_color = n),
        ),
        entry(Picker::Radius, "Radius", RADII.iter().find(|r| r.0 == cfg.radius).map(|r| r.1.to_string()), None, None, radius_options),
        entry(
            Picker::Accent,
            "Menu Accent",
            Some((if cfg.menu_accent == MenuAccent::Bold { "Bold" } else { "Subtle" }).to_string()),
            None,
            None,
            accent_options,
        ),
    ]
}

/// The button under the fields that shuffles the design.
fn shuffle(t: &Theme, phone: bool) -> El {
    Button::new("Shuffle")
        .variant(Variant::Ghost)
        .class(if phone { "flex-1 border border-input" } else { "w-full border border-input" })
        .on_press(|s: &mut State| s.create.shuffle())
        .build(t)
}

fn get_code(t: &Theme, phone: bool) -> El {
    Button::new("Get Code")
        .class(if phone { "flex-1" } else { "w-full" })
        .on_press(|s: &mut State| {
            s.create.code = true;
            s.create.copied = false;
        })
        .build(t)
}

/// The wide customizer: a card of fields in groups that scrolls, and the buttons fixed under them.
fn customizer(s: &State, popups: &mut Vec<El>) -> El {
    let t = dark();
    let mut fields: Vec<El> = entries(s).into_iter().map(|e| picker(&t, s, e, false, popups).w_full()).collect();
    let colours: Vec<El> = fields.drain(1..4).collect();
    let rest: Vec<El> = fields.drain(1..).collect();
    let fields = col().w_full().child(group(&t, fields)).child(group(&t, colours)).child(group(&t, rest));
    let fields = col().w_full().grow(1.0).min_h(0.0).scroll(SCROLL).child(fields);
    let footer = col().w_full().child(group(&t, vec![shuffle(&t, false)])).child(group(&t, vec![get_code(&t, false)]));
    panel(s, &t).child(fields).child(footer)
}

/// The phone customizer: the fields in a row that swipes sideways, and one row of buttons. Get Code is in it
/// too: on the reference's phone layout the export is in the header, here it is the point.
fn bar(s: &State, popups: &mut Vec<El>) -> El {
    let t = dark();
    let strip = row().gap(8.0).children(entries(s).into_iter().map(|e| picker(&t, s, e, true, popups)));
    let buttons = vec![shuffle(&t, true), get_code(&t, true)];
    // Two-way, not `scroll_x`: a page hands a horizontal-only scroller to the browser, whose scroller then takes
    // the taps meant for the fields under it. Rune keeps this one, so a tap presses a field and a drag scrolls.
    panel(s, &t)
        .child(el().key("create-strip").w_full().h(FIELD_H + 24.0).scroll_xy().child(strip.padding(12.0)))
        .child(el().w_full().h(1.0).fill(t.colors.border))
        .child(row().w_full().gap(8.0).padding(12.0).children(buttons))
}

/// A block of the customizer: its children with 12 pt around them, and a 1 pt line under it.
fn group(t: &Theme, children: Vec<El>) -> El {
    col().w_full().child(col().w_full().padding(12.0).gap(8.0).children(children)).child(el().w_full().h(1.0).fill(t.colors.border))
}

/// A field: its button, and its choices in a dark dropdown menu (the reference's popups) that opens beside the
/// customizer, or above the bar on a phone. The menu is modal, so a press outside it (another field too) only
/// closes it.
fn picker(t: &Theme, s: &State, entry: Entry, phone: bool, popups: &mut Vec<El>) -> El {
    let which = entry.picker;
    let head = head(t, &s.create, &entry);
    DropdownMenu::new(format!("create-menu-{}", entry.label))
        .open(s.create.open == Some(which))
        .side(if phone { Side::Top } else { Side::Right })
        .align(Align::Start)
        .side_offset(8.0)
        .class("min-w-48")
        .trigger(if phone { head.w(FIELD_W) } else { head.w_full() })
        .menu(entry.options)
        .on_open_change(move |s: &mut State, open| s.create.open = open.then_some(which))
        .build(t, popups)
}

/// A field's button: its label and current value (and swatch or icon); a press opens or closes its list.
fn head(t: &Theme, state: &CreateState, entry: &Entry) -> El {
    let c = &t.colors;
    let (picker, label) = (entry.picker, entry.label);
    let open = state.open == Some(picker);
    let mut text_col = col().grow(1.0).min_w(0.0);
    match &entry.value {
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
                .child(text(value.clone()).font(TextStyle::new(14.0, 500.0).lh(20.0)).color(c.foreground).single_line().a11y_hidden());
        }
    }
    row()
        .key(format!("create-field-{label}"))
        .role("button")
        .label(format!("{label}{}", entry.value.as_ref().map(|v| format!(": {v}")).unwrap_or_default()))
        .cursor(Cursor::Pointer)
        .focusable(true)
        .items_center()
        .gap(8.0)
        .px(12.0)
        .py(8.0)
        .min_h(FIELD_H)
        .radius(t.radius_lg())
        .border(1.0, c.input)
        .border_layout()
        .fill(if open { oklch(0.31, 0.0, 0.0) } else { Color::TRANSPARENT })
        .hover(oklch(0.31, 0.0, 0.0))
        .child(text_col)
        .children(entry.dot.map(|color| el().w(16.0).h(16.0).radius(8.0).fill(color)))
        .children(entry.glyph.map(|g| icon(g, 16.0).color(c.foreground).a11y_hidden()))
}

/// One choice of a field's menu, checked when it is the current one.
fn option(selected: bool, label: &str, press: impl Fn(&mut State) + 'static) -> MenuRadioItem {
    MenuRadioItem::new(label, selected).on_press(press)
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
}

// ---------------------------------------------------------------- the stage

/// The stage: the design's cards on a muted surface, in the design's own theme, as a board wider and taller
/// than the stage that pans both ways (the reference's preview): columns of cards of one width, in its order.
fn stage(t: &Theme, s: &State, width: f32, wide: bool, popups: &mut Vec<El>) -> El {
    let c = &t.colors;
    let (pad, gap) = if wide { (40.0, 46.0) } else { (20.0, 16.0) };
    // A phone shows one whole column, as the reference's does.
    let column = if wide { COLUMN } else { COLUMN.min(width - 2.0 * pad) };
    // A card's content is 24 pt in from each side.
    let w = column - 48.0;
    let columns = [
        vec![contribution_history(t, w), empty_distribute(t)],
        vec![payout_threshold(t, s, popups), claimable_balance(t), preferences(t, s)],
        vec![savings_targets(t), recent_transactions(t)],
    ];
    let board = row()
        .gap(gap)
        .items_start()
        .padding(pad)
        .children(columns.into_iter().map(|cards| col().w(column).gap(gap).children(cards.into_iter().map(|card| card.w(column)))));
    col()
        .key("create-preview")
        .w_full()
        .fill(if s.dark_seen.get() { c.background } else { c.muted })
        .border(1.0, if s.dark_seen.get() { c.border } else { Color::TRANSPARENT })
        // The stage keeps the default rounding whatever radius is picked, as the reference's does.
        .radius(Theme::light().radius_3xl())
        .clip_rounded(Theme::light().radius_3xl())
        .child(el().key("create-board").w_full().h_full().scroll_xy().child(board))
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
                .child(
                    Chart::new(ChartKind::Bar, vec![ChartSeries::new("Contribution", t.colors.chart[1])], data)
                        .size(w, 200.0)
                        .legend(false)
                        .build(t),
                )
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
        .child(
            CardFooter::new().child(CardDescription::new("You have not met your targets for this year.").class("w-full").build(t)).build(t),
        )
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
        .child(CardFooter::new().child(CardDescription::new("Once your bank is connected, balances over $10.00 are automatically eligible for monthly distribution on the 15th of each month.").class("w-full").build(t)).build(t))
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
