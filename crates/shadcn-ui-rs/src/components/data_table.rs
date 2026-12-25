//! shadcn/ui's Data Table, ported from `ref/ui/apps/v4/registry/new-york-v4/examples/data-table-demo.tsx`.
//!
//! In shadcn it is a recipe over TanStack Table; here it is a component that filters, sorts and pages rows of any type
//! over [`Table`]. What the reader has done to it is a [`DataTableState`] in the caller's state, which the table edits
//! through the accessor it is given. As in TanStack's defaults, a new filter or sort goes back to the first page, and rows stay
//! selected, by their ids, while they are out of sight.
//! A table narrower than its columns need scrolls sideways.
//! Gaps: one filter, on one column; one sorted column; the rows are all in memory (no fetching page by page).

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::ops::Range;
use std::rc::Rc;

use rune::{Align, El, TextEdit, TextStyle, col, icon, row, text};

use super::button::{Button, Size, Variant};
use super::checkbox::Checkbox;
use super::dropdown_menu::DropdownMenu;
use super::input::Input;
use super::menu::{Menu, MenuCheckboxItem};
use super::table::{Column, Table, TableCell, TableHead, TableRow};
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The frame around the rows. Its `overflow-hidden` is the clip of the scrolling box inside.
pub const FRAME_CLASSES: &str = "w-full rounded-md border";
/// The columns of the checkboxes (`p-2` and `size-4`) and of the row menus (`p-2` and `size-8`).
const SELECT_W: f32 = 32.0;
const ACTIONS_W: f32 = 48.0;
/// What a share of the width needs at least before the table scrolls sideways.
const SHARE_W: f32 = 110.0;

#[derive(Clone, Debug, PartialEq)]
enum Open {
    Columns,
    /// The menu of the row with this id.
    Row(String),
}

/// What the reader has done to a [`DataTable`]: sorting, filter, page, hidden columns and selected rows.
#[derive(Clone, Default)]
pub struct DataTableState {
    /// The column's id, and whether it is descending.
    sort: Option<(String, bool)>,
    filter: TextEdit,
    hidden: BTreeSet<String>,
    selected: BTreeSet<String>,
    page: usize,
    open: Option<Open>,
}

impl DataTableState {
    pub fn new() -> DataTableState {
        DataTableState::default()
    }

    /// The ids of the selected rows, on every page.
    pub fn selected(&self) -> impl Iterator<Item = &str> {
        self.selected.iter().map(String::as_str)
    }

    /// Selects a row, or takes it out of the selection.
    pub fn select(&mut self, id: impl Into<String>, on: bool) {
        let id = id.into();
        if on {
            self.selected.insert(id)
        } else {
            self.selected.remove(&id)
        };
    }

    pub fn clear_selection(&mut self) {
        self.selected.clear();
    }

    /// The sorted column's id, and whether it is descending.
    pub fn sorting(&self) -> Option<(&str, bool)> {
        self.sort.as_ref().map(|(id, descending)| (id.as_str(), *descending))
    }

    /// Sorts by a column.
    pub fn sort_by(&mut self, column: impl Into<String>, descending: bool) {
        self.sort = Some((column.into(), descending));
        self.page = 0;
    }

    /// Hides a column, or shows it again.
    pub fn hide(&mut self, column: impl Into<String>, hidden: bool) {
        let column = column.into();
        if hidden {
            self.hidden.insert(column)
        } else {
            self.hidden.remove(&column)
        };
    }
}

type Compare<T> = Box<dyn Fn(&T, &T) -> Ordering>;
type Cell<T> = Box<dyn Fn(&T, &Theme) -> El>;
type Actions<'a, T> = Box<dyn Fn(&T) -> Menu + 'a>;

/// A column over rows of `T`.
pub struct DataColumn<T> {
    id: String,
    header: String,
    text: Box<dyn Fn(&T) -> String>,
    compare: Option<Compare<T>>,
    sortable: bool,
    hideable: bool,
    end: bool,
    width: Column,
    class: String,
    cell: Option<Cell<T>>,
}

impl<T> DataColumn<T> {
    /// `text` is what a row shows in the column, and what the filter and the sorting go by.
    pub fn new(id: impl Into<String>, header: impl Into<String>, text: impl Fn(&T) -> String + 'static) -> DataColumn<T> {
        DataColumn {
            id: id.into(),
            header: header.into(),
            text: Box::new(text),
            compare: None,
            sortable: false,
            hideable: true,
            end: false,
            width: Column::Flex(1.0),
            class: String::new(),
            cell: None,
        }
    }

