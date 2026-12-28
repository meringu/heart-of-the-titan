//! Fights with something else to do than taking everyone down.

use crate::{foes::*, gifts::Relic, math::*, omens::*, sim::*};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Goal {
    /// An ordinary fight: every wave.
    #[default]
    None,
    /// Stand in a circle until it is full.
    Hold,
    /// Break three nests.
    Nests,
    /// Walk with someone who carries a lantern.
    Light,
    /// Catch one creature before it is gone.
    Hunt,
    /// Land few hits.
    Quiet,
}

/// The goals a door can show.
pub const GOALS: [Goal; 5] = [Goal::Hold, Goal::Nests, Goal::Light, Goal::Hunt, Goal::Quiet];

impl Goal {
    /// Name and text.
    pub fn info(self) -> (&'static str, &'static str) {
        match self {
            Goal::None => ("Fight", "Kill every wave of creatures"),
            Goal::Hold => ("Hold the circle", "Stand in the circle until it fills up. It drains while nobody is inside. Once it's full, the creatures leave"),
            Goal::Nests => ("Break the nests", "Three nests keep hatching creatures. Break them all"),
            Goal::Light => ("Protect the light", "Protect a climber with a lantern as she crosses the room. You get 20 marrow if she makes it, or 60 if nothing touches her"),
            Goal::Hunt => ("Catch it", "The marked creature runs away and heals the others. Kill it within 35 seconds for 40 marrow and a better gift"),
            Goal::Quiet => ("Keep it quiet", "Every hit you land makes noise, and getting hit counts as 5. Stay under the line to calm the Titan by 13%"),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Fate {
    #[default]
    Open,
    Reached,
    Missed,
}

/// The goal of the room, and how far it has got.
#[derive(Clone, Debug, Default, Hash)]
pub struct Task {
    pub goal: Goal,
    pub fate: Fate,
    /// Hold: the middle of the circle. Light: where its bearer is.
    pub at: V,
    /// Hold: the size of the circle. Light: how big its bearer is.
    pub radius: i32,
    /// Hold: ticks filled. Nests: how many are broken. Light: distance walked. Quiet: hits heard.
    pub progress: i32,
    /// What `progress` has to reach, or, for Quiet, stay under.
    pub full: i32,
    /// Light: the health of its bearer.
    pub hp: i32,
    pub max: i32,
    /// Light: which way its bearer looks.
    pub face: V,
    /// Hunt: ticks left.
    pub left: u32,
    /// Hunt: the marked creature.
    pub foe: Option<u16>,
    /// Light: the corners of the way still ahead.
    pub(crate) route: Vec<V>,
}

pub const HOLD_TICKS: i32 = 480;
pub const HUNT_TICKS: u32 = 700;
/// Marrow for catching the marked creature, for bringing the light across, and for bringing it unhurt.
pub const HUNT_MARROW: i32 = 40;
pub const LIGHT_MARROW: [i32; 2] = [20, 60];
/// How much a quiet fight calms the Titan, of 1000.
pub const QUIET_CALM: i32 = 130;
/// How often being hit counts in a quiet fight.
pub const QUIET_HURT: i32 = 5;
const LIGHT_SPEED: i32 = 27;

impl Sim {
    pub(crate) fn set_goal(&mut self, goal: Goal) {
        self.run.task = Task { goal, ..Default::default() };
        let start = self.room.start;
        match goal {
            Goal::None => {}
            Goal::Hold => {
                let at = self.roomy(&[start], 5_500, 1_900);
                let k = &mut self.run.task;
                (k.at, k.radius, k.full) = (at, 2_400, HOLD_TICKS);
            }
            Goal::Nests => {
                // One wave at first; the rest hatches.
                let waves = self.run.waves.len();
                self.run.waves.drain(..waves - 1);
                let mut from = vec![start];
                for _ in 0..3 {
                    let at = self.roomy(&from, 5_000, 1_300);
                    from.push(at);
                    self.appear(Foe::Nest, at, None, 30);
                }
                self.run.task.full = 3;
            }
            Goal::Light => {
                let hit = [170, 262, 224, 366][self.run.world.min(3) as usize] * [100, 132, 175][(self.party() - 1).clamp(0, 2) as usize] / 100;
                let from = self.room.keep(start + v(0, 1_100), 420);
                let route = self.room.route(from, self.room.doors[1]);
                let long = route.iter().fold((0, from), |(n, p), q| (n + p.dist(*q), *q)).0;
                let k = &mut self.run.task;
                (k.at, k.radius, k.full, k.face) = (from, 420, long, v(0, 1000));
                k.hp = 2 * hit;
                (k.max, k.route) = (k.hp, route);
            }
            Goal::Hunt => {
                let world = self.run.world.min(3);
                let runs = |f: &Foe| {
                    let i = f.info();
                    i.world == world && i.speed > 0 && i.shell == 0 && i.cost >= 3 && !matches!(i.mind, Mind::Burst | Mind::Burrow | Mind::Bomb | Mind::Steal)
                };
                let all: Vec<Foe> = FOES.iter().copied().filter(runs).collect();
                let kind = all[self.rng.below(all.len() as u32) as usize];
                let at = self.roomy(&[start], 7_000, 900);
                let t = self.appear(kind, at, None, 20);
                let f = self.foe_mut(t).unwrap();
                (f.hp, f.max) = (f.hp * 5 / 2, f.max * 5 / 2);
                let k = &mut self.run.task;
                (k.foe, k.left, k.at) = (Some(t), HUNT_TICKS, at);
            }
            Goal::Quiet => {
                // Measured by how many plain attacks it takes to beat everyone.
                let all: i32 = self.run.waves.iter().flatten().map(|(k, e)| self.hp_of(*k, *e)).sum();
                let hits: i32 = self.heroes.iter().filter(|h| !h.empty).map(|h| h.stats().damage).sum::<i32>() / self.party();
                let spare = [140, 115, 100][(self.party() - 1).clamp(0, 2) as usize];
                self.run.task.full = (all / 100 * spare / hits).max(20);
            }
        }
    }

    /// A place with space around it, away from others.
    fn roomy(&mut self, from: &[V], away: i32, space: i32) -> V {
        let mut rng = self.rng.clone();
        let mut best = (i32::MIN, self.room.start);
        for _ in 0..16 {
            let p = self.room.anywhere(&mut rng, from, away);
            let near = from.iter().map(|f| f.dist(p)).min().unwrap_or(away).min(away);
            let like = near + if self.room.inside(p, space) { 3_000 } else { 0 };
            if like > best.0 {
                best = (like, p);
            }
        }
        self.rng = rng;
        best.1
    }

    /// Whether the goal of this room is still to be reached.
    pub fn task(&self, goal: Goal) -> bool {
        self.run.task.goal == goal && self.run.task.fate == Fate::Open && self.fighting()
    }

    fn task_done(&mut self, reached: bool) {
        self.run.task.fate = if reached { Fate::Reached } else { Fate::Missed };
        let goal = self.run.task.goal;
        self.events.push(Event::Goal { goal, reached });
        self.run.goals[goal as usize - 1][reached as usize] += 1;
        if !reached {
            return;
        }
        let k = &self.run.task;
        let pay = match goal {
            Goal::Light => LIGHT_MARROW[(k.hp == k.max) as usize],
            Goal::Hunt => HUNT_MARROW,
            _ => 0,
        } + if self.omen(Omen::ManyTasks) { TASK_MARROW } else { 0 };
        if goal == Goal::Quiet {
            self.calm(QUIET_CALM);
        }
        self.run.unhurt_lights += (goal == Goal::Light && self.run.task.hp == self.run.task.max) as u16;
        for i in 0..SEATS {
            let pay = pay + if self.heroes[i].has(Relic::TallyStick) { 30 } else { 0 };
            if !self.heroes[i].empty && pay > 0 {
                self.earn(i, pay);
            }
        }
    }

    /// Every creature goes, and no more come.
    fn all_leave(&mut self) {
        self.run.waves.clear();
        for t in self.foes.iter().filter(|f| f.hp > 0).map(|f| f.id).collect::<Vec<_>>() {
            self.leaves(t);
        }
    }

    pub(crate) fn step_task(&mut self) {
        if self.run.task.fate != Fate::Open || self.hush > 0 {
            return;
        }
        match self.run.task.goal {
            Goal::None | Goal::Quiet => {}
            Goal::Hold => {
                let k = &self.run.task;
                let inside = self.heroes.iter().any(|h| h.alive() && h.pos.within(k.at, k.radius));
                let k = &mut self.run.task;
                if inside {
                    k.progress += 1;
                } else if self.run.age.is_multiple_of(2) {
                    k.progress = (k.progress - 1).max(0);
                }
                if self.run.task.progress >= HOLD_TICKS {
                    self.task_done(true);
                    self.all_leave();
                } else if self.run.waves.is_empty() {
                    self.plan_waves();
                }
            }
            Goal::Nests => {
                let left = self.foes.iter().filter(|f| f.kind == Foe::Nest && f.hp > 0).count() as i32;
                self.run.task.progress = 3 - left;
                if left == 0 {
                    self.task_done(true);
                }
            }
            Goal::Light => {
                let alone = self.run.waves.is_empty() && self.foes.iter().all(|f| f.hp <= 0);
                let k = &mut self.run.task;
                if self.run.age < 50 && !alone {
                    return;
                }
                let speed = if alone { 3 * LIGHT_SPEED } else { LIGHT_SPEED };
                if let Some(to) = k.route.first().copied() {
                    let away = to - k.at;
                    if away.len() <= speed {
                        k.at = to;
                        k.route.remove(0);
                    } else {
                        k.at += away.with_len(speed);
                        k.face = away.with_len(1000);
                    }
                    k.progress = (k.progress + speed.min(away.len())).min(k.full);
                }
                if k.route.is_empty() {
                    self.task_done(true);
                    self.all_leave();
                }
            }
            Goal::Hunt => {
                let k = &mut self.run.task;
                k.left -= 1;
                let (left, t) = (k.left, k.foe.unwrap());
                if let Some(at) = self.foe(t).map(|f| f.pos) {
                    self.run.task.at = at;
                    if left == 0 {
                        self.leaves(t);
                        self.task_done(false);
                    }
                } else {
                    self.task_done(true);
                }
            }
        }
    }

    /// The marked creature runs, and heals the others while it does.
    pub(crate) fn hunted(&mut self, t: u16, speed: i32) -> bool {
        if !self.task(Goal::Hunt) || self.run.task.foe != Some(t) {
            return false;
        }
        let kind = self.foe(t).unwrap().kind.info();
        let f = self.foe_mut(t).unwrap();
        f.act = Act::Walk;
        let at = f.pos;
        // Every kind runs equally fast.
        self.flee(t, speed * 160 / kind.speed);
        if self.run.task.left.is_multiple_of(60) && !self.salted() {
            self.events.push(Event::Ring { at });
            for o in self.foes_within(at, 5_000) {
                let o = self.foe_mut(o).unwrap();
                if o.id != t && !o.kind.boss() {
                    o.hp = (o.hp + o.max / 8).min(o.max);
                }
            }
        }
        true
    }

    /// Something in a quiet fight was heard.
    pub(crate) fn heard(&mut self, times: i32) {
        if self.task(Goal::Quiet) {
            self.run.task.progress += times;
            if self.run.task.progress > self.run.task.full {
                self.task_done(false);
            }
        }
    }

    /// Whether `near` holds for the bearer of the light, who is then hurt.
    pub(crate) fn light_hurt(&mut self, amount: i32, near: impl Fn(V) -> bool) -> bool {
        if !self.task(Goal::Light) || amount <= 0 || !near(self.run.task.at) {
            return false;
        }
        let k = &mut self.run.task;
        k.hp = (k.hp - amount).max(0);
        let (at, dead) = (k.at, k.hp == 0);
        self.events.push(Event::LightHurt { at, amount });
        if dead {
            // An ordinary fight from here on.
            self.task_done(false);
        }
        true
    }

    /// When a room is clear, a quiet fight that stayed under its line is won.
    pub(crate) fn end_task(&mut self) {
        if self.task(Goal::Quiet) {
            self.task_done(true);
        }
    }
}
