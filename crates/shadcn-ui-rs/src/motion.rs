//! The TSX files' motion, as Rune transitions.
//!
//! tw-animate-css runs `animate-in` and `animate-out` for 150 ms on `ease` (a `duration-N` class
//! changes the time, an `ease-*` class the curve). Rune's transitions are springs, and a critically
//! damped one of duration D passes 10, 50 and 90 % of its way at 0.09, 0.27 and 0.62 D, where CSS
//! `ease` passes them at 0.10, 0.29 and 0.62 D: so the CSS duration is the spring's duration.
//! `cargo xtask motion-probe` measures what a component really does.

use rune::{Anim, Color, Curve, Cycle, Easing, Effect, El, LoopSpec, Side, Spring, SpringPair, Transition, Vec2, col, el};

use crate::theme::Theme;

/// A CSS duration, in seconds, as the spring that moves like `ease` over it.
pub const fn css(seconds: f32) -> Spring {
    Spring::new(seconds, 0.0)
}

/// `animate-in` and `animate-out` with no `duration-N`: 150 ms each way.
pub const ANIMATE: SpringPair = SpringPair::new(css(0.15), css(0.15));

/// The same, with the enter and exit durations in seconds.
pub const fn pair(enter: f32, exit: f32) -> SpringPair {
    SpringPair::new(css(enter), css(exit))
}

/// A backdrop's `fade-in-0` / `fade-out-0` (`bg-black/50` Overlay of Dialog and Sheet; Drawer sets its own time).
pub fn backdrop() -> Transition {
    Transition::opacity().springs(ANIMATE)
}

/// A popup's `data-[state=open]:animate-in fade-in-0 zoom-in-95 data-[side=…]:slide-in-from-…-2`
/// and `data-[state=closed]:animate-out fade-out-0 zoom-out-95`: it fades and zooms from 95 %
/// about `origin` both ways, and on entry also slides 8 pt (`-2`) from the side of its trigger.
pub fn popup(side: Side, origin: Vec2) -> Transition {
    let (dx, dy) = match side {
        Side::Bottom => (0.0, -8.0),
        Side::Top => (0.0, 8.0),
        Side::Right => (-8.0, 0.0),
        Side::Left => (8.0, 0.0),
    };
    let zoom = Transition::scale_anchor(0.95, origin).springs(ANIMATE);
    Transition::asymmetric(zoom.combined(Transition::offset(dx, dy)), zoom)
}

/// A container that only holds its children while they play their own transitions: it shows no
/// change itself (Rune's default would fade it, and the fade would multiply theirs), and stays
/// mounted for as long as the longest of them runs.
pub fn holder(enter: f32, exit: f32) -> Transition {
    Transition::identity().springs(pair(enter, exit))
}

/// Something that swaps in the frame, with all it holds, where the TSX has no animation class: a tab's panel, a new
/// message. `Transition::none()` alone would let each child play Rune's default fade; children ride a parent that is
/// itself entering, so this enters from an opacity nobody can tell from 1. What changes inside later animates as usual.
pub fn swap() -> Transition {
    let springs = SpringPair::new(css(0.05), Spring::NONE);
    Transition { insertion: Effect::opacity(0.999), ..Transition::identity().springs(springs) }
}

/// `animate-accordion-down` and `animate-accordion-up`: the height goes between 0 and the content's
/// on `.2s ease-out`, which passes 50 and 90 % at 0.34 and 0.74 of it, as a 0.24 s spring does.
/// Set it as the `motion` of what holds the items so the items below follow in step.
pub const ACCORDION: Spring = css(0.24);

/// The region that opens and closes: always mounted, clipped to a height that is 0 while closed
/// (inert and out of the accessibility tree then, as Radix's `hidden` content is), so the height change springs.
pub fn collapse(content: El, open: bool) -> El {
    let region = col().w_full().clip_rounded(0.0).child(content);
    if open { region } else { region.max_h(0.0).inert().a11y_hidden() }
}

/// Tailwind's `transition`, `transition-all`, `transition-colors`, `transition-transform` and the
/// like: 150 ms on `cubic-bezier(0.4, 0, 0.2, 1)`, which passes 50 and 90 % at 0.35 and 0.63 of it,
/// as a 0.17 s spring does. A control's `motion` makes its colour, size and position changes run on it.
pub const TRANSITION: Spring = css(0.17);

