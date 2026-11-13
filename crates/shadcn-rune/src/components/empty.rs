//! shadcn/ui `Empty`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/empty.tsx`.
//!
//! Rune has no CSS inheritance, so the parent's `text-center` is written into the title and
//! description. `flex-1` is left off [`Empty`]: Rune's flex basis is zero, which collapses it in
//! an auto-height column; call `.grow(1.0)` on the built element where a bounded parent should
//! stretch it. Add `border` for the usual dashed outline: `Empty::new().class("border")`.

use rune::{El, Icon, icon};

use super::part::part;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

part!(
    box Empty,
    "flex min-w-0 flex-col items-center justify-center gap-6 rounded-lg border-dashed p-6 text-center text-balance md:p-12"
);
// `w-full` is added: a CSS flex item shrinks to its container, Rune's centred one does not.
part!(box EmptyHeader, "flex w-full max-w-sm flex-col items-center gap-2 text-center");
part!(text EmptyTitle, "text-lg font-medium tracking-tight text-center");
part!(text EmptyDescription, "w-full text-sm/relaxed text-muted-foreground text-center");
part!(box EmptyContent, "flex w-full max-w-sm min-w-0 flex-col items-center gap-4 text-sm text-balance");

const MEDIA_BASE: &str = "mb-2 flex shrink-0 items-center justify-center [&_svg]:pointer-events-none [&_svg]:shrink-0";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MediaVariant {
    #[default]
    Default,
    Icon,
}

impl MediaVariant {
    pub const ALL: [MediaVariant; 2] = [MediaVariant::Default, MediaVariant::Icon];

    pub const fn classes(self) -> &'static str {
        match self {
            MediaVariant::Default => "bg-transparent",
            MediaVariant::Icon => {
                "flex size-10 shrink-0 items-center justify-center rounded-lg bg-muted text-foreground [&_svg:not([class*='size-'])]:size-6"
            }
        }
    }
}

/// The picture above an empty state's title.
pub struct EmptyMedia {
    variant: MediaVariant,
    class: String,
    icon: Option<&'static Icon>,
    children: Vec<El>,
}

impl EmptyMedia {
    pub fn new() -> EmptyMedia {
        EmptyMedia { variant: MediaVariant::Default, class: String::new(), icon: None, children: Vec::new() }
    }

    pub fn variant(mut self, variant: MediaVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        let class = class.as_ref();
        if !class.is_empty() {
            if !self.class.is_empty() {
                self.class.push(' ');
            }
            self.class.push_str(class);
        }
        self
    }

    /// An icon drawn in the media's text colour at the variant's icon size.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&merge_classes([MEDIA_BASE, self.variant.classes(), &self.class]), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let mut el = style.apply(rune::row(), theme);
        if let Some(glyph) = self.icon {
            let size = style.icon_size.unwrap_or(16.0);
            el = el.child(icon(glyph, size).a11y_hidden().color(style.resolved_text_color(theme)));
        }
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

impl Default for EmptyMedia {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::INBOX;
    use crate::tw::Length;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let media = EmptyMedia::new().variant(MediaVariant::Icon).resolved_style(&theme);
        assert_eq!((media.width, media.height), (Some(Length::Px(40.0)), Some(Length::Px(40.0))));
        assert_eq!(media.icon_size, Some(24.0));
        let empty = Empty::new().style(&theme);
        assert_eq!(empty.padding[0], Some(48.0), "md:p-12 applies at desktop width");
        let description = EmptyDescription::new("x").style(&theme);
        assert_eq!(description.text_style().line_height, 14.0 * 1.625);
        let _ = Empty::new()
            .child(EmptyHeader::new().child(EmptyMedia::new().variant(MediaVariant::Icon).icon(&INBOX).build(&theme)).build(&theme))
            .build(&theme);
    }
}
