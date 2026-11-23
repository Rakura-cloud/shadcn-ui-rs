A set of layered sections of content, known as tab panels, that are displayed one at a time.

## Usage

`Tabs::new(value)` takes the active tab. Report changes in `on_change`.

```rust
use shadcn_ui_rs::components::Tabs;

Tabs::new(if state.tab.is_empty() { "account" } else { state.tab.as_str() })
    .class("w-full max-w-sm")
    .trigger("account", "Account")
    .trigger("password", "Password")
    .content("account", text("Make changes to your account here."))
    .content("password", text("Change your password here."))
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

Tabs::new("a").trigger("a", "Active").disabled_trigger("b", "Billing").content("a", text("Content")).build(theme)
```
