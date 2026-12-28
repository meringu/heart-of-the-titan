//! Rooms: round chambers grown into each other, with pillars in them, and the grid creatures find their way on.

use crate::{foes::turned, math::*, sim::off_line};

/// A chamber or a pillar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Disc {
    pub at: V,
    pub r: i32,
}

const fn d(x: i32, y: i32, r: i32) -> Disc {
    Disc { at: v(x, y), r }
}

/// The grid covers `-HALF..HALF` both ways, in cells of `CELL`.
pub const CELL: i32 = 600;
pub const HALF: i32 = 16_800;
pub const SIDE: usize = (2 * HALF / CELL) as usize;
const FAR: u16 = u16::MAX;
/// The place of the light among the ways through a room, after those to the heroes.
pub const LIGHT: usize = 3;

#[derive(Clone, Debug, Default)]
pub struct Room {
    /// The ground is everything inside any of these.
    pub chambers: Vec<Disc>,
    pub pillars: Vec<Disc>,
    pub start: V,
    /// Where doors open, left to right.
    pub doors: Vec<V>,
    /// Open spots for a merchant, a nerve or a reward.
    pub spots: Vec<V>,
    /// Cells someone can stand on, all in one piece.
    walkable: Vec<bool>,
    /// One bit for each of the eight neighbours that someone can walk straight to.
    steps: Vec<u8>,
    /// How many cells are cut off from the rest.
    lost: usize,
    /// Steps to each hero and to the light, by cell.
    paths: [Vec<u16>; 4],
    path_from: [usize; 4],
}

fn cell(p: V) -> usize {
    let c = |n: i32| ((n + HALF) / CELL).clamp(0, SIDE as i32 - 1) as usize;
    c(p.y) * SIDE + c(p.x)
}

fn middle(n: usize) -> V {
    v((n % SIDE) as i32 * CELL - HALF + CELL / 2, (n / SIDE) as i32 * CELL - HALF + CELL / 2)
}

pub fn push_out(p: V, centre: V, distance: i32) -> V {
    let away = p - centre;
    if away.len2() >= distance as i64 * distance as i64 {
        return p;
    }
    let away = if away == V::ZERO { v(1, 0) } else { away };
    centre + away.with_len(distance)
}

impl Room {
    /// Where two chambers meet there is no wall, so half the distance to each of them is enough.
    fn within_walls(&self, p: V, radius: i32) -> bool {
        self.chambers.iter().any(|c| p.within(c.at, c.r - radius))
            || self.chambers.iter().filter(|c| p.within(c.at, c.r - radius / 2)).count() >= 2
    }

    pub fn inside(&self, p: V, radius: i32) -> bool {
        self.within_walls(p, radius)
            && self.pillars.iter().all(|c| !p.within(c.at, c.r + radius))
    }

    /// Moves a circle out of pillars and walls.
    pub fn keep(&self, mut p: V, radius: i32) -> V {
        for _ in 0..2 {
            for c in &self.pillars {
                p = push_out(p, c.at, c.r + radius);
            }
            if !self.within_walls(p, radius)
                && let Some(c) = self.chambers.iter().min_by_key(|c| p.dist(c.at) - c.r)
            {
                p = c.at + (p - c.at).with_len(c.r - radius - 10);
            }
        }
        if self.inside(p, radius - 100) {
            return p;
        }
        // Between a pillar and a wall: the nearest place with room enough.
        let near = (1..60).flat_map(|n| (0..24).map(move |a| turned(v(150 * n, 0), a * 15)));
        near.map(|d| p + d).find(|q| self.inside(*q, radius - 50)).unwrap_or(self.start)
    }

    /// Whether something small can fly from `a` to `b`.
    pub fn sees(&self, a: V, b: V) -> bool {
        self.passes(a, b, 0)
    }

