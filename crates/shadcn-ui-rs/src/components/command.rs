//! shadcn/ui `Command` (cmdk), ported from `ref/ui/apps/v4/registry/new-york-v4/ui/command.tsx`.
//!
//! The query (a [`TextEdit`]) and the active item are the caller's state, as with the other popups:
//! [`Command::on_edit`] reaches the query, [`Command::on_active`] reports the item the pointer or the
//! arrow keys moved to, and each [`CommandItem::on_select`] runs on a press or Enter. Focus stays in
//! the input, as in cmdk: Up and Down move the active item (wrapping), Home and End jump to the
//! ends. Items filter by their label (and keywords): a substring ranks above a subsequence, and
//! results are sorted by that rank. Gaps: cmdk's exact scoring, `CommandDialog` (put a [`Command`]
//! in a [`super::Dialog`] with `overflow-hidden p-0`). The arrows scroll the active item into view.

use std::rc::Rc;

use rune::{Cursor, El, Icon, Key, ScrollSpec, TextEdit, col, icon, row, text};

use super::input::Input;
use super::menu::{Press, press_of};
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// `h-full` is left out: its parent has no set height, so it is `auto` there too.
pub const ROOT_CLASSES: &str = "flex w-full flex-col overflow-hidden rounded-md bg-popover text-popover-foreground";
pub const INPUT_WRAPPER_CLASSES: &str = "flex h-9 items-center gap-2 px-3";
pub const INPUT_CLASSES: &str = "h-9 border-0 bg-transparent px-0 py-0 shadow-none rounded-md dark:bg-transparent focus-visible:ring-0";
pub const LIST_CLASSES: &str = "max-h-[300px] scroll-py-1 overflow-x-hidden overflow-y-auto";
pub const EMPTY_CLASSES: &str = "py-6 text-center text-sm";
pub const GROUP_CLASSES: &str = "overflow-hidden p-1 text-foreground";
pub const HEADING_CLASSES: &str = "px-2 py-1.5 text-xs font-medium text-muted-foreground";
/// `-mx-1` is left out: the list has no padding to cancel.
pub const SEPARATOR_CLASSES: &str = "h-px bg-border";
pub const ITEM_CLASSES: &str = "relative flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm outline-hidden select-none";
pub const SHORTCUT_CLASSES: &str = "ml-auto text-xs tracking-widest text-muted-foreground";

/// Reports an item active when the pointer moves onto it; and wires the input's keys.
type ItemWire = Rc<dyn Fn(El, &str) -> El>;
/// Called with the new active value.
type Report<S> = Rc<dyn Fn(&mut S, &str)>;
type KeyWire = Rc<dyn Fn(El, Vec<(String, Option<Press>)>, Option<String>) -> El>;

pub struct CommandItem {
    label: String,
    value: Option<String>,
    keywords: Vec<String>,
    icon: Option<&'static Icon>,
    shortcut: Option<String>,
    disabled: bool,
    check: Option<bool>,
    press: Option<Press>,
    click: Option<Rc<dyn Fn(El) -> El>>,
}

impl CommandItem {
    pub fn new(label: impl Into<String>) -> Self {
        CommandItem {
            label: label.into(),
            value: None,
            keywords: Vec::new(),
            icon: None,
            shortcut: None,
            disabled: false,
            check: None,
            press: None,
            click: None,
        }
    }

    /// `value`, which the active item is named by; the label by default.
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Extra text the filter matches.
    pub fn keywords(mut self, keywords: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.keywords = keywords.into_iter().map(Into::into).collect();
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `CommandShortcut`.
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The combobox's trailing `<Check className="ml-auto" />`: always laid out, drawn when `checked`.
    pub fn check(mut self, checked: bool) -> Self {
        self.check = Some(checked);
        self
    }

    /// Runs on a press and on Enter while the item is active.
    pub fn on_select<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let press = press_of(f);
        self.press = Some(press.clone());
        self.click = Some(Rc::new(move |el| {
            let press = press.clone();
            el.on_press(move |s: &mut S| press(s))
        }));
        self
    }

    fn value_of(&self) -> &str {
        self.value.as_deref().unwrap_or(&self.label)
    }

    /// How well `query` matches (0 = hidden): 1 for an exact match, then prefix, substring, and
    /// subsequence of the label and keywords.
    fn score(&self, query: &str) -> f32 {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return 1.0;
        }
        let best = std::iter::once(self.label.as_str()).chain(self.keywords.iter().map(String::as_str)).map(|hay| {
            let hay = hay.to_lowercase();
            if hay == query {
                1.0
            } else if hay.starts_with(&query) {
                0.9
            } else if hay.contains(&query) {
                0.7
            } else if is_subsequence(&query, &hay) {
                0.3
            } else {
                0.0
            }
        });
        best.fold(0.0, f32::max)
    }
}

