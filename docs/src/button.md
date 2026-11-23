Displays a button or a component that looks like a button.

## Usage

`Button::new(label)` takes the text. Pass handlers with `on_press`; they receive your app state, the same one you pass to `AppSpec`.

```rust
use shadcn_ui_rs::components::Button;

Button::new("Button").on_press(|s: &mut State| s.count += 1).build(theme)
```

## Examples

### Variants

```rust
use shadcn_ui_rs::components::{Button, Variant};

row()
    .gap(8.0)
    .flex_wrap()
    .justify_center()
    .child(Button::new("Default").build(theme))
    .child(Button::new("Destructive").variant(Variant::Destructive).build(theme))
    .child(Button::new("Outline").variant(Variant::Outline).build(theme))
    .child(Button::new("Secondary").variant(Variant::Secondary).build(theme))
    .child(Button::new("Ghost").variant(Variant::Ghost).build(theme))
    .child(Button::new("Link").variant(Variant::Link).build(theme))
```

### Sizes

`Size::Xs`, `Sm`, `Default` and `Lg` are text sizes. `Icon`, `IconXs`, `IconSm` and `IconLg` are square, for buttons that hold only an icon.

```rust
use shadcn_ui_rs::components::{Button, Size, Variant};

row()
    .gap(8.0)
    .child(Button::new("Small").variant(Variant::Outline).size(Size::Sm).build(theme))
    .child(Button::new("Default").variant(Variant::Outline).build(theme))
    .child(Button::new("Large").variant(Variant::Outline).size(Size::Lg).build(theme))
```

### With an icon

```rust
use shadcn_ui_rs::{components::{Button, Variant}, icons};

Button::new("New").variant(Variant::Outline).icon(&icons::PLUS).build(theme)
```

### Icon only

`icon_only` makes a square icon button. Give it an accessible name with `aria_label`.

```rust
use shadcn_ui_rs::{components::{Button, Size, Variant}, icons};

Button::icon_only(&icons::PLUS).variant(Variant::Outline).size(Size::Icon).aria_label("Add").build(theme)
```

### Disabled

```rust
use shadcn_ui_rs::components::Button;

Button::new("Disabled").disabled(true).build(theme)
```

### Async work

`on_press_tx` also gives you the `Tx`, to schedule follow-up work such as a timer.

```rust
use std::time::Duration;
use shadcn_ui_rs::components::Button;

Button::new("Save").on_press_tx(|s: &mut State, tx| { s.on = true; tx.wake_after(Duration::from_secs(2)); }).build(theme)
```
