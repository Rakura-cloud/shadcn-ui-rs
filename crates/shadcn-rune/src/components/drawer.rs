//! shadcn/ui `Drawer`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/drawer.tsx` (vaul).
//!
//! The same modal edge panel as [`super::Sheet`], with rounded inner corners, a `border` on the side
//! facing the page and, from the bottom, a grab handle. Dragging the panel toward its edge past a
//! quarter of its size closes it, otherwise it springs back (vaul's gesture, minus the velocity
//! flick). Gap: no `max-h-[80vh]` (Rune has no viewport units). `md:` classes are taken as met.

use std::cell::Cell;
use std::rc::Rc;

use rune::{Edge, El, Phase, Transition, col, el, row};

use super::overlay;
use super::part::part;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// vaul's `CLOSE_THRESHOLD`: the fraction of the panel a drag must cover to close it.
const CLOSE_THRESHOLD: f32 = 0.25;

thread_local! {
    /// How far the open drawer is dragged toward its edge. Only one drawer is modal at a time.
    static DRAGGED: Cell<f32> = const { Cell::new(0.0) };
}

const BASE: &str = "fixed z-50 flex h-auto flex-col bg-background";
const SIDE: &str = "inset-y-0 w-3/4 sm:max-w-sm";
const EDGE: &str = "inset-x-0";

part!(box DrawerHeader, "flex flex-col gap-1.5 p-4");
part!(text DrawerTitle, "font-semibold text-foreground");
part!(text DrawerDescription, "text-sm text-muted-foreground");

impl DrawerTitle {
    /// `group-data-[vaul-drawer-direction=top|bottom]:text-center`.
    pub fn side(self, side: DrawerSide) -> Self {
        if side.centered() { self.class("text-center") } else { self }
    }
}

impl DrawerDescription {
    pub fn side(self, side: DrawerSide) -> Self {
        if side.centered() { self.class("text-center") } else { self }
    }
}

/// `mt-auto flex flex-col gap-2 p-4`.
pub struct DrawerFooter(super::part::Part);

impl DrawerFooter {
    pub fn new() -> Self {
        DrawerFooter(super::part::Part::new("flex flex-col gap-2 p-4", false))
    }

    pub fn class(self, class: impl AsRef<str>) -> Self {
        DrawerFooter(self.0.class(class))
    }

    pub fn child(self, child: El) -> Self {
        DrawerFooter(self.0.child(child))
    }

    pub fn build(self, theme: &Theme) -> El {
        // `mt-auto`: a growing column takes the free height and keeps the footer at its end
        // (a `flex-1` body shares the space; the footer still ends at the bottom, as in `SheetFooter`).
        col().w_full().grow(1.0).justify_end().child(self.0.build(theme))
    }
}

impl Default for DrawerFooter {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSide {
    Top,
    Right,
    #[default]
    Bottom,
    Left,
}

impl DrawerSide {
    fn centered(self) -> bool {
        matches!(self, DrawerSide::Top | DrawerSide::Bottom)
    }
}

pub struct Drawer {
    key: String,
    aria_label: Option<String>,
    open: bool,
    side: DrawerSide,
    class: String,
    content: Vec<El>,
    modal: Option<Rc<dyn Fn(El) -> El>>,
    drag: Option<Rc<dyn Fn(El, DrawerSide) -> El>>,
}

impl Drawer {
    pub fn new(key: impl Into<String>) -> Drawer {
        Drawer { key: key.into(), aria_label: None, open: false, side: DrawerSide::Bottom, class: String::new(), content: Vec::new(), modal: None, drag: None }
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

    /// `direction`; the default is `bottom`.
    pub fn side(mut self, side: DrawerSide) -> Self {
        self.side = side;
        self
    }

    /// Classes for `DrawerContent`, applied after its own.
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    /// Runs for Escape, a press on the scrim and a drag past the close threshold.
    pub fn on_close<S: 'static>(mut self, f: impl Fn(&mut S) + Clone + 'static) -> Self {
        let close = f.clone();
        self.modal = Some(Rc::new(move |el| {
            let f = f.clone();
            // Escape can end a drag the pointer-up never reports: drop its offset too.
            el.modal(true, move |s: &mut S| {
                DRAGGED.set(0.0);
                f(s)
            })
        }));
        self.drag = Some(Rc::new(move |el, side| {
            let close = close.clone();
            el.on_drag(move |s: &mut S, d, tx| {
                let travel = match side {
                    DrawerSide::Bottom => d.dy,
                    DrawerSide::Top => -d.dy,
                    DrawerSide::Right => d.dx,
                    DrawerSide::Left => -d.dx,
                }
                .max(0.0);
                match d.phase {
                    Phase::Down => {}
                    Phase::Move => DRAGGED.set(travel),
                    Phase::Up => {
                        DRAGGED.set(0.0);
                        let size = if side.centered() { d.h } else { d.w };
                        if !d.cancelled() && travel > size * CLOSE_THRESHOLD {
                            close(s);
                        } else {
                            tx.animated();
                        }
                    }
                }
            })
        }));
        self
    }

