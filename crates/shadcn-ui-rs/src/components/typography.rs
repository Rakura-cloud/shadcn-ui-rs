//! shadcn/ui's typography styles, ported from `ref/ui/apps/v4/registry/new-york-v4/examples/typography-*.tsx`.
//!
//! In shadcn these are examples to copy, not a component. Here [`Typography`] has one constructor per style, and
//! [`TypographyList`] and [`TypographyTable`] draw what holds more than one text. Everything wraps at its parent's width.
//! Margins between blocks (`mt-6`) are left to the parent's `gap`.
//! Gaps: Geist is bundled up to Bold, so `font-extrabold` draws as Bold, and its italic is slanted; its mono is Regular
//! only, so code is not semibold; no `text-balance`; a table's columns are equally wide.

use std::rc::Rc;

use rune::{El, Link, Span, col, el, rich, row, text};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const H1_CLASSES: &str = "scroll-m-20 text-4xl font-extrabold tracking-tight";
pub const H2_CLASSES: &str = "scroll-m-20 pb-2 text-3xl font-semibold tracking-tight";
pub const H3_CLASSES: &str = "scroll-m-20 text-2xl font-semibold tracking-tight";
pub const H4_CLASSES: &str = "scroll-m-20 text-xl font-semibold tracking-tight";
pub const P_CLASSES: &str = "leading-7";
pub const BLOCKQUOTE_CLASSES: &str = "pl-6 italic";
pub const INLINE_CODE_CLASSES: &str = "rounded bg-muted px-[0.3rem] py-[0.2rem] font-mono text-sm font-semibold";
pub const LEAD_CLASSES: &str = "text-xl text-muted-foreground";
pub const LARGE_CLASSES: &str = "text-lg font-semibold";
pub const SMALL_CLASSES: &str = "text-sm leading-none font-medium";
pub const MUTED_CLASSES: &str = "text-sm text-muted-foreground";
/// The table's cells; a header cell adds `font-bold`.
pub const TABLE_CELL_CLASSES: &str = "px-4 py-2 text-left";

/// `list-disc`'s marker, and where the browser puts it in the list's `ml-6`.
const DISC: f32 = 5.0;
const INDENT: f32 = 24.0;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Text,
    Heading(u32),
    Blockquote,
    InlineCode,
}

type OnLink = Rc<dyn Fn(El) -> El>;

/// A text in one of the styles: `Typography::h1("Title").build(theme)`.
pub struct Typography {
    kind: Kind,
    text: String,
    classes: &'static str,
    class: String,
    code: Vec<String>,
    links: Vec<String>,
    on_link: Option<OnLink>,
}

impl Typography {
    fn new(kind: Kind, classes: &'static str, text: impl Into<String>) -> Typography {
        Typography { kind, text: text.into(), classes, class: String::new(), code: Vec::new(), links: Vec::new(), on_link: None }
    }

