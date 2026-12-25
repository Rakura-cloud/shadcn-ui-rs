//! What `DropdownMenu`, `ContextMenu` and `Menubar` share: the menu surface and its entries,
//! ported from the `*MenuContent`, `*Item`, `*CheckboxItem`, `*RadioItem`, `*Label`, `*Separator`,
//! `*Shortcut` and `*Sub*` parts of the three TSX files (they differ in a few classes, see
//! [`MenuKind`]).
//!
//! Handlers are stored type-erased and wired when the owning menu gets its `on_open_change`:
//! a pressed entry runs its own handler, then closes the menu, as Radix does. A sub menu opens
//! while its trigger is hovered (caller state plus [`MenuSub::on_open_change`]) and closes when the
//! pointer moves to a sibling. Arrow keys and typeahead move through the items (Rune's focus group). A menu taller than `MAX_H` scrolls (a sub menu does not). Gaps: none known.

use std::any::Any;
use std::rc::Rc;

use rune::{Align, Cursor, El, Icon, Side, col, el, icon, row, text};

use super::overlay;
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

const ITEM: &str = "relative flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-hidden select-none";
const CHECK_ITEM: &str = "relative flex cursor-default items-center gap-2 rounded-sm py-1.5 pr-2 pl-8 text-sm outline-hidden select-none";
const SUB_TRIGGER: &str = "flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-hidden select-none";
const LABEL: &str = "px-2 py-1.5 text-sm font-medium";
const SEPARATOR: &str = "-mx-1 my-1 h-px bg-border";
/// The tallest a menu grows before it scrolls, in points.
const MAX_H: f32 = 384.0;
/// What the scroll cap estimates a menu's height with, from the class strings (the test below checks
/// them): an item, sub trigger or label is `py-1.5` around `text-sm`'s 20 pt line, a separator `h-px my-1`,
/// and the content adds its `p-1` and 1 pt border at each end. A sub menu moves up by that inset so
/// its first entry lines up with its trigger.
const ROW_H: f32 = 32.0;
const SEPARATOR_H: f32 = 9.0;
const CONTENT_INSET: f32 = 5.0;
const SHORTCUT: &str = "ml-auto text-xs tracking-widest text-muted-foreground";
const SUB_CONTENT: &str = "z-50 min-w-[8rem] overflow-hidden rounded-md border bg-popover p-1 text-popover-foreground shadow-lg";

/// Which component's variant of the shared parts to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuKind {
    Dropdown,
    Context,
    Menubar,
}

impl MenuKind {
    /// `*MenuContent`'s classes.
    pub(crate) const fn content_classes(self) -> &'static str {
        match self {
            MenuKind::Dropdown | MenuKind::Context => {
                "z-50 min-w-[8rem] overflow-x-hidden overflow-y-auto rounded-md border bg-popover p-1 text-popover-foreground shadow-md"
            }
            MenuKind::Menubar => "z-50 min-w-[12rem] overflow-hidden rounded-md border bg-popover p-1 text-popover-foreground shadow-md",
        }
    }

    /// The checkbox and radio items' corner: `rounded-xs` in the menubar.
    const fn check_radius(self) -> &'static str {
        match self {
            MenuKind::Menubar => "rounded-xs",
            _ => "rounded-sm",
        }
    }

    /// The sub trigger's `gap-2`: the context menu's and the menubar's have none.
    const fn sub_gap(self) -> &'static str {
        match self {
            MenuKind::Dropdown => "gap-2",
            MenuKind::Context | MenuKind::Menubar => "gap-0",
        }
    }
}

/// An entry's own handler, run before the menu closes.
pub type Press = Rc<dyn Fn(&mut dyn Any)>;
/// Adds the press that runs an entry's handler and closes the menu.
pub type Wire = Rc<dyn Fn(El, Option<Press>) -> El>;
/// Makes a sub menu's open state follow the hover: `true` on its trigger, `false` on a sibling.
type Hover = Rc<dyn Fn(El, bool) -> El>;
/// Adds a sub menu's keys: Right, Enter or Space on its trigger opens it and focuses `String` (its content), Left
/// inside it (`true`) closes it and focuses `String` (the trigger).
type Keys = Rc<dyn Fn(El, bool, String) -> El>;

