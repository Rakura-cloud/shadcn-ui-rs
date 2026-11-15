# Table

A responsive table component.

Rust port of the shadcn/ui Table. Source: [`table.rs`](../../crates/shadcn-rune/src/components/table.rs).

![Table](../screenshots/scenes/blocks.png)

_Shown in the `blocks` gallery scene (full page, click to open)._

## Usage

Rune has no table layout, so tell the table its columns: a fixed width in points (`Px`) or a share of the leftover space (`Flex`).

```rust
use shadcn_rune::components::{Table, TableCell, TableColumn, TableHead, TableRow};

Table::new()
    .columns([TableColumn::Px(100.0), TableColumn::Flex(1.0), TableColumn::Flex(1.0)])
    .caption("A list of your recent invoices.")
    .header(TableRow::new().cell(TableHead::new("Invoice")).cell(TableHead::new("Status")).cell(TableHead::new("Amount").class("justify-end text-right")))
    .row(TableRow::new().cell(TableCell::new("INV001")).cell(TableCell::new("Paid")).cell(TableCell::new("$250.00").class("justify-end text-right")))
    .row(TableRow::new().selected(true).cell(TableCell::new("INV002")).cell(TableCell::new("Pending")).cell(TableCell::new("$150.00").class("justify-end text-right")))
    .footer(TableRow::new().cell(TableCell::new("Total")).cell(TableCell::new("")).cell(TableCell::new("$400.00").class("justify-end text-right")))
    .build(theme)
```

## Differences from React

Rune has no table layout, so a `Table` is told its `Column`s: a fixed width, or a share of
the space left over, and every row lays its cells out the same way, which keeps columns
aligned. A browser sizes auto columns by content; here the shares are the caller's choice.
There is no `colSpan`: fill the spanned columns with empty cells. `border-b` / `border-t` rules
are drawn as 1 pt lines between rows, as the TSX's `tr` / `tfoot` borders appear.

## API reference

### `Table`

| Method | Description |
|---|---|
| `new() -> Table` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `columns(columns: impl IntoIterator<Item = Column>) -> Self` | Sets `columns`. |
| `header(row: TableRow) -> Self` | Sets `header`. |
| `row(row: TableRow) -> Self` | Sets `row`. |
| `footer(row: TableRow) -> Self` | Sets `footer`. |
| `caption(caption: impl Into<String>) -> Self` | Sets `caption`. |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `Column`

How a column takes width.

Variants: `Px`, `Flex`.

### `TableHead`

`TableHead::new("Invoice")`: a header cell. Chain `.class("text-right")` on the result.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Part` | Creates it with the given arguments. |

### `TableCell`

`TableCell::new("$250.00")`: a body cell.

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Part` | Creates it with the given arguments. |

### `TableRow`

A row of cells. `selected` is `data-state=selected`.

| Method | Description |
|---|---|
| `new() -> TableRow` | Creates it with shadcn's defaults. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `selected(selected: bool) -> Self` | Which entry is selected. |
| `cell(cell: Part) -> Self` | Sets `cell`. |
