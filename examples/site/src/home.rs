//! The landing page: what this is, and a small crate-release app made of the library's components. The app is
//! one piece of state, so its cards work on each other: publishing adds a release, a picked date schedules it.

use rune::{Align, Color, El, Live, Span, Spring, TextEdit, TextStyle, Transition, Tx, col, el, icon, oklch, rich, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::{Theme, icons};

use super::{PAGES, REPO, Route, State, code_box, crawl, find, go, heading, peek, swarm, web};

/// The crate the demo publishes.
const CRATE: &str = "gravel";
/// Seconds an upload takes, and a toast stays.
const UPLOAD: f64 = 2.4;
const TOAST: f64 = 4.0;
/// shortcut: the releases card shows the newest six; a longer list needs a scroll area.
const SHOWN: usize = 6;
const GAP: f32 = 24.0;
/// The parts of the page that make an entrance: three in the hero, six cards, the code.
const PARTS: usize = 10;
const CHART: usize = 4;
const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
const CHANNELS: [&str; 3] = ["Stable", "Beta", "Nightly"];
const ROLES: [&str; 3] = ["Owner", "Publisher", "Reader"];
const TARGETS: [&str; 4] = ["x86_64-unknown-linux-gnu", "aarch64-apple-darwin", "x86_64-pc-windows-msvc", "wasm32-unknown-unknown"];
const DAYS: [(&str, f32); 7] =
    [("Mon", 412.0), ("Tue", 508.0), ("Wed", 467.0), ("Thu", 621.0), ("Fri", 549.0), ("Sat", 203.0), ("Sun", 178.0)];
const WEEKS: [(&str, f32); 6] = [("W1", 1840.0), ("W2", 2105.0), ("W3", 1977.0), ("W4", 2460.0), ("W5", 2718.0), ("W6", 2938.0)];

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Live,
    Yanked,
    Scheduled(Date),
}

struct Release {
    version: String,
    channel: &'static str,
    notes: String,
    status: Status,
}

pub struct HomeState {
    version: TextEdit,
    channel: usize,
    channel_open: bool,
    notes: TextEdit,
    dry_run: bool,
    /// When the running upload started, and how far it is (0 to 100).
    upload: Option<f64>,
    progress: f32,
    /// Newest first.
    releases: Vec<Release>,
    menu: Option<usize>,
    /// The release whose notes are shown, and the one about to be yanked. The index outlives the closing
    /// dialog, which still draws its text while it fades.
    notes_of: usize,
    notes_open: bool,
    yank: usize,
    yank_open: bool,
    today: Date,
    month: Date,
    day: Option<Date>,
    by_week: bool,
    chart: ChartKind,
    hover: Option<usize>,
    owners: Vec<(String, usize)>,
    owner_menu: Option<usize>,
    invite: TextEdit,
    targets: [bool; 4],
    jobs: f32,
    toasts: Vec<(u32, String, f64)>,
    next_toast: u32,
    clicks: u32,
    entrances: Vec<Entrance>,
    /// The chart has been on screen: its bars rise then.
    charted: bool,
}

/// Where a part of the page waits before it is first seen: a little lower, and transparent.
struct Entrance {
    offset: Live<[f32; 2]>,
    opacity: Live<f32>,
}

impl HomeState {
    pub fn new(motion: bool) -> HomeState {
        let today = web::today();
        let release =
            |version: &str, channel, notes: &str, status| Release { version: version.into(), channel, notes: notes.into(), status };
        HomeState {
            version: TextEdit::new("0.4.0"),
            channel: 0,
            channel_open: false,
            notes: TextEdit::new(""),
            dry_run: false,
            upload: None,
            progress: 0.0,
            releases: vec![
                release("0.3.2", "Stable", "Fixes a panic when the config file is empty.", Status::Live),
                release("0.3.1", "Stable", "Broke --quiet on Windows. Use 0.3.2.", Status::Yanked),
                release("0.3.0-beta.1", "Beta", "Adds the watch command.", Status::Live),
            ],
            menu: None,
            notes_of: 0,
            notes_open: false,
            yank: 0,
            yank_open: false,
            today,
            month: today.first_of_month(),
            day: None,
            by_week: false,
            chart: ChartKind::Bar,
            hover: None,
            owners: vec![("mara-lind".into(), 0), ("tobiade".into(), 1), ("yuki".into(), 2)],
            owner_menu: None,
            invite: TextEdit::new(""),
            targets: [true, true, true, false],
            jobs: 2.0,
            toasts: Vec::new(),
            next_toast: 0,
            clicks: 0,
            entrances: (0..PARTS)
                .map(|_| if motion { (28.0, 0.0) } else { (0.0, 1.0) })
                .map(|(y, opacity)| Entrance { offset: Live::new([0.0, y]), opacity: Live::new(opacity) })
                .collect(),
            charted: !motion,
        }
    }

