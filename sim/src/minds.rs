//! What creatures and bosses do each tick.

use crate::{foes::*, goals::*, math::*, omens::*, sim::*};

/// How many creatures may be about to attack at the same moment, for each hero.
const TOKENS: usize = 5;
/// Ticks until a Moulter comes out of its egg.
const EGG_TICKS: i32 = 100;

impl Sim {
    /// The full health of a creature that comes now.
    pub(crate) fn hp_of(&self, kind: Foe, elite: Option<Trait>) -> i32 {
        let (world, depth) = (self.run.world.min(3) as usize, self.setup.depth as i32);
        let on = |n: i32| (depth >= n) as i32;
        let mut hp = kind.info().hp as i64;
        if !kind.boss() {
            hp = hp * [143, 280, 336, 640][world] / 100;
            // Later rooms of a world are harder than its first.
            hp = hp * (100 + 6 * self.run.step as i64) / 100;
        }
        hp = hp * [100, 195, 285][(self.party() - 1).clamp(0, 2) as usize] / 100;
        hp = hp * (100 + 12 * on(1) + 25 * on(18) + if kind.boss() { 25 * on(5) } else { 0 }) as i64 / 100;
        if elite.is_some() {
            hp = hp * (260 + 80 * on(10)) as i64 / 100;
        }
        hp = match self.run.omen {
            Some(Omen::Giants) if !kind.boss() => hp * 170 / 100,
            Some(Omen::ThinShells) => hp * 70 / 100,
            Some(Omen::ThickShells) => hp * 135 / 100,
            _ => hp,
        };
        hp as i32
    }

    /// Someone has a bag of salt, so creatures can't heal or get shields.
    pub(crate) fn salted(&self) -> bool {
        self.heroes.iter().any(|h| h.has(crate::gifts::Relic::SaltBag))
    }

    pub(crate) fn appear(&mut self, kind: Foe, at: V, elite: Option<Trait>, delay: u16) -> u16 {
        let info = kind.info();
        let (world, depth) = (self.run.world.min(3) as usize, self.setup.depth as i32);
        let on = |n: i32| (depth >= n) as i32;
        let hp = self.hp_of(kind, elite);
        let mut damage = info.damage;
        if !kind.boss() {
            damage = damage * [170, 262, 224, 366][world] / 100;
        }
        damage = damage * (100 + 12 * on(2) + 25 * on(15)) / 100;
        damage = damage * [100, 132, 175][(self.party() - 1).clamp(0, 2) as usize] / 100;
        if elite.is_some() {
            damage = damage * 125 / 100;
        }
        if self.easy_room() {
            damage /= 2;
        }
        damage = match self.run.omen {
            Some(Omen::Giants) if !kind.boss() => damage * 130 / 100,
            Some(Omen::ThinShells) => damage * 130 / 100,
            Some(Omen::ThickShells) => damage * 70 / 100,
            _ => damage,
        };
        let id = self.id() as u16;
        let turn = if self.rng.below(2) == 0 { 1 } else { -1 };
        let cd = 10 + self.rng.below(30) as i32;
        self.foes.push(Creature {
            id,
            kind,
            pos: self.room.keep(at, info.radius),
            face: v(0, -1000),
            hp,
            max: hp,
            damage,
            act: Act::Appear(delay.max(1)),
            cd: if kind.boss() { 40 } else { cd },
            shield: if elite == Some(Trait::Armoured) && !self.salted() { hp / 3 } else { 0 },
            elite,
            burn: 0,
            burn_by: 0,
            chill: 0,
            frozen: 0,
            venom: 0,
            venom_by: 0,
            venom_ticks: 0,
            stun: 0,
            slow: 0,
            cursed: 0,
            held: 0,
            hurried: 0,
            fresh: true,
            turn,
            boss: BossMind::default(),
            damped: 0,
        });
        self.events.push(Event::FoeAppear { at, kind });
        id
    }

    pub(crate) fn spit(&mut self, t: Option<u16>, at: V, dir: V, speed: i32, damage: i32, shot: Shot) {
        if self.shots.iter().filter(|s| s.by.is_none()).count() >= 90 {
            return;
        }
        let id = self.id();
        let foe = t.and_then(|t| self.foes.iter().find(|f| f.id == t)).map(|f| (f.id, f.kind));
        self.shots.push(Projectile {
            id,
            shot,
            by: None,
            pos: at,
            vel: dir.with_len(speed),
            damage,
            life: 110,
            bounces: 0,
            foe,
            how: How::Gift,
            hit: vec![],
            trap: false,
            back: Back::No,
        });
    }

    pub(crate) fn spit_around(&mut self, t: Option<u16>, at: V, count: i32, turn: i32, damage: i32, shot: Shot) {
        self.events.push(Event::FoeShot { at });
        for n in 0..count {
            self.spit(t, at, turned(v(0, 1000), n * 360 / count + turn), 200, damage, shot);
        }
    }