    /// Whether something with this radius can go straight from `a` to `b`.
    pub fn passes(&self, a: V, b: V, radius: i32) -> bool {
        let n = a.dist(b) / 200 + 2;
        // A pillar may be touched on the way: whoever does slides along it.
        let free = |p: V| self.within_walls(p, radius) && self.pillars.iter().all(|c| !p.within(c.at, c.r + (radius - 60).max(0)));
        free(a + (b - a).clamp_len(100)) && (1..n).all(|i| free(a + (b - a).scale(i, n)))
    }

    /// The direction something flies on in after it has hit a wall or a pillar at `p`.
    pub fn bounce(&self, p: V, vel: V) -> V {
        let pillar = self.pillars.iter().find(|c| p.within(c.at, c.r)).map(|c| p - c.at);
        let wall = || self.chambers.iter().min_by_key(|c| p.dist(c.at) - c.r).map(|c| c.at - p);
        let n = pillar.or_else(wall).unwrap_or(-vel).with_len(1000);
        let back = (vel.dot(n) * 2 / 1000) as i32;
        if back >= 0 { -vel } else { (vel - n.scale(back, 1000)).with_len(vel.len()) }
    }

    /// The nearest cell someone can stand on.
    pub fn open_near(&self, p: V) -> V {
        if self.walkable[cell(p)] {
            return p;
        }
        let open = || (0..SIDE * SIDE).filter(|n| self.walkable[*n]).map(middle);
        // One that isn't behind a wall, if there is one close by.
        let mut near: Vec<V> = open().filter(|m| m.within(p, 2_400)).collect();
        near.sort_by_key(|m| ((*m - p).len2(), m.x, m.y));
        // Who touches a wall is a little closer to it than their size.
        let to = |radius: i32| near.iter().copied().find(|m| self.passes(p, *m, radius));
        to(400).or_else(|| to(330)).or_else(|| to(260)).or_else(|| to(200)).or_else(|| open().min_by_key(|m| (*m - p).len2())).unwrap_or(V::ZERO)
    }

    /// Any spot at least `away` from each of `from`, or as far as chance finds.
    pub fn anywhere(&self, rng: &mut Rng, from: &[V], away: i32) -> V {
        let mut best = (i32::MIN, self.start);
        for _ in 0..12 {
            let c = self.chambers[rng.below(self.chambers.len() as u32) as usize];
            let p = c.at + v(rng.range(-c.r, c.r), rng.range(-c.r, c.r));
            if !self.inside(p, 800) || !self.reachable(p) {
                continue;
            }
            let near = from.iter().map(|f| f.dist(p)).min().unwrap_or(away);
            if near >= away {
                return p;
            }
            if near > best.0 {
                best = (near, p);
            }
        }
        best.1
    }

    fn reachable(&self, p: V) -> bool {
        self.walkable[cell(p)]
    }

    /// Works out the way to hero `i`, or to the light for `LIGHT`, again if they moved to another cell.
    pub fn find_paths(&mut self, i: usize, to: V) {
        let from = cell(self.open_near(to));
        if self.path_from[i] == from && !self.paths[i].is_empty() {
            return;
        }
        self.path_from[i] = from;
        let mut field = std::mem::take(&mut self.paths[i]);
        flood(&self.steps, from, &mut field);
        self.paths[i] = field;
    }