    /// A popup that belongs to the whole window is open (a toast is not one).
    pub fn popup_open(&self) -> bool {
        self.channel_open || self.menu.is_some() || self.owner_menu.is_some() || self.notes_open || self.yank_open
    }

    /// The reader left the page with one open.
    pub fn close_popups(&mut self) {
        (self.menu, self.owner_menu) = (None, None);
        (self.channel_open, self.notes_open, self.yank_open) = (false, false, false);
    }

    /// For the headless scenes.
    pub fn show_menu(&mut self) {
        self.menu = Some(0);
    }

    fn toast(&mut self, message: String, clock: f64) {
        self.next_toast += 1;
        self.toasts.push((self.next_toast, message, clock + TOAST));
    }

    /// What is wrong with the typed version, if anything.
    fn version_error(&self) -> Option<&'static str> {
        let version = &self.version.text;
        let mut parts = 0;
        let digits = version.split('.').all(|p| {
            parts += 1;
            p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u32>().is_ok()
        });
        if !digits || parts != 3 {
            Some("Use three numbers, like 0.4.0.")
        } else if self.releases.iter().any(|r| r.version == *version) {
            Some("This version is taken.")
        } else {
            None
        }
    }

    /// The Publish button: a dry run and a scheduled release are done at once, an upload takes a moment.
    fn publish(&mut self, clock: f64) {
        if self.upload.is_some() || self.version_error().is_some() {
            return;
        }
        let version = self.version.text.to_string();
        if self.dry_run {
            self.toast(format!("{CRATE} {version} is ready to publish"), clock);
        } else if let Some(day) = self.day.take() {
            self.toast(format!("{CRATE} {version} goes out on {}", short(day)), clock);
            self.add_release(Status::Scheduled(day));
        } else {
            self.upload = Some(clock);
            self.progress = 0.0;
        }
    }

    /// Moves the form's contents to the top of the list and suggests the next version.
    fn add_release(&mut self, status: Status) {
        let version = self.version.text.to_string();
        let next =
            version.rsplit_once('.').and_then(|(head, patch)| Some(format!("{head}.{}", patch.parse::<u64>().ok()?.checked_add(1)?)));
        let notes = self.notes.text.trim().to_string();
        self.releases.insert(0, Release { version, channel: CHANNELS[self.channel], notes, status });
        // An upload can end while a menu or dialog is open: it stays on its release, now one further down.
        self.menu = self.menu.map(|i| i + 1).filter(|i| *i < SHOWN);
        self.notes_of += 1;
        self.yank += 1;
        self.version = TextEdit::new(next.unwrap_or_default());
        self.notes = TextEdit::new("");
    }

    fn invite(&mut self) {
        let name = self.invite.text.trim().to_string();
        if !name.is_empty() && !self.owners.iter().any(|(n, _)| *n == name) {
            self.owners.push((name, 2));
            self.invite = TextEdit::new("");
        }
    }

    /// Runs the upload and drops old toasts; true when something changed.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        if let Some(start) = self.upload {
            changed = true;
            self.progress = ((clock - start) / UPLOAD * 100.0).clamp(0.0, 100.0) as f32;
            if clock - start >= UPLOAD {
                self.upload = None;
                self.toast(format!("{CRATE} {} published", self.version.text), clock);
                self.add_release(Status::Live);
                // Nothing pressed caused this commit, and the new row should still slide in.
                tx.animated();
            } else {
                tx.wake_at(clock + 0.1);
            }
        }
        let before = self.toasts.len();
        self.toasts.retain(|t| t.2 > clock);
        if let Some(next) = self.toasts.iter().map(|t| t.2).reduce(f64::min) {
            tx.wake_at(next);
        }
        changed || self.toasts.len() != before
    }
}

fn short(d: Date) -> String {
    format!("{} {}", MONTHS[d.month as usize - 1], d.day)
}