pub(super) fn press_of<S: 'static>(f: impl Fn(&mut S) + 'static) -> Press {
    Rc::new(move |any| {
        let s = any.downcast_mut::<S>();
        debug_assert!(s.is_some(), "a menu entry's handler takes the state type of the menu's on_open_change");
        if let Some(s) = s {
            f(s)
        }
    })
}

/// A wire from a menu's `close` callback, for the owning component's `on_open_change`.
pub fn wire<S: 'static>(close: Rc<dyn Fn(&mut S)>) -> Wire {
    Rc::new(move |el, press| {
        let close = close.clone();
        el.on_press(move |s: &mut S| {
            if let Some(press) = &press {
                press(s);
            }
            close(s);
        })
    })
}

pub struct MenuItem {
    label: String,
    shortcut: Option<String>,
    icon: Option<&'static Icon>,
    destructive: bool,
    disabled: bool,
    inset: bool,
    press: Option<Press>,
}

impl MenuItem {
    pub fn new(label: impl Into<String>) -> Self {
        MenuItem { label: label.into(), shortcut: None, icon: None, destructive: false, disabled: false, inset: false, press: None }
    }

    /// `*MenuShortcut`, at the end of the row.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `variant="destructive"`.
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// `inset`: `pl-8`, lining up with checkbox and radio items.
    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(press_of(f));
        self
    }
}

pub struct MenuCheckboxItem {
    label: String,
    checked: bool,
    shortcut: Option<String>,
    disabled: bool,
    press: Option<Press>,
}

impl MenuCheckboxItem {
    pub fn new(label: impl Into<String>, checked: bool) -> Self {
        MenuCheckboxItem { label: label.into(), checked, shortcut: None, disabled: false, press: None }
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(press_of(f));
        self
    }
}

pub struct MenuRadioItem {
    label: String,
    checked: bool,
    disabled: bool,
    press: Option<Press>,
}

impl MenuRadioItem {
    pub fn new(label: impl Into<String>, checked: bool) -> Self {
        MenuRadioItem { label: label.into(), checked, disabled: false, press: None }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(press_of(f));
        self
    }
}

pub struct MenuSub {
    label: String,
    inset: bool,
    class: String,
    open: bool,
    menu: Menu,
    hover: Option<Hover>,
    keys: Option<Keys>,
}

impl MenuSub {
    pub fn new(label: impl Into<String>, menu: Menu) -> Self {
        MenuSub { label: label.into(), inset: false, class: String::new(), open: false, menu, hover: None, keys: None }
    }

    pub fn inset(mut self) -> Self {
        self.inset = true;
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Classes for `*MenuSubContent`, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Called with `true` when the trigger is hovered and `false` when the pointer moves to a
    /// sibling entry. The caller closes the sub menu with its menu (and any nested one): the
    /// component does not reset `open`. One open sub menu per menu: a second one's trigger
    /// cannot also close the first, since a row keeps a single hover handler.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let f = Rc::new(f);
        let key_f = f.clone();
        self.keys = Some(Rc::new(move |el, inside, focus| {
            let f = key_f.clone();
            el.on_key(move |s: &mut S, key, tx| {
                let wanted = match &key.key {
                    rune::Key::Left => inside,
                    rune::Key::Right | rune::Key::Enter => !inside,
                    rune::Key::Text(t) => !inside && t == " ",
                    _ => false,
                };
                if !wanted {
                    return false;
                }
                f(s, !inside);
                tx.focus(focus.clone(), true);
                true
            })
        }));
        self.hover = Some(Rc::new(move |el, open| {
            let f = f.clone();
            el.on_hover_change(move |s: &mut S, hovered, _tx| {
                if hovered {
                    f(s, open)
                }
            })
        }));
        self
    }
}

enum Entry {
    Item(MenuItem),
    Check(MenuCheckboxItem),
    Radio(MenuRadioItem),
    Label(String, bool),
    Separator,
    Sub(MenuSub),
}

