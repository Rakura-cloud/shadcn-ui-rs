//! The landing page's picture: some 700 rust-coloured squares that stand together as Ferris, then regroup as a
//! button, a switch, a chart and a calendar. They make room for the pointer. A press flips the switch, and
//! moves on from any other picture to the next one.
//!
//! Every square is one element whose place and colour are [`Live`] values, so the runtime springs them on its own
//! and the view is not rebuilt while they move. The pictures are drawn in `swarm.txt`; [`pose`] is what each one does.
//!
//! Ferris is redrawn in squares from Karen Rustad Tölva's original (CC0, https://rustacean.net).

use rune::color::hex;
use rune::{Color, El, Live, Spring, Tx, el, memo};

use super::State;

/// A picture's size in squares, and the distance between two of them in points.
pub const COLS: usize = 46;
const ROWS: usize = 30;
const STEP: f32 = 12.0;
pub const W: f32 = COLS as f32 * STEP;
const H: f32 = ROWS as f32 * STEP;
const SIDE: f32 = 10.0;
/// How far around the pointer the squares step aside.
const REACH: f32 = 72.0;

const ART: &str = include_str!("swarm.txt");
const NAMES: [&str; 5] = ["Ferris", "Button", "Switch", "Chart", "Calendar"];
const SWITCH: usize = 2;
/// Seconds a switch flipped by hand stays so before the pictures go on.
const HELD: f64 = 5.0;
/// A picture forms, then plays its move twice: whether it is in its [`pose`], and the seconds that stays.
const BEATS: [(bool, f64); 5] = [(false, 1.8), (true, 0.5), (false, 0.5), (true, 0.5), (false, 1.2)];

/// `0` to `4` are the rusts, `5` the mouse arrow, `6` Ferris's eyes and mouth.
pub const DARK: [&str; 7] = ["#5a4238", "#8a3a1c", "#c4501a", "#e0763a", "#f3c9a4", "#fafafa", "#24130c"];
pub const LIGHT: [&str; 7] = ["#b9a196", "#96401f", "#c4501a", "#dd7434", "#fbe3cd", "#171717", "#2b140b"];

/// A square of a picture: column, row, colour.
pub type Cell = (usize, usize, usize);

struct Square {
    cell: Cell,
    at: Live<[f32; 2]>,
    color: Live<Color>,
}

pub struct Swarm {
    squares: Vec<Square>,
    picture: usize,
    beat: usize,
    playing: bool,
    /// It goes through the pictures once and rests on Ferris; a press for the next one ends that, and plays only this one.
    tour: bool,
    /// When the next beat is due; zero for a picture that is still to form.
    next: f64,
    visible: bool,
    motion: bool,
    dark: Option<bool>,
}

/// The cells of every picture.
pub fn pictures() -> Vec<Vec<Cell>> {
    let cells = |art: &str| -> Vec<Cell> {
        art.lines()
            .enumerate()
            .flat_map(|(y, line)| line.bytes().enumerate().filter(|(_, b)| *b != b' ').map(move |(x, b)| (x, y, usize::from(b - b'0'))))
            .collect()
    };
    let mut pictures: Vec<Vec<Cell>> = ART.split("\n=\n").map(cells).collect();
    // The switch's track goes on under its thumb, which slides over it.
    let track: Vec<Cell> = pictures[2].iter().filter(|c| c.2 == 4).map(|(x, y, _)| (*x, *y, 0)).collect();
    pictures[2].extend(track);
    pictures
}

/// Ferris's claws with their arms, from the shoulder up.
pub fn is_claw((x, y, _): &Cell) -> bool {
    *y < 18 && !(9..COLS - 9).contains(x)
}

fn place([x, y]: [f32; 2]) -> [f32; 2] {
    [x * STEP, y * STEP]
}

/// Where a cell of a picture goes, and its colour, when the picture makes its move. Whole parts move, so they keep
/// their shape: Ferris raises the claws, the button goes down, the switch flips, the bars sort themselves, and the
/// calendar picks another day.
fn pose(picture: usize, (x, y, color): Cell) -> ([f32; 2], usize) {
    let (fx, fy) = (x as f32, y as f32);
    match picture {
        0 if is_claw(&(x, y, color)) => {
            // About the shoulder, the right claw as the left one's mirror image.
            let side = if x < 9 { 1.0 } else { -1.0 };
            let (sin, cos) = (side * 0.28_f32).sin_cos();
            let shoulder = [(COLS - 1) as f32 / 2.0 - side * 14.5, 18.0];
            let (dx, dy) = (fx - shoulder[0], fy - shoulder[1]);
            ([shoulder[0] + dx * cos - dy * sin, shoulder[1] + dx * sin + dy * cos], color)
        }
        1 => ([fx, fy + 0.6], if color == 2 { 1 } else { color }),
        2 if color == 4 => ([fx + 18.0, fy], color),
        2 => ([fx, fy], 2),
        3 if y < 27 => {
            const RANK: [usize; 6] = [1, 3, 2, 5, 4, 0];
            let bar = (x - 2) / 7;
            ([(x + RANK[bar] * 7 - bar * 7) as f32, fy], color)
        }
        4 if color == 3 => ([fx + 6.0, fy + 5.0], color),
        4 if (31..34).contains(&x) && (21..23).contains(&y) => ([fx - 6.0, fy - 5.0], color),
        _ => ([fx, fy], color),
    }
}

