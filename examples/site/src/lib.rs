//! The shadcn/ui docs website, built with shadcn-rune. Pages come from `docs/` through
//! `scripts/gen-docs.py` (`pages.rs`); every snippet on them is built live.
//!
//! ```sh
//! cargo run -p site
//! cargo run -p site -- --snap /tmp/site.png --scene button --size 1280x900
//! ```

use std::collections::HashSet;

use rune::{AppSpec, Cx, LiveRegion, Tx, Waker, El, ScrollSpec, Span, TextEdit, TextStyle, col, el, rich, row, rule, text};
use shadcn_rune::components::*;
use shadcn_rune::{Theme, icons};

mod highlight;
mod page;
mod pages;
mod web;

use page::{Block, Page, Spans};
use pages::{PAGES, SCENES};

/// The sidebar shows from this window width; narrower windows get a menu button and a sheet.
const WIDE: f32 = 1024.0;
const SCROLL: ScrollSpec = ScrollSpec { stick_bottom: false };

#[derive(Clone, Copy, PartialEq)]
pub enum Route {
    Home,
    Components,
    Doc(usize),
}

impl Route {
    /// A key that changes with the page, so each page starts scrolled to the top.
    fn id(self) -> usize {
        match self {
            Route::Home => 0,
            Route::Components => 1,
            Route::Doc(i) => 2 + i,
        }
    }
}

/// The site's state, plus the fields the docs snippets' handlers write to.
pub struct State {
    route: Route,
    /// The address-bar hash last read or written, to tell a back-button change from our own.
    synced: String,
    dark: Option<bool>,
    menu_open: bool,
    search_open: bool,
    /// The sidebar should scroll the current page's entry into view (on load and when the page changes).
    reveal: bool,
    search_q: TextEdit,
    search_active: Option<String>,
    /// Examples (page, block) showing their code instead of the preview.
    code_tabs: HashSet<(usize, usize)>,
    // One value per docs example (indexed by the example's id), so two examples on a page never
    // share a toggle, a text field (two inputs on one TextEdit can't take focus) or a popup.
    pub count: Per<u32>,
    pub on: Per<bool>,
    pub open: Per<bool>,
    pub value: Per<String>,
    pub tab: Per<String>,
    pub index: Per<usize>,
    pub text: Per<TextEdit>,
    pub query: Per<TextEdit>,
    pub name: Per<TextEdit>,
    pub email: Per<TextEdit>,
    pub message: Per<TextEdit>,
    pub search: Per<TextEdit>,
    pub num: Per<f32>,
    pub pick: Per<Option<String>>,
    pub month: Per<Date>,
    pub day: Per<Option<Date>>,
    pub range: Per<DateRange>,
    pub at: Per<Option<(f32, f32)>>,
    pub list: Per<Vec<String>>,
    pub sizes: Per<Vec<f32>>,
    pub sizes2: Per<Vec<f32>>,
    pub due: Per<f32>,
}

/// A value for each docs example, read as `state.field[id]`.
pub struct Per<T>(Vec<T>);

impl<T> Per<T> {
    fn new(make: impl Fn() -> T) -> Per<T> {
        Per((0..pages::EXAMPLES).map(|_| make()).collect())
    }
}

impl<T> std::ops::Index<usize> for Per<T> {
    type Output = T;
    fn index(&self, i: usize) -> &T {
        &self.0[i]
    }
}

impl<T> std::ops::IndexMut<usize> for Per<T> {
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut self.0[i]
    }
}

