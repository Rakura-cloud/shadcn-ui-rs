//! Native select, scroll area, resizable panels and carousel: each scene shows one over the page.

use rune::{El, TextStyle, col, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::theme::Theme;

use crate::State as App;
use crate::menus::page;

pub struct ToastData {
    pub id: u32,
    pub kind: ToastKind,
    pub title: &'static str,
    pub description: Option<&'static str>,
    pub undo: bool,
    /// Seconds on the app clock when it expires; infinite for `duration: Infinity`.
    pub due: f64,
}

pub struct State {
    pub chart_active: Option<usize>,
    pub sidebar_collapsed: bool,
    pub sidebar_mobile: bool,
    pub toasts: Vec<ToastData>,
    pub next_toast: u32,
    pub native_open: [bool; 3],
    pub native_value: [String; 3],
    pub outer: Vec<f32>,
    pub inner: Vec<f32>,
    pub slide: usize,
}

impl Default for State {
    fn default() -> Self {
        State {
            chart_active: Some(1),
            sidebar_collapsed: false,
            sidebar_mobile: false,
            toasts: Vec::new(),
            next_toast: 0,
            native_open: [false; 3],
            native_value: Default::default(),
            outer: vec![50.0, 50.0],
            inner: vec![25.0, 75.0],
            slide: 0,
        }
    }
}

pub fn native_select_section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    let status = Select::new("ns-status")
        .native(true)
        .class("w-[220px]")
        .value(Some(&state.native_value[0]))
        .open(state.native_open[0])
        .item("", "Select status")
        .item("todo", "Todo")
        .item("done", "Done")
        .on_change(|s: &mut App, v| s.extras.native_value[0] = v.to_string(), |s: &mut App, open| s.extras.native_open[0] = open)
        .build(theme, layer);
    let department = Select::new("ns-dept")
        .native(true)
        .size(SelectSize::Sm)
        .class("w-[220px]")
        .value(Some(&state.native_value[1]))
        .open(state.native_open[1])
        .item("", "Select department")
        .label("Engineering")
        .item("frontend", "Frontend")
        .on_change(|s: &mut App, v| s.extras.native_value[1] = v.to_string(), |s: &mut App, open| s.extras.native_open[1] = open)
        .build(theme, layer);
    let role = Select::new("ns-role")
        .native(true)
        .invalid(true)
        .class("w-[220px]")
        .value(Some(&state.native_value[2]))
        .open(state.native_open[2])
        .item("", "Select role")
        .item("admin", "Admin")
        .on_change(|s: &mut App, v| s.extras.native_value[2] = v.to_string(), |s: &mut App, open| s.extras.native_open[2] = open)
        .build(theme, layer);
    let disabled =
        Select::new("ns-off").native(true).disabled(true).class("w-[220px]").value(Some("")).item("", "Disabled").build(theme, layer);
    let anchor = |el: El| row().items_start().child(el);
    page(theme, "Native select", "A styled system select (closed).").child(
        col().w_full().gap(24.0).items_start().child(anchor(status)).child(anchor(department)).child(anchor(role)).child(anchor(disabled)),
    )
}

pub fn scroll_area_section(theme: &Theme) -> El {
    let mut tags =
        col().w_full().padding(16.0).child(text("Tags").font(TextStyle::new(14.0, 500.0).lh(14.0)).color(theme.colors.foreground).mb(16.0));
    for i in (1..=50).rev() {
        tags = tags
            .child(text(format!("v1.2.0-beta.{i}")).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.foreground))
            .child(Separator::new().class("my-2").build(theme));
    }
    let vertical = ScrollArea::new().class("h-72 w-48 rounded-md border").child(tags).build(theme);

    let mut photos = row().gap(16.0).padding(16.0);
    for artist in ["Ornella Binni", "Tom Byrom", "Vladimir Malyavko"] {
        let caption = row()
            .child(text("Photo by ").font(TextStyle::new(12.0, 400.0).lh(16.0)).color(theme.colors.muted_foreground).single_line())
            .child(text(artist).font(TextStyle::new(12.0, 600.0).lh(16.0)).color(theme.colors.foreground).single_line());
        photos = photos
            .child(col().child(rune::el().w(120.0).h(160.0).radius(theme.radius_md()).fill(theme.colors.muted)).child(caption.pt(8.0)));
    }
    let horizontal = ScrollArea::new().class("w-96 rounded-md border").horizontal(true).child(photos).build(theme);
    page(theme, "Scroll area", "Vertical and horizontal, scroll bars always shown.")
        .child(col().w_full().gap(40.0).items_start().child(vertical).child(horizontal))
}

