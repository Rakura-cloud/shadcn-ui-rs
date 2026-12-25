//! Tailwind-class strings for Rune elements — a deliberately small subset of Tailwind v4 that
//! covers shadcn/ui's components.
//!
//! Classes are parsed left to right, so the last class in a conflicting group wins. Components
//! concatenate their class strings in the order shadcn writes them (base, variant, size,
//! consumer), which is what `cn()` + tailwind-merge does on the web:
//!
//! ```ignore
//! let classes = merge_classes([BASE, variant.classes(), size.classes(), extra]);
//! let style = Style::parse(&classes, &theme);
//! let button = style.apply(row(), &theme);
//! ```
//!
//! Apply the result to a container with [`Style::apply`], and style its text children with
//! [`Style::text_style`] and [`Style::resolved_text_color`]. Rune has no runtime flex-direction
//! switch, so a component picks `row()` or `col()` from [`Style::flow`] before applying the rest.

pub(crate) mod apply;
mod merge;
mod parser;

pub use merge::merge_classes;

use rune::{Color, TextStyle};

use crate::theme::Theme;

/// Rune's equivalent of `display`. Layout is always flexbox; `block` and `grid` are approximated
/// as a column, `hidden` as zero opacity that keeps its layout.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Display {
    #[default]
    Flex,
    InlineFlex,
    Block,
    InlineBlock,
    Grid,
    Inline,
    Hidden,
}

/// `flex-row` / `flex-col`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Flow {
    #[default]
    Row,
    Column,
}

/// `items-*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Items {
    Start,
    End,
    Center,
    Stretch,
}

/// `justify-*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Justify {
    Start,
    End,
    Center,
    Between,
    Around,
    Evenly,
}

/// A width or height. Percentages are fractions (`w-1/2` is `Fraction(0.5)`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Length {
    Px(f32),
    Full,
    Fraction(f32),
}

/// `shadow-xs`, `shadow-sm` (also bare `shadow`), `shadow-md`, `shadow-lg`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShadowKind {
    Xs,
    Sm,
    Md,
    Lg,
}

impl ShadowKind {
    /// The CSS box-shadow layers as Rune shadows. `blur` is Tailwind's blur radius, `spread`
    /// its spread radius.
    pub fn shadows(self) -> Vec<rune::Shadow> {
        let black = Color::BLACK;
        let layer =
            |y: f32, blur: f32, spread: f32, alpha: f32| rune::Shadow { x: 0.0, y, blur, spread, color: black.alpha(alpha), inset: false };
        match self {
            ShadowKind::Xs => vec![layer(1.0, 2.0, 0.0, 0.05)],
            ShadowKind::Sm => vec![layer(1.0, 3.0, 0.0, 0.10), layer(1.0, 2.0, -1.0, 0.10)],
            ShadowKind::Md => vec![layer(4.0, 6.0, -1.0, 0.10), layer(2.0, 4.0, -2.0, 0.10)],
            ShadowKind::Lg => vec![layer(10.0, 15.0, -3.0, 0.10), layer(4.0, 6.0, -4.0, 0.10)],
        }
    }
}

/// What `hover:` classes paint.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Hover {
    pub background: Option<Color>,
    pub foreground: Option<Color>,
    /// Parsed but not painted by [`Style::apply`]: Rune's text decoration cannot change on
    /// hover without a state commit.
    pub underline: bool,
}

/// What `focus-visible:` classes paint.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Focus {
    pub ring_width: Option<f32>,
    pub ring_color: Option<Color>,
}

/// The concrete result of parsing a class string for one theme. Every field is the last class
/// that wrote it, which is the merge rule.
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub display: Display,
    pub flow: Flow,
    pub gap: Option<f32>,
    pub items: Option<Items>,
    pub justify: Option<Justify>,

    pub width: Option<Length>,
    pub height: Option<Length>,
    pub min_width: Option<Length>,
    pub max_width: Option<Length>,
    pub min_height: Option<Length>,
    pub max_height: Option<Length>,

    /// Top, right, bottom, left.
    pub padding: [Option<f32>; 4],
    /// Top, right, bottom, left.
    pub margin: [Option<f32>; 4],

    pub radius: Option<f32>,
    pub border_width: Option<f32>,
    pub border_color: Option<Color>,
    pub background: Option<Color>,

    pub text_color: Option<Color>,
    pub font_size: Option<f32>,
    pub font_weight: Option<f32>,
    pub font_mono: bool,
    pub line_height: Option<f32>,
    /// `tracking-tight` (-0.025) … `tracking-widest` (0.1): tracking in em, resolved against the font size.
    pub tracking: Option<f32>,
    /// `leading-none` / `leading-snug` / `text-sm/relaxed`: line height as a multiple of the font size;
    /// it beats the `text-*` size's own line height whatever the order, as in Tailwind v4.
    pub leading: Option<f32>,
    /// `leading-7`: line height in points. Beats the size's own too; it and `leading` replace each other.
    pub leading_px: Option<f32>,
    pub italic: bool,
    /// `text-center` / `text-right`: Rune aligns on the text element, so text parts read this.
    pub text_align: Option<rune::Align>,
    /// `flex-1` / `grow`.
    pub grow: Option<f32>,
    /// `shrink`, which Rune leaves off where CSS has it on.
    pub shrink: bool,
    /// `aspect-square` (1) / `aspect-video` (16/9): width over height.
    pub aspect: Option<f32>,
    /// `flex-wrap`.
    pub wrap: bool,
    /// `border-dashed`.
    pub border_dashed: bool,

    pub shadow: Option<ShadowKind>,
    pub opacity: Option<f32>,
    pub disabled_opacity: Option<f32>,

    pub hover: Hover,
    pub focus: Focus,

    /// From `has-[>svg]:px-3`; the component applies it only when it actually has an icon.
    pub has_svg_padding: Option<f32>,
    /// From `[&_svg:not([class*='size-'])]:size-4`.
    pub icon_size: Option<f32>,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            display: Display::Flex,
            flow: Flow::Row,
            gap: None,
            items: None,
            justify: None,
            width: None,
            height: None,
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            padding: [None; 4],
            margin: [None; 4],
            radius: None,
            border_width: None,
            border_color: None,
            background: None,
            text_color: None,
            font_size: None,
            font_weight: None,
            font_mono: false,
            line_height: None,
            tracking: None,
            leading: None,
            leading_px: None,
            italic: false,
            text_align: None,
            grow: None,
            shrink: false,
            aspect: None,
            wrap: false,
            border_dashed: false,
            shadow: None,
            opacity: None,
            disabled_opacity: None,
            hover: Hover::default(),
            focus: Focus::default(),
            has_svg_padding: None,
            icon_size: None,
        }
    }
}