    /// The hero a creature at `at` goes for, or something that draws it: index and place.
    pub(crate) fn prey(&self, at: V) -> Option<(Option<usize>, V)> {
        let lure = self.helpers.iter().filter(|h| {
            matches!(h.kind, HelperKind::Lantern | HelperKind::Bell | HelperKind::Doll) && h.pos.within(at, 7_000) && h.life > 0 && self.room.sees(at, h.pos)
        });
        if let Some(h) = lure.min_by_key(|h| h.pos.dist(at)) {
            return Some((None, h.pos));
        }
        let hero = (0..SEATS).filter(|i| self.seen(*i)).map(|i| (self.heroes[i].pos.dist(at), i)).min();
        // Light draws those who are closer to it than to a hero.
        let light = self.run.task.at;
        if self.task(Goal::Light) && light.within(at, hero.map_or(6_000, |h| h.0.min(6_000))) {
            return Some((None, light));
        }
        hero.map(|(_, i)| (Some(i), self.heroes[i].pos))
    }

    /// The direction in which `f` gets to its prey at `at`, around walls.
    fn way_to(&self, f: &Creature, hero: Option<usize>, at: V) -> V {
        // Lanterns, bells and dolls draw only those who see them.
        let light = self.task(Goal::Light) && at == self.run.task.at;
        match hero.or(light.then_some(crate::rooms::LIGHT)) {
            Some(i) => self.room.way(i, f.pos, at, f.girth()),
            None if self.room.passes(f.pos, at, f.girth()) => at - f.pos,
            None => self.room.route(f.pos, at)[0] - f.pos,
        }
    }

    /// The pace of everything creatures do, in percent.
    fn pace(&self) -> i32 {
        let quick = if self.omen(Omen::QuickBlood) { 35 } else { 0 };
        100 + quick + if self.wake_stage() >= 1 { 8 } else { 0 } + if self.setup.depth >= 12 { 10 } else { 0 }
    }

    pub(crate) fn step_foes(&mut self) {
        let ids: Vec<u16> = self.foes.iter().map(|f| f.id).collect();
        for t in ids {
            if self.foe(t).is_none() {
                continue;
            }
            self.step_ills(t);
            let Some(f) = self.foe_mut(t) else { continue };
            if let Act::Appear(left) = f.act {
                f.act = if left <= 1 { Act::Walk } else { Act::Appear(left - 1) };
                continue;
            }
            if self.hush > 0 {
                continue;
            }
            let f = self.foe_mut(t).unwrap();
            if f.frozen > 0 {
                continue;
            }
            if f.stun > 0 {
                f.stun -= 1;
                continue;
            }
            if f.kind.boss() {
                self.step_boss(t);
            } else {
                self.step_foe(t);
            }
        }
    }