    /// The direction to walk in from `p` to `to`, where the steps of `i` lead: straight on if a body of this radius fits
    /// through, or else towards the farthest place on the way that it can walk straight to.
    pub fn way(&self, i: usize, p: V, to: V, radius: i32) -> V {
        if self.passes(p, to, radius) {
            return to - p;
        }
        let field = &self.paths[i];
        if field.is_empty() {
            return to - p;
        }
        // The cell close by from which the whole way is shortest: closer with each step, so nobody walks to and fro.
        let (x, y) = ((p.x + HALF) / CELL, (p.y + HALF) / CELL);
        let mut near: Vec<(i32, usize)> = (0..49)
            .map(|k| (x + k % 7 - 3, y + k / 7 - 3))
            .filter(|(x, y)| (0..SIDE as i32).contains(x) && (0..SIDE as i32).contains(y))
            .map(|(x, y)| y as usize * SIDE + x as usize)
            .filter(|n| self.walkable[*n] && field[*n] != FAR)
            .map(|n| (middle(n).dist(p) + field[n] as i32 * CELL / 5, n))
            .collect();
        near.sort_unstable();
        let Some(mut here) = near.iter().map(|n| n.1).find(|n| self.passes(p, middle(*n), radius)) else {
            // Squeezed into a corner: out of it first.
            return self.open_near(p) - p;
        };
        for _ in 0..12 {
            let next = self.neighbours(here).filter(|n| field[*n] < field[here]).min_by_key(|n| (field[*n], *n));
            let Some(n) = next.filter(|n| self.passes(p, middle(*n), radius)) else { break };
            here = n;
        }
        middle(here) - p
    }

    /// Whether there is a way from `p` to where the steps of `i` lead.
    pub fn leads(&self, i: usize, p: V) -> bool {
        self.paths[i].get(cell(self.open_near(p))).is_some_and(|n| *n != FAR)
    }

    /// The same room with more pillars.
    pub fn with(&self, more: impl Iterator<Item = Disc>) -> Room {
        let mut room = Room { paths: Default::default(), ..self.clone() };
        for d in more {
            for n in (0..SIDE * SIDE).filter(|n| middle(*n).within(d.at, d.r + 1_400)) {
                room.walkable[n] &= !middle(n).within(d.at, d.r + 520);
                for (k, (m, _)) in around(n) {
                    if off_line(d.at, middle(n), middle(m)) < d.r + NEEDS {
                        room.steps[n] &= !(1 << k);
                    }
                }
            }
            room.pillars.push(d);
        }
        room
    }
}

impl Room {
    /// The corners of a way from one place to another, the last one being `to`.
    pub fn route(&self, from: V, to: V) -> Vec<V> {
        let mut field = vec![];
        flood(&self.steps, cell(self.open_near(to)), &mut field);
        let mut cells = vec![];
        let mut n = cell(self.open_near(from));
        while field[n] > 0 && field[n] < FAR {
            let next = self.neighbours(n).min_by_key(|m| (field[*m], *m)).unwrap();
            n = next;
            cells.push(middle(n));
        }
        cells.push(to);
        let (mut out, mut at, mut next) = (vec![], from, 0);
        while next < cells.len() {
            // As far as one can see from here.
            let far = (next..cells.len()).rev().find(|k| self.passes(at, cells[*k], 420)).unwrap_or(next);
            at = cells[far];
            out.push(at);
            next = far + 1;
        }
        out
    }
}

/// The neighbours of a cell, each with its number and what the step costs.
fn around(n: usize) -> impl Iterator<Item = (usize, (usize, u16))> {
    let (x, y) = ((n % SIDE) as i32, (n / SIDE) as i32);
    const ALL: [(i32, i32, u16); 8] =
        [(1, 0, 5), (-1, 0, 5), (0, 1, 5), (0, -1, 5), (1, 1, 7), (1, -1, 7), (-1, 1, 7), (-1, -1, 7)];
    ALL.into_iter().enumerate().filter_map(move |(k, (dx, dy, cost))| {
        let (x, y) = (x + dx, y + dy);
        let ok = x >= 0 && y >= 0 && x < SIDE as i32 && y < SIDE as i32;
        ok.then(|| (k, (y as usize * SIDE + x as usize, cost)))
    })
}

/// How much room a step needs on both sides.
const NEEDS: i32 = 490;