/// The input's keys: Up / Down / Home / End move the active item (through `report`), Enter runs it.
/// The scrolling list's key; the arrow keys scroll an item into view inside it.
fn list_key(command: &str) -> String {
    format!("{command}-list")
}

/// An item row's key.
fn item_key(command: &str, value: &str) -> String {
    format!("{command}-item-{value}")
}

fn keys<S: 'static>(report: Option<Report<S>>, scope: String) -> KeyWire {
    Rc::new(move |el, items, active| {
        let (report, scope) = (report.clone(), scope.clone());
        el.on_input_key(move |s: &mut S, key, tx| {
            if items.is_empty() {
                return false;
            }
            let at = active.as_ref().and_then(|a| items.iter().position(|(v, _)| v == a)).unwrap_or(0);
            let to = match key.key {
                Key::Down => (at + 1) % items.len(),
                Key::Up => (at + items.len() - 1) % items.len(),
                Key::Home => 0,
                Key::End => items.len() - 1,
                Key::Enter => {
                    if let Some(press) = &items[at].1 {
                        press(s);
                    }
                    return true;
                }
                _ => return false,
            };
            if let Some(report) = &report {
                report(s, &items[to].0);
            }
            // `scroll-py-1`: cmdk scrolls the active item into view.
            tx.scroll_into_view_in(list_key(&scope), item_key(&scope, &items[to].0));
            true
        })
    })
}

/// Drops the items the query does not match and the groups left empty; groups keep their order,
/// items sort by score within a group.
fn filter(entries: Vec<Entry>, query: &str) -> Vec<Entry> {
    let mut groups = Vec::new();
    for entry in entries {
        match entry {
            Entry::Group(mut group) => {
                let mut scored: Vec<(f32, CommandItem)> =
                    group.items.drain(..).map(|i| (i.score(query), i)).filter(|(s, _)| *s > 0.0).collect();
                scored.sort_by(|a, b| b.0.total_cmp(&a.0));
                group.items = scored.into_iter().map(|(_, i)| i).collect();
                if !group.items.is_empty() {
                    groups.push(Entry::Group(group));
                }
            }
            Entry::Separator => groups.push(Entry::Separator),
        }
    }
    groups
}

fn is_subsequence(needle: &str, hay: &str) -> bool {
    let mut hay = hay.chars();
    needle.chars().all(|c| hay.any(|h| h == c))
}

pub struct CommandGroup {
    heading: Option<String>,
    items: Vec<CommandItem>,
}

impl CommandGroup {
    pub fn new() -> Self {
        CommandGroup { heading: None, items: Vec::new() }
    }

    pub fn heading(mut self, heading: impl Into<String>) -> Self {
        self.heading = Some(heading.into());
        self
    }

    pub fn item(mut self, item: CommandItem) -> Self {
        self.items.push(item);
        self
    }
}

impl Default for CommandGroup {
    fn default() -> Self {
        Self::new()
    }
}

enum Entry {
    Group(CommandGroup),
    Separator,
}

pub struct Command {
    key: String,
    class: String,
    input_class: String,
    placeholder: String,
    query: TextEdit,
    active: Option<String>,
    empty: String,
    entries: Vec<Entry>,
    input: Option<Box<dyn FnOnce(El) -> El>>,
    search: Option<Box<dyn FnOnce(El) -> El>>,
    item_wire: Option<ItemWire>,
    key_wire: Option<KeyWire>,
}

impl Command {
    pub fn new(key: impl Into<String>) -> Command {
        Command {
            key: key.into(),
            class: String::new(),
            input_class: String::new(),
            placeholder: String::new(),
            query: TextEdit::new(""),
            active: None,
            empty: "No results found.".into(),
            entries: Vec::new(),
            input: None,
            search: None,
            item_wire: None,
            key_wire: None,
        }
    }

    /// Classes for the root, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Classes for `CommandInput`'s field, applied after its own.
    pub fn input_class(mut self, class: impl AsRef<str>) -> Self {
        self.input_class = merge_classes([self.input_class.as_str(), class.as_ref()]);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn query(mut self, query: &TextEdit) -> Self {
        self.query = query.clone();
        self
    }

    /// The active item's value; the first match while it is `None` or filtered out.
    pub fn active(mut self, active: Option<&str>) -> Self {
        self.active = active.map(str::to_string);
        self
    }

    /// `CommandEmpty`'s text.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    pub fn group(mut self, group: CommandGroup) -> Self {
        self.entries.push(Entry::Group(group));
        self
    }