    fn step_foe(&mut self, t: u16) {
        self.elite_ways(t);
        let pace = self.pace();
        let quick = if self.setup.depth >= 8 { 110 } else { 100 };
        let f = self.foe(t).unwrap().clone();
        let info = f.kind.info();
        let swift = if f.elite == Some(Trait::Swift) { 140 } else { 100 };
        let cold = if f.chill > 0 { 100 - f.chill.min(60) * 2 / 3 } else { 100 };
        let mut speed = info.speed * pace / 100 * swift / 100 * cold / 100;
        if f.slow > 0 {
            speed = speed * 60 / 100;
        }
        if f.hurried > 0 {
            speed = speed * 140 / 100;
        }
        if f.held > 0 {
            speed = 0;
        }
        if f.venom > 0 {
            speed = speed * (100 - self.heroes[f.venom_by as usize].gift(crate::gifts::Gift::Weakness).min(60)) / 100;
        }
        if self.hunted(t, speed) || self.own_ways(t, speed) {
            return;
        }
        match f.act {
            Act::Appear(_) => return,
            Act::Walk => {}
            Act::Warn { ticks, aim } => {
                let act = Act::Warn { ticks: ticks - 1, aim };
                self.foe_mut(t).unwrap().act = act;
                if ticks <= 1 {
                    self.foe_mut(t).unwrap().act = Act::Walk;
                    self.strike(t, aim);
                }
                return;
            }
            Act::Rush { ticks, dir, hit } => {
                let to = self.room.keep(f.pos + dir, f.girth());
                let mut hit = hit;
                for i in 0..SEATS {
                    let near = self.heroes[i].alive() && self.heroes[i].pos.within(to, f.radius() + HERO_RADIUS + 100);
                    if near && hit & (1 << i) == 0 {
                        hit |= 1 << i;
                        self.hurt(i, f.damage, Some((t, f.kind)));
                        self.push_hero(i, dir.with_len(900));
                    }
                }
                if hit & 8 == 0 && self.light_hurt(f.damage, |p| p.within(to, f.radius() + HERO_RADIUS + 100)) {
                    hit |= 8;
                }
                let stuck = to.dist(f.pos) < dir.len() / 3;
                if let Some(f) = self.foe_mut(t) {
                    f.pos = to;
                    f.act = if ticks <= 1 || stuck { Act::Walk } else { Act::Rush { ticks: ticks - 1, dir, hit } };
                    if stuck {
                        // Dazed by the wall: a moment to hit it.
                        f.stun = f.stun.max(22);
                    }
                }
                return;
            }
            Act::Jump { ticks, total, from, to } => {
                let k = total - ticks + 1;
                let f = self.foe_mut(t).unwrap();
                f.pos = from + (to - from).scale(k, total);
                f.act = if ticks <= 1 { Act::Walk } else { Act::Jump { ticks: ticks - 1, total, from, to } };
                return;
            }
            Act::Under { ticks } => {
                let f = self.foe_mut(t).unwrap();
                f.act = if ticks <= 1 { Act::Walk } else { Act::Under { ticks: ticks - 1 } };
                return;
            }
        }
        let f = self.foe_mut(t).unwrap();
        f.cd = (f.cd - 1).max(0);
        let ready = f.cd == 0;
        let f = f.clone();
        let Some((hero, at)) = self.prey(f.pos) else { return };
        let away = at - f.pos;
        let distance = away.len();
        let sees = self.room.sees(f.pos, at);
        let goal = self.way_to(&f, hero, at);
        let far = matches!(
            info.mind,
            Mind::Shoot(..) | Mind::Heal | Mind::Guard | Mind::Call(_) | Mind::Lob | Mind::Turret(_) | Mind::Web | Mind::Hook | Mind::Drum | Mind::Sweep
        );
        if ready && distance <= info.reach + HERO_RADIUS && (sees || matches!(info.mind, Mind::Burrow | Mind::Lob | Mind::Web)) && self.may_attack(t) {
            let mut aim = away;
            // Shooters aim a little ahead of someone who is walking.
            if let (Some(i), Mind::Shoot(..)) = (hero, info.mind) {
                let h = &self.heroes[i];
                if h.moving && f.turn > 0 {
                    aim += h.face.with_len(h.speed()).scale(distance, 420);
                }
            }
            let every = info.every * 100 / (quick * swift / 100);
            let f = self.foe_mut(t).unwrap();
            f.cd = every + (t % 7) as i32;
            if away != V::ZERO {
                f.face = away.with_len(1000);
            }
            f.act = Act::Warn { ticks: info.warn, aim };
            self.events.push(Event::FoeWarn { foe: t });
            self.telegraph(t, aim, at);
            return;
        }
        if info.speed == 0 {
            if away != V::ZERO {
                self.foe_mut(t).unwrap().face = away.with_len(1000);
            }
            return;
        }
        // Where to walk.
        let mut step = if far && sees {
            let (near, wide) = (info.reach * 55 / 100, info.reach * 85 / 100);
            if distance < near {
                -away
            } else if distance > wide {
                goal
            } else {
                away.left() * f.turn as i32
            }
        } else if sees && distance < info.reach * 7 / 10 {
            // Close enough, but not its turn: circle.
            away.left() * f.turn as i32
        } else {
            goal
        };
        step = step.with_len(speed);
        // Room for the others.
        let mut others = V::ZERO;
        for o in &self.foes {
            if o.id != t && o.here() {
                let room = o.radius() + f.radius() + 150;
                if o.pos.within(f.pos, room) {
                    let a = f.pos - o.pos;
                    let a = if a == V::ZERO { v(if o.id > t { 60 } else { -60 }, 10) } else { a };
                    others += a.with_len(70);
                }
            }
        }
        let mut others = others.clamp_len(130);
        // They push aside, but never stop anyone.
        let against = others.dot(step) / step.len().max(1) as i64 + step.len() as i64 / 2;
        if against < 0 {
            others = others - step.with_len(against as i32);
        }
        let p = self.room.keep(f.pos + step + others, f.girth());
        let turn_back = p.dist(f.pos) < speed / 4;
        let f = self.foe_mut(t).unwrap();
        if step != V::ZERO {
            // Those with a hard front turn slowly, so walking around them works.
            let want = if distance < info.reach { away } else { step };
            f.face = if info.shell > 0 {
                (f.face.with_len(1000) + want.with_len(140)).with_len(1000)
            } else {
                want.with_len(1000)
            };
        }
        f.pos = p;
        if turn_back {
            f.turn = -f.turn;
        }
    }