impl Room {
    fn neighbours(&self, n: usize) -> impl Iterator<Item = usize> + '_ {
        around(n).filter(move |(k, _)| self.steps[n] & 1 << k != 0).map(|(_, (m, _))| m)
    }

    /// Finds the cells to stand on and the steps between them. Two cells can both be free with a corner between them.
    fn connect(&mut self) {
        self.walkable = (0..SIDE * SIDE).map(|n| self.inside(middle(n), 520)).collect();
        let free = |a: V, b: V| (1..8).all(|k| self.inside(a + (b - a).scale(k, 8), NEEDS));
        let step = |n: usize, m: usize| self.walkable[n] && self.walkable[m] && free(middle(n), middle(m));
        self.steps = (0..SIDE * SIDE).map(|n| around(n).filter(|(_, (m, _))| step(n, *m)).map(|(k, _)| 1 << k).sum()).collect();
    }

    /// Adds a pillar. The grid becomes what `connect` would make of it, but only the cells close by are looked at.
    fn block(&mut self, d: Disc) {
        self.pillars.push(d);
        let near: Vec<usize> = (0..SIDE * SIDE).filter(|n| middle(*n).within(d.at, d.r + 520 + 2 * CELL)).collect();
        for n in &near {
            self.walkable[*n] &= !middle(*n).within(d.at, d.r + 520);
        }
        for n in near {
            let a = middle(n);
            for (k, (m, _)) in around(n) {
                let free = |i: i32| !(a + (middle(m) - a).scale(i, 8)).within(d.at, d.r + NEEDS);
                if !(self.walkable[n] && self.walkable[m] && (1..8).all(free)) {
                    self.steps[n] &= !(1 << k);
                }
            }
        }
    }

    /// Whatever can't be reached from the start is no place to stand on.
    fn cut_off(&mut self) {
        let mut field = vec![];
        flood(&self.steps, cell(self.start), &mut field);
        self.lost = 0;
        for (w, f) in self.walkable.iter_mut().zip(field) {
            if *w && f == FAR {
                *w = false;
                self.lost += 1;
            }
        }
    }
}

/// Fills `field` with the distance to `from`: a queue that visits cells again when it finds a shorter way.
fn flood(steps: &[u8], from: usize, field: &mut Vec<u16>) {
    field.clear();
    field.resize(SIDE * SIDE, FAR);
    field[from] = 0;
    let mut queue = std::collections::VecDeque::from([from]);
    while let Some(n) = queue.pop_front() {
        let here = field[n];
        for (k, (m, cost)) in around(n) {
            if steps[n] & 1 << k != 0 && here + cost < field[m] {
                field[m] = here + cost;
                queue.push_back(m);
            }
        }
    }
}

