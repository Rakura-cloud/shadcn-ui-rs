//! shadcn/ui `Sidebar`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/sidebar.tsx`.
//!
//! A column laid out beside the page (`row().child(sidebar).child(SidebarInset…)`): the expanded
//! width is 16rem and `collapsible="icon"`'s is 3rem ([`Sidebar::collapsed`]). Rune has no context,
//! so the collapsed flag is passed to the parts that change with it ([`SidebarGroup::collapsed`],
//! [`SidebarMenuButton::collapsed`], [`SidebarMenuSub::collapsed`]), and the open state is the
//! caller's: [`sidebar_trigger`] only reports a press. The `--sidebar-*` colours are
//! [`SidebarColors`]. The `floating` and `inset` variants are [`Sidebar::variant`] with
//! [`sidebar_inset_card`] for the page, and the mobile sidebar is [`Sidebar::build_sheet`] (a left
//! `Sheet` 18 rem wide; the caller decides when the window is mobile). Gaps: the `offcanvas`
//! mode and the right side, the cookie and the ⌘B shortcut, the rail, hiding badges while collapsed (the caller drops them), menu actions, skeletons and the collapsed tooltips.

use rune::{Color, Cursor, El, Icon, TextStyle, Transition, col, icon, oklch, oklcha, row, text};

use super::button::{Button, Size, Variant};
use super::sheet::{Sheet, SheetSide};
use crate::icons;
use crate::theme::Theme;

/// `transition-[width] duration-200 ease-linear`. A spring has no straight line; 0.3 s passes 50 and 90 % within
/// 20 ms of where 200 ms of linear does.
const SLIDE: rune::Spring = crate::motion::css(0.3);

/// `--sidebar-width` and `--sidebar-width-icon`.
const WIDTH: f32 = 256.0;
const WIDTH_ICON: f32 = 48.0;

/// The `--sidebar-*` tokens of `:root` and `.dark`.
#[derive(Clone, Copy, Debug)]
pub struct SidebarColors {
    pub background: Color,
    pub foreground: Color,
    pub primary: Color,
    pub primary_foreground: Color,
    pub accent: Color,
    pub accent_foreground: Color,
    pub border: Color,
    pub ring: Color,
}

impl SidebarColors {
    pub fn of(theme: &Theme) -> SidebarColors {
        if theme.dark {
            SidebarColors {
                background: oklch(0.205, 0.0, 0.0),
                foreground: oklch(0.985, 0.0, 0.0),
                primary: oklch(0.488, 0.243, 264.376),
                primary_foreground: oklch(0.985, 0.0, 0.0),
                accent: oklch(0.269, 0.0, 0.0),
                accent_foreground: oklch(0.985, 0.0, 0.0),
                border: oklcha(1.0, 0.0, 0.0, 0.1),
                ring: oklch(0.439, 0.0, 0.0),
            }
        } else {
            SidebarColors {
                background: oklch(0.985, 0.0, 0.0),
                foreground: oklch(0.0, 0.0, 0.0),
                primary: oklch(0.205, 0.0, 0.0),
                primary_foreground: oklch(0.985, 0.0, 0.0),
                accent: oklch(0.97, 0.0, 0.0),
                accent_foreground: oklch(0.205, 0.0, 0.0),
                border: oklch(0.922, 0.0, 0.0),
                ring: oklch(0.708, 0.0, 0.0),
            }
        }
    }
}

/// `variant`: `sidebar` (a bordered column), `floating` (a rounded card inset by 8 pt) or `inset`
/// (the column blends into the page, which becomes the card).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarVariant {
    #[default]
    Sidebar,
    Floating,
    Inset,
}

pub struct Sidebar {
    variant: SidebarVariant,
    collapsed: bool,
    children: Vec<El>,
}

impl Sidebar {
    pub fn new() -> Sidebar {
        Sidebar { variant: SidebarVariant::Sidebar, collapsed: false, children: Vec::new() }
    }

    pub fn variant(mut self, variant: SidebarVariant) -> Self {
        self.variant = variant;
        self
    }

