//! Popups: tooltip, popover, select; and the dialog scene.

use rune::{El, TextEdit, TextStyle, col, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::theme::Theme;

use crate::{State as App, caption, section_title};

pub struct State {
    pub tip: bool,
    pub pop: bool,
    pub a: Option<String>,
    pub a_open: bool,
    pub b: Option<String>,
    pub b_open: bool,
    pub c: Option<String>,
    pub c_open: bool,
    pub dialog: bool,
    pub name: TextEdit,
    pub username: TextEdit,
    pub width: TextEdit,
}

impl Default for State {
    fn default() -> Self {
        State {
            tip: false,
            pop: false,
            a: None,
            a_open: false,
            b: Some("banana".into()),
            b_open: false,
            c: Some("banana".into()),
            c_open: false,
            dialog: false,
            name: TextEdit::new("Pedro Duarte"),
            username: TextEdit::new("@peduarte"),
            width: TextEdit::new("100%"),
        }
    }
}

impl State {
    /// What the snapshot scenes show: every popup open.
    pub fn open_all(&mut self) {
        self.tip = true;
        self.pop = true;
        self.c_open = true;
    }
}

fn group(theme: &Theme, title: &str, content: El) -> El {
    col().w_full().gap(8.0).child(section_title(title, theme)).child(content)
}

fn tooltip(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    Tooltip::new("tip")
        .open(state.tip)
        .trigger(Button::new("Hover").variant(Variant::Outline).build(theme))
        .text("Add to library")
        .on_open_change(|s: &mut App, open| s.popups.tip = open)
        .build(theme, layer)
}

fn popover(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    let body = col()
        .w_full()
        .child(
            PopoverHeader::new()
                .child(PopoverTitle::new("Dimensions").build(theme))
                .child(PopoverDescription::new("Set the dimensions for the layer.").build(theme))
                .build(theme),
        )
        .child(
            row().w_full().mt(12.0).items_center().gap(16.0).child(Label::new("Width").build(theme)).child(
                Input::new()
                    .aria_label("Width")
                    .value(&state.width)
                    .class("h-8 min-w-0 flex-1")
                    .on_edit(|s: &mut App| &mut s.popups.width)
                    .build(theme),
            ),
        );
    Popover::new("pop")
        .aria_label("Dimensions")
        .open(state.pop)
        .trigger(Button::new("Open popover").variant(Variant::Outline).build(theme))
        .child(body)
        .on_open_change(|s: &mut App, open| s.popups.pop = open)
        .build(theme, layer)
}

fn fruits(select: Select) -> Select {
    select
        .label("Fruits")
        .item("apple", "Apple")
        .item("banana", "Banana")
        .item("blueberry", "Blueberry")
        .disabled_item("grapes", "Grapes")
        .separator()
        .label("Vegetables")
        .item("carrot", "Carrot")
        .item("potato", "Potato")
}

fn selects(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    row()
        .items_center()
        .gap(8.0)
        .child(
            fruits(Select::new("a").value(state.a.as_deref()).placeholder("Select a fruit").open(state.a_open).class("w-[180px]"))
                .on_change(|s: &mut App, v| s.popups.a = Some(v.to_string()), |s: &mut App, open| s.popups.a_open = open)
                .build(theme, layer),
        )
        .child(
            fruits(Select::new("b").value(state.b.as_deref()).open(state.b_open).size(SelectSize::Sm).class("w-[140px]"))
                .on_change(|s: &mut App, v| s.popups.b = Some(v.to_string()), |s: &mut App, open| s.popups.b_open = open)
                .build(theme, layer),
        )
        .child(fruits(Select::new("d").placeholder("Disabled").disabled(true).class("w-[120px]")).build(theme, layer))
}

fn open_select(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    fruits(Select::new("c").value(state.c.as_deref()).placeholder("Select a fruit").open(state.c_open).class("w-[180px]"))
        .on_change(|s: &mut App, v| s.popups.c = Some(v.to_string()), |s: &mut App, open| s.popups.c_open = open)
        .build(theme, layer)
}

pub fn section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(text("Popups").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(group(theme, "tooltip", row().w_full().h(96.0).items_end().child(tooltip(theme, state, layer))))
        .child(group(theme, "popover", row().w_full().h(224.0).items_start().child(popover(theme, state, layer))))
        .child(group(theme, "select", selects(theme, state, layer)))
        .child(group(theme, "select · open", col().w_full().h(288.0).pt(96.0).child(open_select(theme, state, layer))))
}

fn field(theme: &Theme, label: &str, edit: &TextEdit, f: for<'a> fn(&'a mut App) -> &'a mut TextEdit) -> El {
    col().w_full().gap(12.0).child(Label::new(label).build(theme)).child(Input::new().aria_label(label).value(edit).on_edit(f).build(theme))
}

fn name(s: &mut App) -> &mut TextEdit {
    &mut s.popups.name
}

fn username(s: &mut App) -> &mut TextEdit {
    &mut s.popups.username
}

pub fn dialog_section(theme: &Theme, state: &State, layer: &mut Vec<El>) -> El {
    Dialog::new("profile")
        .aria_label("Edit profile")
        .open(state.dialog)
        .on_close(|s: &mut App| s.popups.dialog = false)
        .child(
            DialogHeader::new()
                .child(DialogTitle::new("Edit profile").build(theme))
                .child(DialogDescription::new("Make changes to your profile here. Click save when you're done.").build(theme))
                .build(theme),
        )
        .child(col().w_full().gap(16.0).child(field(theme, "Name", &state.name, name)).child(field(
            theme,
            "Username",
            &state.username,
            username,
        )))
        .child(
            DialogFooter::new()
                .child(Button::new("Cancel").variant(Variant::Outline).on_press(|s: &mut App| s.popups.dialog = false).build(theme))
                .child(Button::new("Save changes").on_press(|s: &mut App| s.popups.dialog = false).build(theme))
                .build(theme),
        )
        .build(theme, layer);
    col()
        .w_full()
        .gap(18.0)
        .child(text("Dialog").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(caption("The dialog is open over the page.", theme))
        .child(Button::new("Open dialog").variant(Variant::Outline).on_press(|s: &mut App| s.popups.dialog = true).build(theme))
}
