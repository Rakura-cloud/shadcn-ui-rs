//! shadcn/ui `Card`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/card.tsx`.
//!
//! The class strings are the TSX file's. The web header is a CSS grid; Rune has no grid container,
//! so [`CardHeader`] stacks its children in a column and parks [`CardAction`]s at the top right,
//! which is where the grid's `1fr auto` columns put them.

use rune::{El, col, row, text};

use crate::theme::Theme;
use crate::tw::{Flow, Style, merge_classes};

/// `Card`'s class string.
pub const CARD_CLASSES: &str = "flex flex-col gap-6 rounded-xl border bg-card py-6 text-card-foreground shadow-sm";
/// `CardHeader`'s class string.
pub const CARD_HEADER_CLASSES: &str = "@container/card-header grid auto-rows-min grid-rows-[auto_auto] items-start gap-2 px-6 has-data-[slot=card-action]:grid-cols-[1fr_auto] [.border-b]:pb-6";
/// `CardTitle`'s class string.
pub const CARD_TITLE_CLASSES: &str = "leading-none font-semibold";
/// `CardDescription`'s class string.
pub const CARD_DESCRIPTION_CLASSES: &str = "text-sm text-muted-foreground";
/// `CardAction`'s class string.
pub const CARD_ACTION_CLASSES: &str = "col-start-2 row-span-2 row-start-1 self-start justify-self-end";
/// `CardContent`'s class string.
pub const CARD_CONTENT_CLASSES: &str = "px-6";
/// `CardFooter`'s class string.
pub const CARD_FOOTER_CLASSES: &str = "flex items-center px-6 [.border-t]:pt-6";

/// A shadcn Card: a column with 24 pt gaps, 14 pt corners, a border and a small shadow.
pub struct Card {
    class: String,
    children: Vec<El>,
}

impl Card {
    pub fn new() -> Card {
        Card { class: String::new(), children: Vec::new() }
    }

    /// Consumer classes, applied after the base so they win conflicts.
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn classes(&self) -> String {
        merge_classes([CARD_CLASSES, &self.class])
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&self.classes(), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let mut el = if style.flow == Flow::Column { col() } else { row() };
        el = style.apply(el, theme);
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

/// The card's header. Children stack on the left; [`CardHeader::action`]s sit at the top right.
pub struct CardHeader {
    class: String,
    children: Vec<El>,
    actions: Vec<El>,
}

impl CardHeader {
    pub fn new() -> CardHeader {
        CardHeader { class: String::new(), children: Vec::new(), actions: Vec::new() }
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

    /// A title or description for the left column.
    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    /// The action (`CardAction`, a badge, a button) placed at the top right.
    pub fn action(mut self, action: El) -> Self {
        self.actions.push(action);
        self
    }

    pub fn classes(&self) -> String {
        merge_classes([CARD_HEADER_CLASSES, &self.class])
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&self.classes(), theme);
        let gap = style.gap.unwrap_or(8.0);
        let mut left = col().gap(gap).items_start();
        for child in self.children {
            left = left.child(child);
        }
        if self.actions.is_empty() {
            return style.apply(left, theme);
        }
        let mut right = col().gap(gap).items_start();
        for action in self.actions {
            right = right.child(action);
        }
        let mut el = row().items_start().gap(gap).justify_between().child(left.grow(1.0)).child(right);
        el = style.apply(el, theme);
        el
    }
}

impl Default for CardHeader {
    fn default() -> Self {
        Self::new()
    }
}

/// The card's title: one line, semibold, line height equal to the font size.
pub struct CardTitle {
    label: String,
    class: String,
}

impl CardTitle {
    pub fn new(label: impl Into<String>) -> CardTitle {
        CardTitle { label: label.into(), class: String::new() }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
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

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([CARD_TITLE_CLASSES, &self.class]), theme);
        let mut el =
            text(self.label).key("title").font(style.text_style()).color(style.resolved_text_color(theme)).single_line();
        el = style.apply(el, theme);
        el
    }
}

/// The card's description: 14 pt muted text, wrapping.
pub struct CardDescription {
    label: Option<String>,
    class: String,
    children: Vec<El>,
}

impl CardDescription {
    pub fn new(label: impl Into<String>) -> CardDescription {
        CardDescription { label: Some(label.into()), class: String::new(), children: Vec::new() }
    }

