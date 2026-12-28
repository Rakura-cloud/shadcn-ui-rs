//! shadcn/ui `CodeBlock`, ported from `ref/ui/apps/v4/registry/bases/radix/ui/code-block.tsx` with the
//! `cn-code-block-*` rules of the `vega` style, the one that follows new-york (new-york-v4 itself has no CodeBlock).
//!
//! The header is there once [`CodeBlock::title`] or [`CodeBlock::header`] fills it, and holds the actions; without
//! one they float over the code. Colours for the syntax are the caller's ([`CodeBlockLine::spans`]), as they are on
//! the web. Whether the copy button says "Copied" is the caller's state too, which React resets after 2 s.
//! Gap: a `max-h-*` block whose lines don't wrap shows no scroll bar.

use rune::{El, Icon, ScrollFade, ScrollSpec, Shadow, Span, TextStyle, Tx, col, el, icon, row, text};

use super::button::{Button, Size as ButtonSize, Variant as ButtonVariant};
use crate::icons;
use crate::motion;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// `CodeBlock`'s class string with `cn-code-block`.
pub const ROOT_CLASSES: &str = "group/code-block relative flex w-full min-w-0 flex-col overflow-hidden rounded-lg text-sm";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Default,
    Destructive,
}

impl Variant {
    pub const ALL: [Variant; 2] = [Variant::Default, Variant::Destructive];

