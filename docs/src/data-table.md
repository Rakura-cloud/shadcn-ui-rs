Rows to filter, sort, page through and select from.

## Usage

Keep a `DataTableState` in your state and tell the table where it is: it does the rest itself. The closure after the rows gives each row an id that stays its own, which its selection goes by.

```rust
use shadcn_ui_rs::components::{DataColumn, DataTable, Menu, MenuItem, TableColumn};

const PAYMENTS: [(&str, u32, &str, &str); 5] = [
    ("m5gr84i9", 316, "Success", "ken99@example.com"),
    ("3u1reuv4", 242, "Success", "abe45@example.com"),
    ("derv1ws0", 837, "Processing", "monserrat44@example.com"),
    ("5kma53ae", 874, "Success", "silas22@example.com"),
    ("bhqecj4p", 721, "Failed", "carmella@example.com"),
];
DataTable::new("payments", &state.table, |s: &mut State| &mut s.table, &PAYMENTS, |p| p.0.to_string())
    .column(DataColumn::new("status", "Status", |p: &(&str, u32, &str, &str)| p.2.to_string()))
    .column(DataColumn::new("email", "Email", |p: &(&str, u32, &str, &str)| p.3.to_string()).sortable().width(TableColumn::Flex(2.0)))
    .column(
        DataColumn::new("amount", "Amount", |p: &(&str, u32, &str, &str)| format!("${}.00", p.1))
            .sort_by(|a, b| a.1.cmp(&b.1))
            .end()
            .class("font-medium"),
    )
    .filter("email", "Filter emails...")
    .column_menu(true)
    .selectable(true)
    .page_size(3)
    .actions(|p| {
        let id = p.0;
        Menu::new().label("Actions").item(MenuItem::new("Select only this").on_press(move |s: &mut State| {
            s.table.clear_selection();
            s.table.select(id, true);
        }))
    })
    .build(theme, layer)
```

`state.table.selected()` gives the ids of the selected rows, also of those on another page or filtered out.

## Examples

### Sorting only

Every part is opt-in: without a filter, checkboxes or menus it is a table with headers to sort by. `sortable` goes by the text, `sort_by` by your own comparison, for numbers and dates.

```rust
use shadcn_ui_rs::components::{DataColumn, DataTable};

const LANGUAGES: [(&str, u32); 4] = [("Rust", 2015), ("C", 1972), ("Python", 1991), ("Go", 2009)];
DataTable::new("languages", &state.table, |s: &mut State| &mut s.table, &LANGUAGES, |l| l.0.to_string())
    .column(DataColumn::new("name", "Language", |l: &(&str, u32)| l.0.to_string()).sortable())
    .column(DataColumn::new("year", "Since", |l: &(&str, u32)| l.1.to_string()).sort_by(|a, b| a.1.cmp(&b.1)))
    .build(theme, layer)
```

### Your own cells

`cell` draws a cell its own way. The filter and the sorting still go by the text.

```rust
use shadcn_ui_rs::components::{Badge, BadgeVariant, DataColumn, DataTable};

const BUILDS: [(&str, bool); 3] = [("main", true), ("feat/table", false), ("fix/menu", true)];
DataTable::new("builds", &state.table, |s: &mut State| &mut s.table, &BUILDS, |b| b.0.to_string())
    .column(DataColumn::new("branch", "Branch", |b: &(&str, bool)| b.0.to_string()).sortable())
    .column(
        DataColumn::new("result", "Result", |b: &(&str, bool)| if b.1 { "Passed" } else { "Failed" }.to_string()).cell(|b, theme| {
            let (name, variant) = if b.1 { ("Passed", BadgeVariant::Secondary) } else { ("Failed", BadgeVariant::Destructive) };
            Badge::new(name).variant(variant).build(theme)
        }),
    )
    .filter("branch", "Filter branches...")
    .build(theme, layer)
```