    /// A description with no text of its own, only children.
    pub fn empty() -> CardDescription {
        CardDescription { label: None, class: String::new(), children: Vec::new() }
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([CARD_DESCRIPTION_CLASSES, &self.class]), theme);
        let color = style.resolved_text_color(theme);
        let mut el = col().gap(4.0).items_start();
        if let Some(label) = self.label {
            el = el.child(text(label).key("description").font(style.text_style()).color(color).wrap());
        }
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

/// A grid-placed action; the header parks it at the top right.
pub struct CardAction {
    class: String,
    children: Vec<El>,
}

impl CardAction {
    pub fn new() -> CardAction {
        CardAction { class: String::new(), children: Vec::new() }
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([CARD_ACTION_CLASSES, &self.class]), theme);
        let mut el = col().self_start();
        for child in self.children {
            el = el.child(child);
        }
        style.apply(el, theme)
    }
}

impl Default for CardAction {
    fn default() -> Self {
        Self::new()
    }
}

/// The card's content: 24 pt horizontal padding.
pub struct CardContent {
    class: String,
    children: Vec<El>,
}

impl CardContent {
    pub fn new() -> CardContent {
        CardContent { class: String::new(), children: Vec::new() }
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([CARD_CONTENT_CLASSES, &self.class]), theme);
        let mut el = col();
        for child in self.children {
            el = el.child(child);
        }
        style.apply(el, theme)
    }
}

impl Default for CardContent {
    fn default() -> Self {
        Self::new()
    }
}

/// The card's footer: a centered row with 24 pt horizontal padding.
pub struct CardFooter {
    class: String,
    children: Vec<El>,
}

impl CardFooter {
    pub fn new() -> CardFooter {
        CardFooter { class: String::new(), children: Vec::new() }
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

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = El>) -> Self {
        self.children.extend(children);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([CARD_FOOTER_CLASSES, &self.class]), theme);
        let mut el = if style.flow == Flow::Column { col() } else { row() };
        el = style.apply(el, theme);
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

impl Default for CardFooter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::badge::Badge;

    fn light() -> Theme {
        Theme::light()
    }

    #[test]
    fn card_metrics_match_shadcn() {
        let theme = light();
        let s = Card::new().resolved_style(&theme);
        assert_eq!(s.flow, crate::tw::Flow::Column);
        assert_eq!(s.gap, Some(24.0));
        assert_eq!(s.radius, Some(14.0));
        assert_eq!(s.border_width, Some(1.0));
        assert_eq!(s.background, Some(theme.colors.card));
        assert_eq!(s.text_color, Some(theme.colors.card_foreground));
        assert_eq!(s.padding[0], Some(24.0));
        assert_eq!(s.shadow, Some(crate::tw::ShadowKind::Sm));
    }

    #[test]
    fn header_padding_and_gap() {
        let s = Style::parse(&merge_classes([CARD_HEADER_CLASSES, ""]), &light());
        assert_eq!(s.padding[1], Some(24.0));
        assert_eq!(s.gap, Some(8.0));
        assert_eq!(s.items, Some(crate::tw::Items::Start));
    }

    #[test]
    fn title_is_semibold_with_unit_line_height() {
        let theme = light();
        let style = Style::parse(&merge_classes([CARD_TITLE_CLASSES, ""]), &theme);
        let t = style.text_style();
        assert_eq!((t.size, t.weight, t.line_height), (16.0, 600.0, 16.0));
        let _ = CardTitle::new("Title").build(&theme);
    }

    #[test]
    fn description_is_muted() {
        let theme = light();
        let style = Style::parse(&merge_classes([CARD_DESCRIPTION_CLASSES, ""]), &theme);
        assert_eq!(style.font_size, Some(14.0));
        assert_eq!(style.text_color, Some(theme.colors.muted_foreground));
        let _ = CardDescription::new("Description").build(&theme);
    }

    #[test]
    fn content_and_footer_padding() {
        let content = Style::parse(&merge_classes([CARD_CONTENT_CLASSES, ""]), &light());
        assert_eq!(content.padding[1], Some(24.0));
        let footer = Style::parse(&merge_classes([CARD_FOOTER_CLASSES, ""]), &light());
        assert_eq!(footer.padding[1], Some(24.0));
        assert_eq!(footer.items, Some(crate::tw::Items::Center));
    }

    #[test]
    fn every_part_builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let card = Card::new()
                .child(
                    CardHeader::new()
                        .child(CardTitle::new("Title").build(&theme))
                        .child(CardDescription::new("Description").build(&theme))
                        .action(CardAction::new().child(Badge::new("Beta").build(&theme)).build(&theme))
                        .build(&theme),
                )
                .child(CardContent::new().child(text("Body").color(theme.colors.card_foreground)).build(&theme))
                .child(CardFooter::new().child(text("Footer").color(theme.colors.card_foreground)).build(&theme))
                .build(&theme);
            let _ = card;
        }
    }
}
