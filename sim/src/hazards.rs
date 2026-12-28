//! What the ground of each world does by itself. It hurts creatures as well as heroes, and shows itself first.

use crate::{foes::*, gifts::Relic, goals::*, math::*, omens::*, rooms::push_out, run::*, sim::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum HazardKind {
    /// The Shell: loose plates that crack under heroes, fall with whoever stands on them, and come back.
    Plates,
    /// The Lungs: wind that blows one way and then the other.
    Wind,
    /// The Gut: pools of acid that rise and fall.
    Tides,
    /// The Heart: a ring that runs out from the middle at every strong beat.
    Beat,
}
/// The hazard of each world.
pub const HAZARDS: [HazardKind; 4] = [HazardKind::Plates, HazardKind::Wind, HazardKind::Tides, HazardKind::Beat];

impl HazardKind {
    pub fn info(self) -> (&'static str, &'static str) {
        [
            ("Loose plates", "The floor cracks when you step on it. It falls away a second later and comes back after 4 seconds. Falling hurts"),
            ("The breath", "Wind blows everyone and every shot one way, then the other. Arrows on the ground warn you"),
            ("Tides", "Pools of acid grow and shrink. The outer line shows how far they'll reach"),
            ("The strong beat", "Every 13 seconds a ring spreads out from the middle. Get through one of its two gaps"),
        ][self as usize]
    }
}

/// What a plate is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plate {
    Whole,
    /// Falls after this many ticks.
    Cracked(u16),
    /// A hole for this many ticks more. Nobody can walk through it.
    Gone(u16),
}

/// A plate or a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spot {
    pub at: V,
    /// A plate's size, or how far a pool comes when it is highest.
    pub radius: i32,
    /// Only plates change it.
    pub plate: Plate,
    /// Where in its tide a pool is, in ticks ahead of the others.
    pub ahead: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Hazard {
    pub kind: HazardKind,
    /// Plates or pools. Empty for wind and beat.
    pub spots: Vec<Spot>,
    /// The first direction of the wind, or of the gaps of the next ring.
    pub dir: V,
    /// Ticks since the room's fight began.
    pub clock: u32,
}

pub const PLATE_CRACKS: u16 = 20;
pub const PLATE_GONE: u16 = 80;
/// Ticks of calm, of warning and of wind. Then the same the other way.
pub const WIND: [u32; 3] = [110, 30, 60];
/// How far wind carries someone in a tick.
pub const WIND_PUSH: i32 = 95;
pub const TIDE: u32 = 240;
/// Ticks between two strong beats, and of warning before the ring runs.
pub const BEAT: u32 = 260;
pub const BEAT_WARN: u16 = 44;

/// Wind as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wind {
    Calm,
    /// About to blow in this direction, after this many ticks.
    Soon(V, u32),
    /// Blows in this direction for this many ticks more.
    Blows(V, u32),
}

impl Hazard {
    pub fn wind(&self) -> Wind {
        if self.kind != HazardKind::Wind {
            return Wind::Calm;
        }
        let round = WIND.iter().sum::<u32>();
        let dir = if (self.clock / round).is_multiple_of(2) { self.dir } else { -self.dir };
        let now = self.clock % round;
        if now < WIND[0] {
            Wind::Calm
        } else if now < WIND[0] + WIND[1] {
            Wind::Soon(dir, WIND[0] + WIND[1] - now)
        } else {
            Wind::Blows(dir, round - now)
        }
    }

    /// How far a pool reaches now: from a third of its radius up to all of it.
    pub fn reach(&self, spot: &Spot) -> i32 {
        self.reach_at(spot, self.clock)
    }

    pub fn reach_at(&self, spot: &Spot, clock: u32) -> i32 {
        let now = ((clock + spot.ahead as u32) % TIDE) as i32;
        let up = TIDE as i32 / 2 - (now - TIDE as i32 / 2).abs();
        spot.radius / 3 + spot.radius * 2 / 3 * up / (TIDE as i32 / 2)
    }

    /// Where the gaps of beat number `n` lie.
    pub fn gap(&self, n: u32) -> V {
        turned(self.dir, (n * 65 % 360) as i32)
    }
}

/// Percent of a creature's full health that a fall, half a second of acid and a ring take from it.
pub const FALL_SCALD: i32 = 22;
pub const TIDE_SCALD: i32 = 4;
pub const BEAT_SCALD: i32 = 12;

