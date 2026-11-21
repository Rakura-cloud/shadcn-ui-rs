//! shadcn/ui `Resizable`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/resizable.tsx`
//! (react-resizable-panels).
//!
//! The panel sizes (percentages that add up to 100) are the caller's state: pass them with
//! [`ResizablePanelGroup::sizes`] and take dragged ones from [`ResizablePanelGroup::on_resize`].
//! Rune has no container queries, so the group needs its length along its axis
//! ([`ResizablePanelGroup::length`], in points) to turn a drag distance into a percentage.
//! Gaps: no keyboard resizing, no min/max or collapsible panels (a panel stops at 5%), no
//! layout persistence.

use std::rc::Rc;

use rune::{Cursor, El, Phase, col, el, icon, row};

use crate::icons;
use crate::theme::Theme;
use crate::tw::{Style, merge_classes};

/// The TSX's `h-full` is left to the caller (`.class("h-full")`): in an auto-height parent Rune resolves it
/// against the page, not to the content.
pub const GROUP_CLASSES: &str = "flex w-full";
/// The grip: `z-10 flex h-4 w-3 items-center justify-center rounded-xs border bg-border`.
pub const GRIP_CLASSES: &str = "z-10 flex h-4 w-3 items-center justify-center rounded-xs border bg-border";
/// The least a panel may shrink to while dragging, in percent.
const MIN_SIZE: f32 = 5.0;
/// The handle's drag area: `after:w-1`, centred on its 1 pt line.
const HIT: f32 = 4.0;

type Resize = Rc<dyn Fn(El, usize, Vec<f32>, f32, bool) -> El>;

enum Item {
    Panel { content: El, default: f32 },
    Handle { grip: bool },
}

/// The sizes after the handle between panels `index` and `index + 1` moved `along` points from where
/// the first panel was `base` percent: the pair keeps its total, and neither shrinks below
/// [`MIN_SIZE`] (or half the total when that is smaller).
fn dragged(sizes: &[f32], index: usize, base: f32, along: f32, length: f32) -> Option<Vec<f32>> {
    if length <= 0.0 || index + 1 >= sizes.len() {
        return None;
    }
    let total = sizes[index] + sizes[index + 1];
    let lo = MIN_SIZE.min(total / 2.0);
    let first = (base + along / length * 100.0).clamp(lo, total - lo);
    let mut next = sizes.to_vec();
    next[index] = first;
    next[index + 1] = total - first;
    Some(next)
}

pub struct ResizablePanelGroup {
    vertical: bool,
    class: String,
    items: Vec<Item>,
    sizes: Option<Vec<f32>>,
    length: f32,
    resize: Option<Resize>,
}

impl ResizablePanelGroup {
    /// `orientation="horizontal"` (panels side by side) is the default.
    pub fn new() -> ResizablePanelGroup {
        ResizablePanelGroup { vertical: false, class: String::new(), items: Vec::new(), sizes: None, length: 0.0, resize: None }
    }