    /// The page's title, a level 1 heading.
    pub fn h1(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Heading(1), H1_CLASSES, text)
    }

    /// A section's title over a line across the page.
    pub fn h2(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Heading(2), H2_CLASSES, text)
    }

    /// A level 3 heading.
    pub fn h3(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Heading(3), H3_CLASSES, text)
    }

    /// A level 4 heading.
    pub fn h4(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Heading(4), H4_CLASSES, text)
    }

    /// A paragraph.
    pub fn p(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Text, P_CLASSES, text)
    }

    /// A quote, slanted beside a line.
    pub fn blockquote(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Blockquote, BLOCKQUOTE_CLASSES, text)
    }

    /// Code on its own. Inside a paragraph, use [`Typography::code`].
    pub fn inline_code(text: impl Into<String>) -> Typography {
        Typography::new(Kind::InlineCode, INLINE_CODE_CLASSES, text)
    }

    /// The large grey text that opens a page.
    pub fn lead(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Text, LEAD_CLASSES, text)
    }

    /// Larger, heavier text.
    pub fn large(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Text, LARGE_CLASSES, text)
    }

    /// Small text, such as a label.
    pub fn small(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Text, SMALL_CLASSES, text)
    }

    /// Small grey text, such as a hint.
    pub fn muted(text: impl Into<String>) -> Typography {
        Typography::new(Kind::Text, MUTED_CLASSES, text)
    }

    /// Extra classes, applied after the style's own so they win conflicts.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Draws `part`, where it first occurs in the text, as inline code.
    pub fn code(mut self, part: impl Into<String>) -> Self {
        self.code.push(part.into());
        self
    }

    /// Makes `part`, where it first occurs in the text, a link: a press calls [`Typography::on_link`] with it.
    pub fn link(mut self, part: impl Into<String>) -> Self {
        self.links.push(part.into());
        self
    }

    /// Called with the text of the pressed link.
    pub fn on_link<S: 'static>(mut self, f: impl Fn(&mut S, &str) + 'static) -> Self {
        let f = Rc::new(f);
        self.on_link = Some(Rc::new(move |el| {
            let f = f.clone();
            el.on_link(move |s: &mut S, link, _| f(s, link))
        }));
        self
    }

    pub fn style(&self, theme: &Theme) -> Style {
        Style::parse(&merge_classes([self.classes, &self.class]), theme)
    }

    fn leaf(&self, style: &Style, theme: &Theme) -> El {
        let c = &theme.colors;
        let find = |part: &str| self.text.find(part).filter(|_| !part.is_empty()).map(|at| at..at + part.len());
        let mut spans = Vec::new();
        for at in self.code.iter().filter_map(|part| find(part)) {
            // `rounded bg-muted px-[0.3rem] font-mono text-sm font-semibold`. Rune paints the padding over the spaces beside
            // it instead of making room, so it is less than the CSS's 4.8.
            spans.push(Span::new(at.start, at.end).mono().bold().size(14.0).bg(c.muted, 3.0));
        }
        let links: Vec<_> = self.links.iter().filter_map(|part| Some((part, find(part)?))).collect();
        for (_, at) in &links {
            // `font-medium text-primary underline`
            spans.push(Span { color: Some(c.primary), ..Span::new(at.start, at.end).weight(500.0).underline(c.primary) });
        }
        // Rune wants them in order.
        spans.sort_by_key(|span| span.start);
        let mut leaf = rich(self.text.clone(), spans).font(style.text_style()).color(style.resolved_text_color(theme));
        if let Some(align) = style.text_align {
            leaf = leaf.align(align);
        }
        if let Some(on_link) = &self.on_link {
            leaf = links.into_iter().fold(on_link(leaf), |leaf, (part, at)| leaf.link(Link::new(at, part.clone())));
        }
        leaf
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.style(theme);
        let leaf = self.leaf(&style, theme);
        let border = theme.colors.border;
        let block = style.apply(col().w_full(), theme);
        match self.kind {
            Kind::Text => block.child(leaf.w_full()),
            Kind::Heading(level) => {
                let heading = block.child(leaf.w_full().role("heading").level(level));
                // `border-b`
                if level == 2 { heading.border_sides([0.0, 0.0, 1.0, 0.0], border).border_layout() } else { heading }
            }
            // `border-l-2`
            Kind::Blockquote => block.border_sides([0.0, 0.0, 0.0, 2.0], border).border_layout().child(leaf.w_full()),
            Kind::InlineCode => style.apply(row(), theme).self_start().shrink().child(leaf.wrap_anywhere().shrink()),
        }
    }
}

/// `ul.list-disc`: `TypographyList::new(["one", "two"])`.
pub struct TypographyList {
    items: Vec<String>,
    class: String,
}

impl TypographyList {
    pub fn new<T: Into<String>>(items: impl IntoIterator<Item = T>) -> TypographyList {
        TypographyList { items: items.into_iter().map(Into::into).collect(), class: String::new() }
    }

    /// Classes for the items' text.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&self.class, theme);
        let (font, color) = (style.text_style(), style.resolved_text_color(theme));
        // `[&>li]:mt-2`
        style.apply(col().w_full(), theme).gap(8.0).role("list").children(self.items.into_iter().map(|item| {
            // The disc sits on the middle of the first line, however many there are.
            let disc = el().w(DISC).h(DISC).radius(DISC / 2.0).fill(color).a11y_hidden();
            let marker = row().w(INDENT).h(font.line_height).items_center().justify_end().pr(9.0).child(disc);
            row().w_full().items_start().role("listitem").child(marker).child(text(item).font(font).color(color).wrap().grow(1.0).shrink())
        }))
    }
}