impl Sim {
    /// About half the fights from the second room on have the hazard of their world.
    pub(crate) fn lay_hazard(&mut self) {
        self.hazard = None;
        let always = self.run.omen == Some(Omen::UneasyGround);
        let chance = self.rng.below(2) == 0;
        if !matches!(self.run.kind, RoomKind::Fight | RoomKind::Elite) || !(always || chance && self.run.rooms > if self.setup.first { 2 } else { 1 }) {
            return;
        }
        let kind = HAZARDS[self.run.world.min(3) as usize];
        let dir = turned(v(0, 1000), self.rng.below(360) as i32);
        let mut spots: Vec<Spot> = vec![];
        let (count, low, high, apart) = match kind {
            HazardKind::Plates => (7, 1_300, 1_700, 500),
            HazardKind::Tides => (4, 2_300, 3_000, 900),
            _ => (0, 0, 0, 0),
        };
        // Never at a door, where heroes come in, or where something stands.
        let free: Vec<V> = self.room.doors.iter().chain(&self.room.spots).copied().chain([self.room.start]).collect();
        // Nests stand still, and a circle has to stay a place to stand in.
        let hold = self.run.task.goal == Goal::Hold;
        let free: Vec<V> = free.into_iter().chain(self.foes.iter().filter(|f| f.kind == Foe::Nest).map(|f| f.pos)).collect();
        let circle = self.run.task.at;
        let mut rng = self.rng.clone();
        for _ in 0..count * 6 {
            if spots.len() >= count {
                break;
            }
            let radius = rng.range(low, high);
            let at = self.room.anywhere(&mut rng, &free, radius + 1_200);
            let clear = !(hold && circle.within(at, radius + 2_000))
                && free.iter().all(|p| !p.within(at, radius + 1_200))
                && spots.iter().all(|s| !s.at.within(at, radius + s.radius + apart));
            if clear {
                spots.push(Spot { at, radius, plate: Plate::Whole, ahead: rng.below(TIDE) as u16 });
            }
        }
        if count > 0 && spots.is_empty() {
            // A cramped room: one small one, as far from everything as it goes.
            let at = self.room.anywhere(&mut rng, &free, 4_000);
            spots.push(Spot { at, radius: low, plate: Plate::Whole, ahead: 0 });
        }
        self.rng = rng;
        self.hazard = Some(Hazard { kind, spots, dir, clock: 0 });
    }

    /// The ground hurts hero `i`.
    pub(crate) fn hazard_hurts(&mut self, i: usize, amount: i32) {
        if self.heroes[i].has(Relic::Umbrella) {
            return;
        }
        let more = if self.run.omen == Some(Omen::UneasyGround) { 125 } else { 100 };
        self.hurt(i, amount * more / 100, None);
    }

    /// The ground takes a share of a creature's full health. The nearest hero gets what a kill gives.
    pub(crate) fn scald(&mut self, t: u16, percent: i32) {
        let more = if self.run.omen == Some(Omen::UneasyGround) { 3 } else { 1 };
        let Some(f) = self.foe_mut(t).filter(|f| f.here() && !f.kind.boss()) else { return };
        let share = if f.elite.is_some() { percent / 2 } else { percent };
        let amount = (f.max * share * more / 100).max(1);
        let soaked = amount.min(f.shield);
        f.shield -= soaked;
        f.hp -= amount - soaked;
        let (at, dead) = (f.pos, f.hp <= 0);
        self.events.push(Event::FoeHurt { at, foe: t, amount });
        let near = (0..SEATS).filter(|i| self.heroes[*i].alive()).min_by_key(|i| self.heroes[*i].pos.dist(at));
        if dead && let Some(i) = near.or_else(|| (0..SEATS).find(|i| !self.heroes[*i].empty)) {
            self.run.scalded += 1;
            self.foe_down(i, t, How::Gift);
        }
    }