    /// Makes the header a button that sorts by the column's text, upper and lower case alike.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// Makes the header a button that sorts by `compare`: for numbers and dates, whose text sorts wrongly.
    pub fn sort_by(mut self, compare: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.compare = Some(Box::new(compare));
        self.sortable()
    }

    /// `enableHiding`: whether the column menu lists the column (it does unless told not to).
    pub fn hideable(mut self, hideable: bool) -> Self {
        self.hideable = hideable;
        self
    }

    /// Puts the header and the cells at the end of the column, as numbers go.
    pub fn end(mut self) -> Self {
        self.end = true;
        self
    }

    /// The column's width (an equal share by default).
    pub fn width(mut self, width: Column) -> Self {
        self.width = width;
        self
    }

    /// Classes for the column's cells.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Draws a cell its own way, in place of the text.
    pub fn cell(mut self, cell: impl Fn(&T, &Theme) -> El + 'static) -> Self {
        self.cell = Some(Box::new(cell));
        self
    }

    fn order(&self, a: &T, b: &T) -> Ordering {
        match &self.compare {
            Some(compare) => compare(a, b),
            None => (self.text)(a).to_lowercase().cmp(&(self.text)(b).to_lowercase()),
        }
    }
}

/// The rows left by the filter, in order, and the part of them on the page in sight.
struct Shown {
    rows: Vec<usize>,
    page: usize,
    pages: usize,
    range: Range<usize>,
}

fn arrange<T>(rows: &[T], columns: &[DataColumn<T>], filter: Option<&str>, state: &DataTableState, size: usize) -> Shown {
    let column = |id: &str| columns.iter().find(|c| c.id == id);
    let mut left: Vec<usize> = (0..rows.len()).collect();
    let wanted = state.filter.text.to_lowercase();
    if let Some(column) = filter.and_then(column).filter(|_| !wanted.is_empty()) {
        left.retain(|&i| (column.text)(&rows[i]).to_lowercase().contains(&wanted));
    }
    if let Some((column, descending)) = state.sorting().and_then(|(id, descending)| Some((column(id)?, descending))) {
        // The sort is stable both ways: rows that compare equal keep the order they came in.
        left.sort_by(|&a, &b| {
            let order = column.order(&rows[a], &rows[b]);
            if descending { order.reverse() } else { order }
        });
    }
    let size = size.max(1);
    let pages = left.len().div_ceil(size).max(1);
    // Rows can go away under a page that was in sight.
    let page = state.page.min(pages - 1);
    let range = page * size..left.len().min((page + 1) * size);
    Shown { rows: left, page, pages, range }
}

type Access<S> = Rc<dyn for<'s> Fn(&'s mut S) -> &'s mut DataTableState>;

/// A table to filter, sort, page through and select from.
pub struct DataTable<'a, S, T> {
    key: String,
    state: &'a DataTableState,
    access: Access<S>,
    columns: Vec<DataColumn<T>>,
    rows: &'a [T],
    id: Box<dyn Fn(&T) -> String + 'a>,
    filter: Option<(String, String)>,
    column_menu: bool,
    selectable: bool,
    actions: Option<Actions<'a, T>>,
    page_size: usize,
    empty: String,
    class: String,
}