/// The plans rooms are made from. Chance mirrors them, moves their parts and adds pillars.
fn plan(n: u32) -> (Vec<Disc>, Vec<Disc>) {
    match n {
        // One wide chamber.
        0 => (vec![d(0, 0, 9_000)], vec![]),
        // Two chambers with a waist.
        1 => (vec![d(0, -5_500, 6_800), d(0, 5_500, 6_800)], vec![]),
        // A ring around a great pillar.
        2 => (vec![d(0, 0, 9_800)], vec![d(0, 0, 3_000)]),
        // A bend to the side.
        3 => (vec![d(-2_500, -6_500, 5_800), d(3_000, 0, 5_600), d(-2_000, 6_500, 6_000)], vec![]),
        // A cross.
        4 => (vec![d(0, 0, 5_400), d(-6_000, 0, 4_400), d(6_000, 0, 4_400), d(0, -6_500, 5_000), d(0, 6_500, 5_000)], vec![]),
        // A long gallery with pillars down the middle.
        5 => (vec![d(0, -8_000, 6_000), d(0, -2_500, 6_300), d(0, 3_000, 6_300), d(0, 8_000, 6_000)], vec![d(0, -4_500, 1_300), d(0, 1_500, 1_300)]),
        // Three chambers around a middle.
        6 => (vec![d(0, 1_000, 5_000), d(0, -6_800, 5_200), d(-5_800, 5_200, 4_900), d(5_800, 5_200, 4_900)], vec![]),
        // A moon.
        7 => (vec![d(-1_000, -7_500, 5_000), d(-4_200, -2_500, 5_000), d(-4_200, 3_000, 5_000), d(-500, 7_500, 5_200), d(2_500, 0, 4_600)], vec![d(1_800, 300, 2_100)]),
        // Two lanes that meet at both ends.
        8 => (vec![d(0, -8_200, 5_000), d(-4_600, -2_800, 4_300), d(4_600, -2_800, 4_300), d(-4_600, 3_000, 4_300), d(4_600, 3_000, 4_300), d(0, 8_200, 5_000)], vec![]),
        // A wide hall with four pillars.
        9 => (vec![d(-3_000, 0, 8_000), d(3_000, 0, 8_000), d(0, -4_000, 7_000), d(0, 4_000, 7_000)], vec![d(-4_000, -3_500, 1_200), d(4_000, -3_500, 1_200), d(-4_000, 3_500, 1_200), d(4_000, 3_500, 1_200)]),
        // A flask: narrow below, wide above.
        10 => (vec![d(0, -9_000, 4_400), d(0, -4_500, 4_400), d(0, 3_000, 8_200)], vec![d(0, 3_600, 1_500)]),
        // Steps.
        _ => (vec![d(-4_800, -7_500, 5_200), d(-1_600, -2_500, 5_200), d(1_600, 2_500, 5_200), d(4_800, 7_500, 5_200)], vec![]),
    }
}
pub const PLANS: u32 = 12;

/// A fight room.
pub fn fight(rng: &mut Rng) -> Room {
    let which = rng.below(PLANS);
    let (chambers, pillars) = plan(which);
    let flip = if rng.below(2) == 0 { 1 } else { -1 };
    let mut room = Room::default();
    for c in &chambers {
        let at = v(c.at.x * flip, c.at.y) + v(rng.range(-500, 500), rng.range(-400, 400));
        room.chambers.push(Disc { at, r: c.r + rng.range(-200, 500) });
    }
    for c in &pillars {
        room.pillars.push(Disc { at: v(c.at.x * flip, c.at.y), r: c.r + rng.range(-200, 200) });
    }
    room.connect();
    // The grid before anything is cut off from it.
    let mut grid = (room.walkable.clone(), room.steps.clone());
    settle(&mut room);
    // More pillars, only where the room stays in one piece with space to pass.
    let more = if pillars.is_empty() { 3 + rng.below(4) } else { rng.below(3) };
    for _ in 0..more * 3 {
        if room.pillars.len() as u32 >= more + pillars.len() as u32 {
            break;
        }
        let r = rng.range(650, 1_500);
        let c = room.chambers[rng.below(room.chambers.len() as u32) as usize];
        let at = c.at + v(rng.range(-c.r, c.r), rng.range(-c.r, c.r));
        let clear = room.inside(at, 0)
            && room.pillars.iter().all(|o| at.dist(o.at) > o.r + r + 2_000)
            && !at.within(room.start, r + 2_600)
            && room.doors.iter().all(|p| !at.within(*p, r + 2_600));
        if clear {
            let mut with = room.clone();
            (with.walkable, with.steps) = grid.clone();
            with.block(Disc { at, r });
            let more = (with.walkable.clone(), with.steps.clone());
            settle(&mut with);
            if with.whole() {
                (room, grid) = (with, more);
            }
        }
    }
    room.spots.clear();
    find_spots(&mut room, rng);
    room
}

/// A boss's hall: wide and open.
pub fn hall(pillars: &[Disc]) -> Room {
    let chambers = vec![d(0, 0, 10_800), d(0, -4_500, 8_000), d(0, 4_500, 8_000)];
    let mut room = Room { chambers, pillars: pillars.to_vec(), ..Default::default() };
    finish(&mut room);
    room.spots = vec![v(0, 0), v(-3_500, -2_000), v(3_500, -2_000)];
    room
}

