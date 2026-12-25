//! A small Ferris that looks out from behind things now and then: a card, a code block, the headline, the header.
//! It pops up, waves, and goes away by itself after a while; a press sends it away at once. It then turns up
//! somewhere else, only ever at a place the reader can see. Someone who asked for less motion never meets it.

use std::sync::OnceLock;

use rune::color::hex;
use rune::{Color, Cursor, El, Live, Path, Shape, Spring, Tx, canvas, el};

use super::State;
use super::swarm::{COLS, Cell, DARK, LIGHT, is_claw, pictures};

/// One of Ferris's squares in points, and the rows that show above the edge: down to the mouth.
const SIDE: f32 = 2.0;
const W: f32 = COLS as f32 * SIDE;
pub const H: f32 = 19.0 * SIDE;
/// The empty rows over Ferris in the drawing.
const TOP: usize = 3;
/// Seconds: on a page before the first visit, up when nobody presses, and away after that or after a press.
const FIRST: f64 = 4.0;
const STAY: f64 = 6.0;
const AWAY: f64 = 12.0;
const SHOOED: f64 = 30.0;

/// Places on a page. A docs page numbers its own by block, from [`BLOCKS`].
pub const HEADER: usize = 0;
pub const HEADLINE: usize = 1;
pub const CODE: usize = 2;
pub const FOOTER: usize = 3;
pub const CARDS: usize = 4;
pub const BLOCKS: usize = 10;

/// A place on a page: the page's `Route::id`, and the number above.
type Spot = (usize, usize);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Step {
    Away,
    /// Mounted out of sight, for a frame to draw it there first.
    Hidden,
    /// Up; the claws go up and down four times before it rests.
    Up(u8),
    Ducking,
}

pub struct Peek {
    seen: Vec<Spot>,
    at: Option<Spot>,
    last: Option<Spot>,
    step: Step,
    /// When the next step is due; zero on a page just opened.
    due: f64,
    away: f64,
    offset: Live<[f32; 2]>,
    motion: bool,
}

impl Peek {
    pub fn new(motion: bool) -> Peek {
        Peek { seen: Vec::new(), at: None, last: None, step: Step::Away, due: 0.0, away: AWAY, offset: Live::new([0.0, H]), motion }
    }

    /// The reader went to another page.
    pub fn leave(&mut self) {
        *self = Peek::new(self.motion);
    }

    fn duck(&mut self, clock: f64, away: f64) {
        self.offset.set([0.0, H]);
        (self.step, self.due, self.away) = (Step::Ducking, clock + 0.5, away);
    }

    /// Takes the next step when it is due; true when the view has to change. `pick` chooses among the places in sight.
    pub fn poll(&mut self, clock: f64, pick: u32, tx: &mut Tx) -> bool {
        if !self.motion {
            return false;
        }
        if self.due == 0.0 {
            self.due = clock + FIRST;
        }
        let mut changed = false;
        if clock >= self.due {
            match self.step {
                Step::Away => {
                    // Not the same place twice in a row, unless it is the only one.
                    let mut spots: Vec<Spot> = self.seen.iter().copied().filter(|s| Some(*s) != self.last).collect();
                    if spots.is_empty() {
                        spots.clone_from(&self.seen);
                    }
                    if spots.is_empty() {
                        self.due = clock + 2.0;
                    } else {
                        self.at = Some(spots[pick as usize % spots.len()]);
                        self.last = self.at;
                        self.offset.snap([0.0, H]);
                        (self.step, self.due) = (Step::Hidden, clock + 0.05);
                        changed = true;
                    }
                }
                Step::Hidden => {
                    self.offset.set([0.0, 0.0]);
                    (self.step, self.due) = (Step::Up(0), clock + 0.8);
                }
                Step::Up(n) if n < 4 => {
                    (self.step, self.due) = (Step::Up(n + 1), clock + if n == 3 { STAY } else { 0.3 });
                    changed = true;
                }
                Step::Up(_) => self.duck(clock, AWAY),
                Step::Ducking => {
                    self.at = None;
                    (self.step, self.due) = (Step::Away, clock + self.away);
                    changed = true;
                }
            }
        }
        tx.wake_at(self.due);
        changed
    }
}

