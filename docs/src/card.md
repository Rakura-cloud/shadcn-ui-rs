Displays a card with header, content, and footer.

## Usage

```rust
use shadcn_ui_rs::components::{Button, Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle, Input};

let name = state.name.text.trim();
Card::new()
    .class("w-full max-w-sm")
    .child(
        CardHeader::new()
            .child(CardTitle::new("Create project").build(theme))
            .child(CardDescription::new(if state.value.is_empty() { "Deploy your new project in one click.".to_string() } else { format!("{} is live.", state.value) }).build(theme))
            .build(theme),
    )
    .child(
        CardContent::new()
            .child(Input::new().aria_label("Name").placeholder("Name of your project").value(&state.name).on_edit(|s: &mut State| &mut s.name).build(theme))
            .build(theme),
    )
    .child(
        CardFooter::new()
            .child(Button::new("Deploy").class("w-full").disabled(name.is_empty()).on_press(|s: &mut State| s.value = s.name.text.trim().to_string()).build(theme))
            .build(theme),
    )
    .build(theme)
```

## Examples

### With an action

`CardAction` sits at the top right of the header.

```rust
use shadcn_ui_rs::components::{Button, Card, CardAction, CardHeader, CardTitle, Variant};

let (title, other) = if state.on { ("Create an account", "Log in") } else { ("Login to your account", "Sign up") };
Card::new()
    .class("w-full max-w-sm")
    .child(
        CardHeader::new()
            .child(CardTitle::new(title).build(theme))
            .action(CardAction::new().child(Button::new(other).variant(Variant::Link).on_press(|s: &mut State| s.on = !s.on).build(theme)).build(theme))
            .build(theme),
    )
    .build(theme)
```
