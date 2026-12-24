//! The small Ferrises that come out from under the landing page's last button, one for every press, and crawl about
//! the page. They keep to the part of it the reader is looking at, and never take a press from what they walk over.
//!
//! Where each one is, and which of its two steps it is in, are [`Live`] values that [`Crawl::poll`] moves every frame,
//! so the view is only rebuilt when one is added.

use std::cell::Cell;
use std::sync::OnceLock;

use rune::{Cx, El, Live, Pixels, Transition, Tx, el};

use super::swarm::{COLS, DARK, LIGHT, is_claw, pictures};
use super::{State, web};

/// The keys of the page they crawl on, and of the button they come from.
pub const PAGE: &str = "home-page";
pub const DOOR: &str = "home-clicks";
/// In points, one for a square of the big Ferris; the rows of the drawing over him are left out.
const SIZE: [f32; 2] = [COLS as f32, 27.0];
const TOP: usize = 3;
/// Points from one step to the next.
const STRIDE: f32 = 6.0;
/// How far out of sight one may fall behind the reader.
const BEHIND: f32 = 240.0;
/// shortcut: with more than this the oldest go home, so that a phone keeps up and the page can be read.
const MOST: usize = 80;

struct Crab {
    id: u32,
    at: [f32; 2],
    to: [f32; 2],
    /// Points a second.
    pace: f32,
    /// Stands still until then.
    rest: f64,
    walked: f32,
    place: Live<[f32; 2]>,
    /// How visible each of the two steps is.
    steps: [Live<f32>; 2],
}

/// The page as last laid out, in its own points.
#[derive(Clone, Copy, Default)]
struct Ground {
    size: [f32; 2],
    door: [f32; 2],
    /// The top and height of the part in sight.
    sight: [f32; 2],
}

pub struct Crawl {
    crabs: Vec<Crab>,
    ground: Cell<Ground>,
    /// The browser scrolls the page, so it is asked what is in sight.
    document: Cell<bool>,
    next: u32,
    last: f64,
    seed: u32,
    motion: bool,
}

impl Crawl {
    pub fn new(motion: bool, seed: u32) -> Crawl {
        Crawl { crabs: Vec::new(), ground: Cell::default(), document: Cell::new(false), next: 0, last: 0.0, seed: seed | 1, motion }
    }

    /// Notes where the page, the button and, unless the page is a `document`, the window are.
    pub fn look(&self, cx: &Cx<State>, document: bool) {
        let (Some(page), Some(door)) = (cx.layout(PAGE), cx.layout(DOOR)) else { return };
        self.document.set(document);
        let mut ground = self.ground.get();
        ground.size = [page[2], page[3]];
        ground.door = [door[0] - page[0] + (door[2] - SIZE[0]) / 2.0, door[1] - page[1] + door[3] - SIZE[1] / 2.0];
        if !document {
            // In steps, or every frame of a scroll would rebuild the view.
            let scrolled = cx.window_layout_with(PAGE, |r| (r[1] / 100.0).round() as i32).unwrap_or(0);
            ground.sight = [scrolled as f32 * -100.0, cx.layout_size("site-root").map_or(800.0, |s| s[1])];
        }
        self.ground.set(ground);
    }

    fn see(&self) {
        if self.document.get() {
            let (top, height) = web::visible();
            // Under the header, where the page starts too.
            self.ground.set(Ground { sight: [top, height - 56.0], ..self.ground.get() });
        }
    }

    /// 0 to 1.
    fn random(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1 << 24) as f32
    }

    /// Somewhere in sight to go to from `at`: a crab goes far to the side and little up or down.
    fn somewhere(&mut self, at: [f32; 2]) -> [f32; 2] {
        let Ground { size, sight: [top, height], .. } = self.ground.get();
        let low = (top + 8.0).max(0.0);
        let high = (top + height - SIZE[1] - 8.0).min(size[1] - SIZE[1]).max(low);
        let y = if (low..=high).contains(&at[1]) { at[1] + (self.random() - 0.5) * 320.0 } else { low + self.random() * (high - low) };
        [4.0 + self.random() * (size[0] - SIZE[0] - 8.0).max(0.0), y.clamp(low, high)]
    }

    /// One more comes out of the door. With less motion it is just there, somewhere, and stays.
    pub fn spawn(&mut self, tx: &mut Tx) {
        self.see();
        let door = self.ground.get().door;
        let to = self.somewhere(door);
        let at = if self.motion { door } else { to };
        let pace = 45.0 + 55.0 * self.random();
        let steps = [Live::new(1.0), Live::new(0.0)];
        self.crabs.push(Crab { id: self.next, at, to, pace, rest: 0.0, walked: 0.0, place: Live::new(at), steps });
        self.next += 1;
        if self.crabs.len() > MOST {
            self.crabs.remove(0);
        }
        tx.wake_at(tx.clock());
    }

    /// Moves everyone on by a frame.
    pub fn poll(&mut self, clock: f64, tx: &mut Tx) {
        if self.crabs.is_empty() || !self.motion {
            return;
        }
        self.see();
        // Not a leap after a pause, such as a tab in the background.
        let time = (clock - self.last).clamp(0.0, 0.05) as f32;
        self.last = clock;
        let [top, height] = self.ground.get().sight;
        for i in 0..self.crabs.len() {
            let crab = &mut self.crabs[i];
            let lost = crab.at[1] + SIZE[1] < top || crab.at[1] > top + height;
            if lost {
                // The reader scrolled on: it hurries after them.
                crab.at[1] = crab.at[1].clamp(top - BEHIND, top + height + BEHIND);
            } else if clock < crab.rest {
                continue;
            }
            let [dx, dy] = [crab.to[0] - crab.at[0], crab.to[1] - crab.at[1]];
            let left = dx.hypot(dy);
            let step = crab.pace * time * if lost { 4.0 } else { 1.0 };
            if left <= step.max(1.0) || lost && !(top..top + height).contains(&crab.to[1]) {
                let at = crab.at;
                let (to, rest) = (self.somewhere(at), self.random());
                let crab = &mut self.crabs[i];
                // Half of the time it goes on at once.
                (crab.to, crab.rest) = (to, clock + f64::from((rest - 0.5).max(0.0) * 4.0));
                continue;
            }
            crab.at = [crab.at[0] + dx / left * step, crab.at[1] + dy / left * step];
            crab.walked += step;
            let second = (crab.walked / STRIDE) as u32 % 2 == 1;
            crab.place.set(crab.at);
            crab.steps[0].set(if second { 0.0 } else { 1.0 });
            crab.steps[1].set(if second { 1.0 } else { 0.0 });
        }
        tx.wake_at(clock);
    }
}

