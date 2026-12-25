//! shadcn/ui `Resizable`, ported from `ref/ui/apps/v4/registry/new-york-v4/ui/resizable.tsx`
//! (react-resizable-panels).
//!
//! The panel sizes (percentages that add up to 100) are the caller's state: pass them with
//! [`ResizablePanelGroup::sizes`] and take dragged ones from [`ResizablePanelGroup::on_resize`].
//! Rune has no container queries, so the group needs its length along its axis
//! ([`ResizablePanelGroup::length`], in points) to turn a drag distance into a percentage.
//! A focused handle moves with the arrow keys (10 % a press, as react-resizable-panels does) and
//! [`ResizablePanelGroup::limits`] sets a panel's `minSize` and `maxSize`. Gaps: no collapsible
//! panels, no layout persistence.

use std::rc::Rc;

use rune::{Cursor, El, Key, Phase, Tx, col, el, icon, row};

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
/// The handle's drag area, centred on its 1 pt line: react-resizable-panels adds 5 px on each side for a mouse and 15 for
/// a finger (`hitAreaMargins`).
const fn hit_width(touch: bool) -> f32 {
    if touch { 31.0 } else { 11.0 }
}

/// `(hit area, handle line, handle index, sizes, limits, group length, vertical)` -> the same two, wired.
type Resize = Rc<dyn Fn(El, El, usize, Vec<f32>, Vec<(f32, f32)>, f32, bool) -> (El, El)>;
/// A key press moves a handle this many percent.
const KEY_STEP: f32 = 10.0;

#[allow(clippy::large_enum_variant)] // built once per group, never stored in bulk
enum Item {
    Panel { content: El, default: f32, min: f32, max: f32 },
    Handle { grip: bool },
}