pub fn resizable_section(theme: &Theme, state: &State) -> El {
    let label = |value: &str| text(value.to_string()).font(TextStyle::new(16.0, 600.0).lh(24.0)).color(theme.colors.foreground);
    let centered = |value: &str| row().w_full().h_full().padding(24.0).items_center().justify_center().child(label(value));
    let inner = ResizablePanelGroup::new()
        .vertical(true)
        .sizes(&state.inner)
        .length(199.0)
        .class("h-[200px]")
        .panel(25.0, centered("Two"))
        .handle(true)
        .panel(75.0, centered("Three"))
        .on_resize(|s: &mut App, sizes| s.extras.inner = sizes)
        .build(theme);
    let outer = ResizablePanelGroup::new()
        .class("max-w-md rounded-lg border md:min-w-[450px]")
        .sizes(&state.outer)
        .length(447.0)
        .panel(50.0, row().w_full().h(200.0).padding(24.0).items_center().justify_center().child(label("One")))
        .handle(true)
        .panel(50.0, inner)
        .on_resize(|s: &mut App, sizes| s.extras.outer = sizes)
        .build(theme);
    page(theme, "Resizable", "Nested panel groups with grips.").child(outer)
}

pub fn carousel_section(theme: &Theme, state: &State) -> El {
    let mut carousel =
        Carousel::new().class("w-full max-w-xs").length(320.0).index(state.slide).on_change(|s: &mut App, i| s.extras.slide = i);
    for n in 1..=5 {
        let card = Card::new().child(
            CardContent::new()
                .class("flex aspect-square items-center justify-center p-6")
                .child(text(n.to_string()).font(TextStyle::new(36.0, 600.0).lh(40.0)).color(theme.colors.foreground))
                .build(theme),
        );
        carousel = carousel.item(col().w_full().padding(4.0).child(card.build(theme)));
    }
    page(theme, "Carousel", "The first slide; previous is disabled.").child(row().w_full().px(48.0).child(carousel.build(theme)))
}

pub fn sonner_section(theme: &Theme, state: &State, interactive: bool, layer: &mut Vec<El>) -> El {
    Toaster::new()
        .toasts(state.toasts.iter().map(|t| {
            let id = t.id;
            let mut toast = Toast::new(format!("toast-{id}"), t.title).kind(t.kind);
            if let Some(description) = t.description {
                toast = toast.description(description);
            }
            if t.undo {
                toast = toast.on_action("Undo", move |s: &mut App| s.extras.toasts.retain(|t| t.id != id));
            }
            toast
        }))
        .build(theme, layer);
    let note = if state.toasts.iter().any(|t| t.undo) || state.toasts.is_empty() {
        "A toast with a description and an action."
    } else {
        "Toast types, listed."
    };
    let mut page = page(theme, "Sonner", note);
    if interactive {
        page = page.child(
            row().child(
                Button::new("Show Toast")
                    .variant(Variant::Outline)
                    .on_press_tx(|s: &mut App, tx: &mut rune::Tx| {
                        let id = s.extras.next_toast;
                        s.extras.next_toast += 1;
                        s.extras.toasts.push(ToastData {
                            id,
                            kind: ToastKind::Default,
                            title: "Event has been created",
                            description: Some("Sunday, December 03, 2023 at 9:00 AM"),
                            undo: true,
                            due: tx.clock() + 4.0,
                        });
                        tx.wake_at(tx.clock() + 4.0);
                    })
                    .build(theme),
            ),
        );
    }
    page
}