impl<'a, S: 'static, T> DataTable<'a, S, T> {
    /// `state` is what is drawn, `access` is where in the app's state it lives, and `id` names a row for good: its
    /// selection and its menu go by it.
    pub fn new(
        key: impl Into<String>,
        state: &'a DataTableState,
        access: impl for<'s> Fn(&'s mut S) -> &'s mut DataTableState + 'static,
        rows: &'a [T],
        id: impl Fn(&T) -> String + 'a,
    ) -> Self {
        DataTable {
            key: key.into(),
            state,
            access: Rc::new(access),
            columns: Vec::new(),
            rows,
            id: Box::new(id),
            filter: None,
            column_menu: false,
            selectable: false,
            actions: None,
            page_size: 10,
            empty: "No results.".into(),
            class: String::new(),
        }
    }

    pub fn column(mut self, column: DataColumn<T>) -> Self {
        self.columns.push(column);
        self
    }

    /// A field that filters by the text of the column `id`.
    pub fn filter(mut self, id: impl Into<String>, placeholder: impl Into<String>) -> Self {
        self.filter = Some((id.into(), placeholder.into()));
        self
    }

    /// The "Columns" menu, which hides and shows columns.
    pub fn column_menu(mut self, column_menu: bool) -> Self {
        self.column_menu = column_menu;
        self
    }

    /// Checkboxes to select rows with, and how many are.
    pub fn selectable(mut self, selectable: bool) -> Self {
        self.selectable = selectable;
        self
    }

    /// A menu at the end of every row. Its handlers take the app's state.
    pub fn actions(mut self, actions: impl Fn(&T) -> Menu + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }

    /// Rows on a page (10).
    pub fn page_size(mut self, page_size: usize) -> Self {
        self.page_size = page_size;
        self
    }

    /// What stands in place of the rows when there are none.
    pub fn empty(mut self, empty: impl Into<String>) -> Self {
        self.empty = empty.into();
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Something a press does to the table's state.
    fn act(&self, f: impl Fn(&mut DataTableState) + 'static) -> impl Fn(&mut S) + 'static {
        let access = self.access.clone();
        move |s: &mut S| f(access(s))
    }

    /// Opens a menu, or closes it.
    fn toggle(&self, menu: Open) -> impl Fn(&mut S, bool) + 'static {
        let access = self.access.clone();
        move |s: &mut S, open| access(s).open = open.then(|| menu.clone())
    }

    fn checkbox(&self, name: &str, checked: bool, ids: Vec<String>) -> Checkbox {
        let access = self.access.clone();
        Checkbox::new().aria_label(name).checked(checked).on_toggle(move |s: &mut S, on| {
            for id in &ids {
                access(s).select(id.as_str(), on);
            }
        })
    }

    /// The filter and the column menu.
    fn bar(&self, theme: &Theme, layer: &mut Vec<El>) -> El {
        // The field's room, all that the menu leaves: the menu's `ml-auto`.
        let mut room = row().grow(1.0);
        if let Some((_, placeholder)) = &self.filter {
            let access = self.access.clone();
            let input = Input::new()
                .value(&self.state.filter)
                .placeholder(placeholder.clone())
                .aria_label(placeholder.clone())
                .class("max-w-sm")
                .on_edit(move |s: &mut S| &mut access(s).filter);
            let access = self.access.clone();
            room = room.child(input.on_change(move |s: &mut S, _| access(s).page = 0).build(theme).key(format!("{}-filter", self.key)));
        }
        let mut bar = row().w_full().items_center().gap(8.0).py(16.0).child(room);
        if self.column_menu {
            let menu = self.columns.iter().filter(|c| c.hideable).fold(Menu::new(), |menu, column| {
                let (id, hidden) = (column.id.clone(), self.state.hidden.contains(&column.id));
                let press = self.act(move |state| state.hide(id.as_str(), !hidden));
                menu.checkbox(MenuCheckboxItem::new(column.header.clone(), !hidden).on_press(press))
            });
            let chevron = icon(&icons::CHEVRON_DOWN, 16.0).a11y_hidden().color(theme.colors.foreground);
            let menu = DropdownMenu::new(format!("{}-columns", self.key))
                .align(Align::End)
                .trigger(Button::new("Columns").variant(Variant::Outline).class("px-3").child(chevron).build(theme))
                .menu(menu)
                .open(self.state.open == Some(Open::Columns))
                .on_open_change(self.toggle(Open::Columns))
                .build(theme, layer);
            bar = bar.child(menu);
        }
        bar
    }

    fn header(&self, theme: &Theme, columns: &[&DataColumn<T>], ids: &[String]) -> TableRow {
        let mut header = TableRow::new();
        if self.selectable {
            let on = ids.iter().filter(|id| self.state.selected.contains(*id)).count();
            let all = !ids.is_empty() && on == ids.len();
            let checkbox = self.checkbox("Select all", all, ids.to_vec()).indeterminate(on > 0 && !all).disabled(ids.is_empty());
            header = header.cell(TableHead::new("").child(checkbox.build(theme).key(format!("{}-select-all", self.key))));
        }
        for column in columns {
            let end = if column.end { "justify-end text-right" } else { "" };
            if !column.sortable {
                header = header.cell(TableHead::new(column.header.clone()).class(end));
                continue;
            }
            let descending = self.state.sorting().filter(|(id, _)| *id == column.id).map(|(_, descending)| descending);
            let id = column.id.clone();
            // `column.toggleSorting(column.getIsSorted() === "asc")`
            let press = self.act(move |state| state.sort_by(id.as_str(), descending == Some(false)));
            let button = Button::new(column.header.clone())
                .variant(Variant::Ghost)
                .class("px-3")
                .child(icon(&icons::ARROW_UP_DOWN, 16.0).a11y_hidden().color(theme.colors.foreground))
                .on_press(press)
                .build(theme)
                .key(format!("{}-sort-{}", self.key, column.id))
                .sorted(descending.map(|descending| !descending));
            header = header.cell(TableHead::new("").class(end).child(button));
        }
        if self.actions.is_some() {
            header = header.cell(TableHead::new(""));
        }
        header
    }

    fn row(&self, theme: &Theme, columns: &[&DataColumn<T>], item: &T, id: &str, layer: &mut Vec<El>) -> TableRow {
        let selected = self.selectable && self.state.selected.contains(id);
        let mut line = TableRow::new().selected(selected);
        if self.selectable {
            let checkbox = self.checkbox("Select row", selected, vec![id.to_string()]).build(theme);
            line = line.cell(TableCell::new("").child(checkbox.key(format!("{}-select-{id}", self.key))));
        }
        for column in columns {
            let class = merge_classes([if column.end { "justify-end text-right" } else { "" }, &column.class]);
            let cell = match &column.cell {
                Some(cell) => TableCell::new("").child(cell(item, theme)),
                None => TableCell::new((column.text)(item)),
            };
            line = line.cell(cell.class(class));
        }
        if let Some(actions) = &self.actions {
            let open = Open::Row(id.to_string());
            let trigger = Button::icon_only(&icons::ELLIPSIS).variant(Variant::Ghost).size(Size::Icon).class("size-8 p-0");
            let menu = DropdownMenu::new(format!("{}-row-{id}", self.key))
                .align(Align::End)
                .trigger(trigger.aria_label("Open menu").build(theme))
                .menu(actions(item))
                .open(self.state.open.as_ref() == Some(&open))
                .on_open_change(self.toggle(open));
            line = line.cell(TableCell::new("").child(menu.build(theme, layer)));
        }
        line
    }

    fn footer(&self, theme: &Theme, shown: &Shown) -> El {
        let mut footer = row().w_full().items_center().justify_end().gap(8.0).py(16.0);
        if self.selectable {
            let selected = shown.rows.iter().filter(|&&i| self.state.selected.contains(&(self.id)(&self.rows[i]))).count();
            // `flex-1 text-sm text-muted-foreground`
            let note = text(format!("{selected} of {} row(s) selected.", shown.rows.len()));
            let note = note.font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.muted_foreground).wrap();
            footer = footer.child(note.grow(1.0));
        }
        let turn = |label: &str, to: Option<usize>| {
            let button = Button::new(label).variant(Variant::Outline).size(Size::Sm).disabled(to.is_none());
            let button = if let Some(to) = to { button.on_press(self.act(move |state| state.page = to)) } else { button };
            button.build(theme).key(format!("{}-{label}", self.key))
        };
        footer
            .child(turn("Previous", shown.page.checked_sub(1)))
            .child(turn("Next", Some(shown.page + 1).filter(|next| *next < shown.pages)))
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) -> El {
        let shown = arrange(self.rows, &self.columns, self.filter.as_ref().map(|(id, _)| id.as_str()), self.state, self.page_size);
        let columns: Vec<&DataColumn<T>> = self.columns.iter().filter(|c| !self.state.hidden.contains(&c.id)).collect();
        let page: Vec<(&T, String)> = shown.rows[shown.range.clone()].iter().map(|&i| (&self.rows[i], (self.id)(&self.rows[i]))).collect();
        let ids: Vec<String> = page.iter().map(|(_, id)| id.clone()).collect();

        let mut widths: Vec<Column> = columns.iter().map(|c| c.width).collect();
        if self.selectable {
            widths.insert(0, Column::Px(SELECT_W));
        }
        if self.actions.is_some() {
            widths.push(Column::Px(ACTIONS_W));
        }
        let least: f32 = widths
            .iter()
            .map(|width| match width {
                Column::Px(px) => *px,
                Column::Flex(share) => share * SHARE_W,
            })
            .sum();

        let mut table = Table::new().columns(widths).header(self.header(theme, &columns, &ids));
        for (item, id) in &page {
            table = table.row(self.row(theme, &columns, item, id, layer));
        }
        let mut body = col().w_full().min_w(least).child(table.build(theme));
        if page.is_empty() {
            // `h-24 text-center`, across all columns
            let note = text(self.empty.clone()).font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.foreground);
            body = body.child(row().w_full().h(96.0).center().child(note));
        }
        let style = Style::parse(FRAME_CLASSES, theme);
        // The box scrolls inside the border, so its corners are the border's inner ones.
        let inner = style.radius.unwrap_or(0.0) - style.border_width.unwrap_or(0.0);
        let frame = style.apply(col(), theme).border_layout();
        let view = col().w_full().scroll_x().clip_rounded(inner);

        let mut root = Style::parse(&merge_classes(["w-full", &self.class]), theme).apply(col(), theme).key(self.key.clone());
        if self.filter.is_some() || self.column_menu {
            root = root.child(self.bar(theme, layer));
        }
        // The scrolling box sets its content's own minimum, to fill it, so the table's is one box further in.
        root.child(frame.child(view.child(col().w_full().child(body)))).child(self.footer(theme, &shown))
    }
}

