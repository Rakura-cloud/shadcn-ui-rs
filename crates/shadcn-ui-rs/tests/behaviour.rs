//! The components under a real pointer, finger and keyboard, with the focus a web page has (`Cx::web_focus`).

use std::cell::Cell;

use rune::{Cx, El, Env, Key, KeyEvent, Mods, Runtime, TextEdit, col, el, row, text};
use shadcn_ui_rs::Theme;
use shadcn_ui_rs::components::{
    Alert, AlertTitle, BreadcrumbItem, BreadcrumbLink, BreadcrumbList, BreadcrumbPage, Button, Calendar, CardHeader, CardTitle, Carousel,
    Checkbox, Command, CommandGroup, CommandItem, ContextMenu, DataColumn, DataTable, DataTableState, Date, Drawer, DropdownMenu, Empty,
    EmptyHeader, EmptyTitle, HoverCard, Input, InputOTP, Label, Menu, MenuItem, MenuSub, Menubar, MenubarMenu, NavigationMenu,
    NavigationMenuItem, Popover, Progress, ResizablePanelGroup, Select, Tabs, Textarea, Toast, Toaster, Tooltip,
};

#[derive(Default)]
struct App {
    open: bool,
    sub: bool,
    at: Option<(f32, f32)>,
    edit: TextEdit,
    value: String,
    picked: Vec<&'static str>,
    index: usize,
    edits: usize,
    sizes: Vec<f32>,
    month: Option<Date>,
    table: DataTableState,
}

type Page = fn(&App, &Theme, &mut Vec<El>) -> El;

thread_local! {
    static PAGE: Cell<Option<(Page, bool)>> = const { Cell::new(None) };
}

fn view(app: &App, cx: &mut Cx<App>) -> El {
    cx.web_focus();
    let mut layer = Vec::new();
    let page = PAGE.get().map(|(page, touch)| page(app, &Theme::light().touch(touch), &mut layer));
    col().w_full().h_full().padding(100.0).children(page).children(layer)
}

/// What the accessibility tree says of one element.
#[derive(Debug)]
struct Node {
    name: String,
    role: String,
    focused: bool,
    bounds: [f32; 4],
}

struct Screen(Runtime<App>);

impl Screen {
    fn new(page: Page) -> Screen {
        Screen::sized(page, 800.0, 700.0, false)
    }

    fn sized(page: Page, w: f32, h: f32, touch: bool) -> Screen {
        PAGE.set(Some((page, touch)));
        let mut screen = Screen(Runtime::new(App::default(), view, (w, h), Env::new(false, 1.0)));
        screen.settle();
        screen
    }

    fn app(&self) -> &App {
        &self.0.state
    }

    fn settle(&mut self) {
        for _ in 0..6 {
            self.0.frame(0.25);
        }
    }

    fn nodes(&self) -> Vec<Node> {
        let mut stack = vec![self.0.accessibility_json()];
        let mut nodes = Vec::new();
        while let Some(n) = stack.pop() {
            stack.extend(n["children"].as_array().into_iter().flatten().rev().cloned());
            nodes.push(Node {
                name: n["name"].as_str().unwrap_or_default().to_string(),
                role: n["role"].as_str().unwrap_or_default().to_string(),
                focused: n["states"].as_array().is_some_and(|s| s.iter().any(|s| s == "focused")),
                bounds: std::array::from_fn(|i| n["bounds"][i].as_f64().unwrap_or_default() as f32),
            });
        }
        nodes
    }

    /// The bounds of the element called `name`.
    fn at(&self, name: &str) -> [f32; 4] {
        let found = self.nodes().into_iter().find(|n| n.name == name);
        assert!(found.is_some(), "nothing here is called {name}");
        found.map_or([0.0; 4], |n| n.bounds)
    }

    /// The text `text` as drawn this frame, also while it leaves.
    fn text(&self, text: &str) -> Option<rune::ElementInfo> {
        self.0.elements().into_iter().find(|e| e.text.as_deref() == Some(text))
    }

    /// Where `text` starts in this frame.
    fn x_y(&self, text: &str) -> (f32, f32) {
        let found = self.text(text);
        assert!(found.is_some(), "{text} is not drawn");
        found.map_or((0.0, 0.0), |e| (e.rect[0], e.rect[1]))
    }