/// 12345 as "12,345".
fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

pub fn page(theme: &Theme, s: &State, width: f32, layer: &mut Vec<El>) -> El {
    // The library's own theme with one colour changed: rust.
    let theme = &theme.primary(rust()).primary_foreground(oklch(0.985, 0.0, 0.0)).ring(rust());
    let c = &theme.colors;
    let pad = if width >= 1024.0 { 24.0 } else { 20.0 };
    let inner = width.min(1440.0) - 2.0 * pad;
    let large = width >= 900.0;
    let count = PAGES.iter().filter(|p| p.group == "Components").count();
    let enter = |part: usize, slow: f32, child: El| enter(&s.home, part, slow, child);

    let size = if width >= 1280.0 {
        92.0
    } else if large {
        68.0
    } else {
        52.0
    };
    let title = "shadcn/ui,\noxidized";
    let oxidized = Span::new(title.len() - "oxidized".len(), title.len()).color(accent(theme));
    let words = col()
        .child(enter(
            0,
            0.7,
            // Ferris looks over the low letters "cn", painted before them, its lower edge hidden by their tops.
            el().w_full()
                .child(el().absolute(size * 2.13, size * 0.42 - peek::H).child(peek::window(s, theme.dark, peek::HEADLINE, false)))
                .child(
                    rich(title, vec![oxidized])
                        .font(TextStyle::new(size, 600.0).lh(size).tracking(-0.045))
                        .color(c.foreground)
                        .w_full()
                        .role("heading")
                        .level(1)
                        // Selectable text would take a phone's tap from Ferris behind it.
                        .unselectable(),
                ),
        ))
        .child(enter(
            1,
            0.85,
            text(format!("{count} components for Rune, a Rust UI framework. They run in native windows and in the browser."))
                .font(TextStyle::new(18.0, 400.0).lh(28.0))
                .color(c.muted_foreground)
                .wrap()
                .w_full()
                .max_w(440.0)
                .mt(24.0),
        ))
        .child(enter(
            2,
            1.0,
            row()
                .gap(12.0)
                .mt(32.0)
                .child(Button::new("Get started").size(Size::Lg).on_press(go(find("getting-started"))).build(theme))
                .child(Button::new("Components").size(Size::Lg).variant(Variant::Outline).on_press(go(Route::Components)).build(theme)),
        ));
    let hero = if large {
        let art = (inner * 0.5).min(swarm::W);
        row().w(inner).items_center().gap(40.0).py(64.0).child(words.w(0.0).grow(1.0)).child(swarm::view(&s.swarm, art))
    } else {
        col().w(inner).pt(40.0).pb(56.0).gap(48.0).items_center().child(words.w_full()).child(swarm::view(&s.swarm, inner.min(swarm::W)))
    };

    let board = board(theme, s, inner, layer, |part, card| {
        // Cards side by side don't arrive as one block: each column a little after the one before it.
        enter(part, 0.7 + 0.15 * (part % 3) as f32, peek::behind(s, theme.dark, peek::CARDS + part, 28.0, 0.0, card))
    });

    let center = |child: El| row().w_full().justify_center().child(child);
    col()
        .key(crawl::PAGE)
        .w_full()
        .child(center(hero))
        .child(center(board))
        .child(enter(9, 0.8, center(code(theme, s, inner, large))).mt(if large { 112.0 } else { 72.0 }))
        .child(center(footer(theme, s, inner).mt(if large { 112.0 } else { 72.0 })))
        .child(crawl::view(theme.dark, &s.crawl))
}

/// The release app in `theme`, `inner` points wide, and its toasts. `dress` gets each card with its part's number.
fn board(theme: &Theme, s: &State, inner: f32, layer: &mut Vec<El>, dress: impl Fn(usize, El) -> El) -> El {
    let columns = if inner >= 1032.0 {
        3
    } else if inner >= 680.0 {
        2
    } else {
        1
    };
    let w = (inner - GAP * (columns - 1) as f32) / columns as f32;
    let h = &s.home;
    let publish = dress(3, publish(theme, h, layer));
    let downloads = dress(CHART, downloads(theme, h, w - 48.0));
    let releases = dress(7, releases(theme, h, layer));
    let schedule = dress(5, schedule(theme, h));
    let owners = dress(8, owners(theme, h, layer));
    let build = dress(6, build(theme, h));
    let cards = match columns {
        3 => vec![vec![publish, build], vec![downloads, releases], vec![schedule, owners]],
        2 => vec![vec![publish, build, schedule], vec![downloads, releases, owners]],
        _ => vec![vec![publish, downloads, releases, schedule, owners, build]],
    };

    let toasts = h.toasts.iter().map(|(id, message, _)| {
        let id = *id;
        Toast::new(format!("home-toast-{id}"), message.clone())
            .kind(ToastKind::Success)
            .on_dismiss(move |s: &mut State| s.home.toasts.retain(|t| t.0 != id))
    });
    Toaster::new().toasts(toasts).build(theme, layer);

    row().w(inner).gap(GAP).items_start().children(cards.into_iter().map(|cards| col().w(w).gap(GAP).children(cards)))
}