    pub fn separator(mut self) -> Self {
        self.entries.push(Entry::Separator);
        self
    }

    /// Reaches the query the input edits.
    pub fn on_edit<S: 'static>(mut self, f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self {
        self.input = Some(Box::new(move |el| el.on_edit(f)));
        // Enter works without `on_active`; only the arrows need it.
        if self.key_wire.is_none() {
            self.key_wire = Some(keys::<S>(None, self.key.clone()));
        }
        self
    }

    /// Called after every edit of the query: cmdk moves the highlight to the first match then, so
    /// the caller clears its active value here.
    pub fn on_search<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.search = Some(Box::new(move |el| el.on_input_change(move |s: &mut S, _| f(s))));
        self
    }

    /// Called with the value the pointer or the keys made active.
    pub fn on_active<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        let f = Rc::new(f);
        let hover = f.clone();
        self.item_wire = Some(Rc::new(move |el, value| {
            let (hover, value) = (hover.clone(), value.to_string());
            // Moving, not hovering: an item the arrow keys scroll under a resting pointer must not take over.
            el.on_pointer_move(move |s: &mut S, _| hover(s, &value))
        }));
        self.key_wire = Some(keys::<S>(Some(f), self.key.clone()));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let query = self.query.text.clone();
        let groups = filter(self.entries, &query);
        // A separator shows only between two visible groups (cmdk hides it while searching).
        let searching = !query.trim().is_empty();
        let enabled: Vec<(String, Option<Press>)> = groups
            .iter()
            .filter_map(|e| if let Entry::Group(g) = e { Some(g) } else { None })
            .flat_map(|g| g.items.iter().filter(|i| !i.disabled).map(|i| (i.value_of().to_string(), i.press.clone())))
            .collect();
        let active = self.active.filter(|a| enabled.iter().any(|(v, _)| v == a)).or_else(|| enabled.first().map(|(v, _)| v.clone()));

        let root_style = Style::parse(&merge_classes([ROOT_CLASSES, &self.class]), theme);
        let mut root = root_style.apply(col(), theme).key(self.key.clone()).role("combobox").label(if self.placeholder.is_empty() {
            "Command menu".to_string()
        } else {
            self.placeholder.clone()
        });

        // `CommandInput`: the search icon (50%) and the field in an `h-9 border-b px-3` row.
        let wrapper = Style::parse(INPUT_WRAPPER_CLASSES, theme);
        let mut field = Input::new()
            .aria_label(if self.placeholder.is_empty() { "Search".to_string() } else { self.placeholder.clone() })
            .value(&self.query)
            .placeholder(self.placeholder)
            .class(merge_classes([INPUT_CLASSES, &self.input_class]))
            .build(theme)
            .key(format!("{}-input", self.key));
        if let Some(wire) = self.input {
            field = wire(field);
        }
        if let Some(wire) = self.search {
            field = wire(field);
        }
        // A focused text field keeps its keys to itself: `on_input_key` is its hook, `on_key` never runs.
        if let Some(wire) = &self.key_wire {
            field = wire(field, enabled.clone(), active.clone());
        }
        let search = icon(&icons::SEARCH, 16.0).a11y_hidden().color(root_style.resolved_text_color(theme)).layer_opacity(0.5);
        // `border-b`: the tw parser has no one-sided borders, so the rule is drawn by hand.
        root = root.child(
            wrapper.apply(row(), theme).border_sides([0.0, 0.0, 1.0, 0.0], theme.colors.border).border_layout().child(search).child(field),
        );

        let mut list = Style::parse(LIST_CLASSES, theme)
            .apply(col(), theme)
            .key(list_key(&self.key))
            .role("listbox")
            .max_h(300.0)
            .scroll(ScrollSpec { stick_bottom: false });
        let mut shown = false;
        let last = groups.len();
        for (i, entry) in groups.into_iter().enumerate() {
            match entry {
                Entry::Group(group) => {
                    shown = true;
                    list = list.child(group_el(theme, &self.key, group, active.as_deref(), self.item_wire.as_ref()));
                }
                Entry::Separator => {
                    if !searching && shown && i + 1 < last {
                        list = list
                            .child(Style::parse(SEPARATOR_CLASSES, theme).apply(col(), theme).h(1.0).w_full().fill(theme.colors.border));
                    }
                }
            }
        }
        if !shown {
            let style = Style::parse(EMPTY_CLASSES, theme);
            list = list.child(
                style
                    .apply(row(), theme)
                    .w_full()
                    .child(text(self.empty).font(style.text_style()).color(style.resolved_text_color(theme)).single_line()),
            );
        }
        root.child(list)
    }
}