impl Entry {
    /// Whether focus can rest on it.
    fn enabled(&self) -> bool {
        match self {
            Entry::Item(item) => !item.disabled,
            Entry::Check(item) => !item.disabled,
            Entry::Radio(item) => !item.disabled,
            Entry::Sub(_) => true,
            Entry::Label(..) | Entry::Separator => false,
        }
    }
}

/// The entries of one menu: `DropdownMenuContent`'s children.
#[derive(Default)]
pub struct Menu {
    entries: Vec<Entry>,
}

impl Menu {
    pub fn new() -> Self {
        Menu::default()
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.entries.push(Entry::Item(item));
        self
    }

    pub fn checkbox(mut self, item: MenuCheckboxItem) -> Self {
        self.entries.push(Entry::Check(item));
        self
    }

    pub fn radio(mut self, item: MenuRadioItem) -> Self {
        self.entries.push(Entry::Radio(item));
        self
    }

    /// `*MenuLabel`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Label(label.into(), false));
        self
    }

    /// `*MenuLabel inset`.
    pub fn inset_label(mut self, label: impl Into<String>) -> Self {
        self.entries.push(Entry::Label(label.into(), true));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    #[allow(clippy::should_implement_trait)] // `sub` is the shadcn name (`DropdownMenuSub`)
    pub fn sub(mut self, sub: MenuSub) -> Self {
        self.entries.push(Entry::Sub(sub));
        self
    }
}

/// Builds the menu surface (without placing it). An open sub menu goes into `subs`, which the
/// caller pushes after the surface: a sub menu anchors to its trigger, which has to be mounted first.
/// `key` prefixes the keys of the surface (`{key}-content`) and its entries.
pub(crate) fn surface(theme: &Theme, kind: MenuKind, class: &str, key: &str, menu: Menu, wire: Option<&Wire>, subs: &mut Vec<El>) -> El {
    let style = Style::parse(&merge_classes([kind.content_classes(), class]), theme);
    let mut content = style.apply(col(), theme).key(format!("{key}-content")).role("menu").focus_group();
    // Radix caps the content at the window's free height (`max-h-(--radix-*-content-available-height) overflow-y-auto`).
    // Rune has no such variable: a menu taller than `MAX_H` scrolls.
    let height: f32 =
        menu.entries.iter().map(|e| if matches!(e, Entry::Separator) { SEPARATOR_H } else { ROW_H }).sum::<f32>() + 2.0 * CONTENT_INSET;
    if height > MAX_H {
        content = content.max_h(MAX_H).scroll(rune::ScrollSpec { stick_bottom: false });
    }
    // Focus goes to the first entry that can be chosen, so the arrows and Enter work from the start.
    let first = menu.entries.iter().position(Entry::enabled);
    let rows = entries(theme, kind, key, menu, wire, subs).into_iter().enumerate();
    content.children(rows.map(|(i, el)| if Some(i) == first { el.autofocus() } else { el }))
}

fn entries(theme: &Theme, kind: MenuKind, key: &str, menu: Menu, wire: Option<&Wire>, subs: &mut Vec<El>) -> Vec<El> {
    // A sub menu that is open: its trigger's hover closes it from any sibling.
    let closer: Option<Hover> = menu.entries.iter().find_map(|e| match e {
        Entry::Sub(sub) if sub.open => sub.hover.clone(),
        _ => None,
    });
    let mut rows = Vec::new();
    for (i, entry) in menu.entries.into_iter().enumerate() {
        let sibling = |el: El| match &closer {
            Some(close) => close(el, false),
            None => el,
        };
        rows.push(match entry {
            Entry::Item(item) => sibling(item_row(theme, item, wire)),
            Entry::Check(item) => sibling(check_row(theme, kind, item, wire)),
            Entry::Radio(item) => sibling(radio_row(theme, kind, item, wire)),
            Entry::Label(label, inset) => sibling(label_row(theme, &label, inset)),
            Entry::Separator => separator_row(theme),
            Entry::Sub(sub) => sub_row(theme, kind, &format!("{key}-sub{i}"), sub, wire, subs),
        });
    }
    rows
}

