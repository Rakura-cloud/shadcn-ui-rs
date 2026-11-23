//! Hover card, drawer, dropdown / context / navigation menus and the menubar: each scene shows one
//! open over the page, like the reference.

use rune::{El, TextStyle, col, el, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons;
use shadcn_ui_rs::theme::Theme;
use shadcn_ui_rs::tw::Style;

use crate::{State as App, caption};

pub struct State {
    pub hover: bool,
    pub drawer: Option<DrawerSide>,
    pub dropdown: bool,
    pub dropdown_sub: bool,
    pub status_bar: bool,
    pub panel: bool,
    pub position: String,
    pub context: Option<(f32, f32)>,
    pub context_sub: bool,
    pub bookmarks: bool,
    pub urls: bool,
    pub person: String,
    pub menubar: Option<String>,
    pub menubar_sub: bool,
    pub nav: Option<String>,
}

impl Default for State {
    fn default() -> Self {
        State {
            hover: false,
            drawer: None,
            dropdown: false,
            dropdown_sub: false,
            status_bar: true,
            panel: true,
            position: "bottom".into(),
            context: None,
            context_sub: false,
            bookmarks: true,
            urls: false,
            person: "pedro".into(),
            menubar: None,
            menubar_sub: false,
            nav: None,
        }
    }
}

pub(crate) fn page(theme: &Theme, title: &str, note: &str) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(text(title.to_string()).font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(caption(note.to_string(), theme))
}

fn muted(theme: &Theme, value: &str, size: f32, lh: f32) -> El {
    text(value.to_string()).font(TextStyle::new(size, 400.0).lh(lh)).color(theme.colors.muted_foreground)
}

// ── hover card ───────────────────────────────────────────────────────────────────────────────

pub fn hover_section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    let semibold = |value: &str| text(value.to_string()).font(TextStyle::new(14.0, 600.0).lh(20.0)).color(theme.colors.foreground);
    let body = row()
        .w_full()
        .justify_between()
        .gap(16.0)
        .items_start()
        .child(Avatar::new().child(AvatarFallback::new("VC").build(theme)).build(theme))
        .child(
            col()
                .grow(1.0)
                .gap(4.0)
                .child(semibold("@nextjs"))
                .child(
                    text("The React Framework – created and maintained by @vercel.")
                        .wrap()
                        .w_full()
                        .font(TextStyle::new(14.0, 400.0).lh(20.0))
                        .color(theme.colors.foreground),
                )
                .child(muted(theme, "Joined December 2021", 12.0, 16.0)),
        );
    let card = HoverCard::new("hover")
        .open(state.hover)
        .trigger(Button::new("@nextjs").variant(Variant::Link).build(theme))
        .child(body)
        .on_open_change(|s: &mut App, open| s.menus.hover = open)
        .build(theme, layer);
    page(theme, "Hover card", "The card is open under its trigger.").child(row().w_full().h(240.0).items_start().child(card))
}

// ── drawer ────────────────────────────────────────────────────────────────────────────────────

pub fn drawer_section(theme: &Theme, state: &State, all: bool, layer: &mut Vec<El>) -> El {
    let close = |s: &mut App| s.menus.drawer = None;
    for side in [DrawerSide::Bottom, DrawerSide::Right, DrawerSide::Left, DrawerSide::Top] {
        let round = |glyph: &'static rune::Icon, label: &str| {
            Button::icon_only(glyph)
                .aria_label(label.to_string())
                .variant(Variant::Outline)
                .size(shadcn_ui_rs::components::button::Size::Icon)
                .class("size-8 shrink-0 rounded-full")
                .build(theme)
        };
        let goal = row()
            .w_full()
            .items_center()
            .justify_center()
            .gap(8.0)
            .child(round(&icons::MINUS, "Decrease"))
            .child(
                col()
                    .grow(1.0)
                    .items_center()
                    .child(text("350").font(TextStyle::new(72.0, 700.0).lh(72.0).tracking(-3.6)).color(theme.colors.foreground))
                    .child(muted(theme, "CALORIES/DAY", 11.2, 16.8)),
            )
            .child(round(&icons::PLUS, "Increase"));
        Drawer::new(format!("drawer-{side:?}"))
            .aria_label("Move Goal")
            .open(state.drawer == Some(side))
            .side(side)
            .on_close(close)
            .child(
                DrawerHeader::new()
                    .child(DrawerTitle::new("Move Goal").side(side).build(theme))
                    .child(DrawerDescription::new("Set your daily activity goal.").side(side).build(theme))
                    .build(theme),
            )
            .child(col().w_full().px(16.0).pt(16.0).child(goal))
            .child(
                DrawerFooter::new()
                    .child(Button::new("Submit").on_press(close).build(theme))
                    .child(Button::new("Cancel").variant(Variant::Outline).on_press(close).build(theme))
                    .build(theme),
            )
            .build(theme, layer);
    }
    let open = |side: DrawerSide| move |s: &mut App| s.menus.drawer = Some(side);
    let page = page(theme, "Drawer", "The drawer is open over the page.")
        .child(Button::new("Open Drawer").variant(Variant::Outline).on_press(open(DrawerSide::Bottom)).build(theme));
    if !all {
        return page;
    }
    page.child(Button::new("Right").variant(Variant::Outline).on_press(open(DrawerSide::Right)).build(theme))
        .child(Button::new("Left").variant(Variant::Outline).on_press(open(DrawerSide::Left)).build(theme))
        .child(Button::new("Top").variant(Variant::Outline).on_press(open(DrawerSide::Top)).build(theme))
}