/// A square's own number, 0 to 1, unlike its neighbours'.
fn noise(i: usize) -> f32 {
    let h = (i as u32 ^ 0x9e37).wrapping_mul(0x85eb_ca6b);
    let h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    (h >> 16) as f32 / 65536.0
}

impl Swarm {
    pub fn new(motion: bool) -> Swarm {
        let count = pictures().iter().map(Vec::len).max().unwrap_or(0);
        let squares = (0..count)
            // Loose all over the stage until the page is on screen.
            .map(|i| [noise(i) * COLS as f32, noise(i + count) * ROWS as f32])
            .map(|at| Square { cell: (at[0] as usize, 0, 2), at: Live::new(place(at)), color: Live::new(Color::TRANSPARENT) })
            .collect();
        let mut swarm =
            Swarm { squares, picture: 0, beat: 0, playing: motion, tour: motion, next: 0.0, visible: false, motion, dark: None };
        if !motion {
            swarm.regroup();
        }
        swarm
    }

    /// Gives every square a cell of the current picture, and sends it there.
    fn regroup(&mut self) {
        // What lies over the rest, the thumb and the mouse arrow, goes to the squares drawn last. The others cross over
        // from left to right, as one wave. A picture with fewer cells than there are squares has some cells twice.
        let (mut over, mut cells): (Vec<Cell>, Vec<Cell>) =
            pictures().swap_remove(self.picture).into_iter().partition(|c| matches!((self.picture, c.2), (1, 5) | (2, 4)));
        over.sort_unstable();
        cells.sort_unstable();
        let split = self.squares.len() - over.len();
        let (under, last) = self.squares.split_at_mut(split);
        let mut under: Vec<&mut Square> = under.iter_mut().collect();
        under.sort_by_key(|s| s.cell);
        let count = under.len();
        for (n, square) in under.into_iter().enumerate() {
            square.cell = cells[n * cells.len() / count];
        }
        for (square, cell) in last.iter_mut().zip(over) {
            square.cell = cell;
        }
        self.settle();
        self.paint();
    }

    /// A square's place, in cells, and colour in the current beat.
    fn now(&self, square: &Square) -> ([f32; 2], usize) {
        let (x, y, color) = square.cell;
        if BEATS[self.beat].0 { pose(self.picture, square.cell) } else { ([x as f32, y as f32], color) }
    }

    /// Every square to its cell.
    fn settle(&self) {
        for s in &self.squares {
            if self.motion {
                s.at.set(place(self.now(s).0))
            } else {
                s.at.snap(place(self.now(s).0))
            };
        }
    }

    fn paint(&self) {
        let palette = if self.dark == Some(true) { DARK } else { LIGHT };
        for s in &self.squares {
            s.color.set(hex(palette[self.now(s).1]).unwrap_or(Color::TRANSPARENT));
        }
    }

    fn show(&mut self, picture: usize) {
        (self.picture, self.beat, self.next) = (picture, 0, 0.0);
        (self.playing, self.tour) = (self.motion, false);
        self.regroup();
    }

    /// A press on the picture: the switch flips, any other makes room for the next one.
    fn press(&mut self, clock: f64) {
        let on = BEATS[self.beat].0;
        // Without motion nothing goes on by itself, so a second press has to leave the switch.
        if self.picture != SWITCH || on && !self.motion {
            return self.show((self.picture + 1) % NAMES.len());
        }
        // The last beats in either state: left alone, it turns off and the pictures go on from there.
        self.beat = if on { 4 } else { 3 };
        (self.next, self.tour) = (clock + HELD, self.motion);
        self.playing = self.motion;
        self.settle();
        self.paint();
    }

    /// The squares near the pointer step aside.
    fn part(&self, x: f32, y: f32) {
        if !self.motion {
            return;
        }
        for s in &self.squares {
            let [left, top] = place(self.now(s).0);
            let (dx, dy) = (left + SIDE / 2.0 - x, top + SIDE / 2.0 - y);
            let far = dx.hypot(dy).max(1.0);
            let push = (REACH - far).max(0.0) * 0.8 / far;
            s.at.set([left + dx * push, top + dy * push]);
        }
    }

    /// Plays the next beat when it is due; true when it did.
    pub fn poll(&mut self, clock: f64, dark: bool, tx: &mut Tx) -> bool {
        if self.dark != Some(dark) {
            self.dark = Some(dark);
            // Not before the first picture: the squares are unseen until then.
            if !(self.tour && self.next == 0.0) {
                self.paint();
            }
        }
        if !self.playing || !self.visible {
            return false;
        }
        if clock < self.next {
            tx.wake_at(self.next);
            return false;
        }
        if self.next > 0.0 {
            self.beat = (self.beat + 1) % BEATS.len();
            if self.beat == 0 {
                if self.tour {
                    self.picture = (self.picture + 1) % NAMES.len();
                }
                self.tour &= self.picture != 0;
                self.playing = self.tour;
            }
        }
        if self.beat == 0 {
            self.regroup();
        } else {
            self.settle();
            self.paint();
        }
        self.next = clock + BEATS[self.beat].1;
        tx.wake_at(self.next);
        true
    }
}

