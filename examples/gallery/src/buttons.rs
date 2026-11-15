//! Button section of the gallery.

use rune::{El, TextStyle, col, row, text};
use shadcn_rune::components::{Button, Size, Variant};
use shadcn_rune::icons::{ARROW_RIGHT, PLUS};
use shadcn_rune::theme::Theme;

use crate::{State as App, caption, section_title};

/// Click counter: every enabled button bumps it, so a press is visible.
#[derive(Default)]
pub struct State {
    pub clicks: u32,
}

fn click(s: &mut App) {
    s.buttons.clicks += 1;
}

/// Size of one gallery column, wide enough for the longest "Button" label at `lg`.
const CELL: f32 = 110.0;

fn button(theme: &Theme, variant: Variant, size: Size) -> El {
    let button = if size.is_icon() {
        Button::icon_only(&PLUS).aria_label("Add").variant(variant).size(size)
    } else {
        Button::new("Button").variant(variant).size(size)
    };
    button.on_press(click).build(theme)
}

fn cell(theme: &Theme, variant: Variant, size: Size) -> El {
    col()
        .w(CELL)
        .gap(6.0)
        .items_start()
        .child(caption(size.name(), theme))
        .child(button(theme, variant, size))
}

fn variant_section(theme: &Theme, variant: Variant) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(section_title(variant.name(), theme))
        .child(row().flex_wrap().children(Size::ALL.into_iter().map(|size| cell(theme, variant, size))))
}

fn states_section(theme: &Theme) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(section_title("states", theme))
        .child(
            row()
                .flex_wrap()
                .gap(16.0)
                .items_center()
                .child(Button::new("New").icon(&PLUS).on_press(click).build(theme))
                .child(Button::new("Continue").icon(&ARROW_RIGHT).on_press(click).build(theme))
                .child(Button::new("Disabled").disabled(true).on_press(click).build(theme))
                .child(Button::new("Disabled").variant(Variant::Outline).disabled(true).on_press(click).build(theme))
                .child(Button::new("Save").class("w-40 bg-red-500").on_press(click).build(theme)),
        )
}


pub fn section(theme: &Theme, state: &State) -> El {
    let mut c = col()
        .w_full()
        .gap(18.0)
        .child(text("Button").font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground))
        .child(caption(format!("Clicks: {}", state.clicks), theme));
    for variant in Variant::ALL {
        c = c.child(variant_section(theme, variant));
    }
    c.child(states_section(theme))
}