/// Where every run begins, at the foot of the rope: small, and straight ahead to its one door in the middle.
pub fn entrance() -> Room {
    let mut room = Room { chambers: vec![d(0, -2_200, 4_300), d(0, 2_200, 4_300)], ..Default::default() };
    finish(&mut room);
    room.spots = vec![v(0, -1_300), v(0, 2_000)];
    room
}

/// A quiet place without creatures.
pub fn nook(rng: &mut Rng) -> Room {
    let chambers = vec![
        d(0, -4_200, 5_000 + rng.range(-300, 300)),
        d(rng.range(-900, 900), 0, 6_000),
        d(0, 4_200, 5_000 + rng.range(-300, 300)),
    ];
    let mut room = Room { chambers, ..Default::default() };
    finish(&mut room);
    room.spots = vec![v(0, 600), v(-3_200, 0), v(3_200, 0)];
    room
}

fn find_spots(room: &mut Room, rng: &mut Rng) {
    for _ in 0..40 {
        if room.spots.len() >= 4 {
            return;
        }
        let from: Vec<V> = room.spots.iter().chain(&room.doors).copied().chain([room.start]).collect();
        let p = room.anywhere(rng, &from, 3_500);
        if room.inside(p, 1_100) && from.iter().all(|f| f.dist(p) > 2_200) {
            room.spots.push(p);
        }
    }
    if room.spots.is_empty() {
        room.spots.push(room.open_near(v(0, 0)));
    }
}

fn finish(room: &mut Room) {
    room.connect();
    settle(room);
}

fn settle(room: &mut Room) {
    // Come in at the bottom, leave at the top.
    let low = room.chambers.iter().copied().min_by_key(|c| c.at.y - c.r).unwrap();
    let high = room.chambers.iter().copied().max_by_key(|c| c.at.y + c.r).unwrap();
    room.start = room.open_near(low.at + v(0, -low.r + 1_700));
    room.cut_off();
    let k = high.r as i64;
    room.doors = [-52, 0, 52, -84, 84]
        .map(|a: i64| {
            // Around the top of the highest chamber: a hundredth of its radius across.
            let up = (10_000 - a * a).isqrt();
            high.at + v((k * a / 100) as i32, (k * up / 100) as i32)
        })
        .map(|p| high.at + (p - high.at).with_len(high.r - 900))
        .to_vec();
    room.paths = Default::default();
    room.path_from = [usize::MAX; 4];
}

impl Room {
    /// Whether the room is in one piece, but for a few corners, and leads from the start to its doors.
    pub fn whole(&self) -> bool {
        self.lost < 10 && self.walkable[cell(self.start)] && self.doors[..3].iter().all(|d| self.inside(*d, 450) && self.walkable[cell(self.open_near(*d))])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rooms_are_whole() {
        let mut rng = Rng::new(1);
        for n in 0..3_000 {
            let r = fight(&mut rng);
            assert!(r.whole(), "room {n}");
            assert!(!r.spots.is_empty() && r.spots.iter().all(|s| r.inside(*s, 450)), "room {n}");
            assert!(r.start.dist(r.doors[1]) > 9_000, "room {n}");
            // Pillars came one by one, and the grid is as if they had all been there.
            let mut again = r.clone();
            finish(&mut again);
            assert!(again.walkable == r.walkable && again.steps == r.steps && again.lost == r.lost && again.start == r.start, "room {n}");
            assert!(r.chambers.iter().all(|c| c.at.x.abs() + c.r < HALF && c.at.y.abs() + c.r < HALF), "room {n}");
        }
        for _ in 0..100 {
            assert!(nook(&mut rng).whole() && entrance().whole());
        }
        assert!(hall(&[]).whole());
    }
}