/// Dark enough for white text on it.
fn rust() -> Color {
    oklch(0.56, 0.15, 42.0)
}

/// Rust as text and as a mark.
fn accent(theme: &Theme) -> Color {
    if theme.dark { oklch(0.67, 0.15, 45.0) } else { rust() }
}

/// Holds a part of the page back until the reader gets to it, then lets it rise into place over `slow` seconds.
fn enter(h: &HomeState, part: usize, slow: f32, child: El) -> El {
    let Entrance { offset, opacity } = &h.entrances[part];
    // Half of an element has to show before it counts as seen, which is late for a tall card: marks along its height
    // stand for it. The top one comes first on the way down; the others are for a reader who lands in the middle.
    let mark = |_| {
        el().w(1.0).h(48.0).on_visible(move |s: &mut State, on: bool, tx: &mut Tx| {
            if !on || s.home.entrances[part].opacity.get() == 1.0 {
                return tx.live_only();
            }
            s.home.entrances[part].offset.set([0.0, 0.0]);
            s.home.entrances[part].opacity.set(1.0);
            if part == CHART {
                s.home.charted = true;
                tx.animated();
            } else {
                tx.live_only();
            }
        })
    };
    col()
        .w_full()
        .child(child)
        .child(col().absolute(0.0, 0.0).h_full().justify_between().a11y_hidden().children((0..4).map(mark)))
        .live_offset(offset.smooth(Spring::new(slow, 0.0)))
        .live_opacity(opacity.smooth(Spring::new(slow, 0.0)))
}

fn card(theme: &Theme, title: &str, description: String, action: Option<El>, body: Vec<El>) -> El {
    let mut header = CardHeader::new().child(CardTitle::new(title).build(theme)).child(CardDescription::new(description).build(theme));
    if let Some(action) = action {
        header = header.action(action);
    }
    Card::new()
        .class("w-full")
        .child(header.build(theme))
        .child(CardContent::new().child(col().w_full().gap(20.0).children(body)).build(theme))
        .build(theme)
}

fn label(theme: &Theme, content: &str) -> El {
    text(content.to_string()).font(TextStyle::new(14.0, 500.0).lh(20.0)).color(theme.colors.foreground).single_line()
}

fn note(theme: &Theme, content: String) -> El {
    text(content).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.muted_foreground).single_line()
}

