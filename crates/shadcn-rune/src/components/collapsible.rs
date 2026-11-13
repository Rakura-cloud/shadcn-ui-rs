//! shadcn/ui `Collapsible`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/collapsible.tsx`.
//!
//! The TSX is three unstyled Radix wrappers. Here the open state is the caller's: pass `open`, put
//! the always-visible children (the trigger among them, wired by the caller) in [`Collapsible::child`]
//! and what `CollapsibleContent` holds in [`Collapsible::content`], which exists only while open.

use rune::{El, col};

use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub struct Collapsible {
    open: bool,
    class: String,
    children: Vec<El>,
    content: Vec<El>,
}

impl Collapsible {
    pub fn new(open: bool) -> Collapsible {
        Collapsible { open, class: String::new(), children: Vec::new(), content: Vec::new() }
    }

    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn content(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let root = Style::parse(&self.class, theme).apply(col(), theme).children(self.children);
        if self.open { root.children(self.content) } else { root }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::text;

    #[test]
    fn builds_open_and_closed() {
        let theme = Theme::light();
        for open in [false, true] {
            let _ = Collapsible::new(open).child(text("t")).content(text("c")).build(&theme);
        }
    }
}