    /// `collapsible="icon"` while closed.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let c = SidebarColors::of(theme);
        let width = if self.collapsed { WIDTH_ICON } else { WIDTH };
        if self.variant == SidebarVariant::Sidebar {
            // `bg-sidebar` with `border-r` (`group-data-[side=left]:border-r`).
            return col()
                .key("sidebar")
                .motion(SLIDE)
                .role("navigation")
                .w(width)
                .h_full()
                .fill(c.background)
                .border_sides([0.0, 1.0, 0.0, 0.0], c.border)
                .border_layout()
                .children(self.children);
        }
        // `p-2`; collapsed, the layout gap is 3 rem + 1 rem but the fixed container is 2 px wider.
        let outer = width + if self.collapsed { 16.0 } else { 0.0 };
        let inner_w = if self.collapsed { width + 2.0 } else { width - 16.0 };
        let mut inner = col().w(inner_w).h_full().fill(c.background).children(self.children);
        if self.variant == SidebarVariant::Floating {
            inner = inner.radius(theme.radius_lg()).border(1.0, c.border).border_layout();
            for layer in crate::tw::ShadowKind::Sm.shadows() {
                inner = inner.box_shadow(layer);
            }
        }
        col().key("sidebar").motion(SLIDE).role("navigation").w(outer).h_full().py(8.0).pl(8.0).child(inner)
    }

    /// The mobile sidebar: a left `Sheet` (`w-(--sidebar-width)` of 18 rem, `bg-sidebar p-0`, no
    /// close button) holding the same children. `variant` and `collapsed` do not apply.
    pub fn build_sheet<S: 'static>(
        self,
        theme: &Theme,
        key: &str,
        open: bool,
        on_close: impl Fn(&mut S) + Clone + 'static,
        layer: &mut Vec<El>,
    ) {
        let c = SidebarColors::of(theme);
        Sheet::new(key)
            .aria_label("Sidebar")
            .open(open)
            .side(SheetSide::Left)
            .show_close_button(false)
            .class("w-[288px] p-0")
            .on_close(on_close)
            .child(col().w_full().h_full().fill(c.background).children(self.children))
            .build(theme, layer);
    }
}

impl Default for Sidebar {
    fn default() -> Self {
        Self::new()
    }
}

/// `SidebarHeader` and `SidebarFooter`: `flex flex-col gap-2 p-2`.
pub fn sidebar_section(children: impl IntoIterator<Item = El>) -> El {
    col().w_full().gap(8.0).padding(8.0).children(children)
}

/// `SidebarContent`: `flex min-h-0 flex-1 flex-col gap-2 overflow-auto` (hidden while collapsed).
pub fn sidebar_content(collapsed: bool, children: impl IntoIterator<Item = El>) -> El {
    let content = col().w_full().grow(1.0).min_h(0.0).gap(8.0).children(children);
    if collapsed { content.clip_rounded(0.0) } else { content.scroll(rune::ScrollSpec { stick_bottom: false }) }
}

/// `SidebarSeparator`: `mx-2 w-auto bg-sidebar-border`, 1 pt.
pub fn sidebar_separator(theme: &Theme) -> El {
    col().h(1.0).mx(8.0).fill(SidebarColors::of(theme).border)
}

/// `SidebarGroup` with its `SidebarGroupLabel`: `relative flex w-full min-w-0 flex-col p-2`.
pub struct SidebarGroup {
    label: Option<String>,
    collapsed: bool,
    children: Vec<El>,
}

impl SidebarGroup {
    pub fn new() -> SidebarGroup {
        SidebarGroup { label: None, collapsed: false, children: Vec::new() }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The label hides (`group-data-[collapsible=icon]:opacity-0`, pulled up by `-mt-8`).
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let c = SidebarColors::of(theme);
        let mut group = col().w_full().padding(8.0);
        if let (Some(label), false) = (self.label, self.collapsed) {
            // `h-8 px-2 text-xs font-medium text-sidebar-foreground/70`.
            // `transition-[margin,opacity] duration-200 ease-linear`: the opacity half, on the node that unmounts (a spring
            // of 0.3 s reaches 90 % where a linear 200 ms does).
            group = group.child(
                row()
                    .key("group-label")
                    .w_full()
                    .h(32.0)
                    .px(8.0)
                    .items_center()
                    .transition(Transition::opacity().springs(crate::motion::pair(0.3, 0.3)))
                    .child(text(label).font(TextStyle::new(12.0, 500.0).lh(16.0)).color(c.foreground.alpha(0.7)).single_line()),
            );
        }
        group.children(self.children)
    }
}

impl Default for SidebarGroup {
    fn default() -> Self {
        Self::new()
    }
}

