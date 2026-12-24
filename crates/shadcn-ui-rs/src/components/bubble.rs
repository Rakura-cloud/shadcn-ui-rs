//! shadcn/ui `Bubble`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/bubble.tsx`.
//!
//! The variant paints the content, not the bubble, so [`Bubble`] takes its [`BubbleContent`] and
//! [`BubbleReactions`] as values and hands the variant on. The built bubble is a row as wide as its
//! parent, which is what `max-w-[80%]` is measured against. Rune has no CSS inheritance: colour the
//! children you put in a [`BubbleContent::child`] yourself ([`Variant::text_color`]).

use rune::{Color, Cursor, El, Shadow, col, el, row, text};

use super::part::part;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

part!(
    /// Bubbles of one sender, close together.
    box BubbleGroup,
    "flex min-w-0 flex-col gap-2"
);

/// The TSX file's `BubbleContent` class string.
pub const CONTENT_CLASSES: &str = "w-fit max-w-full min-w-0 overflow-hidden rounded-xl border border-transparent px-3 py-2 text-sm leading-relaxed wrap-break-word group-data-[align=end]/bubble:self-end [button]:text-left [button,a]:transition-colors [button,a]:outline-none [button,a]:focus-visible:border-ring [button,a]:focus-visible:ring-3 [button,a]:focus-visible:ring-ring/50";
/// The TSX file's `bubbleReactionsVariants` base string without `ring-3 ring-card`, which `build` draws.
pub const REACTIONS_CLASSES: &str =
    "absolute z-10 flex w-fit shrink-0 items-center justify-center gap-1 rounded-full bg-muted px-1.5 py-0.5 text-sm has-[button]:p-0";
/// The height of the reactions: a `text-sm` line and `py-0.5`, or a `size="xs"` button in `p-0`.
const REACTIONS_HEIGHT: f32 = 24.0;

/// The side of the conversation a message is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    #[default]
    Start,
    End,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Secondary,
    Muted,
    Tinted,
    Outline,
    /// No box, and as wide as the row: an assistant's long answer.
    Ghost,
    Destructive,
}

impl Variant {
    pub const ALL: [Variant; 7] =
        [Variant::Default, Variant::Secondary, Variant::Muted, Variant::Tinted, Variant::Outline, Variant::Ghost, Variant::Destructive];

    pub const fn name(self) -> &'static str {
        match self {
            Variant::Default => "default",
            Variant::Secondary => "secondary",
            Variant::Muted => "muted",
            Variant::Tinted => "tinted",
            Variant::Outline => "outline",
            Variant::Ghost => "ghost",
            Variant::Destructive => "destructive",
        }
    }

    /// What the variant's `*:data-[slot=bubble-content]:` and `:is(button,a):hover` classes give the
    /// content. The colours CSS computes from a token are in [`Variant::computed`].
    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "bg-primary text-primary-foreground hover:bg-primary/80",
            Variant::Secondary => "bg-secondary text-secondary-foreground",
            Variant::Muted => "bg-muted",
            Variant::Tinted => "text-foreground",
            Variant::Outline => "border-border bg-background hover:bg-muted hover:text-foreground dark:hover:bg-input/30",
            Variant::Ghost => "rounded-none bg-transparent p-0 hover:bg-muted hover:text-foreground dark:hover:bg-muted/50",
            Variant::Destructive => {
                "bg-destructive/10 text-destructive dark:bg-destructive/20 hover:bg-destructive/20 dark:hover:bg-destructive/30"
            }
        }
    }

    /// The fill and hover fill that CSS computes from a token, where the variant has them.
    fn computed(self, theme: &Theme) -> (Option<Color>, Option<Color>) {
        let c = &theme.colors;
        // `color-mix(in oklch, var(--token), var(--foreground) 5%)`
        let toward_text = |token: Color| {
            let (from, to) = (token.to_oklab(), c.foreground.to_oklab());
            Some(Color::from_oklab(std::array::from_fn(|i| from[i] + (to[i] - from[i]) * 0.05)))
        };
        // `oklch(from var(--primary) l calc(c * chroma) h)`
        let tint = |l: f32, chroma: f32| {
            let [_, a, b, _] = c.primary.to_oklab();
            Some(Color::from_oklab([l, a * chroma, b * chroma, 1.0]))
        };
        match (self, theme.dark) {
            (Variant::Secondary, _) => (None, toward_text(c.secondary)),
            (Variant::Muted, _) => (None, toward_text(c.muted)),
            (Variant::Tinted, false) => (tint(0.93, 0.4), tint(0.88, 0.5)),
            (Variant::Tinted, true) => (tint(0.3, 0.4), tint(0.35, 0.5)),
            _ => (None, None),
        }
    }

    /// The colour of the variant's text, for children of your own.
    pub fn text_color(self, theme: &Theme) -> Color {
        Style::parse(self.classes(), theme).resolved_text_color(theme)
    }
}

