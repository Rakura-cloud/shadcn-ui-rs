//! Inputs: slider, input.

use rune::{El, TextEdit, TextStyle, col, text};
use shadcn_ui_rs::components::{Input, Slider};
use shadcn_ui_rs::theme::Theme;

use crate::{State as App, caption, section_title};

pub struct State {
    pub email: TextEdit,
    pub input_text: TextEdit,
    pub slider_value: f32,
    pub slider_zero: f32,
    pub slider_hundred: f32,
    pub slider_step: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            email: TextEdit::new(""),
            input_text: TextEdit::new("Hello, Rune"),
            slider_value: 50.0,
            slider_zero: 0.0,
            slider_hundred: 100.0,
            slider_step: 0.0,
        }
    }
}

fn set_slider(s: &mut App, which: &str, v: f32) {
    match which {
        "default" => s.inputs.slider_value = v,
        "zero" => s.inputs.slider_zero = v,
        "hundred" => s.inputs.slider_hundred = v,
        "step" => s.inputs.slider_step = v,
        _ => {}
    }
}

pub fn section(theme: &Theme, state: &State) -> El {
    let mut c = col()
        .w_full()
        .gap(18.0)
        .child(text("Inputs").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(caption(format!("input: {}  slider: {}", state.input_text.text, state.slider_value), theme));

    c = c.child(section_title("input", theme));
    c = c.child(
        col()
            .w_full()
            .gap(10.0)
            .child(Input::new().value(&state.email).placeholder("Email").on_edit(|s: &mut App| &mut s.inputs.email).build(theme))
            .child(Input::new().value(&state.input_text).placeholder("Email").on_edit(|s: &mut App| &mut s.inputs.input_text).build(theme))
            .child(Input::new().aria_label("Disabled input").value(&TextEdit::new("Hello, Rune")).disabled(true).build(theme))
            .child(Input::new().aria_label("Invalid input").value(&TextEdit::new("Hello, Rune")).invalid(true).build(theme)),
    );

    c = c.child(section_title("slider", theme));
    c = c.child(
        col()
            .w_full()
            .gap(10.0)
            .child(
                Slider::new()
                    .aria_label("Slider")
                    .value(state.slider_value)
                    .on_change(|s: &mut App, v| set_slider(s, "default", v))
                    .build(theme),
            )
            .child(caption(format!("default: {}", state.slider_value), theme))
            .child(
                Slider::new()
                    .aria_label("Slider")
                    .value(state.slider_zero)
                    .on_change(|s: &mut App, v| set_slider(s, "zero", v))
                    .build(theme),
            )
            .child(caption(format!("at 0: {}", state.slider_zero), theme))
            .child(
                Slider::new()
                    .aria_label("Slider")
                    .value(state.slider_hundred)
                    .on_change(|s: &mut App, v| set_slider(s, "hundred", v))
                    .build(theme),
            )
            .child(caption(format!("at 100: {}", state.slider_hundred), theme))
            .child(Slider::new().aria_label("Slider").value(50.0).disabled(true).build(theme))
            .child(caption("disabled".to_string(), theme))
            .child(
                Slider::new()
                    .aria_label("Slider")
                    .value(state.slider_step)
                    .step(10.0)
                    .min(0.0)
                    .max(100.0)
                    .on_change(|s: &mut App, v| set_slider(s, "step", v))
                    .build(theme),
            )
            .child(caption(format!("step 10: {}", state.slider_step), theme)),
    );

    c
}
