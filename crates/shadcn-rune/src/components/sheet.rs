//! shadcn/ui `Sheet`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/sheet.tsx`.
//!
//! A [`super::Dialog`]-style modal panel docked to a window edge. `open` is the caller's state;
//! [`Sheet::on_close`] runs for Escape, a press on the scrim and the close button. The edge border
//! (`border-l` …) is a one-sided Rune border. `sm:max-w-sm` is taken as met (desktop widths), and
//! the slide uses Rune's move-from-edge transition.

use rune::{Edge, El, Transition, col, row};

use super::dialog::{Close, close_button};
use super::overlay;
use super::part::part;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

const BASE: &str = "fixed z-50 flex flex-col gap-4 bg-background shadow-lg transition ease-in-out";
const RIGHT: &str = "inset-y-0 right-0 h-full w-3/4 sm:max-w-sm";
const LEFT: &str = "inset-y-0 left-0 h-full w-3/4 sm:max-w-sm";
const TOP: &str = "inset-x-0 top-0 h-auto";
const BOTTOM: &str = "inset-x-0 bottom-0 h-auto";

part!(box SheetHeader, "flex flex-col gap-1.5 p-4");
part!(text SheetTitle, "font-semibold text-foreground");
part!(text SheetDescription, "text-sm text-muted-foreground");

/// `mt-auto flex flex-col gap-2 p-4`: pushed to the bottom of a tall sheet.
pub struct SheetFooter(super::part::Part);

impl SheetFooter {
    pub fn new() -> Self {
        SheetFooter(super::part::Part::new("flex flex-col gap-2 p-4", false))
    }

    pub fn class(self, class: impl AsRef<str>) -> Self {
        SheetFooter(self.0.class(class))
    }

    pub fn child(self, child: El) -> Self {
        SheetFooter(self.0.child(child))
    }

    pub fn build(self, theme: &Theme) -> El {
        // `mt-auto`: a growing column takes the free height and keeps the footer at its end.
        col().w_full().grow(1.0).justify_end().child(self.0.build(theme))
    }
}

impl Default for SheetFooter {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SheetSide {
    Top,
    #[default]
    Right,
    Bottom,
    Left,
}

pub struct Sheet {
    key: String,
    aria_label: Option<String>,
    open: bool,
    side: SheetSide,
    class: String,
    show_close_button: bool,
    content: Vec<El>,
    press: Option<Close>,
    modal: Option<Rc<dyn Fn(El) -> El>>,
}

use std::rc::Rc;

impl Sheet {
    pub fn new(key: impl Into<String>) -> Sheet {
        Sheet { key: key.into(), aria_label: None, open: false, side: SheetSide::Right, class: String::new(), show_close_button: true, content: Vec::new(), press: None, modal: None }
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

    pub fn side(mut self, side: SheetSide) -> Self {
        self.side = side;
        self
    }

    /// Classes for `SheetContent`, applied after its own.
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

    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        let on_press = f.clone();
        self.press = Some(Rc::new(move |el| el.on_press(on_press.clone())));
        self.modal = Some(Rc::new(move |el| el.modal(true, f.clone())));
        self
    }

    /// Pushes the scrim and the sheet into `layer`; nothing while closed.
    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        layer.push(overlay::backdrop(&self.key, theme));

        let side_classes = match self.side {
            SheetSide::Right => RIGHT,
            SheetSide::Left => LEFT,
            SheetSide::Top => TOP,
            SheetSide::Bottom => BOTTOM,
        };
        let style = Style::parse(&merge_classes([BASE, side_classes, &self.class]), theme);
        let mut panel = style.apply(col(), theme).key(format!("{}-content", self.key)).role("dialog");
        if let Some(label) = &self.aria_label {
            panel = panel.label(label.clone());
        }
        // `border-l` and the like: one side, taking its width in layout as a CSS border does.
        let widths = match self.side {
            SheetSide::Right => [0.0, 0.0, 0.0, 1.0],
            SheetSide::Left => [0.0, 1.0, 0.0, 0.0],
            SheetSide::Top => [0.0, 0.0, 1.0, 0.0],
            SheetSide::Bottom => [1.0, 0.0, 0.0, 0.0],
        };
        panel = panel.border_sides(widths, theme.colors.border).border_layout().children(self.content);
        if self.show_close_button {
            // `absolute top-4 right-4`, measured from inside the border.
            let (top, right) = (16.0, 16.0);
            let button = close_button(theme, self.press.as_ref());
            panel = panel.child(row().absolute(0.0, 0.0).w_full().h_full().pt(top).pr(right).justify_end().items_start().child(button));
        }
        let edge = match self.side {
            SheetSide::Right => Edge::Trailing,
            SheetSide::Left => Edge::Leading,
            SheetSide::Top => Edge::Top,
            SheetSide::Bottom => Edge::Bottom,
        };
        // `ease-in-out data-[state=open]:duration-500 data-[state=closed]:duration-300`. A spring has no
        // slow start; 0.65 and 0.4 s reach 90 % where the 500 and 300 ms curves do.
        panel = panel.transition(Transition::move_edge(edge).springs(crate::motion::pair(0.65, 0.4)));
        let panel = match self.modal {
            Some(modal) => modal(panel),
            None => panel,
        };
        // Left and right: the panel is what the layer holds, pinned to its edge, so the node that leaves is the one that
        // slides and its exit plays. A top or bottom panel has no height to pin by, so a full-window layer holds it and
        // slides out in its place (further than the panel is tall, over the same time).
        let (enter, leave) = (0.65, 0.4);
        let hold = || crate::motion::holder(0.65, 0.4);
        let layer_el = |edge| {
            let leaves = Transition::move_edge(edge).springs(crate::motion::pair(enter, leave));
            rune::el().key(format!("{}-layer", self.key)).absolute(0.0, 0.0).w_full().h_full().transition(Transition::asymmetric(hold(), leaves))
        };
        layer.push(match self.side {
            SheetSide::Right => panel.pin(None, Some(0.0), Some(0.0), Some(0.0)),
            SheetSide::Left => panel.pin(Some(0.0), Some(0.0), None, Some(0.0)),
            SheetSide::Top => layer_el(Edge::Top).child(col().w_full().h_full().transition(hold()).child(panel)),
            SheetSide::Bottom => layer_el(Edge::Bottom).child(col().w_full().h_full().transition(hold()).justify_end().child(panel)),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::el;

    #[test]
    fn sides_mount_scrim_and_panel_only_while_open() {
        let theme = Theme::light();
        for side in [SheetSide::Top, SheetSide::Right, SheetSide::Bottom, SheetSide::Left] {
            let mut layer = Vec::new();
            Sheet::new("s").side(side).build(&theme, &mut layer);
            assert!(layer.is_empty());
            Sheet::new("s").side(side).open(true).on_close(|_: &mut ()| {}).child(el()).build(&theme, &mut layer);
            assert_eq!(layer.len(), 2);
        }
    }

    #[test]
    fn side_width_is_three_quarters_capped_at_sm() {
        let theme = Theme::light();
        let style = Style::parse(&merge_classes([BASE, RIGHT]), &theme);
        assert_eq!(style.max_width, Some(crate::tw::Length::Px(384.0)));
    }
}