#[cfg(test)]
mod tests {
    use rune::{Env, Key, KeyEvent, Mods, Runtime};

    use super::*;
    use crate::components::MenuItem;

    /// Name and amount.
    type Row = (&'static str, u32);
    const ROWS: [Row; 5] = [("ken", 316), ("Abe", 242), ("Monserrat", 1837), ("Silas", 874), ("carmella", 242)];

    fn columns() -> Vec<DataColumn<Row>> {
        vec![
            DataColumn::new("name", "Name", |r: &Row| r.0.to_string()).sortable(),
            DataColumn::new("amount", "Amount", |r: &Row| r.1.to_string()).sort_by(|a, b| a.1.cmp(&b.1)).end(),
        ]
    }

    fn names(state: &DataTableState, size: usize) -> Vec<&'static str> {
        let shown = arrange(&ROWS, &columns(), Some("name"), state, size);
        shown.rows[shown.range].iter().map(|&i| ROWS[i].0).collect()
    }

    #[test]
    fn sorts_text_by_letter_and_numbers_by_size() {
        let mut state = DataTableState::new();
        assert_eq!(names(&state, 10), ["ken", "Abe", "Monserrat", "Silas", "carmella"]);
        state.sort_by("name", false);
        assert_eq!(names(&state, 10), ["Abe", "carmella", "ken", "Monserrat", "Silas"]);
        // As text, 1837 would come before 242. Equal amounts stay in the order they came in, both ways.
        state.sort_by("amount", false);
        assert_eq!(names(&state, 10), ["Abe", "carmella", "ken", "Silas", "Monserrat"]);
        state.sort_by("amount", true);
        assert_eq!(names(&state, 10), ["Monserrat", "Silas", "ken", "Abe", "carmella"]);
        state.sort_by("gone", false);
        assert_eq!(names(&state, 10).len(), 5, "a column that is no more sorts nothing");
    }