impl State {
    fn new() -> State {
        let hash = web::hash().unwrap_or_default();
        let route = route_of(&hash);
        web::title(&title_of(route));
        State {
            route,
            synced: hash,
            dark: None,
            menu_open: false,
            search_open: false,
            reveal: true,
            search_q: TextEdit::new(""),
            search_active: None,
            code_tabs: HashSet::new(),
            count: Per::new(|| 0),
            on: Per::new(|| false),
            open: Per::new(|| false),
            value: Per::new(String::new),
            tab: Per::new(String::new),
            index: Per::new(|| 0),
            text: Per::new(|| TextEdit::new("")),
            query: Per::new(|| TextEdit::new("")),
            name: Per::new(|| TextEdit::new("")),
            email: Per::new(|| TextEdit::new("")),
            message: Per::new(|| TextEdit::new("")),
            search: Per::new(|| TextEdit::new("")),
            num: Per::new(|| 50.0),
            pick: Per::new(|| None),
            month: Per::new(|| Date::new(2026, 11, 1)),
            day: Per::new(|| None),
            range: Per::new(DateRange::default),
            at: Per::new(|| None),
            list: Per::new(Vec::new),
            sizes: Per::new(Vec::new),
            sizes2: Per::new(Vec::new),
            due: Per::new(|| 0.0),
        }
    }
}

fn find(slug: &str) -> Route {
    PAGES.iter().position(|p| p.slug == slug).map_or(Route::Home, Route::Doc)
}

/// `#/button`: the address of a page. Home is `#/`.
fn hash_of(route: Route) -> String {
    match route {
        Route::Home => "#/".to_string(),
        Route::Components => "#/components".to_string(),
        Route::Doc(i) => format!("#/{}", PAGES[i].slug),
    }
}

fn route_of(hash: &str) -> Route {
    match hash.trim_start_matches('#').trim_matches('/') {
        "" => Route::Home,
        "components" => Route::Components,
        slug => PAGES.iter().position(|p| p.slug == slug).map_or(Route::Home, Route::Doc),
    }
}

fn title_of(route: Route) -> String {
    match route {
        Route::Home => "shadcn-rune".to_string(),
        Route::Components => "Components - shadcn-rune".to_string(),
        Route::Doc(i) => format!("{} - shadcn-rune", PAGES[i].title),
    }
}

fn go(route: Route) -> impl Fn(&mut State) + Clone + 'static {
    move |s: &mut State| {
        s.route = route;
        s.reveal = true;
        s.synced = hash_of(route);
        web::push(&s.synced);
        web::title(&title_of(route));
        s.menu_open = false;
        s.search_open = false;
    }
}

/// A heading; `level` is what a screen reader's heading navigation sees (1 for the page title).
fn heading(theme: &Theme, level: u32, label: &str, size: f32, weight: f32, lh: f32) -> El {
    text(label.to_string()).font(TextStyle::new(size, weight).lh(lh)).color(theme.colors.foreground).wrap().w_full().role("heading").level(level)
}

/// Plain buttons, not `<a href>`: a web link takes the wheel from the canvas, so a sidebar of links would not scroll.
fn nav_item(theme: &Theme, label: &str, route: Route, current: Route) -> El {
    let variant = if route == current { Variant::Secondary } else { Variant::Ghost };
    Button::new(label.to_string()).variant(variant).size(Size::Sm).class("w-full justify-start font-normal").on_press(go(route)).build(theme).key(format!("nav-{}", route.id())).focus_selected(route == current)
}

/// The sidebar's list: "Get Started", then every component.
fn nav(theme: &Theme, current: Route) -> El {
    let c = &theme.colors;
    let label = |t: &str| text(t.to_string()).font(TextStyle::new(12.0, 500.0).lh(16.0)).color(c.muted_foreground).px(8.0).pt(16.0).pb(6.0);
    let mut list = col().role("navigation").label("Documentation").w_full().gap(2.0).padding(12.0).child(label("Get Started"));
    list = list.child(nav_item(theme, "Introduction", Route::Home, current)).child(nav_item(theme, "Components", Route::Components, current));
    for (i, p) in PAGES.iter().enumerate() {
        // A heading where the group changes ("Get started" is the first page's, under the label above).
        if i > 0 && p.group != PAGES[i - 1].group {
            list = list.child(label(p.group));
        }
        list = list.child(nav_item(theme, p.title, Route::Doc(i), current));
    }
    list
}

