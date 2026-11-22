//! shadcn/ui `Breadcrumb`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/breadcrumb.tsx`.
//!
//! The list's `text-sm text-muted-foreground` is inherited by its items in CSS; here the link
//! and page parts carry it.

use rune::{Cursor, El, col, icon, row, text};

use super::part::part;
use crate::icons::{CHEVRON_RIGHT, ELLIPSIS};
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

part!(box Breadcrumb, "");
part!(box BreadcrumbList, "flex flex-wrap items-center gap-1.5 text-sm break-words text-muted-foreground sm:gap-2.5");
part!(box BreadcrumbItem, "inline-flex items-center gap-1.5");
part!(line BreadcrumbPage, "text-sm font-normal text-foreground");

const LINK_CLASSES: &str = "text-sm text-muted-foreground transition-colors hover:text-foreground";

/// A link in the trail; `hover:text-foreground` is wired, navigation is the caller's `on_press`.
pub struct BreadcrumbLink {
    label: String,
    class: String,
    acts: Vec<Box<dyn FnOnce(El) -> El>>,
}

impl BreadcrumbLink {
    pub fn new(label: impl Into<String>) -> BreadcrumbLink {
        BreadcrumbLink { label: label.into(), class: String::new(), acts: Vec::new() }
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

    /// Makes it a working link: focusable, a pointer cursor, `f` on press (and Enter).
    pub fn on_press<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        self.acts.push(Box::new(move |el| el.focusable(true).cursor(Cursor::Pointer).on_press(f)));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([LINK_CLASSES, &self.class]), theme);
        let mut label = text(self.label)
            .font(style.text_style())
            .color(style.resolved_text_color(theme))
            .single_line();
        let mut el = style.apply(row(), theme).role("link");
        if let Some(hover) = style.hover.foreground {
            el = crate::motion::hover_transition(el).hover_group();
            label = label.group_color(hover);
        }
        el = el.child(label);
        for act in self.acts {
            el = act(el);
        }
        el
    }
}

/// `BreadcrumbSeparator`'s default chevron: `[&>svg]:size-3.5`, in the muted text colour.
pub fn breadcrumb_separator(theme: &Theme) -> El {
    row().child(icon(&CHEVRON_RIGHT, 14.0).a11y_hidden().color(theme.colors.muted_foreground))
}

/// `BreadcrumbEllipsis`: a `size-9` box with a 16 pt "more" glyph.
pub fn breadcrumb_ellipsis(theme: &Theme) -> El {
    col().size(36.0, 36.0).items_center().justify_center().child(
        icon(&ELLIPSIS, 16.0).a11y_hidden().color(theme.colors.muted_foreground),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_trail() {
        let theme = Theme::light();
        let list = BreadcrumbList::new()
            .child(BreadcrumbItem::new().child(BreadcrumbLink::new("Home").build(&theme)).build(&theme))
            .child(breadcrumb_separator(&theme))
            .child(BreadcrumbItem::new().child(BreadcrumbPage::new("Page").build(&theme)).build(&theme))
            .build(&theme);
        let _ = Breadcrumb::new().child(list).build(&theme);
        assert_eq!(BreadcrumbList::new().style(&theme).gap, Some(10.0));
    }
}
