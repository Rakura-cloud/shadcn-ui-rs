# Command

Fast, composable command menu: a search field over a grouped list.

Rust port of the shadcn/ui Command. Source: [`command.rs`](../../crates/shadcn-rune/src/components/command.rs).

![Command](../screenshots/scenes/command.png)

_The `command` gallery scene, light theme._

## Usage

The search text and the highlighted item are your state. The list filters itself as the text changes.

```rust
use shadcn_rune::{components::{Command, CommandGroup, CommandItem}, icons};

Command::new("command")
    .class("rounded-lg border shadow-md md:min-w-[450px]")
    .placeholder("Type a command or search...")
    .query(&state.query)
    .active(state.pick.as_deref())
    .group(
        CommandGroup::new()
            .heading("Suggestions")
            .item(CommandItem::new("Calendar").icon(&icons::CALENDAR))
            .item(CommandItem::new("Search Emoji").icon(&icons::SMILE))
            .item(CommandItem::new("Calculator").icon(&icons::CALCULATOR).disabled(true)),
    )
    .separator()
    .group(
        CommandGroup::new()
            .heading("Settings")
            .item(CommandItem::new("Profile").icon(&icons::USER).shortcut("⌘P"))
            .item(CommandItem::new("Billing").icon(&icons::CREDIT_CARD).shortcut("⌘B")),
    )
    .on_edit(|s: &mut State| &mut s.query)
    .on_active(|s: &mut State, value: &str| s.pick = Some(value.to_string()))
    .on_search(|s: &mut State| s.pick = None)
    .build(theme)
```

## Examples

### Many items

The list scrolls at 300 pt and the arrow keys keep the active item in view.

```rust
use shadcn_rune::components::{Command, CommandGroup, CommandItem};

Command::new("many")
    .class("rounded-lg border shadow-md md:min-w-[450px]")
    .placeholder("Type a command or search...")
    .query(&state.query)
    .active(state.pick.as_deref())
    .group(
        CommandGroup::new()
            .heading("Commands")
            .item(CommandItem::new("Open file"))
            .item(CommandItem::new("Save file"))
            .item(CommandItem::new("Save all"))
            .item(CommandItem::new("Close tab"))
            .item(CommandItem::new("New window"))
            .item(CommandItem::new("Find in files"))
            .item(CommandItem::new("Replace"))
            .item(CommandItem::new("Go to line"))
            .item(CommandItem::new("Go to symbol"))
            .item(CommandItem::new("Toggle sidebar"))
            .item(CommandItem::new("Toggle terminal"))
            .item(CommandItem::new("Zoom in"))
            .item(CommandItem::new("Zoom out"))
            .item(CommandItem::new("Reload window"))
            .item(CommandItem::new("Run task"))
            .item(CommandItem::new("Format document"))
            .item(CommandItem::new("Rename symbol"))
            .item(CommandItem::new("Fold all"))
    )
    .on_edit(|s: &mut State| &mut s.query)
    .on_active(|s: &mut State, value: &str| s.pick = Some(value.to_string()))
    .on_search(|s: &mut State| s.pick = None)
    .build(theme)
```

### Keywords

`keywords` make an item match searches that its label doesn't contain.

```rust
use shadcn_rune::components::{Command, CommandGroup, CommandItem};

Command::new("keywords")
    .query(&state.search)
    .group(CommandGroup::new().item(CommandItem::new("Settings").keywords(["preferences", "config"])))
    .on_edit(|s: &mut State| &mut s.search)
    .build(theme)
```

## Differences from React

The query (a `TextEdit`) and the active item are the caller's state, as with the other popups:
`Command::on_edit` reaches the query, `Command::on_active` reports the item the pointer or the
arrow keys moved to, and each `CommandItem::on_select` runs on a press or Enter. Focus stays in
the input, as in cmdk: Up and Down move the active item (wrapping), Home and End jump to the
ends. Items filter by their label (and keywords): a substring ranks above a subsequence, and
results are sorted by that rank. Gaps: cmdk's exact scoring, `CommandDialog` (put a `Command`
in a `super::Dialog` with `overflow-hidden p-0`). The arrows scroll the active item into view.

## API reference

### `Command`

| Method | Description |
|---|---|
| `new(key: impl Into<String>) -> Command` | Creates it. Pass a stable `key` so state and focus survive rebuilds. |
| `class(class: impl AsRef<str>) -> Self` | Extra Tailwind classes, merged after the component's own (like React's `className`). |
| `input_class(class: impl AsRef<str>) -> Self` | Sets `input_class`. |
| `placeholder(placeholder: impl Into<String>) -> Self` | Placeholder text shown while empty. |
| `query(query: &TextEdit) -> Self` | The current search query. |
| `active(active: Option<&str>) -> Self` | Which item is active. The caller owns this state. |
| `empty(empty: impl Into<String>) -> Self` | Sets `empty`. |
| `group(group: CommandGroup) -> Self` | Sets `group`. |
| `separator() -> Self` | Adds a separator. |
| `on_edit<S: 'static>(f: impl for<'a> Fn(&'a mut S) -> &'a mut TextEdit + 'static) -> Self` | Called as the text is edited. |
| `on_search<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Called when the search text changes. |
| `on_active<S: 'static>(f: impl Fn(&mut S, &str) + 'static) -> Self` | Called when the active item changes (hover or arrow keys). |
| `build(theme: &Theme) -> El` | Builds the Rune element for `theme`. Add it to the tree with `.child(..)`. |

### `CommandItem`

| Method | Description |
|---|---|
| `new(label: impl Into<String>) -> Self` | Creates it with the given arguments. |
| `value(value: impl Into<String>) -> Self` | The current value. The caller owns this state. |
| `keywords(keywords: impl IntoIterator<Item = impl Into<String>>) -> Self` | Sets `keywords`. |
| `icon(icon: &'static Icon) -> Self` | Adds an icon. |
| `shortcut(shortcut: impl Into<String>) -> Self` | Shortcut hint shown at the end of the row. |
| `disabled(disabled: bool) -> Self` | Disables it: 50% opacity and no pointer events. |
| `check(checked: bool) -> Self` | Sets `check`. |
| `on_select<S: 'static>(f: impl Fn(&mut S) + 'static) -> Self` | Called when an entry is picked. |

### `CommandGroup`

| Method | Description |
|---|---|
| `new() -> Self` | Creates it with shadcn's defaults. |
| `heading(heading: impl Into<String>) -> Self` | Sets `heading`. |
| `item(item: CommandItem) -> Self` | Adds one item. |
