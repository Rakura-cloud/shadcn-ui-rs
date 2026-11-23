//! Blocks: kbd, spinner, empty, table, breadcrumb, pagination, aspect ratio, item.

use rune::{El, TextStyle, col, el, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons::{BADGE_CHECK, CHEVRON_RIGHT, INBOX, SHIELD_ALERT};
use shadcn_ui_rs::theme::Theme;

use crate::{State as App, section_title};

fn group(theme: &Theme, title: &str, content: El) -> El {
    col().w_full().gap(8.0).child(section_title(title, theme)).child(content)
}

fn kbd(theme: &Theme) -> El {
    row()
        .items_center()
        .gap(12.0)
        .child(Kbd::new("⌘").build(theme))
        .child(KbdGroup::new().child(Kbd::new("⌘").build(theme)).child(Kbd::new("K").build(theme)).build(theme))
        .child(Kbd::new("Enter").build(theme))
}

fn spinners(theme: &Theme) -> El {
    row()
        .items_center()
        .gap(16.0)
        .child(Spinner::new().build(theme))
        .child(Spinner::new().class("size-6").build(theme))
        .child(Spinner::new().class("size-8 text-muted-foreground").build(theme))
}

fn empty(theme: &Theme) -> El {
    Empty::new()
        .class("border border-dashed")
        .child(
            EmptyHeader::new()
                .child(EmptyMedia::new().variant(EmptyMediaVariant::Icon).icon(&INBOX).build(theme))
                .child(EmptyTitle::new("No projects yet").build(theme))
                .child(
                    EmptyDescription::new("You haven't created any projects yet. Get started by creating your first project.").build(theme),
                )
                .build(theme),
        )
        .child(EmptyContent::new().child(Button::new("Create project").on_press(|_: &mut App| {}).build(theme)).build(theme))
        .build(theme)
}

fn table(theme: &Theme) -> El {
    let mut table = Table::new()
        .columns([TableColumn::Px(100.0), TableColumn::Flex(1.0), TableColumn::Flex(1.4), TableColumn::Flex(1.0)])
        .caption("A list of your recent invoices.")
        .header(
            TableRow::new()
                .cell(TableHead::new("Invoice"))
                .cell(TableHead::new("Status"))
                .cell(TableHead::new("Method"))
                .cell(TableHead::new("Amount").class("justify-end text-right")),
        );
    for (a, b, c, d) in [
        ("INV001", "Paid", "Credit Card", "$250.00"),
        ("INV002", "Pending", "PayPal", "$150.00"),
        ("INV003", "Unpaid", "Bank Transfer", "$350.00"),
    ] {
        table = table.row(
            TableRow::new()
                .cell(TableCell::new(a).class("font-medium"))
                .cell(TableCell::new(b))
                .cell(TableCell::new(c))
                .cell(TableCell::new(d).class("text-right")),
        );
    }
    table
        .footer(
            TableRow::new()
                .cell(TableCell::new("Total"))
                .cell(TableCell::new(""))
                .cell(TableCell::new(""))
                .cell(TableCell::new("$750.00").class("text-right")),
        )
        .build(theme)
}

fn crumb_item(theme: &Theme, content: El) -> El {
    BreadcrumbItem::new().child(content).build(theme)
}

fn breadcrumbs(theme: &Theme) -> El {
    let link = |label: &str| crumb_item(theme, BreadcrumbLink::new(label).on_press(|_: &mut App| {}).build(theme));
    let trail = BreadcrumbList::new()
        .child(link("Home"))
        .child(breadcrumb_separator(theme))
        .child(link("Components"))
        .child(breadcrumb_separator(theme))
        .child(crumb_item(theme, BreadcrumbPage::new("Breadcrumb").build(theme)))
        .build(theme);
    let collapsed = BreadcrumbList::new()
        .child(link("Home"))
        .child(breadcrumb_separator(theme))
        .child(crumb_item(theme, breadcrumb_ellipsis(theme)))
        .child(breadcrumb_separator(theme))
        .child(crumb_item(theme, BreadcrumbPage::new("Page").build(theme)))
        .build(theme);
    col().gap(12.0).child(Breadcrumb::new().child(trail).build(theme)).child(Breadcrumb::new().child(collapsed).build(theme))
}

fn pagination(theme: &Theme) -> El {
    let item = |content: El| PaginationItem::new().child(content).build(theme);
    let content = PaginationContent::new()
        .child(item(pagination_previous().on_press(|_: &mut App| {}).build(theme)))
        .child(item(pagination_link("1", false).on_press(|_: &mut App| {}).build(theme)))
        .child(item(pagination_link("2", true).on_press(|_: &mut App| {}).build(theme)))
        .child(item(pagination_ellipsis(theme)))
        .child(item(pagination_next(theme).on_press(|_: &mut App| {}).build(theme)))
        .build(theme);
    Pagination::new().child(content).build(theme)
}

fn aspect_ratio(theme: &Theme) -> El {
    let label = text("16 / 9").font(TextStyle::new(14.0, 400.0).lh(20.0)).color(theme.colors.muted_foreground);
    let fill = el().w_full().h_full().items_center().justify_center().child(label);
    AspectRatio::new(16.0 / 9.0).child(fill).build().radius(theme.radius_lg()).fill(theme.colors.muted)
}

fn items(theme: &Theme) -> El {
    let outline = Item::new()
        .variant(ItemVariant::Outline)
        .child(ItemMedia::new().variant(ItemMediaVariant::Icon).icon(&SHIELD_ALERT).top(true).build(theme))
        .child(
            ItemContent::new()
                .child(ItemTitle::new("Security Alert").build(theme))
                .child(ItemDescription::new("New login detected from unknown device.").build(theme))
                .build(theme),
        )
        .child(
            ItemActions::new()
                .child(
                    Button::new("Review")
                        .size(Size::Sm)
                        .variant(shadcn_ui_rs::components::Variant::Outline)
                        .on_press(|_: &mut App| {})
                        .build(theme),
                )
                .build(theme),
        )
        .build(theme);
    let muted = Item::new()
        .variant(ItemVariant::Muted)
        .size(ItemSize::Sm)
        .child(ItemMedia::new().icon(&BADGE_CHECK).class("[&_svg:not([class*='size-'])]:size-5").build(theme))
        .child(ItemContent::new().child(ItemTitle::new("Your profile has been verified.").build(theme)).build(theme))
        .child(ItemActions::new().child(rune::icon(&CHEVRON_RIGHT, 16.0).a11y_hidden().color(theme.colors.foreground)).build(theme))
        .build(theme);
    let plain = Item::new()
        .child(
            ItemContent::new()
                .child(ItemTitle::new("Default item").build(theme))
                .child(ItemDescription::new("No border, transparent background.").build(theme))
                .build(theme),
        )
        .build(theme);
    col().w_full().gap(16.0).child(outline).child(muted).child(plain)
}

pub fn section(theme: &Theme) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(text("Blocks").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(group(theme, "kbd", kbd(theme)))
        .child(group(theme, "spinner", spinners(theme)))
        .child(group(theme, "empty", empty(theme)))
        .child(group(theme, "table", table(theme)))
        .child(group(theme, "breadcrumb", breadcrumbs(theme)))
        .child(group(theme, "pagination", pagination(theme)))
        .child(group(theme, "aspect ratio", aspect_ratio(theme)))
        .child(group(theme, "item", items(theme)))
}