    /// What some creatures do instead of walking up and attacking. Returns whether that was all for this tick.
    fn own_ways(&mut self, t: u16, speed: i32) -> bool {
        let f = self.foe_mut(t).unwrap();
        match f.kind.info().mind {
            Mind::Shut(_) => {
                f.boss.left = f.boss.left.saturating_sub(1);
                false
            }
            Mind::Nest => {
                f.boss.wait += 1;
                let (at, hatches) = (f.pos, f.boss.wait % f.kind.info().every == 40);
                if hatches && self.foes.len() < 10 + 4 * self.party() as usize {
                    let kind = self.hatchling();
                    let turn = self.rng.below(360) as i32;
                    let p = self.room.keep(at + turned(v(1_700, 0), turn), 400);
                    self.appear(kind, p, None, 14);
                }
                true
            }
            Mind::Egg => {
                f.boss.wait += 1;
                if f.boss.wait >= EGG_TICKS {
                    // Whatever comes out of it doesn't lay another.
                    f.hp = 0;
                    let at = f.pos;
                    self.events.push(Event::FoeGone { at, kind: Foe::Egg });
                    self.appear(Foe::Moulter, at, None, 4);
                    self.foes.last_mut().unwrap().boss.index = 1;
                }
                true
            }
            Mind::Steal if f.boss.index > 0 => {
                f.boss.wait -= 1;
                if f.boss.wait <= 0 {
                    self.leaves(t);
                } else {
                    f.act = Act::Walk;
                    self.flee(t, speed);
                }
                true
            }
            Mind::Bomb => {
                self.fly(t, speed);
                true
            }
            _ => false,
        }
    }

    /// A creature goes away without dying.
    pub(crate) fn leaves(&mut self, t: u16) {
        let Some(f) = self.foe_mut(t) else { return };
        f.hp = 0;
        let (at, kind) = (f.pos, f.kind);
        self.events.push(Event::FoeGone { at, kind });
    }

    /// Away from everyone, along walls if need be.
    pub(crate) fn flee(&mut self, t: u16, speed: i32) {
        let f = self.foe(t).unwrap();
        let (pos, face, r) = (f.pos, f.face, f.girth());
        let near = |p: V| self.heroes.iter().filter(|h| h.alive()).map(|h| h.pos.dist(p)).min().unwrap_or(0);
        let mut best = (i32::MIN, V::ZERO);
        for n in 0..16 {
            let dir = turned(v(0, 1000), n * 45 / 2);
            // How far it can run this way.
            let free = (1..=5).take_while(|n| self.room.inside(pos + dir.with_len(n * 700), r)).count() as i32;
            if free == 0 {
                continue;
            }
            // It goes on the way it goes rather than turning back and forth.
            let like = near(pos + dir.with_len(free * 700)) + near(pos + dir.with_len(900)) + free * 150 + (dir.dot(face) / 1_500) as i32;
            if like > best.0 {
                best = (like, dir);
            }
        }
        let p = self.room.keep(pos + best.1.with_len(speed), r);
        let f = self.foe_mut(t).unwrap();
        f.pos = p;
        if best.1 != V::ZERO {
            f.face = best.1;
        }
    }

    /// Over heroes' heads in wide turns, dropping seeds.
    fn fly(&mut self, t: u16, speed: i32) {
        let f = self.foe(t).unwrap();
        let (pos, r, damage) = (f.pos, f.radius(), f.damage);
        let mut face = f.face.with_len(1000);
        let prey = self.prey(pos).map(|p| p.1);
        if let Some(at) = prey {
            let away = at - pos;
            if away != V::ZERO {
                face = (face + away.with_len(if away.len() > 3_500 { 170 } else { 45 })).with_len(1000);
            }
        }
        if !self.room.inside(pos + face.with_len(1_300), r) {
            face = turned(face, 40 * f.turn as i32);
        }
        let p = self.room.keep(pos + face.with_len(speed), r);
        let f = self.foe_mut(t).unwrap();
        (f.pos, f.face) = (p, face);
        f.cd -= 1;
        if f.cd <= 0 {
            f.cd = f.kind.info().every;
            if prey.is_some_and(|at| at.within(p, 5_000)) {
                self.zone_of(t, ZoneKind::Slam, p, 1_050, 19, 1, damage);
            }
        }
    }

    /// A pilferer's bite landed on hero `i`.
    pub(crate) fn steal(&mut self, t: u16, i: usize) {
        let take = self.heroes[i].marrow.min(12);
        let Some(f) = self.foe_mut(t) else { return };
        if take <= 0 || f.boss.index > 0 {
            return;
        }
        (f.boss.index, f.boss.left, f.boss.wait) = (take as u8, i as u8, 180);
        self.heroes[i].marrow -= take;
        self.events.push(Event::Stolen { hero: i as u8, amount: take });
    }

    /// Only a few at once attack each hero, so a crowd stays readable.
    fn may_attack(&self, t: u16) -> bool {
        let busy = self.foes.iter().filter(|f| f.id != t && matches!(f.act, Act::Warn { .. })).count();
        busy < TOKENS * self.party() as usize
    }

    fn elite_ways(&mut self, t: u16) {
        let f = self.foe(t).unwrap();
        let Some(way) = f.elite else { return };
        let (at, max, damage) = (f.pos, f.max, f.damage);
        let beat = (self.tick + t as u32) % 240;
        match way {
            Trait::Burning if beat.is_multiple_of(12) => {
                self.zone_of(t, ZoneKind::Flame, at, 850, 12, 70, 8 + damage / 6);
            }
            Trait::Mending | Trait::Armoured if self.salted() => {}
            Trait::Mending if beat.is_multiple_of(20) => {
                let f = self.foe_mut(t).unwrap();
                f.hp = (f.hp + max / 90).min(max);
            }
            Trait::Armoured if beat == 0 => {
                // Slow enough for someone alone with a weak weapon.
                let f = self.foe_mut(t).unwrap();
                f.shield = f.shield.max(max / 6);
            }
            Trait::Stormy if beat % 120 == 30 => {
                if let Some((_, to)) = self.prey(at) {
                    self.zone_of(t, ZoneKind::Slam, to, 1_500, 22, 1, damage);
                }
            }
            _ => {}
        }
    }