    pub(crate) fn step_hazard(&mut self) {
        if !self.fighting() || self.hush > 0 {
            return;
        }
        let Some(mut h) = self.hazard.take() else { return };
        h.clock += 1;
        match h.kind {
            HazardKind::Plates => {
                for s in &mut h.spots {
                    self.step_plate(s);
                }
            }
            HazardKind::Wind => {
                if let Wind::Blows(dir, left) = h.wind() {
                    if left == WIND[2] {
                        self.events.push(Event::WindBlows { dir });
                    }
                    let by = dir.with_len(WIND_PUSH);
                    for i in 0..SEATS {
                        if self.heroes[i].alive() && self.heroes[i].dash.is_none() {
                            self.push_hero(i, by);
                        }
                    }
                    for t in self.foes.iter().filter(|f| f.here()).map(|f| f.id).collect::<Vec<_>>() {
                        // Never so hard that a slow one can't walk against it.
                        let most = self.foe(t).unwrap().kind.info().speed / 2;
                        self.shove(t, by.clamp_len(most));
                    }
                    for s in &mut self.shots {
                        s.pos += by;
                    }
                }
            }
            HazardKind::Tides => {
                if h.clock.is_multiple_of(10) {
                    for s in &h.spots {
                        let reach = h.reach(s);
                        for i in 0..SEATS {
                            let o = &self.heroes[i];
                            if o.alive() && o.dash.is_none() && !o.has(Relic::OiledCloak) && o.pos.within(s.at, reach) {
                                self.hazard_hurts(i, 13);
                            }
                        }
                        for f in self.foes_within(s.at, reach) {
                            self.scald(f, TIDE_SCALD);
                        }
                    }
                }
            }
            HazardKind::Beat => {
                if h.clock % BEAT == BEAT / 3 {
                    let at = self.room.open_near(V::ZERO);
                    let reach = 15_000;
                    self.zone(ZoneKind::Ring, None, at, reach, BEAT_WARN, (reach / RING_SPEED) as u16, 34);
                    self.zones.last_mut().unwrap().to = h.gap(h.clock / BEAT);
                    self.events.push(Event::Beat { at });
                }
            }
        }
        self.hazard = Some(h);
    }

    fn step_plate(&mut self, s: &mut Spot) {
        match s.plate {
            Plate::Whole => {
                if self.heroes.iter().any(|h| h.alive() && h.dash.is_none() && h.pos.within(s.at, s.radius)) {
                    s.plate = Plate::Cracked(PLATE_CRACKS);
                    self.events.push(Event::Crack { at: s.at, radius: s.radius });
                }
            }
            Plate::Cracked(left) if left > 1 => s.plate = Plate::Cracked(left - 1),
            Plate::Cracked(_) => {
                s.plate = Plate::Gone(PLATE_GONE);
                self.events.push(Event::PlateFalls { at: s.at, radius: s.radius });
                for i in 0..SEATS {
                    let h = &self.heroes[i];
                    if h.alive() && h.dash.is_none() && h.pos.within(s.at, s.radius) {
                        self.hazard_hurts(i, 30);
                    }
                }
                let on = |f: &&Creature| f.here() && f.kind != Foe::Kite && f.pos.within(s.at, s.radius);
                let on = self.foes.iter().filter(on).filter(|f| !matches!(f.act, Act::Jump { .. }));
                for t in on.map(|f| f.id).collect::<Vec<_>>() {
                    self.scald(t, FALL_SCALD);
                    self.stun(t, 20);
                }
            }
            Plate::Gone(left) => s.plate = if left > 1 { Plate::Gone(left - 1) } else { Plate::Whole },
        }
        if let Plate::Gone(_) = s.plate {
            // Whoever climbs out does so at the edge. A dash or a jump goes over the hole.
            for i in 0..SEATS {
                let h = &self.heroes[i];
                if h.dash.is_none() && !h.empty && h.pos.within(s.at, s.radius) {
                    let p = self.room.keep(push_out(h.pos, s.at, s.radius + 150), HERO_RADIUS);
                    self.heroes[i].pos = p;
                }
            }
            for n in 0..self.foes.len() {
                let f = &self.foes[n];
                let over = matches!(f.act, Act::Jump { .. } | Act::Rush { .. }) || f.kind == Foe::Kite || f.kind.info().speed == 0;
                if f.here() && !over && f.pos.within(s.at, s.radius) {
                    let p = self.room.keep(push_out(f.pos, s.at, s.radius), f.girth());
                    self.foes[n].pos = p;
                }
            }
        }
    }

    /// A ring of the beat runs over creatures that aren't in a gap.
    pub(crate) fn ring_scalds(&mut self, z: &Zone) {
        let now = ring_at(z);
        // Each creature once: in the tick in which the ring gets to it.
        let there = |f: &&Creature| {
            let away = f.pos - z.pos;
            f.here() && (now - RING_SPEED..now).contains(&away.len()) && !in_gap(away, z.to)
        };
        for t in self.foes.iter().filter(there).map(|f| f.id).collect::<Vec<_>>() {
            self.scald(t, BEAT_SCALD);
        }
    }
}
