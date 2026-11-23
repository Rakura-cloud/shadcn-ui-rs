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
