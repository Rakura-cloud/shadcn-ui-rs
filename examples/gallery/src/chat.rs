//! What a chat is made of: marker, bubble, attachment, message.

use rune::{El, TextStyle, col, row, text};
use shadcn_ui_rs::components::*;
use shadcn_ui_rs::icons::{FILE_TEXT, GIT_COMMIT_HORIZONTAL, HEART, X};
use shadcn_ui_rs::theme::Theme;

use crate::{State as App, section_title};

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

fn bubbles(theme: &Theme) -> El {
    let mut bubbles = col().w_full().gap(12.0);
    for (variant, label) in [
        (BubbleVariant::Default, "Default: the reader's own words"),
        (BubbleVariant::Secondary, "Secondary"),
        (BubbleVariant::Muted, "Muted"),
        (BubbleVariant::Tinted, "Tinted"),
        (BubbleVariant::Outline, "Outline"),
        (BubbleVariant::Destructive, "Destructive"),
    ] {
        bubbles = bubbles.child(Bubble::new().variant(variant).content(BubbleContent::new(label)).build(theme));
    }
    let heart = rune::icon(&HEART, 14.0).color(theme.colors.foreground);
    let liked = Bubble::new().variant(BubbleVariant::Muted).content(BubbleContent::new("A bubble with a reaction under its end"));
    let liked = liked.reactions(BubbleReactions::new("Liked").child(heart)).build(theme);
    let ghost =
        Bubble::new().variant(BubbleVariant::Ghost).content(BubbleContent::new("Ghost takes the whole width, without a bubble around it."));
    bubbles.child(liked).child(ghost.build(theme))
}

fn messages(theme: &Theme) -> El {
    let avatar = |name: &str| Avatar::new().child(AvatarFallback::new(name).build(theme)).build(theme);
    let bubble = |variant, label: &str| Bubble::new().variant(variant).content(BubbleContent::new(label));
    let them = Message::new().avatar(avatar("CN")).header("shadcn");
    let them = them.bubble(bubble(BubbleVariant::Muted, "Did you see the new components? There are eight of them.")).footer("Read 10:42");
    let me = Message::new().align(MessageAlign::End).avatar(avatar("ME")).bubble(bubble(BubbleVariant::Default, "Porting them now."));
    MessageGroup::new().child(them.build(theme)).child(me.footer("Delivered").build(theme)).build(theme)
}

fn attachments(theme: &Theme) -> El {
    let file = |title: &str, description: &str| Attachment::new(title).description(description).media(AttachmentMedia::icon(&FILE_TEXT));
    let remove = || attachment_action(&X, "Remove").on_press(|_: &mut App| {});
    let failed = file("scan.pdf", "Upload failed").state(AttachmentState::Error).action(remove());
    let sizes = row().w_full().gap(8.0).child(file("small.txt", "2 KB").size(AttachmentSize::Sm).build(theme));
    let sizes = sizes.child(Attachment::new("tiny.txt").media(AttachmentMedia::icon(&FILE_TEXT)).size(AttachmentSize::Xs).build(theme));
    let tall = |title: &str| file(title, "PDF · 1 MB").orientation(AttachmentOrientation::Vertical).build(theme);
    col()
        .w_full()
        .gap(12.0)
        .child(file("report-2026.pdf", "PDF · 2.4 MB").action(remove()).build(theme))
        .child(failed.build(theme))
        .child(sizes)
        .child(AttachmentGroup::new().child(tall("one.pdf")).child(tall("two.pdf")).build(theme))
}

pub fn chat_section(theme: &Theme) -> El {
    col()
        .w_full()
        .gap(18.0)
        .child(heading(theme, "Chat"))
        .child(group(theme, "marker", markers(theme)))
        .child(group(theme, "bubble", bubbles(theme)))
        .child(group(theme, "message", messages(theme)))
        .child(group(theme, "attachment", attachments(theme)))
}