fn publish(theme: &Theme, h: &HomeState, layer: &mut Vec<El>) -> El {
    let busy = h.upload.is_some();
    let error = h.version_error().filter(|_| !busy);
    let mut version = Field::new().child(field_label("Version").build(theme)).child(
        Input::new()
            .aria_label("Version")
            .value(&h.version)
            .invalid(error.is_some())
            .disabled(busy)
            .on_edit(|s: &mut State| &mut s.home.version)
            .on_submit(|s: &mut State, tx: &mut Tx| submit(s, tx))
            .build(theme)
            .key("home-version"),
    );
    if let Some(error) = error {
        version = version.child(FieldError::new(error).build(theme));
    }
    let mut channel = Select::new("home-channel").class("w-full").value(Some(CHANNELS[h.channel])).open(h.channel_open).disabled(busy);
    for c in CHANNELS {
        channel = channel.item(c, c);
    }
    let channel = channel
        .on_change(
            |s: &mut State, v: &str| s.home.channel = CHANNELS.iter().position(|c| *c == v).unwrap_or(0),
            |s: &mut State, open: bool| s.home.channel_open = open,
        )
        .build(theme, layer);
    let channel = Field::new().child(field_label("Channel").build(theme)).child(channel).build(theme);
    let notes = Field::new()
        .child(field_label("Release notes").build(theme))
        .child(
            Textarea::new()
                .aria_label("Release notes")
                .value(&h.notes)
                .placeholder("What changed?")
                .disabled(busy)
                .class("min-h-20")
                .on_edit(|s: &mut State| &mut s.home.notes)
                .build(theme)
                .key("home-notes"),
        )
        .build(theme);
    let dry_run = row()
        .items_center()
        .gap(8.0)
        .child(
            Checkbox::new()
                .aria_label("Dry run")
                .checked(h.dry_run)
                .disabled(busy)
                .on_toggle(|s: &mut State, on: bool| s.home.dry_run = on)
                .build(theme),
        )
        .child(Label::new("Dry run").disabled(busy).on_press(|s: &mut State| s.home.dry_run ^= s.home.upload.is_none()).build(theme));
    let action = match h.day {
        _ if busy => "Publishing".to_string(),
        _ if h.dry_run => "Check package".to_string(),
        Some(day) => format!("Schedule for {}", short(day)),
        None => "Publish".to_string(),
    };
    let button = Button::new(action)
        .class("w-full")
        .disabled(busy || error.is_some())
        .on_press_tx(|s: &mut State, tx: &mut Tx| submit(s, tx))
        .build(theme);
    let mut body = vec![
        row()
            .w_full()
            .gap(12.0)
            .items_start()
            .child(col().w(0.0).grow(1.0).child(version.build(theme)))
            .child(col().w(0.0).grow(1.0).child(channel)),
        notes,
        dry_run,
        button,
    ];
    if busy {
        body.push(Progress::new().value(h.progress).class("w-full").build(theme));
    }
    card(theme, &format!("Publish {CRATE}"), "A made-up crate, so publish freely.".into(), None, body)
}

fn submit(s: &mut State, tx: &mut Tx) {
    s.home.publish(tx.clock());
    tx.wake_at(tx.clock() + 0.1);
}

fn downloads(theme: &Theme, h: &HomeState, w: f32) -> El {
    let data: &[(&str, f32)] = if h.by_week { &WEEKS } else { &DAYS };
    let total: f32 = data.iter().map(|d| d.1).sum();
    let period = if h.by_week { "in the last six weeks" } else { "in the last seven days" };
    let tabs = Tabs::new(if h.by_week { "weeks" } else { "days" })
        .trigger("days", "Days")
        .trigger("weeks", "Weeks")
        .on_change(|s: &mut State, v: &str, _| {
            s.home.by_week = v == "weeks";
            s.home.hover = None;
        })
        .build(theme);
    let kind =
        |name: &str, kind: ChartKind| Toggle::new(name).pressed(h.chart == kind).on_toggle(move |s: &mut State, _| s.home.chart = kind);
    let kinds = ToggleGroup::new()
        .variant(ToggleVariant::Outline)
        .item(kind("Bar", ChartKind::Bar))
        .item(kind("Line", ChartKind::Line))
        .item(kind("Area", ChartKind::Area))
        .build(theme);
    let chart = Chart::new(
        h.chart,
        vec![ChartSeries::new("Downloads", accent(theme))],
        data.iter().map(|(l, v)| (l.to_string(), vec![*v])).collect(),
    )
    .size(w, 200.0)
    .margin_x(16.0)
    .legend(false)
    .active(h.hover)
    .on_active(|s: &mut State, i: Option<usize>| s.home.hover = i)
    .build(theme);
    let controls = row().w_full().items_center().justify_between().gap(8.0).child(tabs).child(kinds);
    card(
        theme,
        "Downloads",
        format!("{} {period}", thousands(total as u32)),
        None,
        vec![controls, el().w(w).h(200.0).children(h.charted.then_some(chart))],
    )
}