fn header(theme: &Theme, s: &State, dark: bool, wide: bool) -> El {
    let ghost = |label: &str, route: Route| {
        let class = if s.route == route { "text-foreground" } else { "text-foreground/70" };
        Button::new(label.to_string()).variant(Variant::Ghost).size(Size::Sm).class(class).on_press(go(route)).build(theme).href(hash_of(route))
    };
    // iOS Safari's back swipe starts in the left ~20 pt; a button there would catch its tap.
    let mut bar = row().role("banner").w_full().h(56.0).items_center().gap(8.0).px(if wide { 24.0 } else { 28.0 });
    if !wide {
        bar = bar.child(Button::icon_only(&icons::MENU).variant(Variant::Ghost).size(Size::Icon).aria_label("Toggle menu").on_press(|s: &mut State| s.menu_open = true).build(theme));
    }
    bar = bar.child(Button::new("shadcn-rune").variant(Variant::Ghost).class("text-base font-semibold").on_press(go(Route::Home)).build(theme).href(hash_of(Route::Home)));
    if wide {
        bar = bar.child(ghost("Docs", find("getting-started"))).child(ghost("Components", Route::Components));
    }
    bar = bar.child(el().grow(1.0));
    let open = |s: &mut State| s.search_open = true;
    bar = bar.child(if wide {
        Button::new("Search documentation...").variant(Variant::Outline).icon(&icons::SEARCH).class("w-64 justify-start font-normal text-muted-foreground").on_press(open).build(theme)
    } else {
        Button::icon_only(&icons::SEARCH).variant(Variant::Ghost).size(Size::Icon).aria_label("Search documentation").on_press(open).build(theme)
    });
    let glyph = if dark { &icons::SUN } else { &icons::MOON };
    bar.child(
        Button::icon_only(glyph).variant(Variant::Ghost).size(Size::Icon).aria_label("Toggle theme").on_press(move |s: &mut State| s.dark = Some(!dark)).build(theme),
    )
}

fn paragraph(theme: &Theme, t: &'static str, spans: Spans, lead: bool) -> El {
    let c = &theme.colors;
    let spans: Vec<Span> = spans.iter().map(|&(a, z, _)| Span::new(a as usize, z as usize).mono().size(13.0).bg(c.muted, 4.0)).collect();
    let (size, lh, color) = if lead { (16.0, 24.0, c.muted_foreground) } else { (15.0, 26.0, c.foreground) };
    rich(t, spans).font(TextStyle::new(size, 400.0).lh(lh)).color(color).w_full()
}

fn code_box(theme: &Theme, src: &str) -> El {
    col().role("group").label("Code example").w_full().fill(theme.colors.muted).radius(theme.radius_md()).padding(16.0).scroll_x().child(highlight::code(theme, src))
}

/// An API table. shadcn's `TableCell` is `whitespace-nowrap`, so long descriptions would overflow;
/// these rows wrap instead.
fn table(theme: &Theme, head: &[&str], rows: &[&[&str]]) -> El {
    let c = &theme.colors;
    let cell = |i: usize, t: &str, header: bool| {
        let font = if i == 0 && !header { TextStyle::new(12.0, 400.0).lh(18.0) } else { TextStyle::new(14.0, if header { 500.0 } else { 400.0 }).lh(20.0) };
        let label = if i == 0 && !header { rich(t.to_string(), vec![Span::new(0, t.len()).mono()]) } else { text(t.to_string()).wrap() };
        let label = label.font(font).color(c.foreground).w_full();
        col().w(0.0).grow(if i == 0 { 1.6 } else { 1.4 }).min_w(0.0).pr(12.0).child(label)
    };
    let line = |cells: &[&str], header: bool| {
        let r = cells.iter().enumerate().fold(row().w_full().px(12.0).py(10.0).gap(0.0), |r, (i, t)| r.child(cell(i, t, header)));
        col().w_full().child(rule(1.0, c.border)).child(r)
    };
    let mut t = col().w_full().child(row().w_full().px(12.0).py(10.0).children(head.iter().enumerate().map(|(i, h)| cell(i, h, true))));
    for r in rows {
        t = t.child(line(r, false));
    }
    col().w_full().border(1.0, c.border).border_layout().radius(theme.radius_lg()).clip_rounded(theme.radius_lg()).child(t)
}

