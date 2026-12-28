//! shadcn/ui `Sonner` (the `Toaster` over the sonner library), ported from
//! `ref/ui/apps/v4/registry/new-york-v4/ui/sonner.tsx` and sonner's own styles.
//!
//! The list of toasts is the caller's state: push a [`Toast`] to show one, drop it (from
//! [`Toast::on_action`] or its own timer) to hide it. [`Toaster::build`] pushes the stack into
//! `layer`, bottom right, newest last, like `<Toaster expand />`. [`Toaster::stack`] is sonner's
//! default instead: older toasts peek out behind the newest (scaled down 5 % each and lifted 14 pt)
//! and the list opens while [`Toaster::hovered`], which the caller sets from [`Toaster::on_hover`] (and
//! stops its timers while it is true, as sonner pauses them). A toast follows the finger to the right, and past 45 pt it
//! leaves that way and [`Toast::on_dismiss`] is called. The 4 s timeout is the caller's (a deadline on its
//! toast data, fired from `AppSpec::poll`). Like sonner, it shows at most three. The toast's font is sonner's
//! 13 px in the app's font (sonner uses the system's).

use std::cell::RefCell;
use std::rc::Rc;

use rune::{Color, Cursor, Edge, Effect, El, Icon, LoopSpec, Phase, TextStyle, Transition, Vec2, col, icon, row, text};

use crate::icons;
use crate::theme::Theme;

/// `--width: 356px` (less on a phone, where a toast fills the width), `--offset: 24px`, the gap between expanded toasts, `visibleToasts`.
const WIDTH: f32 = 356.0;
const OFFSET: f32 = 24.0;
const GAP: f32 = 14.0;
const VISIBLE: usize = 3;
/// sonner's styles.css: `transition: transform 400ms, opacity 400ms, height 400ms` (default `ease`).
const DURATION: f32 = 0.4;
/// `--scale: n * 0.05`: each toast behind the front one is this much smaller.
const STEP: f32 = 0.05;
/// `SWIPE_THRESHOLD`.
const SWIPE: f32 = 45.0;
/// `swipe-out-right 0.2s ease-out`.
const SWIPE_OUT: f32 = 0.2;

thread_local! {
    /// The toast under the finger, by key, and how far it is dragged to the right.
    static SWIPED: RefCell<Option<(String, f32)>> = const { RefCell::new(None) };
}

type Hover = Rc<dyn Fn(El) -> El>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastKind {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

impl ToastKind {
    fn icon(self) -> Option<&'static Icon> {
        match self {
            ToastKind::Default => None,
            ToastKind::Success => Some(&icons::CIRCLE_CHECK),
            ToastKind::Info => Some(&icons::INFO),
            ToastKind::Warning => Some(&icons::TRIANGLE_ALERT),
            ToastKind::Error => Some(&icons::OCTAGON_X),
            ToastKind::Loading => Some(&icons::LOADER_CIRCLE),
        }
    }
}

type Action = Rc<dyn Fn(El) -> El>;

pub struct Toast {
    key: String,
    title: String,
    description: Option<String>,
    kind: ToastKind,
    action: Option<(String, Action)>,
    dismiss: Option<Action>,
}

impl Toast {
    pub fn new(key: impl Into<String>, title: impl Into<String>) -> Toast {
        Toast { key: key.into(), title: title.into(), description: None, kind: ToastKind::Default, action: None, dismiss: None }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// `toast.success(…)` and the other types.
    pub fn kind(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }

    /// `action: { label, onClick }`.
    pub fn on_action<S: 'static>(mut self, label: impl Into<String>, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        self.action = Some((
            label.into(),
            Rc::new(move |el| {
                let f = f.clone();
                el.on_press(move |s: &mut S| f(s))
            }),
        ));
        self
    }
}

impl Toast {
    /// Called when the toast is swiped to the right past 45 pt: drop it from the caller's list.
    pub fn on_dismiss<S: 'static>(mut self, f: impl Fn(&mut S) + 'static) -> Self {
        let f = Rc::new(f);
        let key = self.key.clone();
        self.dismiss = Some(Rc::new(move |el| {
            let (f, key) = (f.clone(), key.clone());
            el.on_drag(move |s: &mut S, d, tx| match d.phase {
                Phase::Down => {}
                Phase::Move => SWIPED.set(Some((key.clone(), d.dx.max(0.0)))),
                Phase::Up => {
                    SWIPED.set(None);
                    if !d.cancelled() && d.dx > SWIPE {
                        f(s);
                    }
                    tx.animated();
                }
            })
        }));
        self
    }
}