    /// A press without waiting for what it starts, then `seconds` of it.
    fn tap(&mut self, name: &str, seconds: f64) {
        let [x, y, w, h] = self.at(name);
        self.0.pointer_move(x + w / 2.0, y + h / 2.0);
        self.settle();
        self.0.pointer_down(x + w / 2.0, y + h / 2.0);
        self.0.pointer_up(x + w / 2.0, y + h / 2.0);
        self.run(seconds);
    }

    fn run(&mut self, seconds: f64) {
        for _ in 0..(seconds * 60.0).round() as usize {
            self.0.frame(1.0 / 60.0);
        }
    }

    fn role(&self, role: &str) -> Vec<Node> {
        self.nodes().into_iter().filter(|n| n.role == role).collect()
    }

    fn focused(&self) -> String {
        self.nodes().into_iter().filter(|n| n.focused).map(|n| n.name).collect()
    }

    fn click(&mut self, x: f32, y: f32) {
        self.0.pointer_move(x, y);
        self.settle();
        self.0.pointer_down(x, y);
        self.0.pointer_up(x, y);
        self.settle();
    }

    fn press(&mut self, name: &str) {
        let [x, y, w, h] = self.at(name);
        self.click(x + w / 2.0, y + h / 2.0);
    }

    fn drag(&mut self, x: f32, y: f32, by: f32) {
        self.0.pointer_move(x, y);
        self.settle();
        self.0.pointer_down(x, y);
        for i in 1..=4 {
            self.0.pointer_move(x + by * i as f32 / 4.0, y);
            self.0.frame(0.02);
        }
        self.0.pointer_up(x + by, y);
        self.settle();
    }

    fn keys(&mut self, keys: impl IntoIterator<Item = Key>) -> String {
        for key in keys {
            self.0.key(KeyEvent { key, mods: Mods::default() });
            self.settle();
        }
        self.focused()
    }

    fn type_text(&mut self, text: &str) {
        for c in text.chars() {
            self.keys([Key::Text(c.to_string())]);
        }
    }
}

fn menu(app: &App) -> Menu {
    let deep = Menu::new().item(MenuItem::new("Deep").on_press(|s: &mut App| s.picked.push("deep")));
    Menu::new()
        .item(MenuItem::new("Off").disabled(true))
        .item(MenuItem::new("Copy").on_press(|s: &mut App| s.picked.push("copy")))
        .sub(MenuSub::new("More", deep).open(app.sub).on_open_change(|s: &mut App, open| s.sub = open))
}

#[test]
fn a_disabled_trigger_opens_nothing() {
    let mut s = Screen::new(|app, theme, layer| {
        DropdownMenu::new("m")
            .trigger(Button::new("Open").disabled(true).build(theme))
            .open(app.open)
            .on_open_change(|s: &mut App, open| s.open = open)
            .menu(menu(app))
            .build(theme, layer)
    });
    s.press("Open");
    assert!(!s.app().open);
    let mut s = Screen::new(|app, theme, layer| {
        Popover::new("p")
            .trigger(Button::new("Open").disabled(true).build(theme))
            .open(app.open)
            .on_open_change(|s: &mut App, open| s.open = open)
            .build(theme, layer)
    });
    s.press("Open");
    assert!(!s.app().open);
}

#[test]
fn a_disabled_field_takes_no_text() {
    let pages: [Page; 2] = [
        |app, theme, _| Input::new().value(&app.edit).aria_label("Name").disabled(true).on_edit(|s: &mut App| &mut s.edit).build(theme),
        |app, theme, _| Textarea::new().value(&app.edit).aria_label("Name").disabled(true).on_edit(|s: &mut App| &mut s.edit).build(theme),
    ];
    for page in pages {
        let mut s = Screen::new(page);
        s.press("Name");
        s.type_text("hi");
        assert_eq!((s.app().edit.text.as_str(), s.focused().as_str()), ("", ""));
    }
}