    /// Shows on the ground what is about to happen.
    fn telegraph(&mut self, t: u16, aim: V, at: V) {
        let f = self.foe(t).unwrap();
        let (info, pos, r, damage) = (f.kind.info(), f.pos, f.radius(), f.damage);
        let warn = info.warn as u16;
        match info.mind {
            Mind::Burst => self.zone_of(t, ZoneKind::Slam, pos, 2_000, warn + 1, 1, damage),
            Mind::Lob => {
                self.zone_of(t, ZoneKind::Slam, at, 1_500, warn + 14, 1, damage);
                self.zone_of(t, ZoneKind::Acid, at, 1_500, warn + 14, 70, damage / 4);
            }
            Mind::Burrow => {
                self.zone_of(t, ZoneKind::Slam, at, 1_300, warn + 16, 1, damage);
                let f = self.foe_mut(t).unwrap();
                f.pos = at;
                f.act = Act::Under { ticks: warn as i32 + 16 };
            }
            Mind::Leap => {
                let to = self.room.keep(pos + aim, r);
                self.zone_of(t, ZoneKind::Slam, to, r + 900, warn + 9, 1, damage);
                self.zones.last_mut().unwrap().bound = true;
            }
            Mind::Web => self.zone_of(t, ZoneKind::Web, at, 1_700, warn + 6, 160, 0),
            Mind::Hook => {
                self.zone_of(t, ZoneKind::Line, pos, 480, warn, 1, damage);
                let z = self.zones.last_mut().unwrap();
                (z.to, z.bound) = (pos + aim.with_len(info.reach + 600), true);
            }
            Mind::Sweep => {
                // One line after the other; it stands still until the last one has landed.
                let side = f.turn as i32;
                for n in 0..3 {
                    self.zone_of(t, ZoneKind::Line, pos, 560, warn + 10 * n as u16, 1, damage);
                    let z = self.zones.last_mut().unwrap();
                    (z.to, z.bound) = (pos + turned(aim, (n - 1) * 26 * side).with_len(info.reach + 1_000), true);
                }
                self.foe_mut(t).unwrap().act = Act::Warn { ticks: info.warn + 20, aim };
            }
            Mind::Bite | Mind::Steal => {
                let front = pos + aim.clamp_len(info.reach);
                self.zone_of(t, ZoneKind::Slam, front, 520 + r, warn, 1, damage);
                self.zones.last_mut().unwrap().bound = true;
            }
            // Only those this close are hurt. The wind reaches further.
            Mind::Blow => self.zone_of(t, ZoneKind::Slam, pos, 2_600, warn, 1, damage),
            _ => {}
        }
    }

