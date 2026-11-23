//! Forms: checkbox, switch, label.

use rune::{El, TextStyle, col, row, text};
use shadcn_ui_rs::components::{Checkbox, Label, Switch};
use shadcn_ui_rs::theme::Theme;

use crate::{State as App, caption, section_title};

#[derive(Default)]
pub struct State {
    pub checkbox: bool,
    pub switch_on: bool,
}

fn toggle_checkbox(s: &mut App, _checked: bool) {
    s.forms.checkbox = !s.forms.checkbox;
}

fn toggle_switch(s: &mut App, _checked: bool) {
    s.forms.switch_on = !s.forms.switch_on;
}

pub fn section(theme: &Theme, state: &State) -> El {
    let mut c = col()
        .w_full()
        .gap(18.0)
        .child(text("Forms").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(caption(format!("checkbox: {}  switch: {}", state.checkbox, state.switch_on), theme));

    c = c.child(section_title("checkbox", theme));
    c = c.child(
        col()
            .w_full()
            .gap(10.0)
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Checkbox::new().aria_label("Checkbox").checked(state.checkbox).on_toggle(toggle_checkbox).build(theme))
                    // `<Label htmlFor>`: clicking the label toggles its control.
                    .child(Label::new("Toggle me").on_press(|s: &mut App| toggle_checkbox(s, false)).build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Checkbox::new().aria_label("Checkbox").checked(true).build(theme))
                    .child(Label::new("Checked").build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Checkbox::new().aria_label("Checkbox").indeterminate(true).build(theme))
                    .child(Label::new("Indeterminate").build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Checkbox::new().aria_label("Checkbox").disabled(true).build(theme))
                    .child(Label::new("Disabled").disabled(true).build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Checkbox::new().aria_label("Checkbox").checked(true).disabled(true).build(theme))
                    .child(Label::new("Disabled checked").disabled(true).build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Checkbox::new().aria_label("Checkbox").invalid(true).build(theme))
                    .child(Label::new("Invalid").build(theme)),
            ),
    );

    c = c.child(section_title("switch", theme));
    c = c.child(
        col()
            .w_full()
            .gap(10.0)
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Switch::new().aria_label("Switch").checked(state.switch_on).on_toggle(toggle_switch).build(theme))
                    .child(Label::new("Toggle me").on_press(|s: &mut App| toggle_switch(s, false)).build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Switch::new().aria_label("Switch").checked(true).build(theme))
                    .child(Label::new("On").build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Switch::new().aria_label("Switch").disabled(true).build(theme))
                    .child(Label::new("Disabled").disabled(true).build(theme)),
            )
            .child(
                row()
                    .gap(8.0)
                    .items_center()
                    .child(Switch::new().aria_label("Switch").checked(true).disabled(true).build(theme))
                    .child(Label::new("Disabled on").disabled(true).build(theme)),
            ),
    );

    c
}
