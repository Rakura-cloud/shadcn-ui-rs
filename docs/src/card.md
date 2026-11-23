Displays a card with header, content, and footer.

## Usage

```rust
use shadcn_ui_rs::components::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};

Card::new()
    .class("w-full max-w-sm")
    .child(
        CardHeader::new()
            .child(CardTitle::new("Create project").build(theme))
            .child(CardDescription::new("Deploy your new project in one click.").build(theme))
            .build(theme),
    )
    .child(CardContent::new().child(text("Content")).build(theme))
    .child(CardFooter::new().build(theme))
    .build(theme)
```

## Examples

### With an action

`CardAction` sits at the top right of the header.

```rust
use shadcn_ui_rs::components::{Button, Card, CardAction, CardHeader, CardTitle, Variant};

Card::new()
    .class("w-full max-w-sm")
    .child(
        CardHeader::new()
            .child(CardTitle::new("Login to your account").build(theme))
            .action(CardAction::new().child(Button::new("Sign Up").variant(Variant::Link).build(theme)).build(theme))
            .build(theme),
    )
    .build(theme)
```