/// Ferris in the middle of a step, as pixels: the legs of both sides swing one way and the claws bob, or the other
/// way about. One picture for all of them, which a crowd of shapes would be too slow for.
fn step(dark: bool, second: bool) -> &'static Pixels {
    /// Pixels to a point, as many as a sharp phone has.
    const SHARP: usize = 3;
    static STEPS: OnceLock<[Pixels; 4]> = OnceLock::new();
    let steps = STEPS.get_or_init(|| {
        [(LIGHT, false), (LIGHT, true), (DARK, false), (DARK, true)].map(|(palette, second)| {
            let [wide, tall] = SIZE.map(|v| v as usize * SHARP);
            let mut rgba = vec![0; wide * tall * 4];
            for (x, y, color) in posed(second) {
                let c = [1, 3, 5].map(|at| u8::from_str_radix(&palette[color][at..at + 2], 16).unwrap_or(0));
                let c = [c[0], c[1], c[2], 255];
                for row in (y - TOP) * SHARP..(y - TOP + 1) * SHARP {
                    let at = (row * wide + x * SHARP) * 4;
                    rgba[at..at + SHARP * 4].copy_from_slice(&c.repeat(SHARP));
                }
            }
            let pixels = Pixels::new();
            pixels.set(wide as u32, tall as u32, rgba);
            pixels
        })
    });
    &steps[usize::from(dark) * 2 + usize::from(second)]
}

fn posed(second: bool) -> impl Iterator<Item = (usize, usize, usize)> {
    pictures().swap_remove(0).into_iter().map(move |(x, y, color)| {
        let left = x < COLS / 2;
        let edge = if left { x } else { COLS - 1 - x };
        let raised = usize::from(left == second);
        if y >= 17 && color == 2 && edge <= 10 {
            (if second { x + 1 } else { x - 1 }, y - raised, color)
        } else if y >= 19 && color == 1 && edge <= 12 {
            (if second { x - 1 } else { x + 1 }, y, color)
        } else if is_claw(&(x, y, color)) && y > TOP {
            (x, y - raised, color)
        } else {
            (x, y, color)
        }
    })
}

/// Everyone, over the whole page.
pub fn view(dark: bool, crawl: &Crawl) -> El {
    let crabs = crawl.crabs.iter().map(|crab| {
        let steps = [false, true].map(|second| {
            let drawn = el().w(SIZE[0]).h(SIZE[1]).pixels(step(dark, second));
            drawn.absolute(0.0, 0.0).live_opacity(&crab.steps[usize::from(second)])
        });
        el().key(format!("crab-{}", crab.id))
            .absolute(0.0, 0.0)
            .w(SIZE[0])
            .h(SIZE[1])
            .transition(Transition::none())
            .live_offset(&crab.place)
            .children(steps)
    });
    el().pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0)).a11y_hidden().children(crabs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crawl(motion: bool, sight: [f32; 2]) -> Crawl {
        let crawl = Crawl::new(motion, 7);
        crawl.ground.set(Ground { size: [390.0, 3000.0], door: [170.0, 2700.0], sight });
        crawl
    }

    #[test]
    fn they_stay_on_the_page_and_follow_the_reader() {
        let mut c = crawl(true, [2400.0, 600.0]);
        let mut clock = 1.0;
        for _ in 0..MOST + 5 {
            c.spawn(&mut Tx::default());
        }
        assert_eq!(c.crabs.len(), MOST);
        // Down where they come from, then the reader goes to the top.
        for top in [2400.0, 0.0] {
            c.ground.set(Ground { sight: [top, 600.0], ..c.ground.get() });
            for _ in 0..1200 {
                clock += 0.016;
                c.poll(clock, &mut Tx::default());
                assert!(c.crabs.iter().all(|b| (0.0..=390.0 - SIZE[0]).contains(&b.at[0])));
            }
            assert!(c.crabs.iter().all(|b| (top..top + 600.0).contains(&b.at[1])), "{top}");
        }
        assert!(c.crabs.iter().any(|b| b.walked > 100.0));
    }

    #[test]
    fn with_less_motion_they_are_in_sight_and_stay() {
        let mut c = crawl(false, [2400.0, 600.0]);
        c.spawn(&mut Tx::default());
        let at = c.crabs[0].place.get();
        c.poll(5.0, &mut Tx::default());
        assert!((2400.0..3000.0).contains(&at[1]) && c.crabs[0].place.get() == at);
    }

    #[test]
    fn both_steps_fit_the_picture_and_differ() {
        for second in [false, true] {
            assert!(posed(second).all(|(x, y, _)| x < COLS && (TOP..TOP + SIZE[1] as usize).contains(&y)));
        }
        assert!(posed(false).ne(posed(true)));
    }
}