#[test]
fn a_menu_works_by_keyboard() {
    let page: Page = |app, theme, layer| {
        DropdownMenu::new("m")
            .trigger(Button::new("Open").build(theme))
            .open(app.open)
            .on_open_change(|s: &mut App, open| {
                s.open = open;
                s.sub &= open;
            })
            .menu(menu(app))
            .build(theme, layer)
    };
    let mut s = Screen::new(page);
    assert_eq!(s.keys([Key::Tab, Key::Enter]), "Copy", "Enter opens it on the first entry that can be chosen");
    assert_eq!(s.keys([Key::Down]), "More");
    assert_eq!(s.keys([Key::Enter]), "Deep", "Enter opens the sub menu");
    assert_eq!(s.keys([Key::Left]), "More");
    assert_eq!(s.keys([Key::Right]), "Deep");
    assert_eq!(s.keys([Key::Enter]), "Open", "focus goes back to the trigger");
    assert_eq!((s.app().open, s.app().picked.as_slice()), (false, ["deep"].as_slice()));
}

#[test]
fn a_context_menu_works_by_keyboard() {
    let mut s = Screen::new(|app, theme, layer| {
        ContextMenu::new("c")
            .at(app.at)
            .trigger(el().w(300.0).h(200.0))
            .on_open_change(|s: &mut App, at| s.at = at)
            .menu(menu(app))
            .build(theme, layer)
    });
    s.0.secondary_down(200.0, 200.0);
    s.0.secondary_up(200.0, 200.0);
    s.settle();
    // The first arrow shows the highlight where it is: the pointer opened this one.
    assert_eq!(s.keys([Key::Down]), "Copy");
    s.keys([Key::Enter]);
    assert_eq!((s.app().at, s.app().picked.as_slice()), (None, ["copy"].as_slice()));
}

#[test]
fn a_menubar_works_by_keyboard() {
    let mut s = Screen::new(|app, theme, layer| {
        let one = |label: &'static str| Menu::new().item(MenuItem::new(label).on_press(move |s: &mut App| s.picked.push(label)));
        Menubar::new("bar")
            .value(Some(app.value.as_str()).filter(|v| !v.is_empty()))
            .menu(MenubarMenu::new("file", "File", one("New")))
            .menu(MenubarMenu::new("edit", "Edit", one("Undo")))
            .on_change(|s: &mut App, open| s.value = open.unwrap_or_default().to_string())
            .build(theme, layer)
    });
    assert_eq!(s.keys([Key::Tab, Key::Down]), "New", "Down opens the menu and goes into it");
    assert_eq!(s.keys([Key::Right]), "Undo");
    assert_eq!(s.app().value, "edit");
    assert_eq!(s.keys([Key::Right]), "New");
    assert_eq!(s.keys([Key::Left]), "Undo");
    assert_eq!(s.keys([Key::Escape]), "Edit");
    assert_eq!(s.app().value, "");
    assert_eq!(s.keys([Key::Enter, Key::Enter]), "Edit");
    assert_eq!((s.app().value.as_str(), s.app().picked.as_slice()), ("", ["Undo"].as_slice()));
}

#[test]
fn a_data_table_works_by_keyboard() {
    const ROWS: [&str; 5] = ["Ken", "Abe", "Monserrat", "Silas", "Carmella"];
    let mut s = Screen::new(|app, theme, layer| {
        DataTable::new("t", &app.table, |s: &mut App| &mut s.table, &ROWS, |r| r.to_string())
            .column(DataColumn::new("name", "Name", |r: &&str| r.to_string()).sortable())
            .filter("name", "Filter")
            .selectable(true)
            .page_size(2)
            .actions(|r: &&'static str| {
                let name = *r;
                Menu::new()
                    .item(MenuItem::new("Off").disabled(true))
                    .item(MenuItem::new("Copy").on_press(move |s: &mut App| s.picked.push(name)))
            })
            .build(theme, layer)
    });
    let tab_to = |s: &mut Screen, name: &str| assert!((0..30).any(|_| s.keys([Key::Tab]) == name), "Tab does not reach {name}");
    let shown = |s: &Screen| ROWS.into_iter().filter(|r| s.nodes().iter().any(|n| n.name == *r)).collect::<Vec<_>>();
    tab_to(&mut s, "Filter");
    s.type_text("ab");
    assert_eq!(shown(&s), ["Abe"]);
    s.keys([Key::Backspace, Key::Backspace]);
    tab_to(&mut s, "Name");
    assert_eq!(s.keys([Key::Enter, Key::Enter]), "Name", "sorting keeps focus on the header");
    assert_eq!((s.app().table.sorting(), shown(&s)), (Some(("name", true)), vec!["Monserrat", "Silas"]));
    tab_to(&mut s, "Select row");
    s.type_text(" ");
    assert_eq!(s.app().table.selected().collect::<Vec<_>>(), ["Silas"]);
    tab_to(&mut s, "Open menu");
    assert_eq!(s.keys([Key::Enter]), "Copy", "the disabled entry is passed over");
    assert_eq!(s.keys([Key::Enter]), "Open menu", "focus goes back to the row's button");
    assert_eq!(s.app().picked.len(), 1);
    tab_to(&mut s, "Next");
    s.keys([Key::Enter, Key::Enter, Key::Enter]);
    assert_eq!(shown(&s), ["Abe"], "the last page");
    tab_to(&mut s, "Previous");
    s.keys([Key::Enter]);
    assert_eq!(shown(&s), ["Ken", "Carmella"]);
}

