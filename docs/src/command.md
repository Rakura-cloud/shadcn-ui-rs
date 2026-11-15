Fast, composable command menu: a search field over a grouped list.

## Usage

The search text and the highlighted item are your state. The list filters itself as the text changes.

```rust
use rune::TextEdit;
use shadcn_rune::{components::{Command, CommandGroup, CommandItem}, icons};

Command::new("command")
    .class("rounded-lg border shadow-md md:min-w-[450px]")
    .placeholder("Type a command or search...")
    .query(&TextEdit::new(""))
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
    .build(theme)
```

## Examples

### Keywords

`keywords` make an item match searches that its label doesn't contain.

```rust
use rune::TextEdit;
use shadcn_rune::components::{Command, CommandGroup, CommandItem};

Command::new("keywords")
    .query(&TextEdit::new(""))
    .group(CommandGroup::new().item(CommandItem::new("Settings").keywords(["preferences", "config"])))
    .on_edit(|s: &mut State| &mut s.query)
    .build(theme)
```