pub struct Bubble {
    variant: Variant,
    align: Align,
    class: String,
    content: Option<BubbleContent>,
    reactions: Option<BubbleReactions>,
}

impl Bubble {
    pub fn new() -> Bubble {
        Bubble { variant: Variant::Default, align: Align::Start, class: String::new(), content: None, reactions: None }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub(super) fn is(&self, variant: Variant) -> bool {
        self.variant == variant
    }

    /// Consumer classes for the box around the content (`max-w-xs`).
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn content(mut self, content: BubbleContent) -> Self {
        self.content = Some(content);
        self
    }

    pub fn reactions(mut self, reactions: BubbleReactions) -> Self {
        self.reactions = Some(reactions);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let end = self.align == Align::End;
        // `group/bubble relative flex w-fit max-w-[80%] min-w-0 flex-col gap-1`
        let mut bubble = Style::parse(&merge_classes(["gap-1", &self.class]), theme).apply(col().shrink(), theme);
        if let Some(content) = self.content {
            bubble = bubble.child(content.build(self.variant, theme));
        }
        if let Some(reactions) = self.reactions {
            bubble = bubble.child(reactions.build(theme));
        }
        // `max-w-[80%]`: the bubble shrinks to what a fifth of the row leaves. `ghost` is `max-w-full`.
        let rest = (self.variant != Variant::Ghost).then(|| el().w_frac(0.2));
        // `data-[align=end]:self-end`
        if end { row().w_full().justify_end().children(rest).child(bubble) } else { row().w_full().child(bubble).children(rest) }
    }
}

impl Default for Bubble {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BubbleContent {
    label: Option<String>,
    class: String,
    children: Vec<El>,
    press: Option<Box<dyn FnOnce(El) -> El>>,
}

impl BubbleContent {
    pub fn new(label: impl Into<String>) -> BubbleContent {
        BubbleContent { label: Some(label.into()), ..Self::empty() }
    }

    /// No text of its own, only children.
    pub fn empty() -> BubbleContent {
        BubbleContent { label: None, class: String::new(), children: Vec::new(), press: None }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// `<BubbleContent asChild><button>`: the whole bubble is pressable.
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn resolved_style(&self, variant: Variant, theme: &Theme) -> Style {
        let mut style = Style::parse(&merge_classes([CONTENT_CLASSES, variant.classes(), &self.class]), theme);
        let (fill, hover) = variant.computed(theme);
        style.background = style.background.or(fill);
        style.hover.background = hover.or(style.hover.background);
        style
    }

    fn build(self, variant: Variant, theme: &Theme) -> El {
        let style = self.resolved_style(variant, theme);
        let color = style.resolved_text_color(theme);
        let mut el = style.apply(col().min_w(0.0), theme).clip_rounded(style.radius.unwrap_or(0.0));
        if let Some(press) = self.press {
            el = el.role("button").focusable(true).cursor(Cursor::Pointer).focus_ring(3.0, 0.0, theme.colors.ring.alpha(0.5));
            if let Some(label) = &self.label {
                el = el.label(label.clone());
            }
            if let Some(hover) = style.hover_background_over(theme.colors.background) {
                el = el.hover(hover).press(hover);
            }
            el = crate::motion::hover_transition(press(el));
        }
        if let Some(label) = self.label {
            el = el.child(text(label).font(style.text_style()).color(color).wrap_anywhere());
        }
        el.children(self.children)
    }
}

/// `side` of the bubble the reactions sit on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReactionsSide {
    Top,
    #[default]
    Bottom,
}

/// A pill that overlaps the bubble's edge: reactions, or a small button. It is as tall as a line of text, also
/// around an icon alone.
pub struct BubbleReactions {
    aria_label: String,
    side: ReactionsSide,
    align: Align,
    class: String,
    button: bool,
    children: Vec<El>,
}

impl BubbleReactions {
    /// `aria_label` says what the pill holds: "Reactions: thumbs up, and 2 more".
    pub fn new(aria_label: impl Into<String>) -> BubbleReactions {
        BubbleReactions {
            aria_label: aria_label.into(),
            side: ReactionsSide::Bottom,
            align: Align::End,
            class: String::new(),
            button: false,
            children: Vec::new(),
        }
    }