fn group_el(theme: &Theme, key: &str, group: CommandGroup, active: Option<&str>, wire: Option<&ItemWire>) -> El {
    let mut el = Style::parse(GROUP_CLASSES, theme).apply(col(), theme).role("group");
    if let Some(heading) = group.heading {
        let style = Style::parse(HEADING_CLASSES, theme);
        el = el.child(
            style
                .apply(row(), theme)
                .w_full()
                .child(text(heading).font(style.text_style()).color(style.resolved_text_color(theme)).single_line()),
        );
    }
    for item in group.items {
        let value = item.value_of().to_string();
        let on = active == Some(value.as_str());
        el = el.child(item_el(theme, key, item, on, wire, &value));
    }
    el
}

fn item_el(theme: &Theme, key: &str, item: CommandItem, active: bool, wire: Option<&ItemWire>, value: &str) -> El {
    let style = Style::parse(ITEM_CLASSES, theme);
    let selected = active && !item.disabled;
    // `data-[selected=true]:bg-accent data-[selected=true]:text-accent-foreground`.
    let color = if selected { theme.colors.accent_foreground } else { style.resolved_text_color(theme) };
    let mut el = style
        .apply(row(), theme)
        .key(item_key(key, value))
        .role("option")
        .label(item.label.clone())
        .w_full()
        .checked(selected)
        .cursor(Cursor::Default);
    if selected {
        el = el.fill(theme.colors.accent);
    }
    if let Some(ic) = item.icon {
        el = el.child(icon(ic, 16.0).a11y_hidden().color(theme.colors.muted_foreground));
    }
    el = el.child(text(item.label).font(style.text_style()).color(color).wrap().shrink().a11y_hidden());
    if let Some(shortcut) = item.shortcut {
        let s = Style::parse(SHORTCUT_CLASSES, theme);
        el = el.child(super::menu::at_end(
            text(shortcut).font(s.text_style()).color(s.resolved_text_color(theme)).single_line().a11y_hidden(),
        ));
    }
    if let Some(checked) = item.check {
        // The TSX's `[&_svg:not([class*='text-'])]:text-muted-foreground`.
        let check =
            icon(&icons::CHECK, 16.0).a11y_hidden().color(theme.colors.muted_foreground).layer_opacity(if checked { 1.0 } else { 0.0 });
        el = el.child(super::menu::at_end(check));
    }
    if item.disabled {
        return el.disabled(true).layer_opacity(0.5);
    }
    if let Some(click) = &item.click {
        el = click(el);
    }
    match wire {
        Some(wire) if !active => wire(el, value),
        _ => el,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(label: &str) -> CommandItem {
        CommandItem::new(label)
    }

    #[test]
    fn scores_rank_exact_then_prefix_then_substring_then_subsequence() {
        let s = |label: &str, q: &str| item(label).score(q);
        assert_eq!(s("Next.js", ""), 1.0);
        assert!(s("Astro", "astro") > s("Astro", "as"));
        assert!(s("Astro", "as") > s("Astro", "tro"));
        assert!(s("Astro", "tro") > s("Astro", "aso"));
        assert_eq!(s("Astro", "xyz"), 0.0);
        assert!(item("Remix").keywords(["router"]).score("rout") > 0.0);
    }

    #[test]
    fn filtering_hides_ranks_and_drops_empty_groups() {
        let entries = || {
            vec![
                Entry::Group(CommandGroup::new().item(item("Calendar")).item(item("Recalibrate"))),
                Entry::Separator,
                Entry::Group(CommandGroup::new().item(item("Billing"))),
            ]
        };
        let labels = |entries: Vec<Entry>| -> Vec<Vec<String>> {
            entries
                .into_iter()
                .filter_map(|e| if let Entry::Group(g) = e { Some(g.items.into_iter().map(|i| i.label).collect()) } else { None })
                .collect()
        };
        assert_eq!(labels(filter(entries(), "")), vec![vec!["Calendar", "Recalibrate"], vec!["Billing"]]);
        // A prefix match outranks the substring match.
        assert_eq!(labels(filter(entries(), "cal")), vec![vec!["Calendar", "Recalibrate"]]);
        assert_eq!(labels(filter(entries(), "bil")), vec![vec!["Billing"]]);
        assert!(labels(filter(entries(), "zzz")).is_empty());
    }
}