fn releases(theme: &Theme, h: &HomeState, layer: &mut Vec<El>) -> El {
    let latest = h.releases.iter().position(|r| r.status == Status::Live && r.channel == "Stable");
    let mut list = col().w_full().gap(12.0);
    for (i, r) in h.releases.iter().enumerate().take(SHOWN) {
        let badge = match r.status {
            Status::Yanked => Some(Badge::new("Yanked").variant(BadgeVariant::Destructive)),
            Status::Scheduled(day) => Some(Badge::new(short(day)).variant(BadgeVariant::Outline)),
            Status::Live => (Some(i) == latest).then(|| Badge::new("Latest").variant(BadgeVariant::Secondary)),
        };
        let yanked = r.status == Status::Yanked;
        let change = match r.status {
            Status::Yanked => MenuItem::new("Restore").on_press(move |s: &mut State| s.home.releases[i].status = Status::Live),
            Status::Scheduled(_) => MenuItem::new("Cancel release").on_press(move |s: &mut State| {
                s.home.releases.remove(i);
            }),
            Status::Live => MenuItem::new("Yank...").destructive().on_press(move |s: &mut State| {
                s.home.yank = i;
                s.home.yank_open = true;
            }),
        };
        let menu = DropdownMenu::new(format!("home-release-{i}"))
            .open(h.menu == Some(i))
            .align(Align::End)
            .trigger(
                Button::icon_only(&icons::ELLIPSIS)
                    .variant(Variant::Ghost)
                    .size(Size::IconSm)
                    .aria_label(format!("Actions for {}", r.version))
                    .build(theme),
            )
            .menu(
                Menu::new()
                    .item(MenuItem::new("Release notes").on_press(move |s: &mut State| {
                        s.home.notes_of = i;
                        s.home.notes_open = true;
                    }))
                    .item(change),
            )
            .on_open_change(move |s: &mut State, open: bool| s.home.menu = open.then_some(i))
            .build(theme, layer);
        let version = label(theme, &r.version).color(if yanked { theme.colors.muted_foreground } else { theme.colors.foreground });
        list = list.child(
            row()
                .key(format!("release-{}", r.version))
                .transition(Transition::opacity().combined(Transition::offset(0.0, -20.0)))
                .w_full()
                .items_center()
                .gap(12.0)
                .child(col().w(0.0).grow(1.0).child(version).child(note(theme, r.channel.to_string())))
                .children(badge.map(|b| b.build(theme)))
                .child(menu),
        );
    }

    if let Some(r) = h.releases.get(h.notes_of) {
        let notes = if r.notes.is_empty() { "No notes for this release.".to_string() } else { r.notes.clone() };
        Dialog::new("home-notes-dialog")
            .aria_label("Release notes")
            .open(h.notes_open)
            .on_close(|s: &mut State| s.home.notes_open = false)
            .child(
                DialogHeader::new()
                    .child(DialogTitle::new(format!("{CRATE} {}", r.version)).build(theme))
                    .child(DialogDescription::new(notes).build(theme))
                    .build(theme),
            )
            .build(theme, layer);
    }
    if let Some(r) = h.releases.get(h.yank) {
        AlertDialog::new("home-yank")
            .aria_label("Yank this release?")
            .open(h.yank_open)
            .on_close(|s: &mut State| s.home.yank_open = false)
            .child(
                AlertDialogHeader::new()
                    .child(AlertDialogTitle::new(format!("Yank {CRATE} {}?", r.version)).build(theme))
                    .child(AlertDialogDescription::new("New projects can't depend on it. Existing lockfiles keep working.").build(theme))
                    .build(theme),
            )
            .child(
                AlertDialogFooter::new()
                    .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut State| s.home.yank_open = false).build(theme))
                    .child(
                        Button::new("Yank")
                            .variant(Variant::Destructive)
                            .on_press(|s: &mut State| {
                                s.home.yank_open = false;
                                let i = s.home.yank;
                                s.home.releases[i].status = Status::Yanked;
                            })
                            .build(theme),
                    )
                    .build(theme),
            )
            .build(theme, layer);
    }
    card(
        theme,
        "Releases",
        format!("{} published versions", h.releases.iter().filter(|r| !matches!(r.status, Status::Scheduled(_))).count()),
        None,
        vec![list],
    )
}

fn schedule(theme: &Theme, h: &HomeState) -> El {
    let today = h.today;
    let calendar = Calendar::new(h.month)
        .key("home-calendar")
        .today(today)
        .selected(h.day)
        .disabled(move |d| d <= today)
        .class("bg-transparent p-0")
        .on_select(|s: &mut State, day: Date| s.home.day = if s.home.day == Some(day) { None } else { Some(day) })
        .on_month_change(|s: &mut State, month: Date| s.home.month = month)
        .build(theme);
    let text = h.day.map_or("Pick a day to publish later.".to_string(), |d| format!("The next version goes out on {}.", short(d)));
    card(theme, "Schedule", text, None, vec![row().w_full().justify_center().child(calendar)])
}