    /// The warning is over.
    fn strike(&mut self, t: u16, aim: V) {
        let f = self.foe(t).unwrap().clone();
        let (info, at) = (f.kind.info(), f.pos);
        match info.mind {
            Mind::Shoot(count, apart) => {
                self.events.push(Event::FoeShot { at });
                for n in 0..count as i32 {
                    let turn = (2 * n - count as i32 + 1) * apart as i32 / 2;
                    self.spit(Some(t), at, turned(aim, turn), 290, f.damage, Shot::Spit);
                }
            }
            Mind::Turret(count) => {
                let turn = self.rng.below(60) as i32;
                self.spit_around(Some(t), at, count as i32, turn, f.damage, Shot::Spit);
            }
            Mind::Charge => {
                let dir = aim.with_len(560);
                self.foe_mut(t).unwrap().act = Act::Rush { ticks: 13, dir, hit: 0 };
            }
            Mind::Leap => {
                let to = self.room.keep(at + aim, f.girth());
                self.foe_mut(t).unwrap().act = Act::Jump { ticks: 9, total: 9, from: at, to };
            }
            Mind::Burst => {
                if let Some(f) = self.foe_mut(t) {
                    f.hp = 0;
                }
                self.events.push(Event::FoeDown { at, kind: f.kind, elite: f.elite.is_some() });
            }
            Mind::Heal | Mind::Guard if self.salted() => {}
            Mind::Heal => {
                let hurt = self.foes.iter().filter(|o| o.id != t && o.here() && o.hp < o.max && o.pos.within(at, 7_000));
                if let Some(o) = hurt.min_by_key(|o| o.hp * 100 / o.max).map(|o| o.id) {
                    let o = self.foe_mut(o).unwrap();
                    let more = if o.kind.boss() { o.max / 40 } else { o.max * 3 / 10 };
                    o.hp = (o.hp + more).min(o.max);
                    let to = o.pos;
                    self.events.push(Event::Boom { at: to, radius: 700, by: None, paint: Paint::Spore });
                }
            }
            Mind::Guard => {
                for o in self.foes_within(at, 5_000) {
                    if o != t {
                        let o = self.foe_mut(o).unwrap();
                        o.shield = o.shield.max(o.max / 6);
                    }
                }
                self.events.push(Event::Ring { at });
            }
            Mind::Call(kind) => {
                // It runs out after five calls.
                let calls = self.foe(t).map_or(9, |f| f.boss.index);
                if self.foes.len() < 26 && calls < 5 {
                    self.foe_mut(t).unwrap().boss.index += 1;
                    for n in 0..3 {
                        let p = self.room.keep(at + turned(v(1_300, 0), n * 120), 300);
                        self.appear(kind, p, None, 14);
                    }
                }
            }
            Mind::Blow => self.gust(at, 1_500, true, 6_000),
            Mind::Shut(count) => {
                self.events.push(Event::FoeShot { at });
                for n in 0..count as i32 {
                    self.spit(Some(t), at, turned(aim, (2 * n - count as i32 + 1) * 9), 230, f.damage, Shot::Spit);
                }
                // Open for two seconds in all.
                self.foe_mut(t).unwrap().boss.left = 40 - info.warn as u8;
            }
            Mind::Drum => {
                for o in self.foes_within(at, 6_000) {
                    let o = self.foe_mut(o).unwrap();
                    if o.id != t && !o.kind.boss() {
                        o.hurried = 60;
                        // One drummer doesn't set off another.
                        if !matches!(o.kind.info().mind, Mind::Drum) {
                            o.cd = 0;
                        }
                    }
                }
                self.events.push(Event::Ring { at });
            }
            _ => {}
        }
    }

    /// A small creature of this world, as nests hatch them.
    fn hatchling(&mut self) -> Foe {
        let small: &[Foe] = match self.run.world {
            0 => &[Foe::Mite, Foe::Mite, Foe::Spitter],
            1 => &[Foe::Gnat, Foe::Gnat, Foe::Clinger],
            2 => &[Foe::Maggot, Foe::Maggot, Foe::Leech],
            _ => &[Foe::Half, Foe::Half, Foe::Lancer],
        };
        small[self.rng.below(small.len() as u32) as usize]
    }

    pub(crate) fn push_hero(&mut self, i: usize, by: V) {
        let h = &self.heroes[i];
        if h.has(crate::gifts::Relic::HeavySoles) || h.storm > 0 || h.down {
            return;
        }
        let p = self.room.keep(h.pos + by, HERO_RADIUS);
        self.heroes[i].pos = p;
    }

    /// Wind that pushes heroes away or pulls them in.
    fn gust(&mut self, at: V, by: i32, out: bool, reach: i32) {
        self.events.push(Event::Gust { at, out });
        for i in 0..SEATS {
            let away = self.heroes[i].pos - at;
            if self.heroes[i].alive() && away.len() < reach {
                let dir = if away == V::ZERO { v(0, -1) } else { away };
                self.push_hero(i, if out { dir.with_len(by) } else { -dir.with_len(by.min(away.len())) });
            }
        }
    }

    // ---- bosses ----

