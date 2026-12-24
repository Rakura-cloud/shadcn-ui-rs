//! shadcn/ui `Message`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/message.tsx`.
//!
//! The parts take their side and spacing from the message and from each other (`group-data-[align=end]/message:`,
//! `group-has-data-[slot=message-footer]/message:`), so [`Message`] takes them as values: `MessageAvatar` is
//! [`Message::avatar`], `MessageContent` is everything added with [`Message::bubble`] and [`Message::child`],
//! and `MessageHeader` and `MessageFooter` are [`Message::header`] and [`Message::footer`].

use rune::{El, col, row, text};

use super::bubble::{Align, Bubble, Variant};
use super::part::part;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

part!(
    /// Messages of one sender, close together.
    box MessageGroup,
    "flex min-w-0 flex-col gap-2"
);

/// The TSX file's class strings, part by part.
pub const MESSAGE_CLASSES: &str = "group/message relative flex w-full min-w-0 gap-2 text-sm data-[align=end]:flex-row-reverse";
pub const AVATAR_CLASSES: &str = "flex w-fit min-w-8 shrink-0 items-center justify-center self-end overflow-hidden rounded-full bg-muted group-has-data-[slot=message-footer]/message:-translate-y-8";
pub const CONTENT_CLASSES: &str =
    "flex w-full min-w-0 flex-col gap-2.5 wrap-break-word group-data-[align=end]/message:*:data-slot:self-end";
pub const HEADER_CLASSES: &str =
    "flex max-w-full min-w-0 items-center px-3 text-xs font-medium text-muted-foreground group-has-data-[variant=ghost]/message:px-0";
pub const FOOTER_CLASSES: &str = "flex max-w-full min-w-0 items-center px-3 text-xs font-medium text-muted-foreground group-has-data-[variant=ghost]/message:px-0 group-data-[align=end]/message:justify-end";

pub struct Message {
    align: Align,
    class: String,
    content_class: String,
    avatar: Option<El>,
    header: Option<String>,
    footer: Option<String>,
    footer_children: Vec<El>,
    /// A `ghost` bubble: the header and footer line up with its text (`px-0`).
    ghost: bool,
    children: Vec<Child>,
}

enum Child {
    Bubble(Bubble),
    El(El),
}

impl Message {
    pub fn new() -> Message {
        Message {
            align: Align::Start,
            class: String::new(),
            content_class: String::new(),
            avatar: None,
            header: None,
            footer: None,
            footer_children: Vec::new(),
            ghost: false,
            children: Vec::new(),
        }
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Classes for `MessageContent`, the column beside the avatar.
    pub fn content_class(mut self, class: impl AsRef<str>) -> Self {
        self.content_class = merge_classes([self.content_class.as_str(), class.as_ref()]);
        self
    }

    /// Usually a built [`super::Avatar`].
    pub fn avatar(mut self, avatar: El) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// A line above the content: who wrote it.
    pub fn header(mut self, label: impl Into<String>) -> Self {
        self.header = Some(label.into());
        self
    }

    /// A line under the content: when, or "Delivered".
    pub fn footer(mut self, label: impl Into<String>) -> Self {
        self.footer = Some(label.into());
        self
    }

    /// Something in the footer besides its text: buttons to copy or rate an answer.
    pub fn footer_child(mut self, child: El) -> Self {
        self.footer_children.push(child);
        self
    }

    /// A bubble, which takes the message's side.
    pub fn bubble(mut self, bubble: Bubble) -> Self {
        self.ghost |= bubble.is(Variant::Ghost);
        self.children.push(Child::Bubble(bubble));
        self
    }

    /// Anything else: an attachment, a trace, a [`super::BubbleGroup`] (whose bubbles set their own side).
    pub fn child(mut self, child: El) -> Self {
        self.children.push(Child::El(child));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let end = self.align == Align::End;
        let line = |label: Option<String>, classes: &str| {
            let style = Style::parse(&merge_classes([classes, if self.ghost { "px-0" } else { "" }]), theme);
            let label = label.map(|l| text(l).font(style.text_style()).color(style.resolved_text_color(theme)).wrap().shrink());
            style.apply(row(), theme).children(label)
        };
        let mut content = Style::parse(&merge_classes([CONTENT_CLASSES, &self.content_class]), theme).apply(col(), theme);
        // `w-full min-w-0` beside an avatar is what is left of the row.
        content = content.w(0.0).grow(1.0);
        if end {
            // `*:data-slot:self-end`
            content = content.items_end();
        }
        let has_footer = self.footer.is_some() || !self.footer_children.is_empty();
        if self.header.is_some() {
            content = content.child(line(self.header, HEADER_CLASSES));
        }
        for child in self.children {
            content = content.child(match child {
                Child::Bubble(bubble) => bubble.align(self.align).build(theme),
                Child::El(el) if end => el.self_end(),
                Child::El(el) => el,
            });
        }
        if has_footer {
            content = content.child(line(self.footer, FOOTER_CLASSES).children(self.footer_children));
        }
        let avatar = self.avatar.map(|avatar| {
            let style = Style::parse(AVATAR_CLASSES, theme);
            let avatar = style.apply(row(), theme).self_end().clip_rounded(style.radius.unwrap_or(0.0)).child(avatar);
            // `-translate-y-8`: beside the bubble, not the footer.
            if has_footer { avatar.offset(0.0, -32.0) } else { avatar }
        });
        let el = Style::parse(&merge_classes([MESSAGE_CLASSES, &self.class]), theme).apply(row(), theme);
        // `flex-row-reverse`
        if end { el.child(content).children(avatar) } else { el.children(avatar).child(content) }
    }
}

impl Default for Message {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::BubbleContent;
    use crate::tw::Length;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let avatar = Style::parse(AVATAR_CLASSES, &theme);
        assert_eq!((avatar.min_width, avatar.background), (Some(Length::Px(32.0)), Some(theme.colors.muted)));
        assert_eq!(Style::parse(CONTENT_CLASSES, &theme).gap, Some(10.0));
        let footer = Style::parse(FOOTER_CLASSES, &theme);
        assert_eq!((footer.padding[1], footer.font_size, footer.font_weight), (Some(12.0), Some(12.0), Some(500.0)));
    }

    #[test]
    fn builds_both_sides_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for align in [Align::Start, Align::End] {
                let _ = Message::new()
                    .align(align)
                    .avatar(rune::el())
                    .header("Olivia")
                    .bubble(Bubble::new().variant(Variant::Ghost).content(BubbleContent::new("Hi")))
                    .child(rune::el())
                    .footer("Delivered")
                    .build(&theme);
            }
        }
    }
}
