//! shadcn/ui `AlertDialog`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/alert-dialog.tsx`.
//!
//! A [`Dialog`] without the close button whose scrim does not dismiss it: the caller closes it from
//! its Cancel and Action buttons ([`AlertDialog::on_close`] runs for Escape). `sm:` classes are taken
//! as met (desktop widths); `group-data-[size=…]` styles are applied by hand from [`AlertDialogSize`],
//! so pass the same size to the header, title, description and footer.

use rune::{El, col, row};

use super::dialog::Dialog;
use super::part::part;
use crate::theme::Theme;
use crate::tw::merge_classes;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertDialogSize {
    #[default]
    Default,
    Sm,
}

impl AlertDialogSize {
    fn centered(self) -> bool {
        self == AlertDialogSize::Sm
    }
}

pub struct AlertDialog {
    dialog: Dialog,
    size: AlertDialogSize,
    class: String,
}

impl AlertDialog {
    pub fn new(key: impl Into<String>) -> AlertDialog {
        AlertDialog {
            dialog: Dialog::new(key).show_close_button(false).close_on_outside_press(false),
            size: AlertDialogSize::Default,
            class: String::new(),
        }
    }

    /// The accessible name a screen reader announces with the dialog: usually its title.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.dialog = self.dialog.aria_label(label);
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.dialog = self.dialog.open(open);
        self
    }

    /// `data-[size=sm]:max-w-xs` replaces `sm:max-w-lg`.
    pub fn size(mut self, size: AlertDialogSize) -> Self {
        self.size = size;
        self
    }

    /// Classes for the content, after the size's.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.dialog = self.dialog.child(child);
        self
    }

    /// Runs for Escape.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        self.dialog = self.dialog.on_close(f);
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) {
        let size = if self.size == AlertDialogSize::Sm { "max-w-xs" } else { "" };
        self.dialog.class(size).class(&self.class).build(theme, layer);
    }
}

pub struct AlertDialogHeader {
    size: AlertDialogSize,
    media: Option<El>,
    children: Vec<El>,
}

impl AlertDialogHeader {
    pub fn new() -> Self {
        AlertDialogHeader { size: AlertDialogSize::Default, media: None, children: Vec::new() }
    }

    pub fn size(mut self, size: AlertDialogSize) -> Self {
        self.size = size;
        self
    }

    /// An [`AlertDialogMedia`]: beside the text in the default size, above it in `sm`.
    pub fn media(mut self, media: El) -> Self {
        self.media = Some(media);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, _theme: &Theme) -> El {
        let text = col().w_full().gap(6.0).children(self.children);
        match (self.media, self.size.centered()) {
            (None, _) => text,
            (Some(media), true) => col().w_full().items_center().gap(6.0).child(media).child(text),
            // `gap-x-6`, media spanning both rows.
            (Some(media), false) => row().w_full().items_start().gap(24.0).child(media).child(text.grow(1.0)),
        }
    }
}

impl Default for AlertDialogHeader {
    fn default() -> Self {
        Self::new()
    }
}

pub struct AlertDialogFooter {
    size: AlertDialogSize,
    children: Vec<El>,
}

impl AlertDialogFooter {
    pub fn new() -> Self {
        AlertDialogFooter { size: AlertDialogSize::Default, children: Vec::new() }
    }

    pub fn size(mut self, size: AlertDialogSize) -> Self {
        self.size = size;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.children.push(child);
        self
    }

    pub fn build(self, _theme: &Theme) -> El {
        if self.size.centered() {
            // `group-data-[size=sm]:grid grid-cols-2`.
            row().w_full().gap(8.0).equal_columns(2).children(self.children)
        } else {
            // `sm:flex-row sm:justify-end`.
            row().w_full().gap(8.0).justify_end().children(self.children)
        }
    }
}

impl Default for AlertDialogFooter {
    fn default() -> Self {
        Self::new()
    }
}

part!(text AlertDialogTitle, "text-lg font-semibold");
part!(text AlertDialogDescription, "text-sm text-muted-foreground");
part!(box AlertDialogMedia, "mb-2 inline-flex size-16 items-center justify-center rounded-md bg-muted");

impl AlertDialogTitle {
    /// `sm` centres the text.
    pub fn size(self, size: AlertDialogSize) -> Self {
        if size.centered() { self.class("text-center") } else { self }
    }
}

impl AlertDialogDescription {
    pub fn size(self, size: AlertDialogSize) -> Self {
        if size.centered() { self.class("text-center") } else { self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tw::{Style, merge_classes};

    #[test]
    fn sm_replaces_the_max_width() {
        let theme = Theme::light();
        let merged = merge_classes([super::super::dialog::CONTENT_CLASSES, "max-w-xs"]);
        assert_eq!(Style::parse(&merged, &theme).max_width, Some(crate::tw::Length::Px(320.0)));
    }

    #[test]
    fn open_alert_dialog_mounts_scrim_and_panel() {
        let theme = Theme::light();
        let mut layer = Vec::new();
        AlertDialog::new("a").build(&theme, &mut layer);
        assert!(layer.is_empty());
        AlertDialog::new("a").open(true).size(AlertDialogSize::Sm).child(rune::el()).build(&theme, &mut layer);
        assert_eq!(layer.len(), 2);
    }
}