/// Tailwind's `transition-*` as the CSS curve itself: 150 ms on `cubic-bezier(0.4, 0, 0.2, 1)`.
/// Rune's hover and fill tracks take a timed curve, so these are exact, not the spring's look.
pub const TRANSITION_CURVE: Curve = transition_curve(0.15);

/// Tailwind's `transition-*` curve with a `duration-N` class: `cubic-bezier(0.4, 0, 0.2, 1)` over `seconds`.
pub const fn transition_curve(seconds: f32) -> Curve {
    Curve::Tween { duration: seconds, easing: Easing::cubic(0.4, 0.0, 0.2, 1.0) }
}

/// `hover:` colours on `transition-*`: the hover overlay fades in and out over 150 ms.
pub fn hover_transition(el: El) -> El {
    el.hover_motion(TRANSITION_CURVE, TRANSITION_CURVE)
}

/// `hover:` colours on a control with no `transition-*` class: the overlay lands and leaves in the frame.
pub fn hover_instant(el: El) -> El {
    el.hover_motion(Anim::INSTANT, Anim::INSTANT)
}

/// The Navigation Menu viewport: `data-[state=open]:animate-in zoom-in-90` and
/// `data-[state=closed]:animate-out zoom-out-95`, a zoom with no fade of its own.
pub fn viewport_zoom(origin: Vec2) -> Transition {
    let zoom = |scale| Effect { scale, anchor: origin, ..Effect::IDENTITY };
    Transition { insertion: zoom(0.9), removal: zoom(0.95), ..Transition::identity().springs(ANIMATE) }
}

/// A centred dialog's layer: it holds while the panel zooms in, and leaves by the panel's own zoom-out (the layer is
/// the node that is removed, so the panel inside it never plays an exit of its own).
pub fn dialog_layer(duration: f32) -> Transition {
    Transition::asymmetric(
        holder(duration, duration),
        Transition::scale_anchor(0.95, Vec2::new(0.5, 0.5)).springs(pair(duration, duration)),
    )
}

/// The `shimmer` utility: a highlight that sweeps over a text every 2 s.
/// `leaf` builds the text in the colour it is given; `color` is its colour at rest.
///
/// CSS paints a gradient clipped to the glyphs. Here a lit copy of the text shows through a window
/// that slides over it: `rise` fades in at the window's left edge, `fall` out at its right one, and
/// the copy slides back by as much as they went, so it stays on the text.
pub fn shimmer(theme: &Theme, color: Color, leaf: impl Fn(Color) -> El) -> El {
    /// Twice `--_spread`, which is `calc(3ch + 40px)`.
    const BAND: f32 = 128.0;
    let lit = if theme.dark {
        // `oklch(from currentColor max(0.8, calc(l + 0.4)) c h / calc(alpha + 0.4))`
        let [l, a, b, alpha] = color.to_oklab();
        Color::from_oklab([(l + 0.4).max(0.8), a, b, alpha + 0.4])
    } else {
        // `oklch(from currentColor l c h / calc(alpha * 0.2))`: the text fades into the page.
        crate::tw::apply::over(color.alpha(color.a * 0.2), theme.colors.background)
    };
    // Every layer is a whole band wider than the text, and slides by its own width: the band goes from just before
    // the text to just after it.
    let slide = |from: f32, to: f32| LoopSpec::slide(2.0, [from, 0.0], [to, 0.0]).easing(Easing::LINEAR);
    let layer = |left: f32| el().absolute(left, 0.0).w_full().h_full();
    let copy = layer(0.0).pr(BAND).looping(slide(1.0, 0.0)).child(leaf(lit));
    let fall = layer(BAND).looping(slide(-1.0, -1.0)).clip_fade_linear(0.0, 0.0, BAND / 2.0, 0.0).child(copy);
    let rise = el().pin(Some(-BAND), Some(0.0), Some(0.0), Some(0.0)).looping(slide(0.0, 1.0));
    let rise = rise.clip_fade_linear(BAND / 2.0, 0.0, 0.0, 0.0).child(fall);
    // Reduced motion stops a slide half way, with the band in the middle of the text: nothing of it shows then.
    let shown = Cycle { period: 2.0, phase: 0.0, stops: &[(0.0, 1.0), (1.0, 1.0)], still: 0.0, fps: 60.0 };
    let sweep = el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).cycle(shown).child(rise);
    el().shrink().child(leaf(color)).child(sweep.inert().a11y_hidden())
}