/// A plain table with a line around every cell: a header, then [`TypographyTable::row`]s. For data to work with, see
/// `Table`.
pub struct TypographyTable {
    rows: Vec<Vec<String>>,
}

impl TypographyTable {
    pub fn new<T: Into<String>>(header: impl IntoIterator<Item = T>) -> TypographyTable {
        TypographyTable { rows: vec![header.into_iter().map(Into::into).collect()] }
    }

    pub fn row<T: Into<String>>(mut self, cells: impl IntoIterator<Item = T>) -> Self {
        self.rows.push(cells.into_iter().map(Into::into).collect());
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let border = theme.colors.border;
        // `border-collapse`: each line once. The frame draws the top and the left ones, each cell its right and bottom.
        let columns = self.rows.iter().map(Vec::len).max().unwrap_or(0);
        let frame = col().w_full().border_sides([1.0, 0.0, 0.0, 1.0], border).border_layout();
        frame.children(self.rows.into_iter().enumerate().map(|(i, mut cells)| {
            cells.resize(columns, String::new());
            let class = if i == 0 { merge_classes([TABLE_CELL_CLASSES, "font-bold"]) } else { TABLE_CELL_CLASSES.to_string() };
            let style = Style::parse(&class, theme);
            let cell = |label: String| {
                let label = text(label).font(style.text_style()).color(style.resolved_text_color(theme)).wrap().w_full();
                style
                    .apply(col(), theme)
                    .justify_center()
                    .grow(1.0)
                    .min_w(0.0)
                    .border_sides([0.0, 1.0, 1.0, 0.0], border)
                    .border_layout()
                    .child(label)
            };
            let line = row().w_full().items_stretch().children(cells.into_iter().map(cell));
            // `even:bg-muted`, counted from the first row under the header.
            if i > 0 && i % 2 == 0 { line.fill(theme.colors.muted) } else { line }
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_match_shadcn_metrics() {
        let theme = Theme::light();
        let metrics = |t: Typography| {
            let font = t.style(&theme).text_style();
            (font.size, font.line_height, font.weight)
        };
        assert_eq!(metrics(Typography::h1("x")), (36.0, 40.0, 800.0));
        assert_eq!(metrics(Typography::h2("x")), (30.0, 36.0, 600.0));
        assert_eq!(metrics(Typography::h3("x")), (24.0, 32.0, 600.0));
        assert_eq!(metrics(Typography::h4("x")), (20.0, 28.0, 600.0));
        assert_eq!(metrics(Typography::p("x")), (16.0, 28.0, 400.0));
        assert_eq!(metrics(Typography::lead("x")), (20.0, 28.0, 400.0));
        assert_eq!(metrics(Typography::large("x")), (18.0, 28.0, 600.0));
        assert_eq!(metrics(Typography::small("x")), (14.0, 14.0, 500.0));
        assert_eq!(metrics(Typography::muted("x")), (14.0, 20.0, 400.0));
        assert_eq!(metrics(Typography::p("x").class("leading-none text-xs")), (12.0, 12.0, 400.0));
        assert!(Typography::blockquote("x").style(&theme).text_style().italic);
        assert!((Typography::h1("x").style(&theme).text_style().tracking + 0.9).abs() < 1e-5);
    }

    /// Parts that are missing, empty, repeated or overlapping draw as plain text instead of breaking the paragraph.
    #[test]
    fn builds_with_odd_parts() {
        for theme in [Theme::light(), Theme::dark()] {
            let _ = Typography::p("Žltý kôň: a plan, a plan")
                .link("a plan")
                .link("kôň")
                .link("nowhere")
                .code("a plan")
                .code("")
                .on_link(|_: &mut (), _| {})
                .build(&theme);
            let _ = TypographyList::new(["one", "two"]).build(&theme);
            let _ = TypographyTable::new(["a", "b"]).row(["only one"]).row(Vec::<String>::new()).build(&theme);
            let _ = TypographyTable::new(Vec::<String>::new()).build(&theme);
        }
    }
}