// ── dropdown menu ─────────────────────────────────────────────────────────────────────────────

fn account_menu(state: &State) -> Menu {
    let invite = Menu::new().item(MenuItem::new("Email")).item(MenuItem::new("Message")).separator().item(MenuItem::new("More..."));
    Menu::new()
        .label("My Account")
        .item(MenuItem::new("Profile").shortcut("⇧⌘P"))
        .item(MenuItem::new("Billing").shortcut("⌘B"))
        .item(MenuItem::new("Settings").shortcut("⌘S"))
        .separator()
        .item(MenuItem::new("Team"))
        .sub(MenuSub::new("Invite users", invite).open(state.dropdown_sub).on_open_change(|s: &mut App, open| s.menus.dropdown_sub = open))
        .item(MenuItem::new("New Team").shortcut("⌘+T"))
        .separator()
        .item(MenuItem::new("GitHub"))
        .item(MenuItem::new("API").disabled(true))
        .separator()
        .item(MenuItem::new("Log out").shortcut("⇧⌘Q").destructive())
}

fn checks_menu(state: &State) -> Menu {
    let position = |value: &'static str, label: &str| {
        MenuRadioItem::new(label, state.position == value).on_press(move |s: &mut App| s.menus.position = value.to_string())
    };
    Menu::new()
        .label("Appearance")
        .separator()
        .checkbox(MenuCheckboxItem::new("Status Bar", state.status_bar).on_press(|s: &mut App| s.menus.status_bar = !s.menus.status_bar))
        .checkbox(MenuCheckboxItem::new("Activity Bar", false).disabled(true))
        .checkbox(MenuCheckboxItem::new("Panel", state.panel).on_press(|s: &mut App| s.menus.panel = !s.menus.panel))
        .separator()
        .label("Panel position")
        .radio(position("top", "Top"))
        .radio(position("bottom", "Bottom"))
        .radio(position("right", "Right"))
}

pub fn dropdown_section(theme: &Theme, state: &State, checks: bool, layer: &mut Vec<El>) -> El {
    let trigger = DropdownMenu::new(if checks { "dropdown-checks" } else { "dropdown" })
        .open(state.dropdown)
        .align(rune::Align::Start)
        .class("w-56")
        .trigger(Button::new("Open").variant(Variant::Outline).build(theme))
        .menu(if checks { checks_menu(state) } else { account_menu(state) })
        .on_open_change(|s: &mut App, open| {
            s.menus.dropdown = open;
            if !open {
                s.menus.dropdown_sub = false;
            }
        })
        .build(theme, layer);
    page(theme, "Dropdown menu", "The menu is open under its trigger.").child(row().w_full().h(420.0).items_start().child(trigger))
}

// ── context menu ──────────────────────────────────────────────────────────────────────────────