/// The picture, `width` points wide.
pub fn view(s: &Swarm, width: f32) -> El {
    let k = width / W;
    // On the way to a picture each square has its own pace; within one they share it, or its parts would come apart.
    let alone = s.beat == 0;
    let switch = s.picture == SWITCH;
    let stage = memo("swarm", (alone, switch), || {
        let squares = s.squares.iter().enumerate().map(|(i, square)| {
            let spring = if alone { Spring::new(0.55 + 0.6 * noise(i), 0.18) } else { Spring::new(0.45, 0.2) };
            el().absolute(0.0, 0.0)
                .w(SIDE)
                .h(SIDE)
                .live_offset(square.at.smooth(spring))
                .live_fill(square.color.smooth(Spring::new(0.5, 0.0)))
        });
        el().w(W)
            .h(H)
            .children(squares)
            .label(if switch { "Flip the switch" } else { "Next picture" })
            .on_press_tx(|s: &mut State, tx: &mut Tx| {
                s.swarm.press(tx.clock());
                tx.wake_at(s.swarm.next);
            })
            .on_pointer_move_local(|s: &mut State, p, tx| {
                s.swarm.part(p.x, p.y);
                tx.live_only();
            })
            .on_hover_change(|s: &mut State, over: bool, tx: &mut Tx| {
                if !over {
                    s.swarm.settle();
                }
                tx.live_only();
            })
            .on_visible(|s: &mut State, on: bool, tx: &mut Tx| {
                s.swarm.visible = on;
                tx.wake_at(tx.clock());
            })
    });
    // `scale` leaves the layout size and works about the centre: put the full-size stage's centre on the box's.
    el().w(width).h(H * k).child(el().absolute((width - W) / 2.0, H * (k - 1.0) / 2.0).scale(k).child(stage))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn every_picture_fits_the_stage_and_moves_without_losing_a_square() {
        let pictures = pictures();
        assert_eq!(pictures.len(), NAMES.len());
        for (i, cells) in pictures.iter().enumerate() {
            assert!(cells.len() > 300, "{}", NAMES[i]);
            assert!(cells.iter().all(|(x, y, c)| *x < COLS && *y < ROWS && *c < DARK.len()), "{}", NAMES[i]);
            let posed: Vec<([f32; 2], usize)> = cells.iter().map(|c| pose(i, *c)).collect();
            assert!(posed.iter().zip(cells).any(|((at, _), c)| *at != [c.0 as f32, c.1 as f32]), "{} moves", NAMES[i]);
            // No two squares of one colour end up on each other.
            let places: BTreeSet<([i32; 2], usize)> = posed.iter().map(|(at, c)| (at.map(|v| (v * 100.0).round() as i32), *c)).collect();
            assert_eq!(places.len(), cells.len(), "{}", NAMES[i]);
        }
        assert!(DARK.iter().chain(&LIGHT).all(|c| hex(c).is_some()));
    }

    #[test]
    fn one_round_fills_every_cell_and_ends_on_ferris() {
        let mut s = Swarm::new(true);
        s.visible = true;
        let (mut clock, mut seen) = (1.0, BTreeSet::new());
        while s.playing {
            assert!(s.poll(clock, true, &mut Tx::default()));
            seen.insert(s.picture);
            let want: BTreeSet<Cell> = pictures().swap_remove(s.picture).into_iter().collect();
            assert_eq!(s.squares.iter().map(|q| q.cell).collect::<BTreeSet<Cell>>(), want, "{}", NAMES[s.picture]);
            clock = s.next;
        }
        assert_eq!((seen.len(), s.picture, s.beat), (NAMES.len(), 0, 0));
    }

    #[test]
    fn a_press_flips_the_switch_which_moves_on_when_left_alone() {
        let mut s = Swarm::new(true);
        s.visible = true;
        s.show(SWITCH);
        for (i, on) in [true, false, true].into_iter().enumerate() {
            let clock = 10.0 + i as f64;
            s.press(clock);
            assert_eq!((s.picture, BEATS[s.beat].0), (SWITCH, on));
            assert!(!s.poll(clock + HELD - 0.1, true, &mut Tx::default()), "it stays that way");
        }
        while s.playing {
            s.poll(s.next, true, &mut Tx::default());
        }
        assert_eq!((s.picture, s.beat), (0, 0), "through the rest of the pictures to Ferris");
        s.press(99.0);
        assert_eq!(s.picture, 1);
    }

    #[test]
    fn presses_alone_get_past_the_switch_without_motion() {
        let mut s = Swarm::new(false);
        let mut seen = Vec::new();
        for _ in 0..6 {
            s.press(1.0);
            seen.push((s.picture, BEATS[s.beat].0));
        }
        assert_eq!(seen, [(1, false), (2, false), (2, true), (3, false), (4, false), (0, false)]);
    }
}