    pub fn side(mut self, side: ReactionsSide) -> Self {
        self.side = side;
        self
    }

    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    /// A `size="xs"` button (24 pt high); the pill gives up its padding for it (`has-[button]:p-0`).
    pub fn button(mut self, button: El) -> Self {
        self.button = true;
        self.children.push(button);
        self
    }

    fn build(self, theme: &Theme) -> El {
        let padding = if self.button { "p-0" } else { "" };
        let style = Style::parse(&merge_classes([REACTIONS_CLASSES, padding, &self.class]), theme);
        // `ring-3 ring-card`, which cuts the pill out of the bubble.
        let ring = Shadow { spread: 3.0, color: theme.colors.card, ..Shadow::default() };
        // `top-0 -translate-y-3/4` or `bottom-0 translate-y-3/4`, and `left-3` or `right-3`.
        let out = Some(-0.75 * REACTIONS_HEIGHT);
        let (top, bottom) = if self.side == ReactionsSide::Top { (out, None) } else { (None, out) };
        let (left, right) = if self.align == Align::Start { (Some(12.0), None) } else { (None, Some(12.0)) };
        let pill = style.apply(row(), theme).h(REACTIONS_HEIGHT).box_shadow(ring).pin(left, top, right, bottom);
        pill.role(if self.button { "group" } else { "img" }).label(self.aria_label).children(self.children)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_match_shadcn() {
        let theme = Theme::light();
        let s = BubbleContent::new("Hi").resolved_style(Variant::Default, &theme);
        assert_eq!((s.padding[0], s.padding[1], s.border_width), (Some(8.0), Some(12.0), Some(1.0)));
        assert_eq!(s.text_style().line_height, 14.0 * 1.625);
        assert_eq!((s.background, s.text_color), (Some(theme.colors.primary), Some(theme.colors.primary_foreground)));
        let ghost = BubbleContent::new("Hi").resolved_style(Variant::Ghost, &theme);
        assert_eq!((ghost.padding[0], ghost.padding[1], ghost.border_width), (Some(0.0), Some(0.0), Some(1.0)));
    }

    #[test]
    fn the_reactions_height_matches_the_classes() {
        let s = Style::parse(REACTIONS_CLASSES, &Theme::light());
        assert_eq!(s.text_style().line_height + s.padding[0].unwrap() + s.padding[2].unwrap(), REACTIONS_HEIGHT);
        let xs = super::super::Button::new("Yes").size(super::super::Size::Xs).resolved_style(&Theme::light());
        assert_eq!(xs.height, Some(crate::tw::Length::Px(REACTIONS_HEIGHT)));
    }

    #[test]
    fn a_consumer_fill_beats_the_computed_one() {
        let theme = Theme::light();
        let s = BubbleContent::new("Hi").class("bg-accent").resolved_style(Variant::Tinted, &theme);
        assert_eq!(s.background, Some(theme.colors.accent));
    }

    #[test]
    fn builds_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in Variant::ALL {
                for align in [Align::Start, Align::End] {
                    let _ = Bubble::new()
                        .variant(variant)
                        .align(align)
                        .content(BubbleContent::new("Hi").on_press(|_: &mut ()| {}))
                        .reactions(BubbleReactions::new("Reactions: check").side(ReactionsSide::Top).align(align).child(text("+2")))
                        .build(&theme);
                }
            }
        }
    }
}