/// `SidebarMenu`: `flex w-full min-w-0 flex-col gap-1`.
pub fn sidebar_menu(items: impl IntoIterator<Item = El>) -> El {
    col().w_full().gap(4.0).children(items)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuVariant {
    #[default]
    Default,
    Outline,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SidebarMenuSize {
    #[default]
    Default,
    Sm,
    Lg,
}

/// `SidebarMenuButton`: icons, labels and any other children in the order they are added.
pub struct SidebarMenuButton {
    variant: SidebarMenuVariant,
    size: SidebarMenuSize,
    active: bool,
    collapsed: bool,
    aria_label: Option<String>,
    children: Vec<Content>,
    press: Option<Box<dyn FnOnce(El) -> El>>,
}

enum Content {
    Icon(&'static Icon),
    Label(String),
    Child(El),
}

impl SidebarMenuButton {
    pub fn new() -> SidebarMenuButton {
        SidebarMenuButton {
            variant: SidebarMenuVariant::Default,
            size: SidebarMenuSize::Default,
            active: false,
            collapsed: false,
            aria_label: None,
            children: Vec::new(),
            press: None,
        }
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.children.push(Content::Icon(icon));
        self
    }

    /// The accessible name, for a button with no `label` of its own (a logo tile).
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.children.push(Content::Label(label.into()));
        self
    }

    /// Any other content (a logo tile, a two-line name).
    pub fn child(mut self, child: El) -> Self {
        self.children.push(Content::Child(child));
        self
    }

    pub fn variant(mut self, variant: SidebarMenuVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: SidebarMenuSize) -> Self {
        self.size = size;
        self
    }

    /// `isActive`.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// `group-data-[collapsible=icon]`: a 2 rem square showing only the first child.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let c = SidebarColors::of(theme);
        let height = match self.size {
            SidebarMenuSize::Default => 32.0,
            SidebarMenuSize::Sm => 28.0,
            SidebarMenuSize::Lg => 48.0,
        };
        let font = TextStyle::new(if self.size == SidebarMenuSize::Sm { 12.0 } else { 14.0 }, if self.active { 500.0 } else { 400.0 })
            .lh(if self.size == SidebarMenuSize::Sm { 16.0 } else { 20.0 });
        let color = if self.active { c.accent_foreground } else { c.foreground };
        let name = self
            .aria_label
            .clone()
            .or_else(|| self.children.iter().find_map(|c| if let Content::Label(l) = c { Some(l.clone()) } else { None }));
        let mut button = row().role("button").items_center().gap(8.0).radius(theme.radius_md()).cursor(Cursor::Pointer).focusable(true);
        button = if self.collapsed {
            button.w(32.0).h(32.0).padding(if self.size == SidebarMenuSize::Lg { 0.0 } else { 8.0 }).justify_center()
        } else {
            button.w_full().h(height).padding(8.0)
        };
        if self.active {
            button = button.fill(c.accent);
        } else {
            button = crate::motion::hover_instant(button.hover(c.accent));
        }
        if self.variant == SidebarMenuVariant::Outline {
            // `bg-background shadow-[0_0_0_1px_var(--sidebar-border)]`.
            button = button.border(1.0, c.border);
            if !self.active {
                button = button.fill(theme.colors.background);
            }
        }
        // Collapsed to an icon, the label is not drawn but is still the button's name.
        if let Some(name) = name {
            button = button.label(name);
        }
        for (i, content) in self.children.into_iter().enumerate() {
            if self.collapsed && i > 0 {
                break;
            }
            button = button.child(match content {
                Content::Icon(glyph) => icon(glyph, 16.0).a11y_hidden().color(color),
                Content::Label(label) => text(label).font(font).color(color).single_line().a11y_hidden(),
                Content::Child(child) => child,
            });
        }
        match self.press {
            Some(press) => press(button),
            None => button,
        }
    }
}

impl Default for SidebarMenuButton {
    fn default() -> Self {
        Self::new()
    }
}

/// `SidebarMenuItem` with an optional `SidebarMenuBadge` and `SidebarMenuSub`.
pub fn sidebar_menu_item(theme: &Theme, button: El, badge: Option<&str>, sub: Option<El>) -> El {
    let c = SidebarColors::of(theme);
    let mut item = col().w_full().child(button);
    if let Some(badge) = badge {
        // `absolute top-1.5 right-1 flex h-5 min-w-5 items-center justify-center rounded-md px-1 text-xs font-medium tabular-nums`.
        item =
            item.child(row().absolute(0.0, 0.0).w_full().h(32.0).justify_end().items_start().pr(4.0).pt(6.0).child(
                row().h(20.0).min_w(20.0).px(4.0).items_center().justify_center().child(
                    text(badge.to_string()).font(TextStyle::new(12.0, 500.0).lh(16.0)).color(c.foreground).single_line().a11y_hidden(),
                ),
            ));
    }
    match sub {
        Some(sub) => item.child(sub),
        None => item,
    }
}

/// `SidebarMenuSub`: `mx-3.5 flex flex-col gap-1 border-l px-2.5 py-0.5`, shifted 1 pt right.
pub fn sidebar_menu_sub(theme: &Theme, collapsed: bool, items: impl IntoIterator<Item = El>) -> El {
    if collapsed {
        return col().h(0.0);
    }
    col()
        .mx(14.0)
        .ml(15.0)
        .gap(4.0)
        .px(10.0)
        .py(2.0)
        .border_sides([0.0, 0.0, 0.0, 1.0], SidebarColors::of(theme).border)
        .border_layout()
        .children(items)
}

/// `SidebarMenuSubButton`: `h-7 gap-2 rounded-md px-2 text-sm`, shifted 1 pt left.
pub struct SidebarMenuSubButton {
    label: String,
    active: bool,
    press: Option<Box<dyn FnOnce(El) -> El>>,
}

impl SidebarMenuSubButton {
    pub fn new(label: impl Into<String>) -> Self {
        SidebarMenuSubButton { label: label.into(), active: false, press: None }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let c = SidebarColors::of(theme);
        let mut button = row()
            .role("link")
            .w_full()
            .h(28.0)
            .px(8.0)
            .ml(-1.0)
            .items_center()
            .radius(theme.radius_md())
            .cursor(Cursor::Pointer)
            .focusable(true);
        button = if self.active { button.fill(c.accent) } else { crate::motion::hover_instant(button.hover(c.accent)) };
        let color = if self.active { c.accent_foreground } else { c.foreground };
        button = button
            .label(self.label.clone())
            .child(text(self.label).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(color).single_line().a11y_hidden());
        match self.press {
            Some(press) => press(button),
            None => button,
        }
    }
}

/// `SidebarTrigger`: a ghost icon button, `size-7`.
pub fn sidebar_trigger<S: 'static>(theme: &Theme, f: impl Fn(&mut S) + 'static) -> El {
    Button::icon_only(&icons::PANEL_LEFT)
        .variant(Variant::Ghost)
        .size(Size::Icon)
        .class("size-7")
        .aria_label("Toggle Sidebar")
        .on_press(f)
        .build(theme)
}