#[test]
fn a_navigation_menu_hands_focus_back() {
    let mut s = Screen::new(|app, theme, layer| {
        NavigationMenu::new("nav")
            .value(app.open.then_some("a"))
            .item(NavigationMenuItem::trigger("a", "Docs", text("Content")))
            .on_change(|s: &mut App, open| s.open = open.is_some())
            .build(theme, layer)
    });
    s.keys([Key::Tab, Key::Enter]);
    assert!(s.app().open);
    assert_eq!(s.keys([Key::Escape]), "Docs");
    assert!(!s.app().open);
}

#[test]
fn a_long_select_opens_on_its_selected_item() {
    let mut s = Screen::new(|app, theme, layer| {
        let value = if app.value.is_empty() { "60" } else { &app.value };
        let select = (0..80).fold(Select::new("s").value(Some(value)).open(app.open), |s, i| s.item(i.to_string(), format!("Item {i}")));
        select.on_change(|s: &mut App, v| s.value = v.to_string(), |s: &mut App, open| s.open = open).build(theme, layer)
    });
    assert_eq!(s.keys([Key::Tab, Key::Enter]), "Item 60");
    let lists = s.role("list-box");
    let items: Vec<Node> = s.role("list-box-option").into_iter().filter(|n| n.name == "Item 60").collect();
    let ([_, top, _, height], [_, y, _, _]) = (lists[0].bounds, items[0].bounds);
    assert!(y >= top && y < top + height, "the item at {y} is outside the list at {top}, {height} high");
    assert_eq!(s.keys([Key::Down, Key::Enter]), "Item 61");
    assert_eq!((s.app().value.as_str(), s.app().open), ("61", false));
}

#[test]
fn a_calendar_walks_across_months_and_over_disabled_days() {
    let page: Page = |app, theme, _| {
        Calendar::new(app.month.unwrap_or(Date::new(2026, 11, 1)))
            .selected(Some(Date::new(2026, 11, 28)))
            .disabled(|d| d.day == 21)
            .on_select(|_: &mut App, _| {})
            .on_month_change(|s: &mut App, month| s.month = Some(month))
            .build(theme)
    };
    // Tab passes the two month buttons first.
    let from_the_28th = |key: Key| Screen::new(page).keys([Key::Tab, Key::Tab, Key::Tab, key]);
    assert_eq!(from_the_28th(Key::Up), "November 14", "the 21st is disabled");
    assert_eq!(from_the_28th(Key::Down), "December 5");
    assert_eq!(from_the_28th(Key::PageDown), "December 28");
    assert_eq!(from_the_28th(Key::PageUp), "October 28");
    assert_eq!(from_the_28th(Key::Home), "November 22");
    let mut s = Screen::new(page);
    assert_eq!(s.keys([Key::Tab, Key::Tab, Key::Tab, Key::Right, Key::Right, Key::Right]), "December 1");
    assert_eq!(s.app().month, Some(Date::new(2026, 12, 1)));
    assert_eq!(s.keys([Key::Left]), "November 30");
}