/// A live example over its code, in tabs, like shadcn's `ComponentPreview`.
/// Pages whose popups belong to the whole window (add a new modal component's slug here, or it opens
/// inside the small preview box): a modal makes the window inert, so it is drawn
/// over everything (as in shadcn), not inside the small preview box where it can sit off screen,
/// and toasts appear at the window's corner. A context menu opens at the pointer, in window coordinates.
const MODAL: &[&str] = &["alert-dialog", "dialog", "sheet", "drawer", "sonner", "getting-started", "sidebar", "context-menu"];

fn example(theme: &Theme, s: &State, at: (usize, usize), src: &'static str, build: fn(&Theme, &mut Vec<El>, &State) -> Option<El>, app_layer: &mut Vec<El>) -> El {
    let c = &theme.colors;
    let mut layer = Vec::new();
    let live = build(theme, &mut layer, s);
    if MODAL.contains(&PAGES[at.0].slug) {
        app_layer.append(&mut layer);
    }
    // A popup builds into the layer and returns nothing; its stage shows the layer alone.
    if live.is_none() && layer.is_empty() {
        return code_box(theme, src);
    }
    let live = live.unwrap_or_else(el);
    // An anchored popup (a menu, a select) opens below its trigger inside the box, so the box is as
    // tall for the closed state as for the open one and nothing below it jumps when it opens.
    let popup = !MODAL.contains(&PAGES[at.0].slug) && src.contains("theme, layer)");
    let open_layer = !layer.is_empty();
    let height = if popup || open_layer { 440.0 } else { 260.0 };
    // min_h: a tall example (a calendar) grows the box instead of spilling out of it.
    let mut stage = col().w_full().min_h(height).items_center().padding(24.0);
    stage = if popup || open_layer { stage.justify_start().pt(48.0) } else { stage.justify_center() };
    // In a row, so a field that grows (an Input) fills the width, not the stage's height.
    let stage = stage.child(row().w_full().max_w(560.0).justify_center().items_center().child(live)).children(layer);
    let value = if s.code_tabs.contains(&at) { "code" } else { "preview" };
    let tabs = Tabs::new(value)
        .variant(TabsVariant::Line)
        .trigger("preview", "Preview")
        .trigger("code", "Code")
        .content("preview", stage)
        .content("code", code_box(theme, src))
        .on_change(move |s: &mut State, v: &str, _| {
            if v == "code" {
                s.code_tabs.insert(at);
            } else {
                s.code_tabs.remove(&at);
            }
        })
        .build(theme);
    col().w_full().border(1.0, c.border).border_layout().radius(theme.radius_lg()).clip_rounded(theme.radius_lg()).child(tabs)
}

fn block(theme: &Theme, s: &State, pi: usize, bi: usize, b: &'static Block, layer: &mut Vec<El>) -> El {
    match b {
        Block::Lead(t, spans) => paragraph(theme, t, spans, true).mt(8.0),
        Block::P(t, spans) => paragraph(theme, t, spans, false).mt(20.0),
        Block::H2(t) => heading(theme, 2, t, 20.0, 600.0, 28.0).mt(40.0),
        Block::H3(t) => heading(theme, 3, t, 17.0, 600.0, 24.0).mt(32.0),
        Block::Code(src) => code_box(theme, src).mt(20.0),
        Block::Example(src, build) => example(theme, s, (pi, bi), src, *build, layer).mt(20.0),
        Block::Table(head, rows) => table(theme, head, rows).mt(20.0),
    }
}