/// `SidebarInset`: the page beside the sidebar, `relative flex w-full flex-1 flex-col bg-background`.
pub fn sidebar_inset(theme: &Theme, children: impl IntoIterator<Item = El>) -> El {
    col().grow(1.0).min_w(0.0).h_full().fill(theme.colors.background).children(children)
}

/// `SidebarInset` beside an `inset` sidebar: `m-2 ml-0 rounded-xl shadow-sm` (`ml-2` while collapsed).
pub fn sidebar_inset_card(theme: &Theme, collapsed: bool, children: impl IntoIterator<Item = El>) -> El {
    let mut inset = col()
        .grow(1.0)
        .min_w(0.0)
        .my(8.0)
        .mr(8.0)
        .ml(if collapsed { 8.0 } else { 0.0 })
        .fill(theme.colors.background)
        .radius(theme.radius_xl())
        .children(children);
    for layer in crate::tw::ShadowKind::Sm.shadows() {
        inset = inset.box_shadow(layer);
    }
    inset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_expanded_and_collapsed_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for collapsed in [false, true] {
                for variant in [SidebarVariant::Sidebar, SidebarVariant::Floating, SidebarVariant::Inset] {
                    let button = SidebarMenuButton::new().icon(&icons::HOUSE).label("Home").active(true).collapsed(collapsed).build(&theme);
                    let sub = sidebar_menu_sub(&theme, collapsed, [SidebarMenuSubButton::new("Overview").build(&theme)]);
                    let group = SidebarGroup::new()
                        .label("Application")
                        .collapsed(collapsed)
                        .child(sidebar_menu([sidebar_menu_item(&theme, button, Some("12"), Some(sub))]))
                        .build(&theme);
                    let _ = Sidebar::new().variant(variant).collapsed(collapsed).child(sidebar_section([group])).build(&theme);
                    let _ = sidebar_inset_card(&theme, collapsed, [col()]);
                }
            }
        }
    }

    #[test]
    fn the_mobile_sidebar_is_a_sheet_only_while_open() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        Sidebar::new().build_sheet(&theme, "m", false, |_: &mut ()| {}, &mut layer);
        assert!(layer.is_empty());
        Sidebar::new().child(col()).build_sheet(&theme, "m", true, |_: &mut ()| {}, &mut layer);
        assert_eq!(layer.len(), 2, "scrim and panel");
    }
}
