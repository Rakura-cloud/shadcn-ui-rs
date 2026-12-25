A container that groups related buttons together with consistent styling.

## Usage

```rust
use shadcn_ui_rs::components::{Button, ButtonGroup, Variant};

let button = |label: &'static str, done: &'static str| {
    Button::new(label).variant(Variant::Outline).on_press(move |s: &mut State| s.value = done.to_string()).build(theme)
};
col()
    .items_center()
    .gap(12.0)
    .child(
        ButtonGroup::new()
            .child(button("Archive", "Archived."))
            .child(button("Report", "Reported."))
            .child(button("Snooze", "Snoozed until tomorrow."))
            .build(theme),
    )
    .child(text(if state.value.is_empty() { "One new message.".to_string() } else { state.value.clone() }).color(theme.colors.muted_foreground))
```

## Examples

### Vertical

```rust
use shadcn_ui_rs::{components::{Button, ButtonGroup, ButtonGroupOrientation, Size, Variant}, icons};

row()
    .items_center()
    .gap(16.0)
    .child(
        ButtonGroup::new()
            .orientation(ButtonGroupOrientation::Vertical)
            .child(Button::icon_only(&icons::PLUS).variant(Variant::Outline).size(Size::Icon).aria_label("More").on_press(|s: &mut State| s.count += 1).build(theme))
            .child(
                Button::icon_only(&icons::MINUS)
                    .variant(Variant::Outline)
                    .size(Size::Icon)
                    .aria_label("Fewer")
                    .on_press(|s: &mut State| s.count = s.count.saturating_sub(1))
                    .disabled(state.count == 0)
                    .build(theme),
            )
            .build(theme),
    )
    .child(text(format!("{} seats", state.count)))
```

### Separator

Use `button_group_separator` between buttons that don't have borders, such as secondary buttons.

```rust
use rune::Tx;
use shadcn_ui_rs::components::{Button, ButtonGroup, ButtonGroupOrientation, Variant, button_group_separator};

ButtonGroup::new()
    .child(
        Button::new(if state.on { "Copied" } else { "Copy" })
            .variant(Variant::Secondary)
            .on_press_tx(|s: &mut State, tx: &mut Tx| {
                tx.copy("cargo add shadcn-ui-rs");
                s.on = true;
            })
            .build(theme),
    )
    .child(button_group_separator(theme, ButtonGroupOrientation::Horizontal))
    .child(Button::new("Clear").variant(Variant::Secondary).disabled(!state.on).on_press(|s: &mut State| s.on = false).build(theme))
    .build(theme)
```