pub struct Toaster {
    toasts: Vec<Toast>,
    stack: bool,
    hovered: bool,
    hover: Option<Hover>,
}

impl Toaster {
    pub fn new() -> Toaster {
        Toaster { toasts: Vec::new(), stack: false, hovered: false, hover: None }
    }

    /// Oldest first; the newest sits at the bottom.
    pub fn toasts(mut self, toasts: impl IntoIterator<Item = Toast>) -> Self {
        self.toasts = toasts.into_iter().collect();
        self
    }

    /// sonner's default: the newest toast in front and the others peeking behind it, open while [`Toaster::hovered`].
    pub fn stack(mut self, stack: bool) -> Self {
        self.stack = stack;
        self
    }

    /// Whether the pointer is over the stack (the caller's state, from [`Toaster::on_hover`]); it opens a [`Toaster::stack`].
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// Called as the pointer enters and leaves the stack.
    pub fn on_hover<S: 'static>(mut self, f: impl Fn(&mut S, bool) + 'static) -> Self {
        let f = Rc::new(f);
        self.hover = Some(Rc::new(move |el| {
            let f = f.clone();
            el.on_hover_change(move |s: &mut S, hovered, _| f(s, hovered))
        }));
        self
    }

    pub fn build(self, theme: &Theme, layer: &mut Vec<El>) {
        if self.toasts.is_empty() {
            return;
        }
        let skip = self.toasts.len().saturating_sub(VISIBLE);
        // `transition: transform 400ms, opacity 400ms, height 400ms` (sonner's styles.css, default `ease`): the toasts below
        // the one that left close the gap on the same 400 ms.
        let mut stack = col()
            .w_full()
            .max_w(WIDTH)
            .shrink()
            .min_w(0.0)
            .gap(GAP)
            .items_end()
            .motion(crate::motion::css(DURATION))
            .transition(crate::motion::holder(DURATION, DURATION));
        // Collapsed (`data-expanded='false'`), the front toast sets the size and the ones behind fill it. They stay the same
        // nodes when the stack opens, so everything between the two states moves on the 400 ms.
        let count = self.toasts.len() - skip;
        for (i, toast) in self.toasts.into_iter().skip(skip).enumerate() {
            let behind = if self.stack && !self.hovered { count - 1 - i } else { 0 };
            stack = stack.child(toast_el(theme, toast, behind));
        }
        if let Some(hover) = &self.hover {
            stack = hover(stack);
        }
        // The last toast goes with this layer, whose own transition is then the one that plays: the toast's, over the same way.
        let swiped = SWIPED.with_borrow(|s| s.is_some());
        let rows = if self.stack && !self.hovered { 1 } else { count };
        let mut motion = crate::motion::holder(DURATION, DURATION);
        motion.removal = if swiped {
            Effect { offset: Vec2::new(WIDTH, 0.0), ..Effect::opacity(0.0) }
        } else {
            Effect { offset_fraction: Vec2::new(0.0, 1.0 / rows as f32), ..Effect::opacity(0.0) }
        };
        if swiped {
            motion.springs.exit = crate::motion::css(SWIPE_OUT);
        }
        layer.push(
            row()
                .key("toaster")
                .transition(motion)
                // As the stack's, so that the front toast stays put while both grow.
                .motion(crate::motion::css(DURATION))
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .justify_end()
                .items_end()
                .child(stack.mx(OFFSET).mb(OFFSET))
                .role("region")
                .label("Notifications"),
        );
    }
}

impl Default for Toaster {
    fn default() -> Self {
        Self::new()
    }
}

