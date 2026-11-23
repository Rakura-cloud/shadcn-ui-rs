//! Alert dialogs and sheets: each scene shows one open over the page.

use rune::{TextEdit, TextStyle, col, icon, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons;
use shadcn_ui_rs::theme::Theme;

use crate::{State as App, caption};

#[derive(Default)]
pub struct State {
    pub alert: bool,
    pub alert_sm: bool,
    pub sheet: Option<SheetSide>,
}

fn title(value: &str, theme: &Theme) -> rune::El {
    text(value).font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground)
}

/// `all`: the unscoped gallery, which also has a button for each variant (a snapshot scene has one, like the reference).
pub fn alert_section(theme: &Theme, state: &State, all: bool, layer: &mut Vec<rune::El>) -> rune::El {
    let sm = AlertDialogSize::Sm;
    AlertDialog::new("alert")
        .aria_label("Are you absolutely sure?")
        .open(state.alert)
        .on_close(|s: &mut App| s.sheets.alert = false)
        .child(
            AlertDialogHeader::new()
                .child(AlertDialogTitle::new("Are you absolutely sure?").build(theme))
                .child(
                    AlertDialogDescription::new(
                        "This action cannot be undone. This will permanently delete your account and remove your data from our servers.",
                    )
                    .build(theme),
                )
                .build(theme),
        )
        .child(
            AlertDialogFooter::new()
                .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut App| s.sheets.alert = false).build(theme))
                .child(Button::new("Continue").on_press(|s: &mut App| s.sheets.alert = false).build(theme))
                .build(theme),
        )
        .build(theme, layer);
    AlertDialog::new("alert-sm")
        .aria_label("Allow accessory to connect?")
        .open(state.alert_sm)
        .size(sm)
        .on_close(|s: &mut App| s.sheets.alert_sm = false)
        .child(
            AlertDialogHeader::new()
                .size(sm)
                .media(AlertDialogMedia::new().child(icon(&icons::BLUETOOTH, 32.0).color(theme.colors.foreground)).build(theme))
                .child(AlertDialogTitle::new("Allow accessory to connect?").size(sm).build(theme))
                .child(
                    AlertDialogDescription::new("Do you want to allow the USB accessory to connect to this device?").size(sm).build(theme),
                )
                .build(theme),
        )
        .child(
            AlertDialogFooter::new()
                .size(sm)
                .child(Button::new("Don't allow").variant(Variant::Outline).on_press(|s: &mut App| s.sheets.alert_sm = false).build(theme))
                .child(Button::new("Allow").on_press(|s: &mut App| s.sheets.alert_sm = false).build(theme))
                .build(theme),
        )
        .build(theme, layer);
    let page = col()
        .w_full()
        .gap(18.0)
        .child(title("Alert dialog", theme))
        .child(caption("The alert dialog is open over the page.", theme))
        .child(Button::new("Show dialog").variant(Variant::Outline).on_press(|s: &mut App| s.sheets.alert = true).build(theme));
    if all {
        page.child(Button::new("Show small dialog").variant(Variant::Outline).on_press(|s: &mut App| s.sheets.alert_sm = true).build(theme))
    } else {
        page
    }
}

fn field(theme: &Theme, label: &str, edit: &TextEdit, f: for<'a> fn(&'a mut App) -> &'a mut TextEdit) -> rune::El {
    col().w_full().gap(12.0).child(Label::new(label).build(theme)).child(Input::new().aria_label(label).value(edit).on_edit(f).build(theme))
}

fn name(s: &mut App) -> &mut TextEdit {
    &mut s.popups.name
}

fn username(s: &mut App) -> &mut TextEdit {
    &mut s.popups.username
}

pub fn sheet_section(theme: &Theme, state: &State, app: &crate::popups::State, all: bool, layer: &mut Vec<rune::El>) -> rune::El {
    let close = |s: &mut App| s.sheets.sheet = None;
    for side in [SheetSide::Right, SheetSide::Left, SheetSide::Top, SheetSide::Bottom] {
        Sheet::new(format!("sheet-{side:?}"))
            .aria_label("Edit profile")
            .open(state.sheet == Some(side))
            .side(side)
            .on_close(close)
            .child(
                SheetHeader::new()
                    .child(SheetTitle::new("Edit profile").build(theme))
                    .child(SheetDescription::new("Make changes to your profile here. Click save when you're done.").build(theme))
                    .build(theme),
            )
            .child(col().w_full().grow(1.0).gap(24.0).px(16.0).child(field(theme, "Name", &app.name, name)).child(field(
                theme,
                "Username",
                &app.username,
                username,
            )))
            .child(
                SheetFooter::new()
                    .child(Button::new("Save changes").on_press(close).build(theme))
                    .child(Button::new("Close").variant(Variant::Outline).on_press(close).build(theme))
                    .build(theme),
            )
            .build(theme, layer);
    }
    let open = |side: SheetSide| move |s: &mut App| s.sheets.sheet = Some(side);
    let page = col()
        .w_full()
        .gap(18.0)
        .child(title("Sheet", theme))
        .child(caption("The sheet is open over the page.", theme))
        .child(Button::new("Open").variant(Variant::Outline).on_press(open(SheetSide::Right)).build(theme));
    if !all {
        return page;
    }
    page.child(Button::new("Left").variant(Variant::Outline).on_press(open(SheetSide::Left)).build(theme))
        .child(Button::new("Top").variant(Variant::Outline).on_press(open(SheetSide::Top)).build(theme))
        .child(Button::new("Bottom").variant(Variant::Outline).on_press(open(SheetSide::Bottom)).build(theme))
}