/// The whole window: the sidebar beside its inset page, as the reference lays it out.
pub fn sidebar_page(theme: &Theme, state: &State, scene: &str, layer: &mut Vec<El>) -> El {
    let mobile = scene == "sidebar-mobile";
    let collapsed = state.sidebar_collapsed && !mobile;
    let variant = match scene {
        "sidebar-floating" => SidebarVariant::Floating,
        "sidebar-inset" => SidebarVariant::Inset,
        _ => SidebarVariant::Sidebar,
    };
    let c = SidebarColors::of(theme);
    let font = |size: f32, weight: f32, lh: f32| TextStyle::new(size, weight).lh(lh);
    let two_lines = |a: &str, b: &str| {
        col()
            .grow(1.0)
            .child(text(a.to_string()).font(font(14.0, 500.0, 17.5)).color(c.foreground).single_line())
            .child(text(b.to_string()).font(font(12.0, 400.0, 15.0)).color(c.foreground).single_line())
    };
    let logo = row()
        .w(32.0)
        .h(32.0)
        .radius(theme.radius_lg())
        .fill(c.primary)
        .items_center()
        .justify_center()
        .child(rune::icon(&shadcn_ui_rs::icons::COMMAND, 16.0).color(c.primary_foreground));
    let header = sidebar_section([sidebar_menu([sidebar_menu_item(
        theme,
        SidebarMenuButton::new()
            .size(SidebarMenuSize::Lg)
            .collapsed(collapsed)
            .aria_label("Acme Inc")
            .child(logo)
            .child(two_lines("Acme Inc", "Enterprise"))
            .build(theme),
        None,
        None,
    )])]);
    let nav = [
        ("Home", &shadcn_ui_rs::icons::HOUSE, true, None),
        ("Inbox", &shadcn_ui_rs::icons::INBOX, false, Some("12")),
        ("Calendar", &shadcn_ui_rs::icons::CALENDAR, false, None),
        ("Search", &shadcn_ui_rs::icons::SEARCH, false, None),
        ("Settings", &shadcn_ui_rs::icons::SETTINGS, false, None),
    ];
    let application = SidebarGroup::new().label("Application").collapsed(collapsed).child(sidebar_menu(nav.iter().map(
        |(title, glyph, active, badge)| {
            // `group-data-[collapsible=icon]:hidden` on the badge.
            sidebar_menu_item(
                theme,
                SidebarMenuButton::new().icon(glyph).label(*title).active(*active).collapsed(collapsed).build(theme),
                if collapsed { None } else { *badge },
                None,
            )
        },
    )));
    let sub = sidebar_menu_sub(
        theme,
        collapsed,
        [SidebarMenuSubButton::new("Overview").active(true).build(theme), SidebarMenuSubButton::new("Releases").build(theme)],
    );
    let projects = SidebarGroup::new().label("Projects").collapsed(collapsed).child(sidebar_menu([sidebar_menu_item(
        theme,
        SidebarMenuButton::new().icon(&shadcn_ui_rs::icons::FOLDER_KANBAN).label("Design Engineering").collapsed(collapsed).build(theme),
        None,
        Some(sub),
    )]));
    let avatar = row()
        .w(32.0)
        .h(32.0)
        .radius(theme.radius_lg())
        .fill(theme.colors.muted)
        .items_center()
        .justify_center()
        .child(text("CN").font(font(12.0, 400.0, 16.0)).color(theme.colors.foreground).single_line());
    let mut user =
        SidebarMenuButton::new().size(SidebarMenuSize::Lg).collapsed(collapsed).child(avatar).child(two_lines("shadcn", "m@example.com"));
    user = user.child(rune::icon(&shadcn_ui_rs::icons::CHEVRONS_UP_DOWN, 16.0).color(c.foreground));
    let footer = sidebar_section([sidebar_menu([sidebar_menu_item(theme, user.build(theme), None, None)])]);
    let sidebar = Sidebar::new()
        .variant(variant)
        .collapsed(collapsed)
        .child(header)
        .child(sidebar_content(collapsed, [application.build(theme), sidebar_separator(theme), projects.build(theme)]))
        .child(footer);
    let top = row()
        .w_full()
        .h(48.0)
        .items_center()
        .gap(8.0)
        .px(16.0)
        .border_sides([0.0, 0.0, 1.0, 0.0], theme.colors.border)
        .border_layout()
        .child(
            sidebar_trigger(theme, move |s: &mut App| {
                if mobile {
                    s.extras.sidebar_mobile = !s.extras.sidebar_mobile
                } else {
                    s.extras.sidebar_collapsed = !s.extras.sidebar_collapsed
                }
            })
            .ml(-4.0),
        )
        .child(Separator::new().orientation(SeparatorOrientation::Vertical).class("mr-2 h-4").build(theme))
        .child(text("Dashboard").font(font(14.0, 400.0, 20.0)).color(theme.colors.foreground).single_line());
    let body = [
        top,
        text("The page content sits beside the sidebar.")
            .font(font(14.0, 400.0, 20.0))
            .color(theme.colors.muted_foreground)
            .wrap()
            .w_full()
            .padding(16.0),
    ];
    if mobile {
        sidebar.build_sheet(theme, "sidebar-sheet", state.sidebar_mobile, |s: &mut App| s.extras.sidebar_mobile = false, layer);
        return row().w_full().h_full().child(sidebar_inset(theme, body));
    }
    let inset = if variant == SidebarVariant::Inset { sidebar_inset_card(theme, collapsed, body) } else { sidebar_inset(theme, body) };
    // `has-data-[variant=inset]:bg-sidebar`: the page behind the inset card is the sidebar's colour.
    let window = row().w_full().h_full().child(sidebar.build(theme)).child(inset);
    if variant == SidebarVariant::Inset { window.fill(c.background) } else { window }
}

pub fn chart_section(theme: &Theme, state: &State, kind: ChartKind) -> El {
    let blue = |hex: &str| rune::color::hex(hex).unwrap_or(theme.colors.primary);
    let series = vec![ChartSeries::new("Desktop", blue("#2563eb")), ChartSeries::new("Mobile", blue("#60a5fa"))];
    let data = [
        ("January", [186.0, 80.0]),
        ("February", [305.0, 200.0]),
        ("March", [237.0, 120.0]),
        ("April", [73.0, 190.0]),
        ("May", [209.0, 130.0]),
        ("June", [214.0, 140.0]),
    ]
    .iter()
    .map(|(month, values)| (month.to_string(), values.to_vec()))
    .collect();
    let margin_x = if kind == ChartKind::Bar { 0.0 } else { 12.0 };
    let chart = Chart::new(kind, series, data)
        .margin_top(70.0)
        .margin_x(margin_x)
        .active(state.chart_active)
        .on_active(|s: &mut App, i| s.extras.chart_active = i)
        .build(theme);
    let note = match kind {
        ChartKind::Bar => "A grouped bar chart with grid, axis, legend and the tooltip open on February.",
        ChartKind::Line => "A line chart with natural curves, dots and the tooltip open on February.",
        ChartKind::Area => "An area chart with natural curves and the tooltip open on February.",
        ChartKind::Pie => "A pie chart: one slice per category.",
    };
    page(theme, "Chart", note).child(row().w_full().items_start().child(chart))
}
