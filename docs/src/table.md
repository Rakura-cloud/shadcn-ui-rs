A responsive table component.

## Usage

Rune has no table layout, so tell the table its columns: a fixed width in points (`Px`) or a share of the leftover space (`Flex`).

```rust
use shadcn_ui_rs::components::{Table, TableCell, TableColumn, TableHead, TableRow};

Table::new()
    .columns([TableColumn::Px(100.0), TableColumn::Flex(1.0), TableColumn::Flex(1.0)])
    .caption("A list of your recent invoices.")
    .header(TableRow::new().cell(TableHead::new("Invoice")).cell(TableHead::new("Status")).cell(TableHead::new("Amount").class("justify-end text-right")))
    .row(TableRow::new().cell(TableCell::new("INV001")).cell(TableCell::new("Paid")).cell(TableCell::new("$250.00").class("justify-end text-right")))
    .row(TableRow::new().selected(true).cell(TableCell::new("INV002")).cell(TableCell::new("Pending")).cell(TableCell::new("$150.00").class("justify-end text-right")))
    .footer(TableRow::new().cell(TableCell::new("Total")).cell(TableCell::new("")).cell(TableCell::new("$400.00").class("justify-end text-right")))
    .build(theme)
```