    #[test]
    fn a_page_is_never_past_the_last() {
        let mut state = DataTableState { page: 2, ..Default::default() };
        assert_eq!(names(&state, 2), ["carmella"]);
        state.filter = TextEdit::new("E");
        assert_eq!(names(&state, 2), ["Monserrat", "carmella"], "the filter leaves four rows, so two pages");
        state.filter = TextEdit::new("nobody");
        assert!(names(&state, 2).is_empty());
        state.filter = TextEdit::new("");
        assert_eq!(names(&state, 0), ["Monserrat"], "a page holds one row at least");
        let none = arrange(&[] as &[Row], &columns(), None, &state, 10);
        assert_eq!((none.page, none.pages, none.range), (0, 1, 0..0));
    }

    #[derive(Default)]
    struct App {
        table: DataTableState,
        copied: Option<&'static str>,
    }

    fn view(app: &App, _: &mut rune::Cx<App>) -> El {
        let theme = Theme::light();
        let mut layer = Vec::new();
        let table = DataTable::new("t", &app.table, |s: &mut App| &mut s.table, &ROWS, |r| r.0.to_string());
        let table = columns().into_iter().fold(table, DataTable::column);
        let table = table.filter("name", "Filter names...").column_menu(true).selectable(true).page_size(2).actions(|r: &Row| {
            let name = r.0;
            Menu::new().item(MenuItem::new("Copy").on_press(move |s: &mut App| s.copied = Some(name)))
        });
        col().w_full().child(table.build(&theme, &mut layer)).children(layer)
    }