    pub const fn classes(self) -> &'static str {
        match self {
            Variant::Default => "border border-input text-foreground dark:bg-input/30",
            Variant::Destructive => "border border-destructive/30 text-destructive dark:border-destructive/40",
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

    /// `px-4`, `px-3`.
    const fn inset(self) -> f32 {
        match self {
            Size::Default => 16.0,
            Size::Sm => 12.0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineVariant {
    #[default]
    Default,
    /// "+" in the margin.
    Added,
    /// "−" in the margin.
    Removed,
    Highlighted,
}

impl LineVariant {
    pub const ALL: [LineVariant; 4] = [LineVariant::Default, LineVariant::Added, LineVariant::Removed, LineVariant::Highlighted];
}

/// One line of code.
pub struct CodeBlockLine {
    code: String,
    variant: LineVariant,
    spans: Vec<Span>,
}

impl CodeBlockLine {
    pub fn new(code: impl Into<String>) -> CodeBlockLine {
        CodeBlockLine { code: code.into(), variant: LineVariant::Default, spans: Vec::new() }
    }

    pub fn variant(mut self, variant: LineVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Colours for parts of the line, from a syntax highlighter.
    pub fn spans(mut self, spans: impl IntoIterator<Item = Span>) -> Self {
        self.spans.extend(spans);
        self
    }
}

/// The code, line by line.
pub struct CodeBlockContent {
    lines: Vec<CodeBlockLine>,
    wrap: bool,
    line_numbers: bool,
    start_line: usize,
    class: String,
}

impl CodeBlockContent {
    /// Every line of `code`, plain.
    pub fn new(code: impl AsRef<str>) -> CodeBlockContent {
        let code = code.as_ref();
        CodeBlockContent::lines(code.strip_suffix('\n').unwrap_or(code).split('\n').map(CodeBlockLine::new))
    }

    /// Lines with variants or colours of their own.
    pub fn lines(lines: impl IntoIterator<Item = CodeBlockLine>) -> CodeBlockContent {
        CodeBlockContent { lines: lines.into_iter().collect(), wrap: false, line_numbers: false, start_line: 1, class: String::new() }
    }

    /// Breaks long lines instead of scrolling them sideways.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    pub fn line_numbers(mut self, line_numbers: bool) -> Self {
        self.line_numbers = line_numbers;
        self
    }

    /// The number of the first line.
    pub fn start_line(mut self, start_line: usize) -> Self {
        self.start_line = start_line;
        self
    }

    /// Classes for the scrolling box, such as `max-h-80`.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    fn build(self, size: Size, font: TextStyle, padding: (f32, f32), color: rune::Color, theme: &Theme) -> El {
        let style = Style::parse(&self.class, theme);
        // `font-mono leading-relaxed`
        let font = font.mono().lh(font.size * 1.625);
        let inset = size.inset();
        let muted = theme.colors.muted_foreground;
        // `grid-cols-[auto_1fr]` with `before:min-w-6`: as wide as the last number, 0.6 em a digit.
        let last = self.start_line + self.lines.len().saturating_sub(1);
        let numbers = (last.to_string().len() as f32 * font.size * 0.6).ceil().max(24.0);
        let (wrap, numbered, start) = (self.wrap, self.line_numbers, self.start_line);
        let rows = self.lines.into_iter().enumerate().map(|(i, line)| {
            let empty = line.code.is_empty();
            // An empty line still has a line's height, and copies as an empty line.
            let mut code = if empty { text(" ").uncopied(0..1) } else { text(line.code).spans(line.spans) };
            code = code.font(font).color(color).selectable(true);
            code = if wrap { code.wrap_anywhere().shrink().grow(1.0) } else { code.single_line() };
            let mut row = row().items_start().gap(12.0).px(inset);
            if numbered {
                let number = text((start + i).to_string()).font(font).color(muted).single_line();
                row = row.child(rune::row().w(numbers).justify_end().child(number));
            }
            // `after:content-['+'] after:start-1`
            let mark = |mark: &str, color| text(mark).font(font).color(color).a11y_hidden().absolute(4.0, 0.0);
            match line.variant {
                LineVariant::Default => row.child(code),
                LineVariant::Highlighted => row.fill(theme.colors.muted).child(code),
                LineVariant::Added => row.fill(theme.colors.muted).child(code).child(mark("+", muted)),
                LineVariant::Removed => {
                    row.fill(theme.colors.destructive.alpha(0.1)).child(code).child(mark("−", theme.colors.destructive))
                }
            }
        });
        let code = col().pt(padding.0).pb(padding.1).selection_group(true).children(rows);
        let tall = style.max_height.is_some() || style.height.is_some();
        let mut view = style.apply(col().w_full().min_h(0.0), theme).key("content");
        view = match (wrap, tall) {
            (true, false) => view,
            (true, true) => view.scroll(ScrollSpec { stick_bottom: false }).scroll_fade(ScrollFade::feather(40.0)),
            (false, false) => view.scroll_x().scroll_fade(ScrollFade::feather(40.0)),
            (false, true) => view.scroll_xy().scroll_fade(ScrollFade::feather(40.0)),
        };
        view.child(if wrap { code.w_full() } else { code })
    }
}

/// `CodeBlockCopyButton`: puts `value` on the clipboard.
pub struct CodeBlockCopyButton {
    copied: bool,
    button: Button,
}

impl CodeBlockCopyButton {
    /// `on_copy` runs after `value` is on the clipboard, to remember that it is.
    pub fn new<S: 'static>(value: impl Into<String>, copied: bool, on_copy: impl Fn(&mut S, &mut Tx) + 'static) -> CodeBlockCopyButton {
        let value = value.into();
        let button = Button::icon_only(if copied { &icons::CHECK } else { &icons::COPY })
            .aria_label(if copied { "Copied" } else { "Copy" })
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::IconXs)
            .on_press_tx(move |s: &mut S, tx| {
                tx.copy(value.clone());
                on_copy(s, tx);
            });
        CodeBlockCopyButton { copied, button }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.button = self.button.class(class);
        self
    }

    /// `muted`: the colour of the header it is in, else it floats over the code.
    fn build(self, muted: Option<rune::Color>, theme: &Theme) -> El {
        let button = match muted {
            Some(color) => self.button.inherited_text(color).build(theme),
            // `[[data-slot=code-block]>&]:*:[button]:bg-background` and `ring-1 ring-foreground/10`
            None => {
                let ring = Shadow { spread: 1.0, color: theme.colors.foreground.alpha(0.1), ..Shadow::default() };
                self.button.class("bg-background").build(theme).box_shadow(ring)
            }
        };
        // `<span aria-live="polite" class="sr-only">`
        let said = el().w(0.0).role("status").live_region(rune::LiveRegion::Polite).label(if self.copied { "Copied" } else { "" });
        row().child(button).child(said)
    }
}

enum Action {
    Copy(CodeBlockCopyButton),
    Child(El),
}

pub struct CodeBlock {
    content: CodeBlockContent,
    variant: Variant,
    size: Size,
    class: String,
    title: Option<String>,
    icon: Option<&'static Icon>,
    header: Vec<El>,
    actions: Vec<Action>,
    footer: Vec<El>,
}

impl CodeBlock {
    pub fn new(content: CodeBlockContent) -> CodeBlock {
        CodeBlock {
            content,
            variant: Variant::Default,
            size: Size::Default,
            class: String::new(),
            title: None,
            icon: None,
            header: Vec::new(),
            actions: Vec::new(),
            footer: Vec::new(),
        }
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
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// `CodeBlockTitle`: a file name, a command.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// An icon before the title.
    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Something else in the header, such as tabs.
    pub fn header(mut self, child: El) -> Self {
        self.header.push(child);
        self
    }

    /// `CodeBlockActions` with a copy button.
    pub fn copy_button(mut self, button: CodeBlockCopyButton) -> Self {
        self.actions.push(Action::Copy(button));
        self
    }

    /// `CodeBlockActions` with something else.
    pub fn action(mut self, child: El) -> Self {
        self.actions.push(Action::Child(child));
        self
    }

    /// `CodeBlockFooter`
    pub fn footer(mut self, child: El) -> Self {
        self.footer.push(child);
        self
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        let size = match self.size {
            Size::Default => "",
            Size::Sm => "text-xs",
        };
        Style::parse(&merge_classes([ROOT_CLASSES, self.variant.classes(), size, &self.class]), theme)
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let color = style.resolved_text_color(theme);
        let font = style.text_style();
        let small = self.size == Size::Sm;
        let inset = self.size.inset();
        let mut block = style.apply(col(), theme).clip_rounded(style.radius.unwrap_or(0.0));

        let has_header = self.title.is_some() || !self.header.is_empty();
        let quiet = if self.variant == Variant::Destructive { theme.colors.destructive } else { theme.colors.muted_foreground };
        let actions = (!self.actions.is_empty()).then(|| {
            row().gap(4.0).children(self.actions.into_iter().map(|action| match action {
                Action::Copy(button) => button.build(has_header.then_some(quiet), theme),
                Action::Child(child) => child,
            }))
        });
        // `py-4`, `pt-2` under a header and `pb-2` over a footer; `sm`: `py-3`, `pt-1.5`, `pb-2`.
        let top = match (has_header, small) {
            (true, false) => 8.0,
            (true, true) => 6.0,
            (false, _) => inset,
        };
        let bottom = if self.footer.is_empty() { inset } else { 8.0 };
        let content = self.content.build(self.size, font, (top, bottom), color, theme);

        if has_header {
            let mut header = row().items_center().gap(8.0).px(inset).pt(inset);
            if let Some(title) = self.title {
                // `font-sans font-medium`, its svg `size-4 me-1.5`
                let glyph = self.icon.map(|i| icon(i, if small { 14.0 } else { 16.0 }).a11y_hidden().color(color));
                let title = text(title).font(TextStyle { weight: 500.0, ..font }).color(color).truncate();
                header = header.child(row().items_center().gap(6.0).shrink().children(glyph).child(title));
            }
            header = header.children(self.header);
            // `ms-auto -my-1 -me-1.5`
            if let Some(actions) = actions {
                header = header.child(el().grow(1.0)).child(actions.my(-4.0).mr(-6.0));
            }
            block = block.child(header).child(content);
        } else {
            // `absolute top-3 end-3`, `sm`: `top-2 end-2`
            let edge = if small { 8.0 } else { 12.0 };
            // `opacity-0 transition-opacity group-hover/code-block:opacity-100 group-focus-within/code-block:opacity-100
            // pointer-coarse:opacity-100`
            let float = |a: El| {
                let a = a.pin(None, Some(edge), Some(edge), None);
                if theme.touch { a } else { a.group_opacity(0.0, 1.0) }
            };
            block = motion::hover_transition(block.hover_group()).child(content).children(actions.map(float));
        }
        if !self.footer.is_empty() {
            block = block.child(row().items_center().gap(8.0).px(inset).pb(inset).children(self.footer));
        }
        block
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_match_the_style() {
        let theme = Theme::light();
        let s = CodeBlock::new(CodeBlockContent::new("a")).resolved_style(&theme);
        assert_eq!((s.font_size, s.border_color, s.border_width), (Some(14.0), Some(theme.colors.input), Some(1.0)));
        let s = CodeBlock::new(CodeBlockContent::new("a")).size(Size::Sm).variant(Variant::Destructive).resolved_style(&theme);
        assert_eq!((s.font_size, s.text_color), (Some(12.0), Some(theme.colors.destructive)));
    }

    #[test]
    fn code_splits_into_its_lines() {
        // One closing line break is the end of the last line; blank lines stay.
        let lines: Vec<String> = CodeBlockContent::new("a\n\nb\n").lines.into_iter().map(|l| l.code).collect();
        assert_eq!(lines, ["a", "", "b"]);
    }

    #[test]
    fn builds_every_variant_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for variant in Variant::ALL {
                for size in Size::ALL {
                    for on in [false, true] {
                        let lines = LineVariant::ALL.map(|v| CodeBlockLine::new("let x = 1;").variant(v).spans([Span::new(0, 3)]));
                        let content = CodeBlockContent::lines(lines).wrap(on).line_numbers(on).class(if on { "max-h-40" } else { "" });
                        let copy = CodeBlockCopyButton::new("x", on, |_: &mut (), _| {});
                        let mut block = CodeBlock::new(content).variant(variant).size(size).copy_button(copy);
                        if on {
                            block = block.title("main.rs").icon(&icons::CHECK).footer(el());
                        }
                        let _ = block.build(&theme);
                    }
                }
            }
        }
    }
}