#[test]
fn a_code_is_typed_deleted_and_pasted() {
    let mut s = Screen::new(|app, theme, _| {
        InputOTP::new(6)
            .groups([3, 3])
            .aria_label("Code")
            .value(&app.edit)
            .on_edit(|s: &mut App| &mut s.edit)
            .on_change(|s: &mut App, _| s.edits += 1)
            .build(theme)
    });
    assert_eq!(s.role("text-input").len(), 1, "a phone raises its keyboard for a text field only");
    s.press("Code");
    s.type_text("12");
    s.keys([Key::Backspace, Key::Left]);
    s.type_text("9");
    assert_eq!((s.app().edit.text.as_str(), s.app().edits), ("19", 4), "typing goes on at the end");
    s.0.paste("12 34 56 78");
    s.settle();
    assert_eq!(s.app().edit.text, "191234");
    s.type_text("5");
    assert_eq!(s.app().edit.text, "191234");
}

#[test]
fn the_arrows_beat_a_resting_pointer_in_a_command_list() {
    let mut s = Screen::new(|app, theme, _| {
        let group = (0..40).fold(CommandGroup::new(), |g, i| g.item(CommandItem::new(format!("Item {i}"))));
        let command = Command::new("c")
            .query(&app.edit)
            .active(Some(app.value.as_str()).filter(|v| !v.is_empty()))
            .group(group)
            .on_edit(|s: &mut App| &mut s.edit)
            .on_active(|s: &mut App, v| s.value = v.to_string());
        col().w(300.0).child(command.build(theme))
    });
    s.press("Search");
    let [x, y, ..] = s.at("Item 6");
    s.0.pointer_move(x + 20.0, y + 10.0);
    s.settle();
    assert_eq!(s.app().value, "Item 6");
    s.keys(vec![Key::Down; 12]);
    assert_eq!(s.app().value, "Item 18");
}

#[test]
fn a_carousel_keeps_its_keys_at_the_end() {
    let mut s = Screen::new(|app, theme, _| {
        let carousel = (0..3).fold(Carousel::new().index(app.index), |c, i| c.item(text(format!("Slide {i}"))));
        col().w(320.0).child(carousel.on_change(|s: &mut App, i| s.index = i).build(theme))
    });
    s.press("Next slide");
    assert_eq!(s.keys([Key::Enter, Key::Enter]), "Next slide");
    assert_eq!(s.app().index, 2);
    s.keys([Key::Left]);
    assert_eq!(s.app().index, 1);
}

#[test]
fn a_resize_handle_drags_from_its_grip() {
    let page: Page = |app, theme, _| {
        let group = ResizablePanelGroup::new().class("h-full").panel(50.0, text("A")).handle(true).panel(50.0, text("B"));
        col().w(400.0).h(200.0).child(group.sizes(&app.sizes).length(400.0).on_resize(|s: &mut App, sizes| s.sizes = sizes).build(theme))
    };
    // A finger gets a wider strip than a mouse.
    for (touch, reach) in [(false, 5.0), (true, 15.0)] {
        for off in [-reach, 0.0, reach] {
            let mut s = Screen::sized(page, 800.0, 700.0, touch);
            let [x, y, w, h] = s.at("Resize");
            s.drag(x + w / 2.0 + off, y + h / 2.0, 80.0);
            assert_eq!(s.app().sizes, [70.0, 30.0], "from {off} beside the line");
        }
    }
}

#[test]
fn toasts_and_tooltips_fit_a_phone() {
    let s = Screen::sized(
        |_, theme, layer| {
            Toaster::new().toasts([Toast::new("t", "Event has been created")]).build(theme, layer);
            Tooltip::new("t")
                .open(true)
                .text("A long explanation that goes on for much longer than a phone is wide, on and on")
                .trigger(Button::new("Hover").build(theme))
                .build(theme, layer)
        },
        320.0,
        600.0,
        true,
    );
    let shown: Vec<Node> = s.role("status").into_iter().chain(s.role("tooltip")).filter(|n| n.bounds[2] > 1.0).collect();
    assert_eq!(shown.len(), 2);
    for n in shown {
        assert!(n.bounds[0] >= 0.0 && n.bounds[0] + n.bounds[2] <= 320.0, "{n:?}");
    }
}

