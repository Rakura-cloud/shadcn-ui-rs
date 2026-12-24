//! What a chat is made of: marker.

use rune::{El, TextStyle, col, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons::{FILE_TEXT, GIT_COMMIT_HORIZONTAL};
use shadcn_ui_rs::theme::Theme;

use crate::section_title;

fn heading(theme: &Theme, title: &str) -> El {
    text(title).font(TextStyle::new(28.0, 600.0).lh(34.0)).color(theme.colors.foreground)
}

fn group(theme: &Theme, title: &str, content: El) -> El {
    col().w_full().gap(8.0).child(section_title(title, theme)).child(content)
}

fn markers(theme: &Theme) -> El {
    let separator = Marker::new("Today").variant(MarkerVariant::Separator);
    let border = Marker::new("Context compacted").variant(MarkerVariant::Border).icon(&FILE_TEXT);
    col()
        .w_full()
        .gap(16.0)
        .child(Marker::new("Switched to main").icon(&GIT_COMMIT_HORIZONTAL).build(theme))
        .child(separator.build(theme))
        .child(border.build(theme))
}

pub fn chat_section(theme: &Theme) -> El {
    col().w_full().gap(18.0).child(heading(theme, "Chat")).child(group(theme, "marker", markers(theme)))
}