    fn step_boss(&mut self, t: u16) {
        let f = self.foe(t).unwrap().clone();
        let phase = match f.hp * 3 / f.max.max(1) {
            2.. => 0,
            1 => 1,
            _ => 2,
        };
        if phase > f.boss.phase {
            self.land(t);
            let f = self.foe_mut(t).unwrap();
            f.boss.phase = phase;
            f.boss.left = 0;
            f.boss.index = 0;
            f.cd = 45;
            f.act = Act::Walk;
            let at = f.pos;
            self.events.push(Event::Phase { foe: t });
            // Everything of the old phase goes, with a push.
            self.shots.retain(|s| s.by.is_some());
            self.zones.retain(|z| z.by.is_some());
            self.gust(at, 1_800, true, 6_000);
            if self.setup.depth >= 19 && phase == 1 {
                let world = self.run.world;
                let kind = self.random_foe(world);
                let way = self.random_trait();
                let p = self.room.anywhere(&mut self.rng.clone(), &[at], 4_000);
                self.appear(kind, p, Some(way), 20);
            }
            return;
        }
        match f.act {
            Act::Rush { ticks, dir, hit } => {
                let to = self.room.keep(f.pos + dir, f.girth());
                let mut hit = hit;
                for i in 0..SEATS {
                    let near = self.heroes[i].alive() && self.heroes[i].pos.within(to, f.radius() + HERO_RADIUS);
                    if near && hit & (1 << i) == 0 {
                        hit |= 1 << i;
                        self.hurt(i, f.damage, Some((t, f.kind)));
                        let side = if dir.left().dot(self.heroes[i].pos - to) > 0 { dir.left() } else { -dir.left() };
                        self.push_hero(i, side.with_len(1_500));
                    }
                }
                let stuck = to.dist(f.pos) < dir.len() / 3;
                // It may just have died of what hurting someone did to it.
                let Some(f) = self.foe_mut(t) else { return };
                f.pos = to;
                f.act = if ticks <= 1 || stuck { Act::Walk } else { Act::Rush { ticks: ticks - 1, dir, hit } };
                return;
            }
            Act::Jump { ticks, total, from, to } => {
                let f = self.foe_mut(t).unwrap();
                f.pos = from + (to - from).scale(total - ticks + 1, total);
                f.act = if ticks <= 1 { Act::Walk } else { Act::Jump { ticks: ticks - 1, total, from, to } };
                return;
            }
            Act::Under { ticks } => {
                let f = self.foe_mut(t).unwrap();
                f.act = if ticks <= 1 { Act::Walk } else { Act::Under { ticks: ticks - 1 } };
                return;
            }
            Act::Warn { ticks, aim } => {
                let f = self.foe_mut(t).unwrap();
                f.act = if ticks <= 1 {
                    Act::Rush { ticks: 22, dir: aim.with_len(620), hit: 0 }
                } else {
                    Act::Warn { ticks: ticks - 1, aim }
                };
                return;
            }
            _ => {}
        }
        let Some((hero, at)) = self.prey(f.pos) else { return };
        let list = moves(f.kind, f.boss.phase as usize);
        let next = list[f.boss.index as usize % list.len()];
        if f.boss.left > 0 {
            if f.boss.wait > 0 {
                self.foe_mut(t).unwrap().boss.wait -= 1;
                return;
            }
            self.boss_part(t, next, at);
            let short = self.setup.depth >= 13;
            let Some(f) = self.foe_mut(t) else { return };
            f.boss.left -= 1;
            if f.boss.left == 0 {
                f.boss.index = f.boss.index.wrapping_add(1);
                let rest = [46, 36, 26][f.boss.phase as usize];
                f.cd = if short { rest * 7 / 10 } else { rest };
            }
            return;
        }
        let tick = self.tick;
        let f = self.foe_mut(t).unwrap();
        f.cd -= 1;
        if f.cd <= 0 {
            f.boss.left = match next {
                Move::Slams(n, _) | Move::Rings(n) | Move::Charges(n) | Move::Dive(n) => n,
                Move::Spiral(_) => 14,
                Move::Burst(_) => 2,
                Move::Inhale => 14,
                _ => 1,
            };
            f.boss.wait = 6;
            f.boss.spin = (tick % 360) as i32;
            self.events.push(Event::FoeWarn { foe: t });
            return;
        }
        // Between moves it comes closer.
        let speed = f.kind.info().speed * self.pace() / 100;
        let f = self.foe(t).unwrap();
        let away = at - f.pos;
        let face = if away == V::ZERO { f.face } else { away.with_len(1000) };
        let mut p = f.pos;
        if speed > 0 && away.len() > f.radius() + 1_600 {
            let way = self.way_to(f, hero, at);
            p = self.room.keep(f.pos + way.with_len(speed), f.girth());
        }
        let f = self.foe_mut(t).unwrap();
        (f.pos, f.face) = (p, face);
    }

