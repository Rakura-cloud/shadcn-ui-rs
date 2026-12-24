Fast, composable command menu: a search field over a grouped list.

## Usage

The search text and the highlighted item are your state. The list filters itself as the text changes.

```rust
use shadcn_ui_rs::{components::{Command, CommandGroup, CommandItem}, icons};

let item = |label: &'static str| CommandItem::new(label).on_select(move |s: &mut State| s.value = label.to_string());
let command = Command::new("command")
    .class("rounded-lg border shadow-md w-full max-w-[450px]")
    .placeholder("Type a command or search...")
    .query(&state.query)
    .active(state.pick.as_deref())
    .group(
        CommandGroup::new()
            .heading("Suggestions")
            .item(item("Calendar").icon(&icons::CALENDAR))
            .item(item("Search Emoji").icon(&icons::SMILE))
            .item(item("Calculator").icon(&icons::CALCULATOR).disabled(true)),
    )
    .separator()
    .group(
        CommandGroup::new()
            .heading("Settings")
            .item(item("Profile").icon(&icons::USER).shortcut("⌘P"))
            .item(item("Billing").icon(&icons::CREDIT_CARD).shortcut("⌘B")),
    )
    .on_edit(|s: &mut State| &mut s.query)
    .on_active(|s: &mut State, value: &str| s.pick = Some(value.to_string()))
    .on_search(|s: &mut State| s.pick = None)
    .build(theme);
let opened = if state.value.is_empty() { "Press an item, or Enter on it".to_string() } else { format!("Opened {}", state.value) };
col().w_full().items_center().gap(12.0).child(command).child(text(opened).color(theme.colors.muted_foreground))
```

## Examples

### Many items

The list scrolls at 300 pt and the arrow keys keep the active item in view.

```rust
use shadcn_ui_rs::components::{Command, CommandGroup, CommandItem};

let commands = [
    "Open file", "Save file", "Save all", "Close tab", "New window", "Find in files", "Replace", "Go to line", "Go to symbol",
    "Toggle sidebar", "Toggle terminal", "Zoom in", "Zoom out", "Reload window", "Run task", "Format document", "Rename symbol", "Fold all",
];
let group = commands.into_iter().fold(CommandGroup::new().heading("Commands"), |group, label| {
    group.item(CommandItem::new(label).on_select(move |s: &mut State| s.value = label.to_string()))
});
let command = Command::new("many")
    .class("rounded-lg border shadow-md w-full max-w-[450px]")
    .placeholder("Type a command or search...")
    .query(&state.query)
    .active(state.pick.as_deref())
    .group(group)
    .on_edit(|s: &mut State| &mut s.query)
    .on_active(|s: &mut State, value: &str| s.pick = Some(value.to_string()))
    .on_search(|s: &mut State| s.pick = None)
    .build(theme);
let ran = if state.value.is_empty() { "Nothing run yet".to_string() } else { format!("Ran {}", state.value) };
col().w_full().items_center().gap(12.0).child(command).child(text(ran).color(theme.colors.muted_foreground))
```

### Keywords

`keywords` make an item match searches that its label doesn't contain. Try "preferences".

```rust
use shadcn_ui_rs::components::{Command, CommandGroup, CommandItem};

let item = |label: &'static str| CommandItem::new(label).on_select(move |s: &mut State| s.value = label.to_string());
let command = Command::new("keywords")
    .class("rounded-lg border shadow-md w-full max-w-[450px]")
    .placeholder("Search...")
    .query(&state.search)
    .active(state.pick.as_deref())
    .group(CommandGroup::new().item(item("Settings").keywords(["preferences", "config"])).item(item("Help").keywords(["support", "docs"])))
    .on_edit(|s: &mut State| &mut s.search)
    .on_active(|s: &mut State, value: &str| s.pick = Some(value.to_string()))
    .on_search(|s: &mut State| s.pick = None)
    .build(theme);
let opened = if state.value.is_empty() { "Nothing opened yet".to_string() } else { format!("Opened {}", state.value) };
col().w_full().items_center().gap(12.0).child(command).child(text(opened).color(theme.colors.muted_foreground))
```