impl Style {
    /// Parse space-separated Tailwind classes for `theme`. Unsupported classes are ignored and
    /// reported on stderr in debug builds; parsing never panics.
    pub fn parse(classes: &str, theme: &Theme) -> Style {
        let mut style = Style::default();
        for class in classes.split_whitespace() {
            parser::apply_class(&mut style, class, theme);
        }
        style
    }

    /// Font size, weight and line height for text children. Defaults to the CSS default
    /// (16/24, weight 400, Tailwind preflight's line-height 1.5).
    pub fn text_style(&self) -> TextStyle {
        let size = self.font_size.unwrap_or(16.0);
        let line_height = self.leading_px.or(self.leading.map(|multiple| size * multiple)).or(self.line_height).unwrap_or(size * 1.5);
        let mut style = TextStyle::new(size, self.font_weight.unwrap_or(400.0)).lh(line_height);
        if self.font_mono {
            style = style.mono();
        }
        if self.italic {
            style = style.italic();
        }
        match self.tracking {
            Some(em) => style.tracking(em * size),
            None => style,
        }
    }

    /// The class's text colour, or the theme's foreground.
    pub fn resolved_text_color(&self, theme: &Theme) -> Color {
        self.text_color.unwrap_or(theme.colors.foreground)
    }

    /// A hover background that replaces the element's fill as CSS `:hover { background: … }`
    /// does, assuming the element sits on `backdrop` (the page's `background` by default).
    /// Rune's hover is an overlay over the fill, so the target is composited first.
    pub fn hover_background_over(&self, backdrop: Color) -> Option<Color> {
        self.hover.background.map(|top| apply::over(top, backdrop))
    }
}

/// Resolves shadcn's `data-[state=…]:` variants for the state a component is drawing, before
/// [`Style::parse`] (which drops any it is handed). A class keyed to `state` loses the prefix and
/// moves to the end, since an attribute selector beats a plain class in CSS; a class keyed to any
/// other state is dropped. Run it on the merged string, so the consumer's own
/// `data-[state=…]:` classes resolve too.
///
/// ```ignore
/// assert_eq!(with_state("bg-input data-[state=checked]:bg-primary", "checked"), "bg-input bg-primary");
/// ```
pub fn with_state(classes: &str, state: &str) -> String {
    let key = format!("data-[state={state}]");
    let (mut plain, mut keyed) = (Vec::new(), Vec::new());
    for class in classes.split_whitespace() {
        let parts = parser::split_variants(class);
        let variants = &parts[..parts.len() - 1];
        match variants.iter().position(|v| v.starts_with("data-[state=")) {
            None => plain.push(class.to_string()),
            Some(i) if variants[i] == key => {
                let rest: Vec<&str> = parts.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| *p).collect();
                keyed.push(rest.join(":"));
            }
            Some(_) => {}
        }
    }
    plain.extend(keyed);
    plain.join(" ")
}

/// Resolves shadcn's `aria-invalid:` variants for a field's `invalid` flag, before
/// [`Style::parse`] (which drops any it is handed). When invalid, the prefix goes and the class
/// moves to the end, as with [`with_state`]; the ring colour becomes a `focus-visible:` one, since a
/// ring only shows while focused (`aria-invalid:ring-destructive/20` only recolours the focus ring).
/// The element should also say so to screen readers: `el.invalid(invalid)`.
pub fn with_invalid(classes: &str, invalid: bool) -> String {
    let (mut plain, mut keyed) = (Vec::new(), Vec::new());
    for class in classes.split_whitespace() {
        let parts = parser::split_variants(class);
        let Some(i) = parts[..parts.len() - 1].iter().position(|v| *v == "aria-invalid") else {
            plain.push(class.to_string());
            continue;
        };
        if invalid {
            let mut rest: Vec<&str> = parts.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, p)| *p).collect();
            if rest.last().is_some_and(|u| u.starts_with("ring-")) {
                rest.insert(rest.len() - 1, "focus-visible");
            }
            keyed.push(rest.join(":"));
        }
    }
    plain.extend(keyed);
    plain.join(" ")
}

/// `text-xs` … `text-4xl`: one list (the parser's), so the merger and the parser can't disagree.
pub(crate) fn is_text_size(name: &str) -> bool {
    parser::text_size(name).is_some()
}

#[cfg(test)]
mod tests;
