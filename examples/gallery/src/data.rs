//! The data table with shadcn's payments.

use rune::El;
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::theme::Theme;

use crate::State as App;
use crate::menus::page;

#[derive(Default)]
pub struct State {
    table: DataTableState,
}

struct Payment {
    id: &'static str,
    amount: u32,
    status: &'static str,
    email: &'static str,
}

const PAYMENTS: [Payment; 5] = [
    Payment { id: "m5gr84i9", amount: 316, status: "Success", email: "ken99@example.com" },
    Payment { id: "3u1reuv4", amount: 242, status: "Success", email: "abe45@example.com" },
    Payment { id: "derv1ws0", amount: 837, status: "Processing", email: "monserrat44@example.com" },
    Payment { id: "5kma53ae", amount: 874, status: "Success", email: "silas22@example.com" },
    Payment { id: "bhqecj4p", amount: 721, status: "Failed", email: "carmella@example.com" },
];

pub fn section(theme: &Theme, state: &State, pages: bool, layer: &mut Vec<El>) -> El {
    let table = DataTable::new("payments", &state.table, |s: &mut App| &mut s.data.table, &PAYMENTS, |p| p.id.to_string())
        .column(DataColumn::new("status", "Status", |p: &Payment| p.status.to_string()))
        .column(DataColumn::new("email", "Email", |p: &Payment| p.email.to_string()).sortable().width(TableColumn::Flex(2.0)))
        .column(DataColumn::new("amount", "Amount", |p: &Payment| format!("${}.00", p.amount)).end().class("font-medium"))
        .filter("email", "Filter emails...")
        .column_menu(true)
        .selectable(true)
        .page_size(if pages { 3 } else { 10 })
        .actions(|_| {
            Menu::new()
                .label("Actions")
                .item(MenuItem::new("Copy payment ID"))
                .separator()
                .item(MenuItem::new("View customer"))
                .item(MenuItem::new("View payment details"))
        });
    page(theme, "Data table", "Filter, sort, select and page through rows.").child(table.build(theme, layer))
}