fn page_shell(wide: bool, children: Vec<El>) -> El {
    let pad = if wide { 48.0 } else { 20.0 };
    row().w_full().justify_center().child(col().w_full().max_w(640.0 + pad * 2.0).px(pad).pt(40.0).pb(96.0).children(children))
}

fn doc_page(theme: &Theme, s: &State, wide: bool, i: usize, layer: &mut Vec<El>) -> El {
    let page: &'static Page = &PAGES[i];
    let mut body = vec![heading(theme, 1, page.title, 30.0, 600.0, 36.0)];
    for (bi, b) in page.blocks.iter().enumerate() {
        body.push(block(theme, s, i, bi, b, layer));
    }
    page_shell(wide, body)
}

fn components_page(theme: &Theme, wide: bool) -> El {
    let c = &theme.colors;
    let mut body = vec![
        heading(theme, 1, "Components", 30.0, 600.0, 36.0),
        text("Here you can find all the components available in the library. We are working on adding more components.".to_string())
            .font(TextStyle::new(16.0, 400.0).lh(24.0))
            .color(c.muted_foreground)
            .wrap()
            .w_full()
            .mt(8.0),
        heading(theme, 2, "All Components", 20.0, 600.0, 28.0).mt(40.0),
    ];
    let per_row = if wide { 3 } else { 2 };
    let items: Vec<(usize, &Page)> = PAGES.iter().enumerate().filter(|(_, p)| p.group == "Components").collect();
    for chunk in items.chunks(per_row) {
        let mut r = row().w_full().gap(8.0).mt(10.0);
        for (i, p) in chunk {
            r = r.child(Button::new(p.title.to_string()).variant(Variant::Link).class("flex-1 justify-start px-0 text-base font-medium text-foreground").on_press(go(Route::Doc(*i))).build(theme).href(hash_of(Route::Doc(*i))));
        }
        body.push(r);
    }
    page_shell(wide, body)
}

fn home_page(theme: &Theme, s: &State, wide: bool, layer: &mut Vec<El>) -> El {
    let c = &theme.colors;
    let mut body = vec![
        text("The Foundation for your Design System".to_string()).font(TextStyle::new(if wide { 48.0 } else { 34.0 }, 700.0).lh(if wide { 52.0 } else { 38.0 })).color(c.foreground).wrap().w_full().mt(24.0).role("heading").level(1),
        text("A set of beautifully designed components, ported to Rust. Built on Rune, it draws natively and in the browser. Accessible. Customizable. Open source.".to_string())
            .font(TextStyle::new(18.0, 400.0).lh(28.0))
            .color(c.muted_foreground)
            .wrap()
            .w_full()
            .mt(16.0),
        row()
            .gap(12.0)
            .mt(24.0)
            .child(Button::new("Get Started").size(Size::Sm).on_press(go(find("getting-started"))).build(theme))
            .child(Button::new("View Components").variant(Variant::Ghost).size(Size::Sm).on_press(go(Route::Components)).build(theme)),
    ];
    for slug in ["card", "tabs", "alert", "badge"] {
        let Route::Doc(pi) = find(slug) else {
            debug_assert!(false, "the home page shows {slug}'s first example, but there is no {slug} page");
            continue;
        };
        if let Some((bi, Block::Example(src, build))) = PAGES[pi].blocks.iter().enumerate().find(|(_, b)| matches!(b, Block::Example(..))) {
            body.push(example(theme, s, (pi, bi), src, *build, layer).mt(32.0));
        }
    }
    page_shell(wide, body)
}

