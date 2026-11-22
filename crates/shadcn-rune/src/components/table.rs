//! shadcn/ui `Table`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/table.tsx`.
//!
//! Rune has no table layout, so a [`Table`] is told its [`Column`]s: a fixed width, or a share of
//! the space left over, and every row lays its cells out the same way, which keeps columns
//! aligned. A browser sizes auto columns by content; here the shares are the caller's choice.
//! There is no `colSpan`: fill the spanned columns with empty cells. `border-b` / `border-t` rules
//! are drawn as 1 pt lines between rows, as the TSX's `tr` / `tfoot` borders appear.

use rune::{El, col, el, row, text};

use super::part::Part;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes, with_state};

const TABLE_CLASSES: &str = "w-full caption-bottom text-sm";
const ROW_CLASSES: &str = "border-b transition-colors hover:bg-muted/50 has-aria-expanded:bg-muted/50 data-[state=selected]:bg-muted";
const HEAD_CLASSES: &str = "h-10 px-2 text-left align-middle font-medium whitespace-nowrap text-foreground";
const CELL_CLASSES: &str = "p-2 align-middle whitespace-nowrap";
const FOOTER_CLASSES: &str = "border-t bg-muted/50 font-medium";
/// What a head or body cell inherits or gets from `table-cell` here.
const CELL_BASE: &str = "flex items-center text-sm text-foreground";
const CAPTION_CLASSES: &str = "mt-4 text-sm text-muted-foreground";

/// How a column takes width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Column {
    /// `w-[100px]`.
    Px(f32),
    /// A share of the width the fixed columns leave: `Flex(1.0)` is an auto column.
    Flex(f32),
}

/// `TableHead::new("Invoice")`: a header cell. Chain `.class("text-right")` on the result.
pub struct TableHead;

impl TableHead {
    pub const CLASSES: &'static str = HEAD_CLASSES;

    // `table-cell` + `align-middle` becomes a flex box that centres vertically; what a cell
    // inherits from the table (`text-sm`, the foreground) is written in before its own classes.
    #[allow(clippy::new_ret_no_self)] // a cell is a `Part`, as every table piece
    pub fn new(label: impl Into<String>) -> Part {
        Part::new(CELL_BASE, true).class(HEAD_CLASSES).label(label)
    }
}

/// `TableCell::new("$250.00")`: a body cell.
pub struct TableCell;

impl TableCell {
    pub const CLASSES: &'static str = CELL_CLASSES;

    #[allow(clippy::new_ret_no_self)] // a cell is a `Part`, as every table piece
    pub fn new(label: impl Into<String>) -> Part {
        Part::new(CELL_BASE, true).class(CELL_CLASSES).label(label)
    }
}

/// A row of cells. `selected` is `data-state=selected`.
pub struct TableRow {
    class: String,
    selected: bool,
    cells: Vec<Part>,
}