/// The sizes after the handle between panels `index` and `index + 1` moved `along` points from where
/// the first panel was `base` percent: the pair keeps its total, and neither shrinks below
/// its `limits` (`minSize`, `maxSize`; [`MIN_SIZE`] and 100 by default, half the total when the minimum is larger).
fn dragged(sizes: &[f32], limits: &[(f32, f32)], index: usize, base: f32, along: f32, length: f32) -> Option<Vec<f32>> {
    if length <= 0.0 || index + 1 >= sizes.len() {
        return None;
    }
    let total = sizes[index] + sizes[index + 1];
    let (min_a, max_a) = limits.get(index).copied().unwrap_or((MIN_SIZE, 100.0));
    let (min_b, max_b) = limits.get(index + 1).copied().unwrap_or((MIN_SIZE, 100.0));
    let (lo, hi) = (min_a.max(total - max_b).max(0.0), max_a.min(total - min_b));
    // Limits that leave no room (two big minimums): the pair splits evenly rather than inverting the clamp.
    let (lo, hi) = if lo <= hi { (lo, hi) } else { (total / 2.0, total / 2.0) };
    let first = (base + along / length * 100.0).clamp(lo, hi);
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
        self.items.push(Item::Panel { content, default: default_size, min: MIN_SIZE, max: 100.0 });
        self
    }

    /// `minSize` and `maxSize` of the panel added last, in percent.
    pub fn limits(mut self, min: f32, max: f32) -> Self {
        let last = self.items.iter_mut().rev().find(|i| matches!(i, Item::Panel { .. }));
        debug_assert!(last.is_some(), "ResizablePanelGroup::limits applies to the panel added last: call it after panel()");
        if let Some(Item::Panel { min: lo, max: hi, .. }) = last {
            (*lo, *hi) = (min, max);
        }
        self
    }

    /// `<ResizableHandle withHandle={grip} />`, between two panels.
    pub fn handle(mut self, grip: bool) -> Self {
        self.items.push(Item::Handle { grip });
        self
    }

    /// The panels' current sizes in percent, one per panel; an empty slice means the defaults.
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
        self.resize = Some(Rc::new(move |hit, line, index, sizes, limits, length, vertical| {
            let (drag, keys) = (f.clone(), f.clone());
            let (drag_sizes, drag_limits) = (sizes.clone(), limits.clone());
            let hit = hit.on_drag(move |s: &mut S, d, _| {
                let along = if vertical { d.dy } else { d.dx };
                match d.phase {
                    Phase::Down => d.data = drag_sizes[index],
                    // A press released without moving reports nothing.
                    Phase::Move if !d.cancelled() => {
                        if let Some(next) = dragged(&drag_sizes, &drag_limits, index, d.data, along, length) {
                            drag(s, next);
                        }
                    }
                    _ => {}
                }
            });
            // The arrows along the group's axis move the handle; the other pair does too, as the library lets them.
            let line = line.on_key(move |s: &mut S, key, _: &mut Tx| {
                let step = match key.key {
                    Key::Left | Key::Up => -KEY_STEP,
                    Key::Right | Key::Down => KEY_STEP,
                    _ => return false,
                };
                match dragged(&sizes, &limits, index, sizes[index], step / 100.0 * length, length) {
                    Some(next) => {
                        keys(s, next);
                        true
                    }
                    None => false,
                }
            });
            (hit, line)
        }));
        self
    }

    pub fn build(self, theme: &Theme) -> El {
        let style = Style::parse(&merge_classes([GROUP_CLASSES, &self.class]), theme);
        // react-resizable-panels sets the sizes as the handle moves, with no transition.
        let mut group = style.apply(if self.vertical { col() } else { row() }, theme).role("group").motion(rune::Spring::NONE);
        let defaults: Vec<f32> =
            self.items.iter().filter_map(|i| if let Item::Panel { default, .. } = i { Some(*default) } else { None }).collect();
        let limits: Vec<(f32, f32)> =
            self.items.iter().filter_map(|i| if let Item::Panel { min, max, .. } = i { Some((*min, *max)) } else { None }).collect();
        debug_assert!(
            self.sizes.as_ref().is_none_or(|s| s.is_empty() || s.len() == defaults.len()),
            "ResizablePanelGroup::sizes needs one size per panel; using the defaults"
        );
        let sizes = self.sizes.filter(|s| s.len() == defaults.len()).unwrap_or(defaults);
        // Panels placed so far: a handle resizes the one before it and the one after it.
        let mut panel = 0;
        for item in self.items {
            match item {
                Item::Panel { content, .. } => {
                    // `flex: size 1 0`: the share of the room the handles leave.
                    let share = sizes[panel];
                    panel += 1;
                    let wrap = if self.vertical { col() } else { row() };
                    group = group.child(wrap.grow(share).min_h(0.0).min_w(0.0).child(content));
                }
                Item::Handle { grip } => {
                    let wide = hit_width(theme.touch);
                    let out = -(wide - 1.0) / 2.0;
                    let mut hit =
                        if self.vertical { el().absolute(0.0, out).w_full().h(wide) } else { el().absolute(out, 0.0).h_full().w(wide) };
                    hit = hit.cursor(if self.vertical { Cursor::ResizeRow } else { Cursor::ResizeColumn });
                    // `relative flex w-px items-center justify-center bg-border` (`h-px w-full` when vertical).
                    let mut line = if self.vertical { row().w_full().h(1.0) } else { col().h_full().w(1.0) };
                    line = line.fill(theme.colors.border).items_center().justify_center().role("separator").focusable(true);
                    // A handle with no panel on either side has nothing to resize.
                    let pair = panel.checked_sub(1).filter(|i| i + 1 < sizes.len());
                    if let Some(pair) = pair {
                        // Radix's focusable `separator` with an `aria-valuenow`. Rune tells a separator apart only when it is
                        // pressable itself, and here the wider `hit` is: a slider reads and steps the same.
                        let (min, max) = limits.get(pair).copied().unwrap_or((MIN_SIZE, 100.0));
                        line = line.role("slider").label("Resize").range_value(sizes[pair].into(), min.into(), max.into());
                    }
                    if let (Some(resize), Some(pair)) = (&self.resize, pair) {
                        (hit, line) = resize(hit, line, pair, sizes.clone(), limits.clone(), self.length, self.vertical);
                    }
                    if grip {
                        let box_style = Style::parse(GRIP_CLASSES, theme);
                        // `[&[aria-orientation=horizontal]>div]:rotate-90`: the horizontal grip is the vertical one turned a quarter.
                        let dots = icon(if self.vertical { &icons::GRIP_HORIZONTAL } else { &icons::GRIP_VERTICAL }, 10.0)
                            .a11y_hidden()
                            .color(theme.colors.foreground);
                        let grip_box = box_style.apply(row(), theme).w(12.0).h(16.0).items_center().justify_center().child(dots);
                        let grip_box = if self.vertical { grip_box.w(16.0).h(12.0) } else { grip_box };
                        line = line.child(grip_box);
                    }
                    // Over the grip, so a press on the dots drags too.
                    line = line.child(hit);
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
        assert_eq!(dragged(&sizes, &[], 0, 50.0, 100.0, 400.0), Some(vec![75.0, 25.0, 0.0]));
        // Clamped at the minimum, either way.
        assert_eq!(dragged(&sizes, &[], 0, 50.0, 10_000.0, 400.0), Some(vec![95.0, 5.0, 0.0]));
        assert_eq!(dragged(&sizes, &[], 0, 50.0, -10_000.0, 400.0), Some(vec![5.0, 95.0, 0.0]));
        // Two small panels: no inverted clamp.
        assert!(dragged(&[4.0, 4.0, 92.0], &[], 0, 4.0, 10.0, 400.0).is_some());
        // No panel after the last handle, and no length yet.
        assert_eq!(dragged(&sizes, &[], 2, 0.0, 10.0, 400.0), None);
        assert_eq!(dragged(&sizes, &[], 0, 50.0, 10.0, 0.0), None);
    }

    #[test]
    fn limits_bound_the_pair() {
        let sizes = [50.0, 50.0];
        let limits = [(20.0, 70.0), (10.0, 100.0)];
        assert_eq!(dragged(&sizes, &limits, 0, 50.0, 10_000.0, 400.0), Some(vec![70.0, 30.0]));
        assert_eq!(dragged(&sizes, &limits, 0, 50.0, -10_000.0, 400.0), Some(vec![20.0, 80.0]));
        // A maximum below half the pair holds, and so does a minimum above it.
        assert_eq!(dragged(&[30.0, 70.0], &[(10.0, 40.0), (5.0, 100.0)], 0, 30.0, 10_000.0, 400.0), Some(vec![40.0, 60.0]));
        assert_eq!(dragged(&[60.0, 40.0], &[(60.0, 100.0), (5.0, 100.0)], 0, 60.0, -10_000.0, 400.0), Some(vec![60.0, 40.0]));
        // The neighbour's maximum holds the first panel up.
        assert_eq!(dragged(&sizes, &[(5.0, 100.0), (5.0, 60.0)], 0, 50.0, -10_000.0, 400.0), Some(vec![40.0, 60.0]));
    }

    #[test]
    fn builds_nested_groups_in_both_appearances() {
        for theme in [Theme::light(), Theme::dark()] {
            let inner = ResizablePanelGroup::new().vertical(true).panel(25.0, el()).handle(true).panel(75.0, el()).build(&theme);
            let _ = ResizablePanelGroup::new()
                .class("max-w-md rounded-lg border")
                .panel(50.0, el())
                .handle(true)
                .panel(50.0, inner)
                .sizes(&[30.0, 70.0])
                .length(448.0)
                .on_resize(|_: &mut (), _| {})
                .build(&theme);
        }
    }
}