    struct Screen(Runtime<App>);

    impl Screen {
        fn new() -> Screen {
            let mut screen = Screen(Runtime::new(App::default(), view, (700.0, 600.0), Env::new(false, 1.0)));
            screen.settle();
            screen
        }

        fn settle(&mut self) {
            for _ in 0..4 {
                self.0.frame(0.5);
            }
        }

        /// The centre and the states of every node with this name.
        fn find(&self, name: &str) -> Vec<((f32, f32), String)> {
            let (mut found, mut stack) = (Vec::new(), vec![self.0.accessibility_json()]);
            while let Some(node) = stack.pop() {
                if node["name"].as_str() == Some(name) {
                    let at = |i: usize| node["bounds"][i].as_f64().unwrap_or_default() as f32;
                    found.push(((at(0) + at(2) / 2.0, at(1) + at(3) / 2.0), node["states"].to_string()));
                }
                stack.extend(node["children"].as_array().into_iter().flatten().rev().cloned());
            }
            found
        }

        fn press(&mut self, name: &str, nth: usize) {
            let found = self.find(name);
            let Some(((x, y), _)) = found.get(nth) else { panic!("no {name} #{nth}") };
            self.0.pointer_move(*x, *y);
            self.0.pointer_down(*x, *y);
            self.0.pointer_up(*x, *y);
            self.settle();
        }

        fn sees(&self, name: &str) -> bool {
            !self.find(name).is_empty()
        }
    }

    #[test]
    fn a_header_sorts_up_then_down_and_goes_to_the_first_page() {
        let mut screen = Screen::new();
        screen.press("Next", 0);
        assert!(screen.sees("Silas") && !screen.sees("ken"));
        screen.press("Name", 0);
        assert_eq!(screen.0.state.table.sorting(), Some(("name", false)));
        assert!(screen.sees("Abe") && screen.sees("carmella"));
        screen.press("Name", 0);
        assert_eq!(screen.0.state.table.sorting(), Some(("name", true)));
        assert!(screen.sees("Silas") && screen.sees("Monserrat"));
    }

    #[test]
    fn select_all_is_for_the_page_and_the_selection_outlives_sorting_and_filtering() {
        let mut screen = Screen::new();
        screen.press("Select row", 0);
        assert!(screen.sees("1 of 5 row(s) selected."));
        assert!(screen.find("Select all")[0].1.contains("mixed"), "{:?}", screen.find("Select all"));
        screen.press("Select all", 0);
        assert_eq!(screen.0.state.table.selected().collect::<Vec<_>>(), ["Abe", "ken"]);
        screen.press("Name", 0);
        assert!(screen.sees("2 of 5 row(s) selected."));
        // Typing from a later page shows the first page of what is left, and counts only that.
        screen.press("Next", 0);
        screen.press("Filter names...", 0);
        screen.0.key(KeyEvent { key: Key::Text("k".into()), mods: Mods::default() });
        screen.settle();
        assert!(screen.sees("ken") && screen.sees("1 of 1 row(s) selected."));
        assert_eq!(screen.0.state.table.selected().count(), 2);
        // With all of the page selected, the box takes only that page out.
        screen.press("Select all", 0);
        assert_eq!(screen.0.state.table.selected().collect::<Vec<_>>(), ["Abe"]);
    }

    #[test]
    fn the_menus_hide_a_column_and_act_on_their_own_row() {
        let mut screen = Screen::new();
        screen.press("Open menu", 1);
        screen.press("Copy", 0);
        assert_eq!(screen.0.state.copied, Some("Abe"));
        assert_eq!(screen.0.state.table.open, None);
        assert!(screen.sees("316"));
        screen.press("Columns", 0);
        // The page behind an open menu is out of the tree, so this is the menu's entry.
        assert_eq!(screen.find("Amount").len(), 1);
        screen.press("Amount", 0);
        assert!(!screen.sees("316") && !screen.sees("Amount") && screen.sees("ken"));
    }
}