impl TableRow {
    pub fn new() -> TableRow {
        TableRow { class: String::new(), selected: false, cells: Vec::new() }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        let class = class.as_ref();
        if !class.is_empty() {
            if !self.class.is_empty() {
                self.class.push(' ');
            }
            self.class.push_str(class);
        }
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    pub fn cell(mut self, cell: Part) -> Self {
        self.cells.push(cell);
        self
    }

    fn build(self, theme: &Theme, columns: &[Column], rule: bool, cell_class: &str, fill: Option<rune::Color>) -> El {
        let classes = merge_classes([ROW_CLASSES, &self.class]);
        let style = Style::parse(&with_state(&classes, if self.selected { "selected" } else { "" }), theme);
        let mut cells = row().w_full();
        for (i, cell) in self.cells.into_iter().enumerate() {
            let mut cell = cell.build_with(theme, cell_class);
            cell = match columns.get(i) {
                Some(Column::Px(px)) => cell.w(*px),
                Some(Column::Flex(share)) => cell.grow(*share),
                None => cell.grow(1.0),
            };
            cells = cells.child(cell);
        }
        let mut outer = col().w_full();
        if let Some(color) = fill {
            outer = outer.fill(color);
        }
        if let Some(color) = style.background {
            outer = outer.fill(color);
        }
        // The hover tint is the CSS `bg-muted/50` over the page.
        if let Some(hover) = style.hover_background_over(theme.colors.background) {
            outer = crate::motion::hover_transition(outer.hover(hover));
        }
        outer = outer.child(cells);
        if rule {
            outer = outer.child(el().w_full().h(1.0).fill(theme.colors.border));
        }
        outer
    }
}

impl Default for TableRow {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Table {
    class: String,
    columns: Vec<Column>,
    header: Vec<TableRow>,
    body: Vec<TableRow>,
    footer: Vec<TableRow>,
    caption: Option<String>,
}

impl Table {
    pub fn new() -> Table {
        Table { class: String::new(), columns: Vec::new(), header: Vec::new(), body: Vec::new(), footer: Vec::new(), caption: None }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        let class = class.as_ref();
        if !class.is_empty() {
            if !self.class.is_empty() {
                self.class.push(' ');
            }
            self.class.push_str(class);
        }
        self
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = Column>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    /// A `TableHeader` row.
    pub fn header(mut self, row: TableRow) -> Self {
        self.header.push(row);
        self
    }

    /// A `TableBody` row.
    pub fn row(mut self, row: TableRow) -> Self {
        self.body.push(row);
        self
    }

    /// A `TableFooter` row.
    pub fn footer(mut self, row: TableRow) -> Self {
        self.footer.push(row);
        self
    }

    /// `TableCaption`, shown below the table.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([TABLE_CLASSES, &self.class]), theme);
        let mut table = style.apply(col(), theme);
        let columns = self.columns;
        // `[&_tr]:border-b` on the header; `[&_tr:last-child]:border-0` on the body.
        for header in self.header {
            table = table.child(header.build(theme, &columns, true, "", None));
        }
        let last = self.body.len().saturating_sub(1);
        for (i, body) in self.body.into_iter().enumerate() {
            table = table.child(body.build(theme, &columns, i != last, "", None));
        }
        if !self.footer.is_empty() {
            let footer = Style::parse(FOOTER_CLASSES, theme);
            let fill = footer.background.map(|c| super::button::composite(c, theme.colors.background));
            table = table.child(el().w_full().h(1.0).fill(theme.colors.border));
            for foot in self.footer {
                table = table.child(foot.build(theme, &columns, false, "font-medium", fill));
            }
        }
        if let Some(caption) = self.caption {
            let caption_style = Style::parse(CAPTION_CLASSES, theme);
            table = table.child(
                col().w_full().pt(16.0).child(
                    text(caption)
                        .font(caption_style.text_style())
                        .color(caption_style.resolved_text_color(theme))
                        .align(rune::Align::Center),
                ),
            );
        }
        table
    }
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::Length;

    #[test]
    fn cells_match_shadcn_metrics() {
        let theme = Theme::light();
        let head = TableHead::new("Invoice").style(&theme);
        assert_eq!(head.height, Some(Length::Px(40.0)));
        assert_eq!(head.padding[1], Some(8.0));
        assert_eq!(head.font_weight, Some(500.0));
        let cell = TableCell::new("INV001").style(&theme);
        assert_eq!(cell.padding[0], Some(8.0));
    }

    #[test]
    fn builds_a_table() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Table::new()
                .columns([Column::Px(100.0), Column::Flex(1.0)])
                .header(TableRow::new().cell(TableHead::new("A")).cell(TableHead::new("B").class("text-right")))
                .row(TableRow::new().cell(TableCell::new("1")).cell(TableCell::new("2")))
                .footer(TableRow::new().cell(TableCell::new("Total")).cell(TableCell::new("3")))
                .caption("Caption")
                .build(&theme);
        }
    }
}
