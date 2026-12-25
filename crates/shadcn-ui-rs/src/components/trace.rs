//! shadcn/ui `Trace`, ported from `ref/ui/apps/v4/registry/bases/radix/ui/trace.tsx` with the `cn-trace-*`
//! rules of the `vega` style, the one that follows new-york (new-york-v4 itself has no Trace).
//!
//! `TraceIcon`, `TraceTitle` and `TraceDescription` are what [`TraceLine`] is built from. A line with
//! [`TraceLine::on_press`] is the one the web wraps in a link or a button. [`TraceCollapsible`] takes the line of
//! its trigger as a value, and its open state is the caller's. The chevron cross-fades to its down twin where the
//! web turns it, as [`super::Accordion`]'s does.

use rune::{Color, Cursor, El, Icon, TextStyle, Transition, col, el, icon, row, text};

use super::part::part;
use crate::icons;
use crate::motion;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

part!(
    /// What an agent did, one line after another.
    box Trace,
    "flex w-full min-w-0 flex-col gap-2"
);

/// `TraceLine`'s class string with `cn-trace-line`.
pub const LINE_CLASSES: &str = "gap-2 text-sm flex w-fit max-w-full min-w-0 items-center text-muted-foreground transition-colors data-[status=running]:*:data-[slot=trace-title]:shimmer";
/// `TraceCollapsibleContent`'s inner class string with `cn-trace-collapsible-content-inner`. Its `border-l` is
/// drawn in `build`.
pub const CONTENT_CLASSES: &str = "mt-2 mb-1 ml-[7px] pr-1 pl-4 leading-relaxed min-w-0 wrap-break-word text-muted-foreground";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    /// Done, which needs no telling.
    #[default]
    None,
    /// The title shimmers.
    Running,
    Error,
    Pending,
}

impl Status {
    pub const ALL: [Status; 4] = [Status::None, Status::Running, Status::Error, Status::Pending];

    pub const fn classes(self) -> &'static str {
        match self {
            Status::None | Status::Running => "",
            Status::Error => "text-destructive",
            Status::Pending => "opacity-60",
        }
    }
}

/// One step: an icon, what was done, and a detail such as how long it took.
pub struct TraceLine {
    title: String,
    description: Option<String>,
    icon: Option<&'static Icon>,
    icon_child: Option<El>,
    end_icon: Option<&'static Icon>,
    status: Status,
    class: String,
    press: Option<Box<dyn FnOnce(El) -> El>>,
}

impl TraceLine {
    pub fn new(title: impl Into<String>) -> TraceLine {
        TraceLine {
            title: title.into(),
            description: None,
            icon: None,
            icon_child: None,
            end_icon: None,
            status: Status::None,
            class: String::new(),
            press: None,
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: &'static Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Something else in the icon's place, such as a [`super::Spinner`].
    pub fn icon_child(mut self, icon: El) -> Self {
        self.icon_child = Some(icon);
        self
    }

    /// An icon after the title: an arrow for a line that leads somewhere.
    pub fn end_icon(mut self, icon: &'static Icon) -> Self {
        self.end_icon = Some(icon);
        self
    }

    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.press = Some(Box::new(move |el| el.on_press(f)));
        self
    }

    pub fn resolved_style(&self, theme: &Theme) -> Style {
        Style::parse(&merge_classes([LINE_CLASSES, self.status.classes(), &self.class]), theme)
    }

    pub fn build(mut self, theme: &Theme) -> El {
        let press = self.press.take();
        let title = self.title.clone();
        let line = self.line(press.is_some(), theme);
        match press {
            Some(press) => press(pressable(line, title, theme)),
            None => line,
        }
    }

    /// The line itself. `lit`: it is in a button, whose hover brings its text to `text-foreground`.
    fn line(self, lit: bool, theme: &Theme) -> El {
        let style = self.resolved_style(theme);
        let color = style.resolved_text_color(theme);
        // `data-[status=error]:in-[a:hover,button:hover]:text-destructive`
        let hover = (lit && self.status != Status::Error).then_some(theme.colors.foreground);
        let paint = |el: El| if let Some(hover) = hover { el.group_color(hover) } else { el };
        // `size-4 [&_svg]:size-4`
        let glyph = |i: &'static Icon| paint(icon(i, 16.0).a11y_hidden().color(color));
        let mut line = style.apply(row().self_start().shrink(), theme);
        if let Some(i) = self.icon {
            line = line.child(glyph(i));
        }
        line = line.children(self.icon_child);
        let leaf = |color: Color| paint(text(self.title.clone()).font(style.text_style()).color(color).truncate());
        line = line.child(if self.status == Status::Running { motion::shimmer(theme, color, leaf) } else { leaf(color) });
        if let Some(description) = self.description {
            // `shrink-0 text-muted-foreground/70 tabular-nums`
            let color = theme.colors.muted_foreground;
            line = line.child(
                text(description)
                    .font(TextStyle { features: "'tnum' 1", ..style.text_style() })
                    .color(color.alpha(color.a * 0.7))
                    .single_line(),
            );
        }
        // `[[data-slot=trace-title]~&]:-ml-1`
        line.children(self.end_icon.map(|i| glyph(i).ml(-4.0)))
    }
}

/// The button around a line: `rounded-md focus-visible:ring-3 focus-visible:ring-ring/50`.
fn pressable(line: El, label: String, theme: &Theme) -> El {
    let button = row().self_start().shrink().items_center().gap(4.0).radius(theme.radius_md()).child(line);
    let button = button.role("button").label(label).focusable(true).cursor(Cursor::Pointer).hover_group();
    button.focus_ring(3.0, 0.0, theme.colors.ring.alpha(0.5))
}

/// A line that opens to show what it was about.
pub struct TraceCollapsible {
    line: TraceLine,
    open: bool,
    class: String,
    content: Vec<El>,
    toggle: Option<Box<dyn FnOnce(El, bool) -> El>>,
}

impl TraceCollapsible {
    pub fn new(line: TraceLine) -> TraceCollapsible {
        TraceCollapsible { line, open: false, class: String::new(), content: Vec::new(), toggle: None }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Called with whether a press asks for it open.
    pub fn on_open_change<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        self.toggle = Some(Box::new(move |el, open| el.on_press(move |s: &mut S| f(s, !open))));
        self
    }