fn owners(theme: &Theme, h: &HomeState, layer: &mut Vec<El>) -> El {
    let mut list = col().w_full().gap(12.0);
    for (i, (name, role)) in h.owners.iter().enumerate() {
        let mut menu = Menu::new();
        for (r, title) in ROLES.iter().enumerate() {
            menu = menu.radio(MenuRadioItem::new(*title, r == *role).on_press(move |s: &mut State| s.home.owners[i].1 = r));
        }
        let menu = menu.separator().item(MenuItem::new("Remove").destructive().on_press(move |s: &mut State| {
            s.home.owners.remove(i);
        }));
        let role = DropdownMenu::new(format!("home-owner-{i}"))
            .open(h.owner_menu == Some(i))
            .align(Align::End)
            .trigger(
                Button::new(ROLES[*role])
                    .variant(Variant::Outline)
                    .size(Size::Sm)
                    .aria_label(format!("Role of {name}: {}", ROLES[*role]))
                    .child(icon(&icons::CHEVRON_DOWN, 16.0).color(theme.colors.muted_foreground))
                    .build(theme),
            )
            .menu(menu)
            .on_open_change(move |s: &mut State, open: bool| s.home.owner_menu = open.then_some(i))
            .build(theme, layer);
        let initials: String = name.chars().take(2).collect::<String>().to_uppercase();
        list = list.child(
            row()
                .key(format!("owner-{name}"))
                .transition(Transition::opacity().combined(Transition::offset(0.0, -20.0)))
                .w_full()
                .items_center()
                .gap(12.0)
                .child(Avatar::new().child(AvatarFallback::new(initials).build(theme)).build(theme))
                .child(col().w(0.0).grow(1.0).child(label(theme, name)))
                .child(role),
        );
    }
    let invite = row()
        .w_full()
        .gap(8.0)
        .child(
            col().w(0.0).grow(1.0).child(
                Input::new()
                    .aria_label("GitHub user")
                    .value(&h.invite)
                    .placeholder("GitHub user")
                    .on_edit(|s: &mut State| &mut s.home.invite)
                    .on_submit(|s: &mut State, _: &mut Tx| s.home.invite())
                    .build(theme)
                    .key("home-invite"),
            ),
        )
        .child(
            Button::new("Add")
                .variant(Variant::Secondary)
                .disabled(h.invite.text.trim().is_empty())
                .on_press(|s: &mut State| s.home.invite())
                .build(theme),
        );
    card(theme, "Owners", format!("Who can publish {CRATE}."), None, vec![list, invite])
}

fn build(theme: &Theme, h: &HomeState) -> El {
    let on = h.targets.iter().filter(|t| **t).count();
    let jobs = h.jobs as usize;
    // Three minutes a target, `jobs` of them at a time.
    let minutes = on.div_ceil(jobs.max(1)) * 3;
    let mut list = col().w_full().gap(14.0);
    for (i, target) in TARGETS.iter().enumerate() {
        list = list.child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .gap(12.0)
                .child(
                    text(target.to_string()).font(TextStyle::new(13.0, 400.0).lh(20.0).mono()).color(theme.colors.foreground).single_line(),
                )
                .child(
                    Switch::new()
                        .aria_label(*target)
                        .checked(h.targets[i])
                        .on_toggle(move |s: &mut State, on: bool| s.home.targets[i] = on)
                        .build(theme),
                ),
        );
    }
    let slider = col()
        .w_full()
        .gap(12.0)
        .child(row().w_full().justify_between().child(label(theme, "Parallel jobs")).child(note(theme, jobs.to_string())))
        .child(
            Slider::new()
                .aria_label("Parallel jobs")
                .min(1.0)
                .max(4.0)
                .step(1.0)
                .value(h.jobs)
                .class("w-full")
                .on_change(|s: &mut State, v: f32| s.home.jobs = v)
                .build(theme),
        );
    let summary =
        if on == 0 { "No targets selected.".into() } else { format!("{on} of {} targets, about {minutes} minutes.", TARGETS.len()) };
    card(theme, "Build", summary, None, vec![list, slider])
}

const EXAMPLE: &str = r#"struct State {
    clicks: u32,
}

