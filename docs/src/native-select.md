A styled select that looks like the system's own, for forms and dense screens.

## Usage

`NativeSelect::new` gives a [Select](select.md) with the native look, so everything a `Select` can do works here. An item with an empty value is the hint shown first.

```rust
use shadcn_ui_rs::components::NativeSelect;

NativeSelect::new("status")
    .class("w-[220px]")
    .value(Some(state.pick.as_deref().unwrap_or("")))
    .open(state.open)
    .item("", "Select status")
    .item("todo", "Todo")
    .item("in-progress", "In Progress")
    .item("done", "Done")
    .item("cancelled", "Cancelled")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

## Examples

### Groups

`label` starts a group, as `<optgroup>` does.

```rust
use shadcn_ui_rs::components::NativeSelect;

NativeSelect::new("department")
    .class("w-[220px]")
    .value(Some(state.pick.as_deref().unwrap_or("")))
    .open(state.open)
    .item("", "Select department")
    .label("Engineering")
    .item("frontend", "Frontend")
    .item("backend", "Backend")
    .item("devops", "DevOps")
    .label("Sales")
    .item("sales-rep", "Sales Rep")
    .item("account-manager", "Account Manager")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Small

```rust
use shadcn_ui_rs::components::{NativeSelect, SelectSize};

NativeSelect::new("priority")
    .size(SelectSize::Sm)
    .class("w-[160px]")
    .value(Some(state.pick.as_deref().unwrap_or("medium")))
    .open(state.open)
    .item("low", "Low")
    .item("medium", "Medium")
    .item("high", "High")
    .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
    .build(theme, layer)
```

### Disabled and invalid

```rust
use shadcn_ui_rs::components::NativeSelect;

// The second is invalid until a role is picked.
col()
    .gap(16.0)
    .child(NativeSelect::new("off").disabled(true).class("w-[220px]").value(Some("")).item("", "Disabled").build(theme, layer))
    .child(
        NativeSelect::new("role")
            .class("w-[220px]")
            .invalid(state.pick.as_deref().unwrap_or("").is_empty())
            .value(Some(state.pick.as_deref().unwrap_or("")))
            .open(state.open)
            .item("", "Select role")
            .item("admin", "Admin")
            .item("editor", "Editor")
            .item("viewer", "Viewer")
            .on_change(|s: &mut State, v: &str| s.pick = Some(v.to_string()), |s: &mut State, open: bool| s.open = open)
            .build(theme, layer),
    )
```