    /// Classes for `TraceCollapsibleContent`.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// Plain text in the content's own style.
    pub fn text(self, content: impl Into<String>, theme: &Theme) -> Self {
        let style = Style::parse(&merge_classes([CONTENT_CLASSES, "text-sm", &self.class]), theme);
        let content = text(content).font(style.text_style()).color(style.resolved_text_color(theme)).wrap_anywhere();
        self.child(content)
    }

    pub fn child(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let open = self.open;
        let color = self.line.resolved_style(theme).resolved_text_color(theme);
        let error = self.line.status == Status::Error;
        let title = self.line.title.clone();
        let mut trigger = pressable(self.line.line(true, theme), title, theme).expanded(open);
        // `transition-transform group-aria-expanded/trace-collapsible-trigger:rotate-90`
        let mut chevron = icon(if open { &icons::CHEVRON_DOWN } else { &icons::CHEVRON_RIGHT }, 16.0)
            .key(if open { "chevron-down" } else { "chevron-right" })
            .transition(Transition::opacity().springs(motion::ANIMATE))
            .a11y_hidden()
            .color(color);
        if !error {
            chevron = chevron.group_color(theme.colors.foreground);
        }
        trigger = trigger.child(chevron);
        if let Some(toggle) = self.toggle {
            trigger = toggle(trigger, open);
        }
        let style = Style::parse(&merge_classes([CONTENT_CLASSES, &self.class]), theme);
        // `border-l`: 1 pt before the padding.
        let content = style.apply(col(), theme).pl(style.padding[3].unwrap_or(0.0) + 1.0).children(self.content);
        let content = content.border_sides([0.0, 0.0, 0.0, 1.0], theme.colors.border);
        // `data-open:animate-accordion-down data-closed:animate-accordion-up duration-200`
        let region = motion::collapse(el().w_full().child(content.grow(1.0)), open).key("content");
        col().w_full().min_w(0.0).motion(motion::ACCORDION).child(trigger).child(region)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metrics_match_the_style() {
        let theme = Theme::light();
        let s = TraceLine::new("Read").resolved_style(&theme);
        assert_eq!((s.gap, s.font_size, s.text_color), (Some(8.0), Some(14.0), Some(theme.colors.muted_foreground)));
        assert_eq!(TraceLine::new("Read").status(Status::Error).resolved_style(&theme).text_color, Some(theme.colors.destructive));
        // `ml-[calc(--spacing(2)-1px)]`: the rule is under the middle of the icon.
        assert_eq!(Style::parse(CONTENT_CLASSES, &theme).margin, [Some(8.0), None, Some(4.0), Some(7.0)]);
    }

    #[test]
    fn builds_every_status_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            for status in Status::ALL {
                for open in [false, true] {
                    let line =
                        || TraceLine::new("Ran").icon(&icons::CHECK).end_icon(&icons::CHEVRON_RIGHT).description("5s").status(status);
                    let _ = line().on_press(|_: &mut ()| {}).build(&theme);
                    let _ = TraceCollapsible::new(line()).open(open).on_open_change(|_: &mut (), _| {}).text("ok", &theme).build(&theme);
                }
            }
        }
    }
}
