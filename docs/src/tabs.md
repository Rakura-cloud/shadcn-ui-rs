A set of layered sections of content, known as tab panels, that are displayed one at a time.

## Usage

`Tabs::new(value)` takes the active tab. Report changes in `on_change`.

```rust
use shadcn_ui_rs::components::{Button, Input, Tabs};

let pane = |label: &str, field: Input, action: &'static str| {
    col().w_full().gap(12.0).pt(8.0).child(field.aria_label(label).placeholder(label).build(theme)).child(Button::new(action).on_press(move |s: &mut State| s.value = action.to_string()).build(theme))
};
Tabs::new(if state.tab.is_empty() { "account" } else { state.tab.as_str() })
    .class("w-full max-w-sm")
    .trigger("account", "Account")
    .trigger("password", "Password")
    .content("account", pane("Name", Input::new().value(&state.name).on_edit(|s: &mut State| &mut s.name), if state.value == "Save name" { "Name saved" } else { "Save name" }))
    .content("password", pane("New password", Input::new().value(&state.text).on_edit(|s: &mut State| &mut s.text), if state.value == "Save password" { "Password saved" } else { "Save password" }))
    .on_change(|s: &mut State, value: &str, _tx| s.tab = value.to_string())
    .build(theme)
```

## Examples

### Line variant

```rust
use shadcn_ui_rs::components::{Tabs, TabsVariant};

Tabs::new(if state.tab.is_empty() { "a" } else { state.tab.as_str() })
    .variant(TabsVariant::Line)
    .trigger("a", "Overview")
    .trigger("b", "Analytics")
    .content("a", text("Overview"))
    .content("b", text("Analytics"))
    .on_change(|s: &mut State, value: &str, _tx| s.tab = value.to_string())
    .build(theme)
```

### Vertical

```rust
use shadcn_ui_rs::components::{Tabs, TabsOrientation};

Tabs::new(if state.tab.is_empty() { "a" } else { state.tab.as_str() })
    .orientation(TabsOrientation::Vertical)
    .trigger("a", "One")
    .trigger("b", "Two")
    .content("a", text("First"))
    .content("b", text("Second"))
    .on_change(|s: &mut State, value: &str, _tx| s.tab = value.to_string())
    .build(theme)
```

### Disabled tab

```rust
use shadcn_ui_rs::components::Tabs;

Tabs::new(if state.tab.is_empty() { "a" } else { state.tab.as_str() })
    .trigger("a", "Plan")
    .disabled_trigger("b", "Billing")
    .trigger("c", "Team")
    .content("a", text("You are on the free plan, so there is no billing."))
    .content("c", text("Just you so far."))
    .on_change(|s: &mut State, value: &str, _tx| s.tab = value.to_string())
    .build(theme)
```