const LONG: &str = "A rather long line that surely does not fit into two hundred points";

#[test]
fn long_text_stays_in_its_box() {
    let pages: [Page; 8] = [
        |_, theme, _| CardHeader::new().child(CardTitle::new(LONG).build(theme)).build(theme),
        |_, theme, _| row().w_full().gap(8.0).child(Checkbox::new().build(theme)).child(Label::new(LONG).build(theme)),
        |_, theme, _| Alert::new().child(AlertTitle::new(LONG).build(theme)).build(theme),
        |_, theme, _| Empty::new().child(EmptyHeader::new().child(EmptyTitle::new(LONG).build(theme)).build(theme)).build(theme),
        |_, theme, _| Command::new("c").group(CommandGroup::new().item(CommandItem::new(LONG))).build(theme),
        |_, theme, layer| Select::new("s").class("w-full").value(Some("a")).item("a", LONG).build(theme, layer),
        |_, theme, _| {
            BreadcrumbList::new().child(BreadcrumbItem::new().child(BreadcrumbLink::new(LONG).build(theme)).build(theme)).build(theme)
        },
        |_, theme, _| {
            BreadcrumbList::new().child(BreadcrumbItem::new().child(BreadcrumbPage::new(LONG).build(theme)).build(theme)).build(theme)
        },
    ];
    // 400 points less the page's 100 on each side.
    for (i, page) in pages.into_iter().enumerate() {
        let s = Screen::sized(page, 400.0, 700.0, false);
        let texts: Vec<[f32; 4]> = s.0.elements().into_iter().filter(|e| e.text.as_deref() == Some(LONG)).map(|e| e.rect).collect();
        assert!(!texts.is_empty(), "page {i} shows no text");
        for [x, _, w, _] in texts {
            assert!(x >= 100.0 && x + w <= 300.5, "page {i}: text from {x}, {w} wide");
        }
    }
}

#[test]
fn a_disabled_label_ignores_a_press() {
    let mut s = Screen::new(|_, theme, _| Label::new("Terms").disabled(true).on_press(|s: &mut App| s.open = true).build(theme));
    s.press("Terms");
    assert!(!s.app().open);
}

#[test]
fn progress_is_announced() {
    let s = Screen::new(|_, theme, _| Progress::new().value(40.0).build(theme));
    assert_eq!(s.role("progress-indicator").len(), 1);
}

#[test]
fn what_a_tab_holds_still_moves() {
    let mut s = Screen::new(|app, theme, _| {
        let carousel = (0..3).fold(Carousel::new().index(app.index), |c, i| c.item(text(format!("Slide {i}"))));
        let carousel = col().w(320.0).child(carousel.on_change(|s: &mut App, i| s.index = i).build(theme));
        Tabs::new("a").trigger("a", "Preview").content("a", carousel).build(theme)
    });
    let rest = s.x_y("Slide 0").0;
    s.tap("Next slide", 0.15);
    let x = s.x_y("Slide 0").0;
    assert!(x < rest - 20.0 && x > rest - 300.0, "the slide is on its way, from {rest} at {x}");
}

#[test]
fn a_drawer_slides_out_by_its_own_height() {
    let mut s = Screen::new(|app, theme, layer| {
        let body = col().grow(1.0).h(200.0).child(text("Body"));
        Drawer::new("d").open(app.open).on_close(|s: &mut App| s.open = false).child(body).build(theme, layer);
        Button::new("Open").on_press(|s: &mut App| s.open = true).build(theme)
    });
    s.press("Open");
    let (_, rest) = s.x_y("Body");
    assert!((450.0..510.0).contains(&rest), "its 200 points show above the window's bottom, not at {rest}");
    s.0.key(KeyEvent { key: Key::Escape, mods: Mods::default() });
    s.run(0.1);
    let (_, y) = s.x_y("Body");
    assert!(y > rest + 10.0 && y < rest + 230.0, "from {rest}, at {y}");
}

