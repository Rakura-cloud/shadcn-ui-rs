Displays a button or a component that looks like a button.

## Usage

`Button::new(label)` takes the text. Pass handlers with `on_press`; they receive your app state, the same one you pass to `AppSpec`.

```rust
use shadcn_ui_rs::components::Button;

Button::new(format!("Clicked {} times", state.count)).on_press(|s: &mut State| s.count += 1).build(theme)
```

## Examples

### Variants

```rust
use shadcn_ui_rs::components::{Button, Variant};

let button = |label: &'static str, variant: Variant| {
    Button::new(label).variant(variant).on_press(move |s: &mut State| s.value = label.to_string()).build(theme)
};
col()
    .w_full()
    .items_center()
    .gap(16.0)
    .child(
        row()
            .w_full()
            .gap(8.0)
            .flex_wrap()
            .justify_center()
            .child(button("Default", Variant::Default))
            .child(button("Destructive", Variant::Destructive))
            .child(button("Outline", Variant::Outline))
            .child(button("Secondary", Variant::Secondary))
            .child(button("Ghost", Variant::Ghost))
            .child(button("Link", Variant::Link)),
    )
    .child(text(if state.value.is_empty() { "Press one".to_string() } else { format!("{} pressed", state.value) }).color(theme.colors.muted_foreground))
```

### Sizes

`Size::Xs`, `Sm`, `Default` and `Lg` are text sizes. `Icon`, `IconXs`, `IconSm` and `IconLg` are square, for buttons that hold only an icon.

```rust
use shadcn_ui_rs::components::{Button, Size, Variant};

let button = |label: &'static str, size: Size| {
    Button::new(label).variant(Variant::Outline).size(size).on_press(move |s: &mut State| s.value = label.to_string()).build(theme)
};
col()
    .w_full()
    .items_center()
    .gap(16.0)
    .child(
        row()
            .w_full()
            .gap(8.0)
            .flex_wrap()
            .justify_center()
            .items_center()
            .child(button("Extra small", Size::Xs))
            .child(button("Small", Size::Sm))
            .child(button("Default", Size::Default))
            .child(button("Large", Size::Lg)),
    )
    .child(text(if state.value.is_empty() { "Press one".to_string() } else { format!("{} pressed", state.value) }).color(theme.colors.muted_foreground))
```

### With an icon

```rust
use shadcn_ui_rs::{components::{Button, Variant}, icons};

row()
    .items_center()
    .gap(12.0)
    .child(Button::new("New file").variant(Variant::Outline).icon(&icons::PLUS).on_press(|s: &mut State| s.count += 1).build(theme))
    .child(text(format!("{} files", state.count)).color(theme.colors.muted_foreground))
```

### Icon only

`icon_only` makes a square icon button. Give it an accessible name with `aria_label`.

```rust
use shadcn_ui_rs::{components::{Button, Size, Variant}, icons};

let (glyph, label) = if state.on { (&icons::SUN, "Use light mode") } else { (&icons::MOON, "Use dark mode") };
Button::icon_only(glyph).variant(Variant::Outline).size(Size::Icon).aria_label(label).on_press(|s: &mut State| s.on = !s.on).build(theme)
```

### Disabled

```rust
use shadcn_ui_rs::components::Button;

Button::new("Disabled").disabled(true).build(theme)
```

### Async work

`on_press_tx` also gives you the `Tx`, to schedule follow-up work such as a timer. Here it wakes `AppSpec::poll` after two seconds, and the poll sets `open` back to false.

```rust
use shadcn_ui_rs::components::{Button, Spinner};

let button = Button::new(if state.open { "Saving" } else { "Save" }).disabled(state.open).on_press_tx(|s: &mut State, tx| {
    s.open = true;
    s.due = (tx.clock() + 2.0) as f32;
    tx.wake_at(tx.clock() + 2.0);
});
if state.open { button.child(Spinner::new().build(theme)) } else { button }.build(theme)
```