/// Ferris's body, left claw and right claw, in the light and the dark page's colours.
fn parts(dark: bool) -> &'static [Shape; 3] {
    static PARTS: OnceLock<[[Shape; 3]; 2]> = OnceLock::new();
    &PARTS.get_or_init(|| {
        [LIGHT, DARK].map(|palette| {
            let ferris = pictures().swap_remove(0);
            let shape = |part: &dyn Fn(&Cell) -> bool| {
                let mut paths = vec![Path::new(); palette.len()];
                for (x, y, color) in ferris.iter().filter(|c| part(c)) {
                    let (x, y) = (*x as f32 * SIDE, (*y - TOP) as f32 * SIDE);
                    let path = std::mem::take(&mut paths[*color]);
                    paths[*color] =
                        path.move_to([x, y]).line_to([x + SIDE, y]).line_to([x + SIDE, y + SIDE]).line_to([x, y + SIDE]).close();
                }
                let colors = palette.map(|c| hex(c).unwrap_or(Color::TRANSPARENT));
                paths.iter().zip(colors).fold(Shape::new(), |s, (path, color)| s.fill_path(path, color)).view_box(W, FULL)
            };
            [shape(&|c| !is_claw(c)), shape(&|c| is_claw(c) && c.0 < COLS / 2), shape(&|c| is_claw(c) && c.0 >= COLS / 2)]
        })
    })[usize::from(dark)]
}

/// The whole drawing's height; what is under [`H`] is cut off by the edge it stands behind.
const FULL: f32 = 27.0 * SIDE;

/// A window [`W`] by [`H`] for Ferris to look out of, empty most of the time: its lower side goes on the edge to
/// look out from behind. `hang` turns it over, for an edge to hang down from.
pub fn window(s: &State, dark: bool, place: usize, hang: bool) -> El {
    let spot = (s.route.id(), place);
    let peek = &s.peek;
    let ferris = (peek.at == Some(spot)).then(|| {
        let [body, left, right] = parts(dark);
        let part = |shape: &Shape| canvas(shape.clone()).absolute(0.0, 0.0).w(W).h(FULL);
        let wave = if matches!(peek.step, Step::Up(1 | 3)) { 0.28 } else { 0.0 };
        let claw = |shape: &Shape, x: f32, angle: f32| {
            part(shape).origin(x / COLS as f32, 15.5 * SIDE / FULL).rotate(angle).rotate_motion(Spring::new(0.3, 0.2))
        };
        el().absolute(0.0, 0.0)
            .w(W)
            .h(H)
            .live_offset(peek.offset.smooth(Spring::new(0.45, 0.25)))
            .child(part(body))
            .child(claw(left, 9.0, wave))
            .child(claw(right, 37.0, -wave))
            .cursor(Cursor::Pointer)
            .focusable(false)
            .on_press_tx(|s: &mut State, tx: &mut Tx| {
                if matches!(s.peek.step, Step::Up(_)) {
                    s.peek.duck(tx.clock(), SHOOED);
                    tx.wake_at(s.peek.due);
                }
            })
    });
    let window = el().w(W).h(H).clip_rounded(0.0).a11y_hidden().children(ferris);
    let window = if hang { window.rotate(std::f32::consts::PI) } else { window };
    window.on_visible(move |s: &mut State, on: bool, tx: &mut Tx| {
        s.peek.seen.retain(|at| *at != spot);
        if on {
            s.peek.seen.push(spot);
        }
        tx.live_only();
    })
}

/// `child` with a window on its top edge, `right` points from its right end. `top` is the child's own top margin.
pub fn behind(s: &State, dark: bool, place: usize, right: f32, top: f32, child: El) -> El {
    el().w_full().child(child).child(el().pin(None, Some(top - H), Some(right), None).child(window(s, dark, place, false)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(p: &mut Peek, clock: &mut f64, until: Step) {
        for _ in 0..20 {
            p.poll(*clock, 7, &mut Tx::default());
            if p.step == until {
                return;
            }
            *clock = p.due;
        }
        panic!("never got to {until:?}, still {:?}", p.step);
    }

    #[test]
    fn it_shows_up_only_where_the_reader_looks_and_moves_on() {
        let (mut p, mut clock) = (Peek::new(true), 1.0);
        for _ in 0..5 {
            p.poll(clock, 0, &mut Tx::default());
            clock = p.due;
        }
        assert_eq!((p.step, p.at), (Step::Away, None), "nothing in sight");
        p.seen = vec![(0, 1), (0, 2)];
        run(&mut p, &mut clock, Step::Up(4));
        let first = p.at;
        run(&mut p, &mut clock, Step::Ducking);
        run(&mut p, &mut clock, Step::Away);
        assert_eq!(p.at, None);
        clock = p.due;
        run(&mut p, &mut clock, Step::Up(0));
        assert!(p.at.is_some() && p.at != first);
    }

    #[test]
    fn a_press_keeps_it_away_longer_and_less_motion_keeps_it_away_for_good() {
        let (mut p, mut clock) = (Peek::new(true), 1.0);
        p.seen = vec![(0, 1)];
        run(&mut p, &mut clock, Step::Up(0));
        p.duck(clock, SHOOED);
        run(&mut p, &mut clock, Step::Away);
        assert!(p.at.is_none() && (p.due - clock - SHOOED).abs() < 1e-6);
        let mut still = Peek::new(false);
        still.seen = vec![(0, 1)];
        assert!(!still.poll(1e6, 0, &mut Tx::default()) && still.at.is_none());
    }
}