fn wired(el: El, press: Option<Press>, wire: Option<&Wire>) -> El {
    // The wire comes from the owning menu's `on_open_change` (or a Menubar's `on_change`).
    debug_assert!(
        press.is_none() || wire.is_some(),
        "a menu entry has on_press, but its menu has no on_open_change, so the press would do nothing"
    );
    match wire {
        Some(wire) => wire(el, press),
        None => el,
    }
}

fn label_text(style: &Style, label: String, color: rune::Color) -> El {
    text(label).font(style.text_style()).color(color).single_line().a11y_hidden()
}

/// `ml-auto`: takes the free width of the row and puts `child` at its end, so the gap to the label
/// stays the row's `gap-2`.
pub(super) fn at_end(child: El) -> El {
    row().grow(1.0).justify_end().items_center().child(child)
}

fn shortcut_text(theme: &Theme, shortcut: String) -> El {
    let style = Style::parse(SHORTCUT, theme);
    text(shortcut).font(style.text_style()).color(style.resolved_text_color(theme)).single_line().a11y_hidden()
}

fn item_row(theme: &Theme, item: MenuItem, wire: Option<&Wire>) -> El {
    let inset = if item.inset { "pl-8" } else { "" };
    let style = Style::parse(&merge_classes([ITEM, inset]), theme);
    let color = if item.destructive { theme.colors.destructive } else { style.resolved_text_color(theme) };
    let mut row_el = style.apply(row(), theme).role("menuitem").label(item.label.clone()).w_full();
    if !item.disabled {
        // `focus:bg-accent`, shown for the pointer's hover as Radix does.
        let hover = if item.destructive {
            crate::components::button::composite(theme.colors.destructive.alpha(if theme.dark { 0.2 } else { 0.1 }), theme.colors.popover)
        } else {
            theme.colors.accent
        };
        row_el = row_el.focusable(true).focus_highlight(hover).cursor(Cursor::Default);
    }
    if let Some(ic) = item.icon {
        // `[&_svg:not([class*='text-'])]:text-muted-foreground`, destructive keeps its colour.
        let tint = if item.destructive { theme.colors.destructive } else { theme.colors.muted_foreground };
        row_el = row_el.child(icon(ic, 16.0).a11y_hidden().color(tint));
    }
    row_el = row_el.child(label_text(&style, item.label, color));
    if let Some(shortcut) = item.shortcut {
        row_el = row_el.child(at_end(shortcut_text(theme, shortcut)));
    }
    if item.disabled {
        return row_el.disabled(true).layer_opacity(0.5);
    }
    wired(row_el, item.press, wire)
}

fn indicator_row(style: &Style, theme: &Theme, label: String, shortcut: Option<String>, indicator: Option<El>, disabled: bool) -> El {
    let mut row_el = style.apply(row(), theme).w_full().label(label.clone());
    if !disabled {
        row_el = row_el.focusable(true).focus_highlight(theme.colors.accent).cursor(Cursor::Default);
    }
    row_el = row_el.child(label_text(style, label, style.resolved_text_color(theme)));
    if let Some(shortcut) = shortcut {
        row_el = row_el.child(at_end(shortcut_text(theme, shortcut)));
    }
    if let Some(indicator) = indicator {
        // `absolute left-2 flex size-3.5 items-center justify-center`.
        row_el = row_el.child(
            row()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .pl(8.0)
                .items_center()
                .child(row().w(14.0).h(14.0).items_center().justify_center().child(indicator)),
        );
    }
    if disabled { row_el.disabled(true).layer_opacity(0.5) } else { row_el }
}

fn check_row(theme: &Theme, kind: MenuKind, item: MenuCheckboxItem, wire: Option<&Wire>) -> El {
    let style = Style::parse(&merge_classes([CHECK_ITEM, kind.check_radius()]), theme);
    let indicator =
        item.checked.then(|| icon(&icons::CHECK, 16.0).a11y_hidden().color(theme.colors.foreground).transition(rune::Transition::none()));
    let row_el =
        indicator_row(&style, theme, item.label, item.shortcut, indicator, item.disabled).role("menuitemcheckbox").checked(item.checked);
    if item.disabled { row_el } else { wired(row_el, item.press, wire) }
}