pub fn context_section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    let tools = Menu::new()
        .item(MenuItem::new("Save Page..."))
        .item(MenuItem::new("Create Shortcut..."))
        .separator()
        .item(MenuItem::new("Developer Tools"))
        .separator()
        .item(MenuItem::new("Delete").destructive());
    let person = |value: &'static str, label: &str| {
        MenuRadioItem::new(label, state.person == value).on_press(move |s: &mut App| s.menus.person = value.to_string())
    };
    let menu = Menu::new()
        .item(MenuItem::new("Back").inset().shortcut("⌘["))
        .item(MenuItem::new("Forward").inset().shortcut("⌘]").disabled(true))
        .item(MenuItem::new("Reload").inset().shortcut("⌘R"))
        .sub(
            MenuSub::new("More Tools", tools)
                .class("w-44")
                .inset()
                .open(state.context_sub)
                .on_open_change(|s: &mut App, open| s.menus.context_sub = open),
        )
        .separator()
        .checkbox(MenuCheckboxItem::new("Show Bookmarks", state.bookmarks).on_press(|s: &mut App| s.menus.bookmarks = !s.menus.bookmarks))
        .checkbox(MenuCheckboxItem::new("Show Full URLs", state.urls).on_press(|s: &mut App| s.menus.urls = !s.menus.urls))
        .separator()
        .inset_label("People")
        .radio(person("pedro", "Pedro Duarte"))
        .radio(person("colm", "Colm Tuite"));
    let style = Style::parse("flex h-[150px] w-[300px] items-center justify-center rounded-md border border-dashed text-sm", theme);
    let area =
        style.apply(col(), theme).child(text("Right click here").font(style.text_style()).color(theme.colors.foreground).single_line());
    let trigger = ContextMenu::new("context")
        .at(state.context)
        .class("w-52")
        .trigger(area)
        .menu(menu)
        .on_open_change(|s: &mut App, at| {
            s.menus.context = at;
            if at.is_none() {
                s.menus.context_sub = false;
            }
        })
        .build(theme, layer);
    page(theme, "Context menu", "The menu is open where the area was right-clicked.").child(trigger)
}

// ── menubar ───────────────────────────────────────────────────────────────────────────────────

pub fn menubar_section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    let share = Menu::new().item(MenuItem::new("Email link")).item(MenuItem::new("Messages")).item(MenuItem::new("Notes"));
    let file = Menu::new()
        .item(MenuItem::new("New Tab").shortcut("⌘T"))
        .item(MenuItem::new("New Window").shortcut("⌘N"))
        .item(MenuItem::new("New Incognito Window").disabled(true))
        .separator()
        .sub(MenuSub::new("Share", share).open(state.menubar_sub).on_open_change(|s: &mut App, open| s.menus.menubar_sub = open))
        .separator()
        .item(MenuItem::new("Print...").shortcut("⌘P"));
    let bar = Menubar::new("menubar")
        .value(state.menubar.as_deref())
        .menu(MenubarMenu::new("file", "File", file))
        .menu(MenubarMenu::new(
            "edit",
            "Edit",
            Menu::new().item(MenuItem::new("Undo").shortcut("⌘Z")).item(MenuItem::new("Redo").shortcut("⇧⌘Z")),
        ))
        .menu(MenubarMenu::new("view", "View", Menu::new().item(MenuItem::new("Reload").shortcut("⌘R"))))
        .menu(MenubarMenu::new("profiles", "Profiles", Menu::new().item(MenuItem::new("Andy"))))
        .on_change(|s: &mut App, value| {
            s.menus.menubar = value.map(str::to_string);
            s.menus.menubar_sub = false;
        })
        .build(theme, layer);
    page(theme, "Menubar", "The File menu is open.").child(col().w_full().h(300.0).child(bar))
}

// ── navigation menu ───────────────────────────────────────────────────────────────────────────

pub fn nav_section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    let entry = |title: &str, description: &str| {
        NavigationMenuLink::new()
            .child(text(title.to_string()).font(TextStyle::new(14.0, 500.0).lh(14.0)).color(theme.colors.foreground).single_line())
            .child(
                text(description.to_string())
                    .wrap()
                    .w_full()
                    .font(TextStyle::new(14.0, 400.0).lh(18.9))
                    .color(theme.colors.muted_foreground),
            )
            .build(theme)
    };
    let left = col()
        .w(246.0)
        .gap(8.0)
        .child(entry("Alert Dialog", "A modal dialog that interrupts the user with important content."))
        .child(entry("Progress", "Displays an indicator showing the completion progress of a task."));
    let right = col()
        .w(246.0)
        .gap(8.0)
        .child(entry("Hover Card", "For sighted users to preview content available behind a link."))
        .child(entry("Scroll-area", "Visually or semantically separates content."));
    let components = row().w(500.0).gap(8.0).child(left).child(right);
    let home = el().w(200.0).padding(8.0).child(text("Welcome").font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.foreground));
    let nav = NavigationMenu::new("nav")
        .value(state.nav.as_deref())
        .item(NavigationMenuItem::trigger("home", "Home", home))
        .item(NavigationMenuItem::trigger("components", "Components", components))
        .item(NavigationMenuItem::link(
            NavigationMenuLink::new()
                .trigger_style()
                .child(text("Docs").font(TextStyle::new(14.0, 500.0).lh(20.0)).color(theme.colors.foreground).single_line())
                .build(theme),
        ))
        .on_change(|s: &mut App, value| s.menus.nav = value.map(str::to_string))
        .build(theme, layer);
    page(theme, "Navigation menu", "The Components item is open.").child(row().w_full().h(330.0).items_start().child(nav))
}
