//! shadcn/ui `Dialog`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/dialog.tsx`.
//!
//! `open` is the caller's state and [`Dialog::on_close`] runs for Escape, a press on the scrim and
//! the close button (without a handler the dialog still shows, but nothing closes it). Rune's modal stack traps focus and makes the page inert while it is mounted.
//! The TSX's `sm:` breakpoints are taken as met (desktop widths).

use std::rc::Rc;

use rune::{Color, Cursor, El, Transition, Vec2, col, el, icon, row};

use super::part::part;
use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

pub const OVERLAY_CLASSES: &str = "fixed inset-0 z-50 bg-black/50";
pub const CONTENT_CLASSES: &str = "fixed top-[50%] left-[50%] z-50 grid w-full max-w-[calc(100%-2rem)] translate-x-[-50%] translate-y-[-50%] gap-4 rounded-lg border bg-background p-6 shadow-lg duration-200 outline-none sm:max-w-lg";
pub const CLOSE_CLASSES: &str = "absolute top-4 right-4 rounded-xs opacity-70 ring-offset-background transition-opacity hover:opacity-100 focus:ring-2 focus:ring-ring focus:ring-offset-2 focus:outline-hidden disabled:pointer-events-none";

part!(box DialogHeader, "flex flex-col gap-2 text-center sm:text-left");
part!(box DialogFooter, "flex flex-col-reverse gap-2 sm:flex-row sm:justify-end");
part!(text DialogTitle, "text-lg leading-none font-semibold");
part!(text DialogDescription, "text-sm text-muted-foreground");

pub(super) type Close = Rc<dyn Fn(El) -> El>;
type Modal = Rc<dyn Fn(El, bool) -> El>;

pub struct Dialog {
    key: String,
    aria_label: Option<String>,
    open: bool,
    class: String,
    show_close_button: bool,
    content: Vec<El>,
    modal: Option<Modal>,
    outside: bool,
    press: Option<Close>,
}

impl Dialog {
    pub fn new(key: impl Into<String>) -> Dialog {
        Dialog { key: key.into(), aria_label: None, open: false, class: String::new(), show_close_button: true, content: Vec::new(), modal: None, outside: true, press: None }
    }

    /// The accessible name a screen reader announces with the dialog: usually its title.
    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Classes for `DialogContent`, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    /// Whether a press outside the panel closes it (Radix's `AlertDialog` does not).
    pub fn close_on_outside_press(mut self, close: bool) -> Self {
        self.outside = close;
        self
    }

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        let on_press = f.clone();
        self.press = Some(Rc::new(move |el| el.on_press(on_press.clone())));
        self.modal = Some(Rc::new(move |el, outside| el.modal(outside, f.clone())));
        self
    }

    /// Pushes the scrim and the dialog into `layer`; nothing while closed.
    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        layer.push(scrim(&self.key, theme));

        let style = Style::parse(&merge_classes([CONTENT_CLASSES, &self.class]), theme);
        // `fixed top-1/2 left-1/2 -translate-1/2 w-full max-w-…`: centred, 16 pt from the window's
        // edges. The max width is the `sm:max-w-lg` unless the caller's class replaced it.
        let max = style.max_width;
        let mut panel = style.apply(col(), theme).key(format!("{}-content", self.key)).role("dialog").w_full();
        if let Some(label) = &self.aria_label {
            panel = panel.label(label.clone());
        }
        if let Some(max) = max {
            panel = match max {
                crate::tw::Length::Px(px) => panel.max_w(px),
                _ => panel,
            };
        }
        // `duration-200 data-[state=open]:animate-in fade-in-0 zoom-in-95` and the `animate-out` pair.
        panel = panel.children(self.content).transition(Transition::scale_anchor(0.95, Vec2::new(0.5, 0.5)).springs(crate::motion::pair(0.2, 0.2)));
        if self.show_close_button {
            let button = close_button(theme, self.press.as_ref());
            // `absolute top-4 right-4`: an overlay as large as the panel places the button.
            panel = panel.child(row().absolute(0.0, 0.0).w_full().h_full().pt(17.0).pr(17.0).justify_end().items_start().child(button));
        }
        layer.push(
            el().key(format!("{}-layer", self.key)).absolute(0.0, 0.0).w_full().h_full().padding(16.0).center().transition(crate::motion::dialog_layer(0.2)).child(match self.modal {
                Some(modal) => modal(panel, self.outside),
                None => panel,
            }),
        );
    }
}

/// `DialogContent`'s and `SheetContent`'s close button: a 16 pt X at 70% opacity, placed by the caller.
pub(super) fn close_button(theme: &Theme, press: Option<&Close>) -> El {
    let close = Style::parse(CLOSE_CLASSES, theme);
    let button = row()
        .key("close")
        .role("button")
        .label("Close")
        .w(16.0)
        .h(16.0)
        .items_center()
        .justify_center()
        .radius(close.radius.unwrap_or(2.0))
        .cursor(Cursor::Pointer)
        .focusable(true)
        // `opacity-70 transition-opacity hover:opacity-100`
        .hover_group()
        .child(icon(&icons::X, 16.0).a11y_hidden().color(theme.colors.foreground).group_opacity(0.7, 1.0));
    let button = crate::motion::hover_transition(button);
    match press {
        Some(press) => press(button),
        None => button,
    }
}

/// The `fixed inset-0 bg-black/50` overlay under a dialog or sheet.
pub(super) fn scrim(key: &str, theme: &Theme) -> El {
    let fill = Style::parse(OVERLAY_CLASSES, theme).background.unwrap_or(Color::BLACK.alpha(0.5));
    el().key(format!("{key}-scrim")).absolute(0.0, 0.0).w_full().h_full().fill(fill).a11y_hidden().transition(crate::motion::backdrop())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_dialog_mounts_scrim_and_panel() {
        let theme = Theme::dark();
        let mut layer = Vec::new();
        Dialog::new("d").on_close(|_: &mut ()| {}).build(&theme, &mut layer);
        assert!(layer.is_empty());
        Dialog::new("d").open(true).on_close(|_: &mut ()| {}).child(rune::el()).build(&theme, &mut layer);
        assert_eq!(layer.len(), 2);
    }
}
