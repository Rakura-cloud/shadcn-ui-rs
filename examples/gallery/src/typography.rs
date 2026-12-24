//! The typography styles, telling shadcn's own story.

use rune::{El, col};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::theme::Theme;

use crate::State;

pub fn section(theme: &Theme) -> El {
    let p = |text: &str| Typography::p(text).build(theme);
    col()
        .w_full()
        .gap(24.0)
        .child(Typography::h1("Taxing Laughter: The Joke Tax Chronicles").build(theme))
        .child(
            Typography::lead("Once upon a time, in a far-off land, there was a very lazy king who spent all day lounging on his throne.")
                .build(theme),
        )
        .child(Typography::h2("The King's Plan").build(theme))
        .child(
            Typography::p(
                "The king thought long and hard, and finally came up with a brilliant plan: he would tax the jokes in the kingdom.",
            )
            .link("a brilliant plan")
            .on_link(|_: &mut State, _| {})
            .build(theme),
        )
        .child(
            Typography::blockquote(
                "\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\"",
            )
            .build(theme),
        )
        .child(Typography::h3("The Joke Tax").build(theme))
        .child(p("The king's subjects were not amused. They grumbled and complained, but the king was firm:"))
        .child(
            TypographyList::new([
                "1st level of puns: 5 gold coins",
                "2nd level of jokes: 10 gold coins",
                "3rd level of one-liners : 20 gold coins",
            ])
            .build(theme),
        )
        .child(Typography::h4("The treasury").build(theme))
        .child(
            TypographyTable::new(["King's Treasury", "People's happiness"])
                .row(["Empty", "Overflowing"])
                .row(["Modest", "Satisfied"])
                .row(["Full", "Ecstatic"])
                .build(theme),
        )
        .child(Typography::p("Install it with cargo add shadcn-ui-rs today.").code("cargo add shadcn-ui-rs").build(theme))
        .child(Typography::inline_code("@radix-ui/react-alert-dialog").build(theme))
        .child(Typography::large("Are you absolutely sure?").build(theme))
        .child(Typography::small("Email address").build(theme))
        .child(Typography::muted("Enter your email address.").build(theme))
}