    /// `orientation="vertical"`.
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }

    /// Classes for the group, applied after its own (`max-w-md rounded-lg border`).
    pub fn class(mut self, class: impl AsRef<str>) -> Self {
        self.class = merge_classes([self.class.as_str(), class.as_ref()]);
        self
    }

    /// `<ResizablePanel defaultSize>`: the panel's share in percent until the caller passes `sizes`.
    pub fn panel(mut self, default_size: f32, content: El) -> Self {
        self.items.push(Item::Panel { content, default: default_size });
        self
    }

    /// `<ResizableHandle withHandle={grip} />`, between two panels.
    pub fn handle(mut self, grip: bool) -> Self {
        self.items.push(Item::Handle { grip });
        self
    }

    /// The panels' current sizes in percent, one per panel.
    pub fn sizes(mut self, sizes: &[f32]) -> Self {
        self.sizes = Some(sizes.to_vec());
        self
    }

    /// The group's length along its axis in points, for dragging.
    pub fn length(mut self, length: f32) -> Self {
        self.length = length;
        self
    }

    /// Called with the new sizes while a handle is dragged.
    pub fn on_resize<S: 'static>(mut self, f: impl Fn(&mut S, Vec<f32>) + 'static) -> Self {
        let f = Rc::new(f);
        self.resize = Some(Rc::new(move |el, index, sizes, length, vertical| {
            let f = f.clone();
            el.on_drag(move |s: &mut S, d, _| {
                let along = if vertical { d.dy } else { d.dx };
                match d.phase {
                    Phase::Down => d.data = sizes[index],
                    // A press released without moving reports nothing.
                    Phase::Move if !d.cancelled() => {
                        if let Some(next) = dragged(&sizes, index, d.data, along, length) {
                            f(s, next);
                        }
                    }
                    _ => {}
                }
            })
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([GROUP_CLASSES, &self.class]), theme);
        // react-resizable-panels sets the sizes as the handle moves, with no transition.
        let mut group = style.apply(if self.vertical { col() } else { row() }, theme).role("group").motion(rune::Spring::NONE);
        let defaults: Vec<f32> = self.items.iter().filter_map(|i| if let Item::Panel { default, .. } = i { Some(*default) } else { None }).collect();
        let sizes = self.sizes.filter(|s| s.len() == defaults.len()).unwrap_or(defaults);
        let (mut panel, mut handle) = (0, 0);
        for item in self.items {
            match item {
                Item::Panel { content, default: _ } => {
                    // `flex: size 1 0`: the share of the room the handles leave.
                    let share = sizes[panel];
                    panel += 1;
                    let wrap = if self.vertical { col() } else { row() };
                    group = group.child(wrap.grow(share).min_h(0.0).min_w(0.0).child(content));
                }
                Item::Handle { grip } => {
                    let mut hit = el().absolute(if self.vertical { 0.0 } else { -(HIT - 1.0) / 2.0 }, if self.vertical { -(HIT - 1.0) / 2.0 } else { 0.0 });
                    hit = if self.vertical { hit.w_full().h(HIT) } else { hit.h_full().w(HIT) };
                    hit = hit.cursor(if self.vertical { Cursor::ResizeRow } else { Cursor::ResizeColumn });
                    // A handle with no panel after it has nothing to resize.
                    if let (Some(resize), true) = (&self.resize, handle + 1 < sizes.len()) {
                        hit = resize(hit, handle, sizes.clone(), self.length, self.vertical);
                    }
                    handle += 1;
                    // `relative flex w-px items-center justify-center bg-border` (`h-px w-full` when vertical).
                    let line = if self.vertical { row().w_full().h(1.0) } else { col().h_full().w(1.0) };
                    let mut line = line.fill(theme.colors.border).items_center().justify_center().role("separator").focusable(true).child(hit);
                    if grip {
                        let box_style = Style::parse(GRIP_CLASSES, theme);
                        // `[&[aria-orientation=horizontal]>div]:rotate-90`: the horizontal grip is the vertical one turned a quarter.
                        let dots = icon(if self.vertical { &icons::GRIP_HORIZONTAL } else { &icons::GRIP_VERTICAL }, 10.0).a11y_hidden().color(theme.colors.foreground);
                        let grip_box = box_style.apply(row(), theme).w(12.0).h(16.0).items_center().justify_center().child(dots);
                        let grip_box = if self.vertical { grip_box.w(16.0).h(12.0) } else { grip_box };
                        line = line.child(grip_box);
                    }
                    group = group.child(line);
                }
            }
        }
        group
    }
}

impl Default for ResizablePanelGroup {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dragging_moves_the_boundary_and_keeps_the_pair_total() {
        let sizes = [50.0, 50.0, 0.0];
        assert_eq!(dragged(&sizes, 0, 50.0, 100.0, 400.0), Some(vec![75.0, 25.0, 0.0]));
        // Clamped at the minimum, either way.
        assert_eq!(dragged(&sizes, 0, 50.0, 10_000.0, 400.0), Some(vec![95.0, 5.0, 0.0]));
        assert_eq!(dragged(&sizes, 0, 50.0, -10_000.0, 400.0), Some(vec![5.0, 95.0, 0.0]));
        // Two small panels: no inverted clamp.
        assert!(dragged(&[4.0, 4.0, 92.0], 0, 4.0, 10.0, 400.0).is_some());
        // No panel after the last handle, and no length yet.
        assert_eq!(dragged(&sizes, 2, 0.0, 10.0, 400.0), None);
        assert_eq!(dragged(&sizes, 0, 50.0, 10.0, 0.0), None);
    }

    #[test]
    fn builds_nested_groups_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let inner = ResizablePanelGroup::new().vertical(true).panel(25.0, el()).handle(true).panel(75.0, el()).build(&theme);
            let _ = ResizablePanelGroup::new().class("max-w-md rounded-lg border").panel(50.0, el()).handle(true).panel(50.0, inner).sizes(&[30.0, 70.0]).length(448.0).on_resize(|_: &mut (), _| {}).build(&theme);
        }
    }
}
