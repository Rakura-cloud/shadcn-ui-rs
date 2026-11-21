//! shadcn/ui `Item`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/item.tsx`.
//!
//! The TSX's `group-has-[[data-slot=item-description]]/item:` classes top-align the media when the
//! item has a description; Rune can't see a sibling, so call [`ItemMedia::top`] in that case.
//! `[a]:hover:bg-accent/50` is [`Item::on_press`]: an item with a handler is the link item, with the hover fill on
//! `duration-100`.

use rune::{Cursor, Curve, Easing, El, Icon, icon, row};

use super::part::part;
use super::separator::Separator;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

part!(box ItemGroup, "group/item-group flex flex-col");
part!(box ItemContent, "flex flex-1 flex-col gap-1");
part!(
    /// `flex w-fit items-center gap-2 text-sm leading-snug font-medium`.
    text ItemTitle,
    "flex w-fit items-center gap-2 text-sm leading-snug font-medium"
);
part!(
    text ItemDescription,
    "text-sm leading-normal font-normal text-balance text-muted-foreground"
);
part!(box ItemActions, "flex items-center gap-2");
part!(box ItemHeader, "flex basis-full items-center justify-between gap-2");
part!(box ItemFooter, "flex basis-full items-center justify-between gap-2");

/// `ItemSeparator`: a horizontal [`Separator`] with no margin.
pub fn item_separator(theme: &Theme) -> El {
    Separator::new().build(theme)
}

const ITEM_BASE: &str = "group/item flex flex-wrap items-center rounded-md border border-transparent text-sm transition-colors duration-100 outline-none focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Outline,
    Muted,
}

impl Variant {
    pub const ALL: [Variant; 3] = [Variant::Default, Variant::Outline, Variant::Muted];

    pub const fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Outline => "outline",
            Variant::Muted => "muted",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "bg-transparent",
            Variant::Outline => "border-border",
            Variant::Muted => "bg-muted/50",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    #[default]
    Default,
    Sm,
}

impl Size {
    pub const ALL: [Size; 2] = [Size::Default, Size::Sm];

    pub const fn name(self) -> &'static str {
        match self {
            Size::Default => "default",
            Size::Sm => "sm",
        }
    }

    pub const fn classes(self) -> &'static str {
        match self {
            Size::Default => "gap-4 p-4",
            Size::Sm => "gap-2.5 px-4 py-3",
        }
    }
}

pub struct Item {
    variant: Variant,
    size: Size,
    class: String,
    children: Vec<El>,
    press: Option<Box<dyn FnOnce(El) -> El>>,
}

impl Item {
    pub fn new() -> Item {
        Item { variant: Variant::Default, size: Size::Default, class: String::new(), children: Vec::new(), press: None }
    }

    /// The link item (`<Item asChild><a>`): pressable, with `[a]:hover:bg-accent/50`.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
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

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&merge_classes([ITEM_BASE, self.variant.classes(), self.size.classes(), &self.class]), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let mut el = style.apply(row(), theme);
        if let (Some(width), Some(color)) = (style.focus.ring_width, style.focus.ring_color) {
            el = el.focus_ring(width, 0.0, color);
        }
        if let Some(press) = self.press {
            // `transition-colors duration-100`: 100 ms on Tailwind's curve.
            let hover = theme.colors.accent.alpha(0.5);
            el = press(el.role("link").focusable(true).cursor(Cursor::Pointer).hover(hover))
                .hover_motion(Curve::Tween { duration: 0.1, easing: Easing::cubic(0.4, 0.0, 0.2, 1.0) }, Curve::Tween { duration: 0.1, easing: Easing::cubic(0.4, 0.0, 0.2, 1.0) });
        }
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

impl Default for Item {
    fn default() -> Self {
        Self::new()
    }
}

const MEDIA_BASE: &str = "flex shrink-0 items-center justify-center gap-2 [&_svg]:pointer-events-none";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MediaVariant {
    #[default]
    Default,
    Icon,
    Image,
}

impl MediaVariant {
    pub const ALL: [MediaVariant; 3] = [MediaVariant::Default, MediaVariant::Icon, MediaVariant::Image];

    pub const fn classes(self) -> &'static str {
        match self {
            MediaVariant::Default => "bg-transparent",
            MediaVariant::Icon => "size-8 rounded-sm border bg-muted [&_svg:not([class*='size-'])]:size-4",
            MediaVariant::Image => "size-10 overflow-hidden rounded-sm",
        }
    }
}

pub struct ItemMedia {
    variant: MediaVariant,
    class: String,
    icon: Option<&'static Icon>,
    top: bool,
    children: Vec<El>,
}

impl ItemMedia {
    pub fn new() -> ItemMedia {
        ItemMedia { variant: MediaVariant::Default, class: String::new(), icon: None, top: false, children: Vec::new() }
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

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `self-start translate-y-0.5`: what the TSX applies when the item has a description.
    pub fn top(mut self, top: bool) -> Self {
        self.top = top;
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
        let mut el = style.apply(row(), theme);
        if self.top {
            el = el.self_start().mt(2.0);
        }
        if let Some(glyph) = self.icon {
            el = el.child(icon(glyph, style.icon_size.unwrap_or(16.0)).a11y_hidden().color(style.resolved_text_color(theme)));
        }
        for child in self.children {
            el = el.child(child);
        }
        el
    }
}

impl Default for ItemMedia {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::Length;

    #[test]
    fn variants_and_sizes() {
        let theme = Theme::light();
        let outline = Item::new().variant(Variant::Outline).resolved_style(&theme);
        assert_eq!(outline.border_color, Some(theme.colors.border));
        assert_eq!(outline.padding[0], Some(16.0));
        let sm = Item::new().size(Size::Sm).resolved_style(&theme);
        assert_eq!((sm.padding[0], sm.padding[1], sm.gap), (Some(12.0), Some(16.0), Some(10.0)));
        let media = ItemMedia::new().variant(MediaVariant::Icon).resolved_style(&theme);
        assert_eq!(media.width, Some(Length::Px(32.0)));
        assert_eq!(media.icon_size, Some(16.0));
        assert_eq!(ItemTitle::new("t").style(&theme).text_style().line_height, 14.0 * 1.375);
    }
}