fn radio_row(theme: &Theme, kind: MenuKind, item: MenuRadioItem, wire: Option<&Wire>) -> El {
    let style = Style::parse(&merge_classes([CHECK_ITEM, kind.check_radius()]), theme);
    // `size-2 fill-current`: lucide's circle (r 10, stroke 2) is 22/24 of the 8 pt box.
    let indicator =
        item.checked.then(|| el().w(7.33).h(7.33).radius(3.67).fill(theme.colors.foreground).transition(rune::Transition::none()));
    let row_el = indicator_row(&style, theme, item.label, None, indicator, item.disabled).role("menuitemradio").checked(item.checked);
    if item.disabled { row_el } else { wired(row_el, item.press, wire) }
}

fn label_row(theme: &Theme, label: &str, inset: bool) -> El {
    let style = Style::parse(&merge_classes([LABEL, if inset { "pl-8" } else { "" }]), theme);
    style.apply(row(), theme).w_full().child(label_text(&style, label.to_string(), style.resolved_text_color(theme)))
}

fn separator_row(theme: &Theme) -> El {
    let style = Style::parse(SEPARATOR, theme);
    style.apply(el(), theme).h(1.0).mx(-4.0).fill(theme.colors.border)
}

fn sub_row(theme: &Theme, kind: MenuKind, key: &str, sub: MenuSub, wire: Option<&Wire>, subs: &mut Vec<El>) -> El {
    let style = Style::parse(&merge_classes([SUB_TRIGGER, kind.sub_gap(), if sub.inset { "pl-8" } else { "" }]), theme);
    let color = style.resolved_text_color(theme);
    let mut trigger = style
        .apply(row(), theme)
        .key(key.to_string())
        .role("menuitem")
        .label(sub.label.clone())
        .expanded(sub.open)
        .w_full()
        .cursor(Cursor::Default);
    // `focus:bg-accent data-[state=open]:bg-accent`.
    trigger = trigger.focusable(true).focus_highlight(theme.colors.accent);
    if sub.open {
        trigger = trigger.fill(theme.colors.accent);
    }
    // The menubar's chevron has no `text-muted-foreground`: it takes the text colour.
    let chevron = if kind == MenuKind::Menubar { theme.colors.foreground } else { theme.colors.muted_foreground };
    trigger =
        trigger.child(label_text(&style, sub.label, color)).child(at_end(icon(&icons::CHEVRON_RIGHT, 16.0).a11y_hidden().color(chevron)));
    if let Some(hover) = &sub.hover {
        trigger = hover(trigger, true);
    }
    if let Some(keys) = &sub.keys {
        trigger = keys(trigger, false, format!("{key}-content"));
    }
    if sub.open {
        let sub_style = Style::parse(&merge_classes([SUB_CONTENT, &sub.class]), theme);
        let rows = entries(theme, kind, key, sub.menu, wire, subs);
        let content = sub_style.apply(col(), theme).key(format!("{key}-content")).role("menu").focus_group().children(rows);
        let content = match &sub.keys {
            Some(keys) => keys(content, true, key.to_string()),
            None => content,
        };
        // `sideOffset 0`, and the first entry lines up with the trigger.
        subs.push(overlay::anchored(content, key, Side::Right, Align::Start, 0.0).mt(-CONTENT_INSET));
    }
    trigger
}

#[cfg(test)]
mod height_tests {
    use super::*;

    #[test]
    fn the_height_estimate_matches_the_classes() {
        let theme = Theme::light();
        for classes in [ITEM, CHECK_ITEM, SUB_TRIGGER, LABEL] {
            let s = Style::parse(classes, &theme);
            assert_eq!(s.padding[0].unwrap() + s.padding[2].unwrap() + s.text_style().line_height, ROW_H, "{classes}");
        }
        let rule = Style::parse(SEPARATOR, &theme);
        assert_eq!(rule.margin[0].unwrap() + rule.margin[2].unwrap() + 1.0, SEPARATOR_H);
        let content = Style::parse(MenuKind::Dropdown.content_classes(), &theme);
        assert_eq!(content.padding[0].unwrap() + content.border_width.unwrap(), CONTENT_INSET);
    }
}