#[test]
fn a_navigation_menu_slides_between_items() {
    let mut s = Screen::new(|app, theme, layer| {
        NavigationMenu::new("nav")
            .value((!app.value.is_empty()).then_some(app.value.as_str()))
            .item(NavigationMenuItem::trigger("a", "One", text("First")))
            .item(NavigationMenuItem::trigger("b", "Two", text("Second")))
            .on_change(|s: &mut App, open| s.value = open.unwrap_or_default().to_string())
            .build(theme, layer)
    });
    s.keys([Key::Tab, Key::Enter]);
    let (rest, _) = s.x_y("First");
    for (go, comes, leaves, side) in [("Two", "Second", "First", 1.0), ("One", "First", "Second", -1.0)] {
        let [x, y, w, h] = s.at(go);
        s.0.pointer_move(x + w / 2.0, y + h / 2.0);
        s.run(0.05);
        assert!((s.x_y(comes).0 - rest) * side > 10.0, "{comes} comes in from that side");
        assert!((s.x_y(leaves).0 - rest) * side < -10.0, "{leaves} makes way to the other");
        s.settle();
        assert_eq!(s.x_y(comes).0, rest);
    }
}

#[test]
fn a_hover_card_waits_for_the_pointer() {
    let mut s = Screen::new(|app, theme, layer| {
        HoverCard::new("h")
            .open(app.open)
            .on_open_change(|s: &mut App, open| s.open = open)
            .trigger(Button::new("Hover").build(theme))
            .child(text("Card"))
            .build(theme, layer)
    });
    let [x, y, w, h] = s.at("Hover");
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    s.0.pointer_move(x, y);
    s.run(0.6);
    assert!(!s.app().open, "700 ms");
    s.run(0.3);
    assert!(s.app().open);
    let (cx, cy) = s.x_y("Card");
    // Into the card, back to the trigger, and across it again: each leaves one area for the other.
    for (x, y) in [(cx + 2.0, cy + 2.0), (x, y), (cx + 2.0, cy + 2.0)] {
        s.0.pointer_move(x, y);
        s.run(0.5);
        assert!(s.app().open, "the pointer is still in one of the two");
    }
    s.0.pointer_move(700.0, 600.0);
    s.run(0.2);
    assert!(s.app().open, "300 ms");
    s.run(0.2);
    assert!(!s.app().open);
}

#[test]
fn a_toast_leaves_where_it_is_swiped() {
    let mut s = Screen::new(|app, theme, layer| {
        let toasts = (!app.open).then(|| Toast::new("t", "Saved").on_dismiss(|s: &mut App| s.open = true));
        Toaster::new().toasts(toasts).build(theme, layer);
        el()
    });
    let (rest, y) = s.x_y("Saved");
    s.drag(rest + 5.0, y + 5.0, 40.0);
    assert!(!s.app().open, "45 points it is");
    assert_eq!(s.x_y("Saved").0, rest, "and back");
    s.0.pointer_down(rest + 5.0, y + 5.0);
    for dx in [30.0, 60.0] {
        s.0.pointer_move(rest + 5.0 + dx, y + 5.0);
        s.run(0.02);
        assert_eq!(s.x_y("Saved").0, rest + dx, "it follows the finger");
    }
    s.0.pointer_up(rest + 65.0, y + 5.0);
    s.run(0.08);
    assert!(s.app().open);
    assert!(s.x_y("Saved").0 > rest + 80.0, "on to the right");
}

#[test]
fn a_toast_stack_opens_in_place() {
    let mut s = Screen::new(|app, theme, layer| {
        let toasts = ["Old", "New"].map(|t| Toast::new(t, t));
        Toaster::new().stack(true).hovered(app.open).on_hover(|s: &mut App, on| s.open = on).toasts(toasts).build(theme, layer);
        el()
    });
    let (behind, front) = (s.x_y("Old").1, s.x_y("New"));
    s.0.pointer_move(front.0 + 5.0, front.1 + 5.0);
    s.run(0.12);
    let (old, new) = (s.x_y("Old").1, s.x_y("New").1);
    s.settle();
    let open = s.x_y("Old").1;
    assert!(old < behind - 5.0 && old > open + 5.0, "the one behind moves from {behind} to {open}, now at {old}");
    assert!((new - front.1).abs() < 1.0, "the front one stays");
}