    /// Pushes the scrim and the drawer into `layer`; nothing while closed.
    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) {
        if !self.open {
            return;
        }
        layer.push(overlay::backdrop(&self.key, theme));
        let placement = if matches!(self.side, DrawerSide::Left | DrawerSide::Right) { SIDE } else { EDGE };
        let style = Style::parse(&merge_classes([BASE, placement, &self.class]), theme);
        let radius = theme.radius;
        // `rounded-t-lg border-t` and the like, on the side facing the page.
        let (widths, corners) = match self.side {
            DrawerSide::Bottom => ([1.0, 0.0, 0.0, 0.0], [radius, radius, 0.0, 0.0]),
            DrawerSide::Top => ([0.0, 0.0, 1.0, 0.0], [0.0, 0.0, radius, radius]),
            DrawerSide::Right => ([0.0, 0.0, 0.0, 1.0], [0.0; 4]),
            DrawerSide::Left => ([0.0, 1.0, 0.0, 0.0], [0.0; 4]),
        };
        let mut panel = style.apply(col(), theme).key(format!("{}-content", self.key)).role("dialog");
        if let Some(label) = &self.aria_label {
            panel = panel.label(label.clone());
        }
        if matches!(self.side, DrawerSide::Left | DrawerSide::Right) {
            panel = panel.h_full();
        }
        panel = panel.corners(corners).border_sides(widths, theme.colors.border).border_layout();
        if self.side == DrawerSide::Bottom {
            // `mx-auto mt-4 h-2 w-[100px] rounded-full bg-muted`.
            panel = panel.child(row().w_full().justify_center().mt(16.0).child(el().w(100.0).h(8.0).radius(4.0).fill(theme.colors.muted)));
        }
        let edge = match self.side {
            DrawerSide::Right => Edge::Trailing,
            DrawerSide::Left => Edge::Leading,
            DrawerSide::Top => Edge::Top,
            DrawerSide::Bottom => Edge::Bottom,
        };
        // Vaul: `transform 0.5s cubic-bezier(0.32, 0.72, 0, 1)`, which passes 50 and 90 % as a 0.3 s spring does.
        panel = panel.children(self.content).transition(Transition::move_edge(edge).springs(crate::motion::pair(0.3, 0.3)));
        if let Some(drag) = &self.drag {
            let dragged = DRAGGED.get();
            panel = drag(panel, self.side).offset(
                match self.side {
                    DrawerSide::Right => dragged,
                    DrawerSide::Left => -dragged,
                    _ => 0.0,
                },
                match self.side {
                    DrawerSide::Bottom => dragged,
                    DrawerSide::Top => -dragged,
                    _ => 0.0,
                },
            );
        }
        let panel = match self.modal {
            Some(modal) => modal(panel),
            None => panel,
        };
        // Left and right: the panel is what the layer holds, pinned to its edge, so the node that leaves is the one that
        // slides and its exit plays. A top or bottom panel has no height to pin by, so a full-window layer holds it and
        // slides out in its place (further than the panel is tall, over the same time).
        let (enter, leave) = (0.3, 0.3);
        let hold = || crate::motion::holder(0.3, 0.3);
        let layer_el = |edge| {
            let leaves = Transition::move_edge(edge).springs(crate::motion::pair(enter, leave));
            rune::el().key(format!("{}-layer", self.key)).absolute(0.0, 0.0).w_full().h_full().transition(Transition::asymmetric(hold(), leaves))
        };
        layer.push(match self.side {
            DrawerSide::Right => panel.pin(None, Some(0.0), Some(0.0), Some(0.0)),
            DrawerSide::Left => panel.pin(Some(0.0), Some(0.0), None, Some(0.0)),
            DrawerSide::Top => layer_el(Edge::Top).child(col().w_full().h_full().transition(hold()).child(panel)),
            DrawerSide::Bottom => layer_el(Edge::Bottom).child(col().w_full().h_full().transition(hold()).justify_end().child(panel)),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::el;

    #[test]
    fn drawer_mounts_scrim_and_panel_for_every_side() {
        let theme = Theme::light();
        for side in [DrawerSide::Top, DrawerSide::Right, DrawerSide::Bottom, DrawerSide::Left] {
            let mut layer = Vec::new();
            Drawer::new("d").side(side).build(&theme, &mut layer);
            assert!(layer.is_empty());
            Drawer::new("d").side(side).open(true).on_close(|_: &mut ()| {}).child(el()).build(&theme, &mut layer);
            assert_eq!(layer.len(), 2);
        }
    }
}
