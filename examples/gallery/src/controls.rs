//! Controls: textarea, radio group, toggle, toggle group, button group, field.

use rune::{El, TextEdit, TextStyle, col, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons::{BOLD, INFO, ITALIC, UNDERLINE};
use shadcn_ui_rs::theme::Theme;

use crate::{State as App, caption, section_title};

pub struct State {
    pub message: TextEdit,
    pub search: TextEdit,
    pub url: TextEdit,
    pub ask: TextEdit,
    pub otp: String,
    pub radio: &'static str,
    pub pressed: bool,
    /// The standalone toggles after the first: icon outline, Italic, Small, Large.
    pub more: [bool; 4],
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub align: &'static str,
    pub spaced: &'static str,
}

impl Default for State {
    fn default() -> Self {
        State {
            message: TextEdit::new(""),
            search: TextEdit::new(""),
            url: TextEdit::new(""),
            ask: TextEdit::new(""),
            otp: "123".to_string(),
            radio: "comfortable",
            pressed: false,
            more: [false; 4],
            bold: true,
            italic: false,
            underline: false,
            align: "left",
            spaced: "a",
        }
    }
}

fn group(theme: &Theme, title: &str, content: El) -> El {
    col().w_full().gap(8.0).child(section_title(title, theme)).child(content)
}

fn textareas(theme: &Theme, state: &State) -> El {
    col()
        .w_full()
        .gap(10.0)
        .child(
            Textarea::new()
                .aria_label("Message")
                .value(&state.message)
                .placeholder("Type your message here.")
                .on_edit(|s: &mut App| &mut s.controls.message)
                .build(theme),
        )
        .child(Textarea::new().aria_label("Disabled message").value(&TextEdit::new("Disabled")).disabled(true).build(theme))
        .child(Textarea::new().aria_label("Invalid message").value(&TextEdit::new("Invalid")).invalid(true).build(theme))
}

fn radios(theme: &Theme, state: &State) -> El {
    let mut group = RadioGroup::new();
    for (value, label) in [("default", "Default"), ("comfortable", "Comfortable"), ("compact", "Compact")] {
        group = group.child(
            row()
                .items_center()
                .gap(12.0)
                .child(
                    RadioGroupItem::new()
                        .aria_label(format!("Option {value}"))
                        .checked(state.radio == value)
                        .on_select(move |s: &mut App| s.controls.radio = value)
                        .build(theme),
                )
                .child(Label::new(label).on_press(move |s: &mut App| s.controls.radio = value).build(theme)),
        );
    }
    group = group.child(
        row()
            .items_center()
            .gap(12.0)
            .child(RadioGroupItem::new().aria_label("Disabled option").disabled(true).build(theme))
            // A radio has no `peer` class, so shadcn leaves its label undimmed.
            .child(Label::new("Disabled").build(theme)),
    );
    group.build(theme)
}

fn toggles(theme: &Theme, state: &State) -> El {
    let m = state.more;
    row()
        .flex_wrap()
        .items_center()
        .gap(8.0)
        .child(
            Toggle::icon_only(&BOLD)
                .aria_label("Toggle bold")
                .pressed(state.pressed)
                .on_toggle(|s: &mut App, v| s.controls.pressed = v)
                .build(theme),
        )
        .child(
            Toggle::icon_only(&ITALIC)
                .aria_label("Toggle italic")
                .variant(ToggleVariant::Outline)
                .pressed(m[0])
                .on_toggle(|s: &mut App, v| s.controls.more[0] = v)
                .build(theme),
        )
        .child(
            Toggle::new("Italic")
                .icon(&ITALIC)
                .variant(ToggleVariant::Outline)
                .pressed(m[1])
                .on_toggle(|s: &mut App, v| s.controls.more[1] = v)
                .build(theme),
        )
        .child(Toggle::new("Small").size(ToggleSize::Sm).pressed(m[2]).on_toggle(|s: &mut App, v| s.controls.more[2] = v).build(theme))
        .child(
            Toggle::new("Large")
                .size(ToggleSize::Lg)
                .variant(ToggleVariant::Outline)
                .pressed(m[3])
                .on_toggle(|s: &mut App, v| s.controls.more[3] = v)
                .build(theme),
        )
        .child(Toggle::new("Disabled").disabled(true).build(theme))
}

fn toggle_groups(theme: &Theme, state: &State) -> El {
    let formats = ToggleGroup::new()
        .variant(ToggleVariant::Outline)
        .item(Toggle::icon_only(&BOLD).aria_label("Toggle bold").pressed(state.bold).on_toggle(|s: &mut App, v| s.controls.bold = v))
        .item(
            Toggle::icon_only(&ITALIC).aria_label("Toggle italic").pressed(state.italic).on_toggle(|s: &mut App, v| s.controls.italic = v),
        )
        .item(
            Toggle::icon_only(&UNDERLINE)
                .aria_label("Toggle underline")
                .pressed(state.underline)
                .on_toggle(|s: &mut App, v| s.controls.underline = v),
        )
        .build(theme);
    let mut align = ToggleGroup::new();
    for (value, label) in [("left", "Left"), ("center", "Center"), ("right", "Right")] {
        align = align.item(Toggle::new(label).pressed(state.align == value).on_toggle(move |s: &mut App, _| s.controls.align = value));
    }
    let mut spaced = ToggleGroup::new().variant(ToggleVariant::Outline).size(ToggleSize::Sm).spacing(2.0);
    for (value, label) in [("a", "One"), ("b", "Two")] {
        spaced = spaced.item(Toggle::new(label).pressed(state.spaced == value).on_toggle(move |s: &mut App, _| s.controls.spaced = value));
    }
    col().items_start().gap(12.0).child(formats).child(align.build(theme)).child(spaced.build(theme))
}

fn outline(label: &str, theme: &Theme) -> El {
    Button::new(label).variant(Variant::Outline).on_press(|_: &mut App| {}).build(theme)
}

fn button_groups(theme: &Theme) -> El {
    let actions =
        ButtonGroup::new().child(outline("Archive", theme)).child(outline("Report", theme)).child(outline("Snooze", theme)).build(theme);
    let url = ButtonGroup::new().child(ButtonGroupText::new("https://").build(theme)).child(outline("Copy", theme)).build(theme);
    let save = ButtonGroup::new()
        .overlap_borders(false)
        .child(Button::new("Save").variant(Variant::Secondary).on_press(|_: &mut App| {}).build(theme))
        .child(button_group_separator(theme, ButtonGroupOrientation::Horizontal))
        .child(Button::new("Cancel").variant(Variant::Secondary).on_press(|_: &mut App| {}).build(theme))
        .build(theme);
    let vertical = ButtonGroup::new()
        .orientation(ButtonGroupOrientation::Vertical)
        .child(outline("Top", theme))
        .child(outline("Bottom", theme))
        .build(theme);
    col().items_start().gap(12.0).child(actions).child(url).child(save).child(vertical)
}

fn input_groups(theme: &Theme, state: &State) -> El {
    let search = InputGroup::new()
        .control(
            input_group_input().value(&state.search).placeholder("Search...").on_edit(|s: &mut App| &mut s.controls.search).build(theme),
        )
        .addon(InputGroupAddon::new().icon(&INFO, theme));
    let url = InputGroup::new()
        .control(input_group_input().value(&state.url).placeholder("example.com").on_edit(|s: &mut App| &mut s.controls.url).build(theme))
        .addon(InputGroupAddon::new().child(InputGroupText::new("https://").build(theme)))
        .addon(
            InputGroupAddon::new()
                .align(InputGroupAlign::InlineEnd)
                .button(input_group_button("Copy", InputGroupButtonSize::Xs, theme).on_press(|_: &mut App| {}).build(theme)),
        );
    let ask = InputGroup::new()
        .control(
            input_group_textarea()
                .value(&state.ask)
                .placeholder("Ask, search or chat...")
                .on_edit(|s: &mut App| &mut s.controls.ask)
                .build(theme),
        )
        .addon(
            InputGroupAddon::new()
                .align(InputGroupAlign::BlockEnd)
                .class("justify-between")
                .child(InputGroupText::new("0 / 280").build(theme))
                .child(
                    input_group_button("Send", InputGroupButtonSize::Sm, theme)
                        .variant(Variant::Default)
                        .on_press(|_: &mut App| {})
                        .build(theme),
                ),
        );
    col().w_full().gap(10.0).child(search.build(theme)).child(url.build(theme)).child(ask.build(theme))
}

fn otp(theme: &Theme, state: &State) -> El {
    InputOTP::new(6).groups([3, 3]).value(state.otp.clone()).on_change(|s: &mut App, v| s.controls.otp = v).build(theme)
}

fn fields(theme: &Theme) -> El {
    let name = TextEdit::new("");
    let mail = TextEdit::new("not-an-email");
    FieldSet::new()
        .legend(FieldLegend::new("Profile").build(theme))
        .description(FieldDescription::new("This appears on invoices and emails.").build(theme))
        .child(
            FieldGroup::new()
                .child(
                    Field::new()
                        .child(field_label("Full name").build(theme))
                        .child(Input::new().value(&name).placeholder("Evil Rabbit").build(theme))
                        .child(FieldDescription::new("Use your legal name.").build(theme))
                        .build(theme),
                )
                .child(
                    Field::new()
                        .orientation(FieldOrientation::Horizontal)
                        .child(Switch::new().aria_label("Airplane Mode").build(theme))
                        .child(field_label("Subscribe to the newsletter").build(theme))
                        .build(theme),
                )
                .child(field_separator(theme, Some("Or")))
                .child(
                    Field::new()
                        .child(field_label("Email").class("text-destructive").build(theme))
                        // `data-[invalid=true]:text-destructive` on the Field is inherited text colour.
                        .child(Input::new().aria_label("Email").value(&mail).invalid(true).class("text-destructive").build(theme))
                        .child(FieldError::new("Enter a valid email address.").build(theme))
                        .build(theme),
                )
                .build(theme),
        )
        .build(theme)
}

pub fn section(theme: &Theme, state: &State) -> El {
    let mut formats = Vec::new();
    for (on, name) in [(state.bold, "bold"), (state.italic, "italic"), (state.underline, "underline")] {
        if on {
            formats.push(name);
        }
    }
    let formats = if formats.is_empty() { "-".to_string() } else { formats.join(",") };
    col()
        .w_full()
        .gap(18.0)
        .child(text("Controls").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(caption(format!("radio: {}  formats: {}  align: {}", state.radio, formats, state.align), theme))
        .child(group(theme, "textarea", textareas(theme, state)))
        .child(group(theme, "radio group", radios(theme, state)))
        .child(group(theme, "toggle", toggles(theme, state)))
        .child(group(theme, "toggle group", toggle_groups(theme, state)))
        .child(group(theme, "button group", button_groups(theme)))
        .child(group(theme, "input group", input_groups(theme, state)))
        .child(group(theme, "input otp", otp(theme, state)))
        .child(group(theme, "field", fields(theme)))
}