fn search(theme: &Theme, s: &State, layer: &mut Vec<El>) {
    let mut group = CommandGroup::new().heading("Documentation");
    for (i, p) in PAGES.iter().enumerate() {
        group = group.item(CommandItem::new(p.title.to_string()).on_select(go(Route::Doc(i))));
    }
    Dialog::new("search")
        .aria_label("Search documentation")
        .open(s.search_open)
        .show_close_button(false)
        .on_close(|s: &mut State| s.search_open = false)
        .child(
            Command::new("palette")
                .placeholder("Type a command or search...")
                .query(&s.search_q)
                .active(s.search_active.as_deref())
                .group(group)
                .on_edit(|s: &mut State| &mut s.search_q)
                .on_active(|s: &mut State, v: &str| s.search_active = Some(v.to_string()))
                .build(theme),
        )
        .build(theme, layer);
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = s.dark.unwrap_or_else(|| cx.system_dark());
    let theme = if dark { Theme::dark() } else { Theme::light() };
    web::chrome(dark);
    let wide = cx.layout_size("site-root").is_none_or(|size| size[0] >= WIDE);
    let c = theme.colors;
    cx.foreground(c.foreground);
    let mut layer = Vec::new();

    let main = match s.route {
        Route::Home => home_page(&theme, s, wide, &mut layer),
        Route::Components => components_page(&theme, wide),
        Route::Doc(i) => doc_page(&theme, s, wide, i, &mut layer),
    };
    let main = col().key(format!("main-{}", s.route.id())).role("main").grow(1.0).min_w(0.0).h_full().scroll(SCROLL).child(main);
    let mut body = row().w_full().grow(1.0).min_h(0.0);
    if wide {
        body = body.child(col().key("sidebar").w(256.0).h_full().scroll(SCROLL).child(nav(&theme, s.route)));
    } else {
        Sheet::new("nav")
            .aria_label("Navigation menu")
            .open(s.menu_open)
            .side(SheetSide::Left)
            .on_close(|s: &mut State| s.menu_open = false)
            .child(col().w_full().grow(1.0).min_h(0.0).scroll(SCROLL).child(nav(&theme, s.route)))
            .build(&theme, &mut layer);
    }
    body = body.child(main);
    search(&theme, s, &mut layer);
    // Read out politely when the page changes (a screen reader gets no other cue).
    let announce = el().w(1.0).h(1.0).role("status").live_region(LiveRegion::Polite).child(text(title_of(s.route)).font(TextStyle::new(1.0, 400.0).lh(1.0)).color(rune::Color::TRANSPARENT));
    el().key("site-root").w_full().h_full().fill(c.background).child(col().w_full().h_full().child(header(&theme, s, dark, wide)).child(rule(1.0, c.border)).child(body)).child(announce).children(layer)
}

fn scene_search(s: &mut State) {
    s.search_open = true;
}
fn scene_menu(s: &mut State) {
    s.menu_open = true;
}

fn setup(_: &mut State, wake: Waker) {
    web::listen(wake);
}

/// Follows the back and forward buttons: the address changed under us, so show that page.
fn poll(s: &mut State, clock: f64, tx: &mut Tx) -> bool {
    // The sidebar keeps the current page's entry in view, whatever page the address opened on.
    if std::mem::take(&mut s.reveal) {
        tx.scroll_into_view(format!("nav-{}", s.route.id()));
    }
    // A toast closes itself once the deadline its button set (`due`) has passed.
    let mut changed = false;
    for i in 0..pages::EXAMPLES {
        if s.due[i] > 0.0 && clock as f32 >= s.due[i] {
            s.due[i] = 0.0;
            s.open[i] = false;
            changed = true;
        }
    }
    let Some(hash) = web::hash() else { return changed };
    if hash == s.synced {
        return changed;
    }
    s.synced = hash.clone();
    let route = route_of(&hash);
    web::title(&title_of(route));
    s.menu_open = false;
    s.search_open = false;
    s.reveal = true;
    std::mem::replace(&mut s.route, route) != route || changed
}

pub fn spec() -> AppSpec<State> {
    AppSpec {
        setup: Some(setup),
        poll: Some(poll),
        fonts: shadcn_rune::fonts::GEIST,
        families: shadcn_rune::fonts::FAMILIES,
        scenes: SCENES,
        ..AppSpec::new("shadcn-rune", (1280.0, 800.0), State::new, view)
    }
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen(start))]
pub fn start() {
    rune::run(spec());
}