    /// One part of a boss's move.
    fn boss_part(&mut self, t: u16, what: Move, at: V) {
        let f = self.foe(t).unwrap().clone();
        let (pos, r, damage, kind) = (f.pos, f.radius(), f.damage, f.kind);
        let mut wait = 0;
        let toward = if at == pos { v(0, -1000) } else { (at - pos).with_len(1000) };
        match what {
            Move::Slams(_, radius) => {
                for to in self.apart(radius) {
                    self.zone_of(t, ZoneKind::Slam, to, radius, 19, 1, damage);
                }
                wait = 12;
            }
            Move::Rain(count) => {
                for n in 0..count {
                    let to = self.somewhere();
                    self.zone_of(t, ZoneKind::Slam, to, 1_700, 22 + n as u16 * 3, 1, damage);
                }
            }
            Move::Lines(count) => {
                for n in 0..count as i32 {
                    let dir = turned(toward, (n - count as i32 / 2) * 360 / (count as i32).max(4));
                    let id = self.id();
                    self.zones.push(Zone {
                        id,
                        kind: ZoneKind::Line,
                        by: None,
                        pos,
                        to: pos + dir.with_len(17_000),
                        radius: 640,
                        delay: 24,
                        total: 24,
                        ticks: 1,
                        damage,
                        foe: Some((t, kind)),
                        bound: false,
                        hit: 0,
                    });
                }
            }
            Move::Burst(count) => {
                self.spit_around(Some(t), pos, count as i32, f.boss.left as i32 * 180 / count as i32, damage * 6 / 10, Shot::Orb);
                wait = 16;
            }
            Move::Spiral(arms) => {
                self.spit_around(Some(t), pos, arms as i32, f.boss.spin, damage * 6 / 10, Shot::Orb);
                self.foe_mut(t).unwrap().boss.spin += 13 * f.turn as i32;
                wait = 4;
            }
            Move::Fan(count) => {
                self.events.push(Event::FoeShot { at: pos });
                for n in 0..count as i32 {
                    let dir = turned(toward, (2 * n - count as i32 + 1) * 7);
                    self.spit(Some(t), pos, dir, 270, damage * 6 / 10, Shot::Orb);
                }
            }
            Move::Rings(_) => {
                self.events.push(Event::Ring { at: pos });
                // The first gap is not far from someone, and each next one not far from the last.
                let first = f.boss.spin < 1_000;
                let near = if first { angle(toward) } else { f.boss.spin - 1_000 };
                let turn = near + self.rng.range(-50, 50);
                self.foe_mut(t).unwrap().boss.spin = 1_000 + turn.rem_euclid(360);
                let gap = turned(v(0, 1000), turn);
                let id = self.id();
                let reach = 17_000;
                self.zones.push(Zone {
                    id,
                    kind: ZoneKind::Ring,
                    by: None,
                    pos,
                    to: gap,
                    radius: reach,
                    delay: 20,
                    total: 20,
                    ticks: ((reach - r) / RING_SPEED) as u16,
                    damage: damage * 8 / 10,
                    foe: Some((t, kind)),
                    bound: false,
                    hit: 0,
                });
                wait = 30;
            }
            Move::Charges(_) => {
                let f = self.foe_mut(t).unwrap();
                f.face = toward;
                f.act = Act::Warn { ticks: 17, aim: toward };
                let id = self.id();
                self.zones.push(Zone {
                    id,
                    kind: ZoneKind::Line,
                    by: None,
                    pos,
                    to: pos + toward.with_len(13_000),
                    radius: r,
                    delay: 17,
                    total: 17,
                    ticks: 1,
                    // Only the warning. Its body does the damage.
                    damage: 0,
                    foe: Some((t, kind)),
                    bound: false,
                    hit: 0,
                });
                wait = 8;
            }
            Move::Jump => {
                let to = self.room.keep(at, r);
                self.zone_of(t, ZoneKind::Slam, to, r + 1_100, 26, 1, damage);
                let id = self.id();
                let gap = toward.left();
                let reach = 13_000;
                self.zones.push(Zone {
                    id,
                    kind: ZoneKind::Ring,
                    by: None,
                    pos: to,
                    to: gap,
                    radius: reach,
                    delay: 28,
                    total: 28,
                    ticks: ((reach - r) / RING_SPEED) as u16,
                    damage: damage * 7 / 10,
                    foe: Some((t, kind)),
                    bound: false,
                    hit: 0,
                });
                self.foe_mut(t).unwrap().act = Act::Jump { ticks: 25, total: 25, from: pos, to };
            }
            Move::Dive(_) => {
                let to = self.room.keep(at, r);
                self.zone_of(t, ZoneKind::Slam, to, r + 900, 30, 1, damage);
                let f = self.foe_mut(t).unwrap();
                f.act = Act::Under { ticks: 30 };
                f.pos = to;
                wait = 14;
            }
            Move::Call(what, count) => {
                let count = count as i32 + (self.party() - 1) * count as i32 / 2;
                let room = 22 - self.foes.len() as i32;
                for n in 0..count.min(room) {
                    let to = self.room.keep(pos + turned(v(r + 1_800, 0), n * 360 / count), 400);
                    self.appear(what, to, None, 18);
                }
            }
            Move::Pools(count) => {
                for n in 0..count {
                    let to = if n == 0 { at } else { self.somewhere() };
                    self.zone_of(t, ZoneKind::Acid, to, 1_900, 20 + n as u16 * 2, 150, damage / 3);
                }
            }
            Move::Inhale => {
                self.gust(pos, 165, false, 14_000);
                if f.boss.left == 14 {
                    self.zone_of(t, ZoneKind::Slam, pos, r + 2_300, 34, 1, damage * 5 / 4);
                }
                wait = 1;
            }
            Move::Exhale => {
                // Then the ground bursts where everyone was blown to.
                self.gust(pos, 2_600, true, 14_000);
                for to in self.apart(1_800) {
                    self.zone_of(t, ZoneKind::Slam, to, 1_800, 20, 1, damage);
                }
            }
        }
        if let Some(f) = self.foe_mut(t) {
            f.boss.wait = wait;
        }
    }

    /// Where heroes stand, without those closer than `least` to one before, so circles don't pile up around a group.
    fn apart(&self, least: i32) -> Vec<V> {
        let mut out: Vec<V> = vec![];
        for i in (0..SEATS).filter(|i| self.seen(*i)) {
            let at = self.heroes[i].pos;
            if out.iter().all(|o| !o.within(at, least)) {
                out.push(at);
            }
        }
        out
    }

    fn somewhere(&mut self) -> V {
        let mut rng = self.rng.clone();
        let p = self.room.anywhere(&mut rng, &[], 0);
        self.rng = rng;
        p
    }
}
