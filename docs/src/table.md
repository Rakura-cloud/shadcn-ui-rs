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

## Examples

### Selecting rows

```rust
use shadcn_ui_rs::components::{Checkbox, Table, TableCell, TableColumn, TableHead, TableRow};

let invoices = [("INV001", "Paid", 250), ("INV002", "Pending", 150), ("INV003", "Unpaid", 350)];
let picked = |id: &str| state.list.iter().any(|v| v == id);
let mut table = Table::new()
    .columns([TableColumn::Px(40.0), TableColumn::Flex(1.0), TableColumn::Flex(1.0), TableColumn::Flex(1.0)])
    .header(TableRow::new().cell(TableHead::new("")).cell(TableHead::new("Invoice")).cell(TableHead::new("Status")).cell(TableHead::new("Amount").class("justify-end text-right")));
for (id, status, amount) in invoices {
    let checkbox = Checkbox::new().aria_label(id).checked(picked(id)).on_toggle(move |s: &mut State, on: bool| {
        if on { s.list.push(id.to_string()) } else { s.list.retain(|v| v != id) }
    });
    table = table.row(
        TableRow::new()
            .selected(picked(id))
            .cell(TableCell::new("").child(checkbox.build(theme)))
            .cell(TableCell::new(id))
            .cell(TableCell::new(status))
            .cell(TableCell::new(format!("${amount}.00")).class("justify-end text-right")),
    );
}
let total: i32 = invoices.iter().filter(|(id, ..)| picked(id)).map(|(.., amount)| amount).sum();
table.caption(format!("{} of {} selected, ${total}.00", state.list.len(), invoices.len())).build(theme)
```
