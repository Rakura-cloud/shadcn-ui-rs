Displays a callout for user attention.

## Usage

```rust
use shadcn_ui_rs::{components::{Alert, AlertDescription, AlertTitle}, icons};

Alert::new()
    .icon(&icons::INFO)
    .child(AlertTitle::new("Heads up!").build(theme))
    .child(AlertDescription::new("You can add components to your app using the CLI.").build(theme))
    .build(theme)
```

## Examples

### Destructive

```rust
use shadcn_ui_rs::{components::{Alert, AlertDescription, AlertTitle, AlertVariant}, icons};

Alert::new()
    .variant(AlertVariant::Destructive)
    .icon(&icons::OCTAGON_X)
    .child(AlertTitle::new("Unable to process your payment.").color(theme.colors.destructive).build(theme))
    .child(AlertDescription::new("Please verify your billing information and try again.").color(theme.colors.destructive).build(theme))
    .build(theme)
```

### Without an icon

```rust
use shadcn_ui_rs::components::{Alert, AlertDescription, AlertTitle};

Alert::new()
    .child(AlertTitle::new("Your trial ends in three days").build(theme))
    .child(AlertDescription::new("Upgrade to keep your projects.").build(theme))
    .build(theme)
```

### Dismissible

Whether it shows is your state.

```rust
use shadcn_ui_rs::{components::{Alert, AlertDescription, AlertTitle, Button, Size, Variant}, icons};

if state.on {
    Button::new("Show the alert").variant(Variant::Outline).on_press(|s: &mut State| s.on = false).build(theme)
} else {
    Alert::new()
        .icon(&icons::CIRCLE_CHECK)
        .child(AlertTitle::new("Your changes are saved").build(theme))
        .child(
            AlertDescription::new("Everyone on your team can see them now.")
                .child(Button::new("Dismiss").variant(Variant::Outline).size(Size::Sm).on_press(|s: &mut State| s.on = true).build(theme).mt(8.0))
                .build(theme),
        )
        .build(theme)
}
```
