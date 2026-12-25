Styles for headings, paragraphs, lists, quotes and inline code.

## Usage

One constructor for each style. The space between blocks is the parent's `gap`. `link` makes a part of a text a link, and `on_link` gets the text of the one pressed.

```rust
use shadcn_ui_rs::components::{Typography, TypographyList, TypographyTable};

col()
    .w_full()
    .gap(24.0)
    .child(Typography::h1("Taxing Laughter: The Joke Tax Chronicles").build(theme))
    .child(Typography::lead("Once upon a time, in a far-off land, there was a very lazy king who spent all day lounging on his throne. One day, his advisors came to him with a problem: the kingdom was running out of money.").build(theme))
    .child(Typography::h2("The King's Plan").build(theme))
    .child(
        Typography::p("The king thought long and hard, and finally came up with a brilliant plan: he would tax the jokes in the kingdom.")
            .link("a brilliant plan")
            .on_link(|s: &mut State, _link: &str| s.count += 1)
            .build(theme),
    )
    .child(Typography::blockquote("\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\"").build(theme))
    .child(Typography::h3("The Joke Tax").build(theme))
    .child(Typography::p("The king's subjects were not amused. They grumbled and complained, but the king was firm:").build(theme))
    .child(TypographyList::new(["1st level of puns: 5 gold coins", "2nd level of jokes: 10 gold coins", "3rd level of one-liners: 20 gold coins"]).build(theme))
    .child(Typography::p("As a result, people stopped telling jokes, and the kingdom fell into a gloom. But there was one person who refused to let the king's foolishness get him down: a court jester named Jokester.").build(theme))
    .child(Typography::h3("The People's Rebellion").build(theme))
    .child(Typography::p("The people of the kingdom, feeling uplifted by the laughter, started to tell jokes and puns again, and soon the entire kingdom was in on the joke.").build(theme))
    .child(
        TypographyTable::new(["King's Treasury", "People's happiness"])
            .row(["Empty", "Overflowing"])
            .row(["Modest", "Satisfied"])
            .row(["Full", "Ecstatic"])
            .build(theme),
    )
    .child(Typography::muted(format!("The plan was read {} times.", state.count)).build(theme))
```

## Examples

### Headings

A screen reader hears levels 1 to 4. Extra classes win over the style's own.

```rust
use shadcn_ui_rs::components::Typography;

col()
    .w_full()
    .gap(16.0)
    .child(Typography::h1("Taxing Laughter").class("text-center").build(theme))
    .child(Typography::h2("The People of the Kingdom").build(theme))
    .child(Typography::h3("The Joke Tax").build(theme))
    .child(Typography::h4("People stopped telling jokes").build(theme))
```

### Inline code

`code` draws a part of a text as code; `inline_code` is a piece on its own.

```rust
use shadcn_ui_rs::components::Typography;

col()
    .w_full()
    .gap(16.0)
    .child(Typography::p("Add it with cargo add shadcn-ui-rs and build a Theme.").code("cargo add shadcn-ui-rs").code("Theme").build(theme))
    .child(Typography::inline_code("@radix-ui/react-alert-dialog").build(theme))
```

### Lead, large, small and muted

```rust
use shadcn_ui_rs::components::Typography;

col()
    .w_full()
    .gap(16.0)
    .child(Typography::lead("A modal dialog that interrupts the user with important content and expects a response.").build(theme))
    .child(Typography::large("Are you absolutely sure?").build(theme))
    .child(Typography::small("Email address").build(theme))
    .child(Typography::muted("Enter your email address.").build(theme))
```