/// `behind`: how many toasts are in front of this one in a collapsed stack.
fn toast_el(theme: &Theme, toast: Toast, behind: usize) -> El {
    let c = &theme.colors;
    // `--normal-bg: var(--popover)`, `--normal-border: var(--border)`, `--border-radius: var(--radius)`.
    let description_color = rune::color::hex(if theme.dark { "#e8e8e8" } else { "#3f3f3f" }).unwrap_or(c.muted_foreground);
    let mut body = col()
        .grow(1.0)
        .gap(2.0)
        .child(text(toast.title).font(TextStyle::new(13.0, 500.0).lh(19.5)).color(c.popover_foreground).wrap().w_full());
    if let Some(description) = toast.description {
        body = body.child(text(description).font(TextStyle::new(13.0, 400.0).lh(18.2)).color(description_color).wrap().w_full());
    }
    let slow = crate::motion::css(DURATION);
    let swiped = SWIPED.with_borrow(|s| s.as_ref().filter(|(key, _)| *key == toast.key).map(|(_, dx)| *dx));
    let gone = |x: f32, y: f32| Effect { offset_fraction: Vec2::new(x, y), ..Effect::opacity(0.0) };
    let mut motion = Transition::move_edge(Edge::Bottom).combined(Transition::opacity()).springs(crate::motion::pair(DURATION, DURATION));
    if swiped.is_some() {
        // From where the finger let go.
        motion.removal = gone(1.0, 0.0);
        motion.springs.exit = crate::motion::css(SWIPE_OUT);
    } else if behind > 0 {
        // `data-front='false'` and collapsed: `--y: translateY(40%)`.
        motion.removal = gone(0.0, 0.4);
    }
    let mut el = row()
        .key(toast.key)
        .role("status")
        .w_full()
        .items_center()
        .gap(6.0)
        .padding(16.0)
        .fill(c.popover)
        .border(1.0, c.border)
        .border_layout()
        .radius(theme.radius)
        .shadow(4.0, 12.0, Color::BLACK.alpha(0.1))
        // `data-mounted` / `data-removed`: in from and out to the bottom edge, fading, 400 ms.
        .transition(motion)
        .motion(slow)
        // `--scale` and `--lift-amount`, and the swipe.
        .scale(1.0 - STEP * behind as f32)
        .offset(swiped.unwrap_or(0.0), -GAP * behind as f32);
    if behind > 0 {
        el = el.absolute(0.0, 0.0).h_full().inert().a11y_hidden();
    }
    // `[data-front='false'] > * { opacity: 0 }`, on the same 400 ms.
    let shown = if behind > 0 { 0.0 } else { 1.0 };
    if let Some(dismiss) = toast.dismiss {
        el = dismiss(el);
    }
    if let Some(glyph) = toast.kind.icon() {
        // `margin-left: -3px` and the svg's `-1px`; `margin-right: 4px`.
        let mut glyph = icon(glyph, 16.0).a11y_hidden().color(c.popover_foreground).ml(-4.0).mr(4.0).opacity(shown).motion(slow);
        if toast.kind == ToastKind::Loading {
            // shadcn's `Loader2Icon animate-spin`.
            glyph = glyph.looping(LoopSpec::rotation(1.0));
        }
        el = el.child(glyph);
    }
    el = el.child(body.opacity(shown).motion(slow));
    if let Some((label, wire)) = toast.action {
        // `[data-button]`: `bg: normal-text`, `color: normal-bg`, 24 pt tall, `px-2`, 12 px / 500, radius 4.
        let button = row()
            .role("button")
            .label(label.clone())
            .h(24.0)
            .px(8.0)
            .items_center()
            .radius(4.0)
            .fill(c.popover_foreground)
            .cursor(Cursor::Pointer)
            .focusable(true)
            .focus_ring(2.0, 0.0, Color::BLACK.alpha(0.4))
            .child(text(label).font(TextStyle::new(12.0, 500.0).lh(16.0)).color(c.popover).single_line().a11y_hidden());
        el = el.child(wire(button).opacity(shown).motion(slow));
    }
    el
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_only_the_newest_three() {
        let theme = Theme::light();
        let toasts = (0..5).map(|i| Toast::new(format!("t{i}"), "x")).collect::<Vec<_>>();
        let mut layer = Vec::new();
        Toaster::new().toasts(toasts).build(&theme, &mut layer);
        assert_eq!(layer.len(), 1);
        Toaster::new().build(&theme, &mut layer);
        assert_eq!(layer.len(), 1, "no toasts, no layer");
    }

    #[test]
    fn builds_the_collapsed_and_the_open_stack() {
        let theme = Theme::light();
        for hovered in [false, true] {
            let toasts = (0..4).map(|i| Toast::new(format!("t{i}"), "x").on_dismiss(|_: &mut ()| {})).collect::<Vec<_>>();
            let mut layer = Vec::new();
            Toaster::new().toasts(toasts).stack(true).hovered(hovered).on_hover(|_: &mut (), _| {}).build(&theme, &mut layer);
            assert_eq!(layer.len(), 1);
        }
        let mut layer = Vec::new();
        Toaster::new().toasts([Toast::new("only", "x")]).stack(true).build(&theme, &mut layer);
        assert_eq!(layer.len(), 1, "a single toast has nothing behind it");
    }
}