fn view(state: &State, cx: &mut Cx<State>) -> El {
    let theme = if cx.system_dark() { Theme::dark() } else { Theme::light() };
    Button::new(format!("Clicked {} times", state.clicks))
        .on_press(|s: &mut State| s.clicks += 1)
        .build(&theme)
}"#;

/// The smallest program, next to what it draws.
fn code(theme: &Theme, s: &State, inner: f32, large: bool) -> El {
    let c = &theme.colors;
    let button = Button::new(format!("Clicked {} times", s.home.clicks)).on_press_tx(|s: &mut State, tx: &mut Tx| {
        s.home.clicks += 1;
        // And a Ferris comes out from under it.
        s.crawl.spawn(tx);
    });
    let live = col()
        .fill(c.background)
        .border(1.0, c.border)
        .border_layout()
        .radius(theme.radius_lg())
        .min_h(160.0)
        .items_center()
        .justify_center()
        .child(button.build(theme).key(crawl::DOOR));
    let source = code_box(theme, EXAMPLE);
    let pair = if large {
        row().w_full().gap(GAP).child(col().w(0.0).grow(2.0).child(source)).child(live.w(0.0).grow(1.0))
    } else {
        col().w_full().gap(16.0).child(source).child(live.w_full())
    };
    col()
        .w(inner)
        .child(heading(theme, 2, "Plain Rust builders", 30.0, 600.0, 36.0))
        .child(
            text("Your state goes in, an element comes out. Handlers change the state.".to_string())
                .font(TextStyle::new(16.0, 400.0).lh(24.0))
                .color(c.muted_foreground)
                .wrap()
                .w_full()
                .mt(8.0),
        )
        .child(peek::behind(s, theme.dark, peek::CODE, 40.0, 24.0, pair.mt(24.0)))
}

fn footer(theme: &Theme, s: &State, inner: f32) -> El {
    let link = |name: &str, url: &str| {
        Button::new(name).variant(Variant::Link).class("h-8 px-0 font-normal text-muted-foreground").build(theme).href(url)
    };
    col().w(inner).child(peek::behind(s, theme.dark, peek::FOOTER, 24.0, 0.0, Separator::new().build(theme))).child(
        row()
            .w_full()
            .flex_wrap()
            .items_center()
            .gap(20.0)
            .py(24.0)
            .child(note(theme, "MIT license".into()))
            .child(link("GitHub", REPO))
            .child(link("shadcn/ui", "https://ui.shadcn.com"))
            .child(link("Rune", "https://github.com/anomalyco/rune"))
            .child(note(theme, "Not affiliated with the Rust Foundation or shadcn/ui".into())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn upload(h: &mut HomeState) {
        let mut tx = Tx::default();
        h.publish(10.0);
        h.poll(11.0, &mut tx);
        h.poll(10.0 + UPLOAD, &mut tx);
    }

    #[test]
    fn publishing_adds_the_release_and_suggests_the_next_version() {
        let mut h = HomeState::new(false);
        upload(&mut h);
        assert_eq!((h.releases[0].version.as_str(), h.version.text.as_str()), ("0.4.0", "0.4.1"));
        assert!(h.upload.is_none() && h.toasts.len() == 1);
        h.poll(100.0, &mut Tx::default());
        assert!(h.toasts.is_empty());
    }

    #[test]
    fn bad_and_taken_versions_are_refused() {
        let mut h = HomeState::new(false);
        for bad in ["", "1", "1.2", "1.2.x", "1..2", "1.2.3.4", "1.2.99999999999", "+1.0.0", "0.3.2"] {
            h.version = TextEdit::new(bad);
            assert!(h.version_error().is_some(), "{bad}");
            upload(&mut h);
        }
        assert_eq!(h.releases.len(), 3);
    }

    #[test]
    fn a_dry_run_adds_nothing_and_a_date_schedules() {
        let mut h = HomeState::new(false);
        h.dry_run = true;
        upload(&mut h);
        assert_eq!(h.releases.len(), 3);
        h.dry_run = false;
        h.day = Some(Date::new(2027, 1, 5));
        upload(&mut h);
        assert!(h.releases[0].status == Status::Scheduled(Date::new(2027, 1, 5)) && h.day.is_none());
    }

    #[test]
    fn thousands_are_grouped() {
        assert_eq!([7, 1000, 2938, 1234567].map(thousands), ["7", "1,000", "2,938", "1,234,567"]);
    }
}
