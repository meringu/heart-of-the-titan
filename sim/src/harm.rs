//! Damage, healing, and everything gifts and relics do about them.

use crate::{arts::*, foes::*, gifts::*, heroes::*, math::*, omens::*, run::LINGER, sim::*};

impl Sim {
    /// Whether something near the hero burns.
    pub(crate) fn warm(&self, i: usize) -> bool {
        let at = self.heroes[i].pos;
        self.heroes[i].gift(Gift::Kiln) > 0 && self.foes.iter().any(|f| f.burn > 0 && f.pos.within(at, 7_000))
    }

    /// Whether a hero may be seen by creatures.
    pub(crate) fn seen(&self, i: usize) -> bool {
        self.heroes[i].alive() && self.heroes[i].eclipse == 0
    }

    // ---- hitting creatures ----

    /// Hero `i` hits creature `t`. All damage to creatures goes through here.
    pub(crate) fn hit(&mut self, i: usize, t: u16, base: i32, how: How) {
        let Some(f) = self.foe(t).filter(|f| f.here()) else { return };
        let h = &self.heroes[i];
        let (at, chilled, big) = (f.pos, f.chill > 0 || f.frozen > 0, f.big());
        let apart = f.pos.dist(h.pos) - f.radius();
        let direct = matches!(how, How::Attack | How::Skill | How::Ultimate);

        // How much more or less, in percent, added up.
        let mut k = 100 + h.talent(Talent::Damage) + h.might;
        if how == How::Attack {
            k += h.gift(Gift::BloodAttack) + if h.has(Relic::Whetstone) { 15 } else { 0 };
        }
        if how == How::Skill {
            k += h.gift(Gift::BloodSkill) + if h.has(Relic::Quill) { 25 } else { 0 };
        }
        if how == How::Ultimate {
            k += h.gift(Gift::BloodUltimate) + if h.has(Relic::Drumstick) { 35 } else { 0 };
        }
        if how == How::Lightning {
            k += h.gift(Gift::Conductor);
        }
        if how == How::Grub {
            k += h.gift(Gift::Brood);
        }
        if h.has(Relic::CrackedLantern) && apart > 4_000 {
            k += 20;
        }
        if h.has(Relic::IronTooth) && apart < 2_000 {
            k += 20;
        }
        if h.has(Relic::HunterKnot) && big {
            k += 25;
        }
        if h.has(Relic::RunnersBell) && h.since_walk < 40 {
            k += 20;
        }
        if h.has(Relic::GlassEye) {
            k += 35;
        }
        if h.shield > 0 {
            k += h.gift(Gift::Bulwark);
        }
        if h.hp * 2 < h.max_hp() {
            k += h.gift(Gift::Frenzy);
        }
        if h.still() {
            k += h.gift(Gift::Stillness);
        }
        if f.fresh && direct {
            k += h.gift(Gift::Ambush);
        }
        // What the creature suffers from, multiplied.
        let mut more = 100;
        if f.burn > 0 {
            more += h.gift(Gift::Bellows);
        }
        if chilled {
            more += h.gift(Gift::Brittle);
        }
        if f.venom >= 15 {
            more += h.gift(Gift::Blight);
        }
        if f.cursed > 0 {
            more += 40;
        }

        let mut damage = base;
        if how == How::Attack {
            damage += h.shield * h.gift(Gift::BoneEdge) / 100;
            damage = match self.run.omen {
                Some(Omen::IdleHands) => damage * 75 / 100,
                Some(Omen::BareHands) => damage * 150 / 100,
                _ => damage,
            };
        }
        damage = (damage as i64 * k as i64 * more as i64 / 10_000) as i32;

        // Critical hits.
        let first = h.gift(Gift::FirstBlood);
        let mut chance = 4 + h.gift(Gift::Keen) + if h.has(Relic::SharpShell) { 12 } else { 0 };
        if chilled {
            chance += h.gift(Gift::ColdCut);
        }
        let mut critical = direct && ((self.rng.below(100) as i32) < chance || h.eclipse > 0);
        let h = &self.heroes[i];
        let mut worth = 200 + h.gift(Gift::Cruel) + if h.has(Relic::LeadWeight) { 60 } else { 0 };
        if direct && first > 0 && self.foe(t).is_some_and(|f| f.fresh) {
            critical = true;
            worth += first;
        }
        let overload = h.gift(Gift::Overload);
        if how == How::Lightning && (self.rng.below(100) as i32) < overload {
            critical = true;
            worth = 200;
        }
        if critical {
            damage = damage * worth / 100;
        }

        // A hard front.
        let from = self.heroes[i].pos;
        let f = self.foe(t).unwrap();
        let shell = f.kind.info().shell;
        let mut blocked = false;
        let hard = match f.kind.info().mind {
            // Shut on all sides.
            Mind::Shut(_) => !f.open(),
            _ => f.face.dot((from - f.pos).with_len(1000)) > 500_000,
        };
        if shell > 0 && direct && f.stun == 0 && f.frozen == 0 && hard {
            damage = damage * (100 - shell) / 100;
            blocked = true;
        }
        let damage = damage.max(1);

        let f = self.foe_mut(t).unwrap();
        f.fresh = false;
        let soaked = damage.min(f.shield);
        f.shield -= soaked;
        let dealt = damage - soaked;
        f.hp -= dealt;
        let (thorny, cool) = (f.elite == Some(Trait::Thorny), f.damped == 0);
        if thorny && cool && direct {
            f.damped = 40;
        }
        let (dead, beyond) = (f.hp <= 0, -f.hp);
        if blocked {
            self.events.push(Event::Blocked { at });
        }
        self.events.push(Event::Hit { at, foe: t, amount: damage, by: i as u8, how, critical });
        if how != How::Slow {
            self.heard(1);
        }
        if thorny && cool && direct {
            self.spit_around(Some(t), at, 8, 0, 14, Shot::Spit);
        }

        let h = &mut self.heroes[i];
        h.damage_done += damage;
        h.best_hit = h.best_hit.max(damage);
        if how != How::Ultimate {
            h.fill((damage / 5).clamp(1, 24));
        }
        self.after_hit(i, t, damage, how, critical, at);
        if dead {
            self.foe_down(i, t, how);
            if beyond > 0
                && self.heroes[i].has(Relic::RedThread)
                && let Some(next) = self.nearest_foe(at, 5_000)
                && let Some(to) = self.foe(next).map(|f| f.pos)
            {
                self.events.push(Event::Bolt { from: at, to });
                self.pass_on(i, next, beyond);
            }
        }
    }

    /// Damage that has been worked out already goes on to another creature, and from there to the next.
    fn pass_on(&mut self, i: usize, t: u16, amount: i32) {
        let Some(f) = self.foe_mut(t) else { return };
        let soaked = amount.min(f.shield);
        f.shield -= soaked;
        f.hp -= amount - soaked;
        let (at, beyond) = (f.pos, -f.hp);
        self.events.push(Event::Hit { at, foe: t, amount, by: i as u8, how: How::Gift, critical: false });
        self.heroes[i].damage_done += amount;
        if beyond >= 0 {
            self.foe_down(i, t, How::Gift);
            if beyond > 0 && let Some(next) = self.nearest_foe(at, 5_000) {
                self.pass_on(i, next, beyond);
            }
        }
    }

    /// Everything that follows from a hit.
    fn after_hit(&mut self, i: usize, t: u16, damage: i32, how: How, critical: bool, at: V) {
        let g = |s: &Sim, g: Gift| s.heroes[i].gift(g);
        match how {
            How::Attack => {
                let burn = g(self, Gift::CinderAttack);
                self.give_burn(i, t, burn);
                let chill = g(self, Gift::RimeAttack);
                self.give_chill(i, t, chill);
                let venom = g(self, Gift::RotAttack);
                self.give_venom(i, t, venom);
                let jump = g(self, Gift::StormAttack);
                if jump > 0 {
                    self.lightning(i, at, damage * jump / 100, 2, &[t]);
                }
                let echo = g(self, Gift::HushAttack);
                self.echo(i, t, damage * echo / 100);
                let shield = g(self, Gift::MarrowAttack);
                if shield > 0 {
                    self.heroes[i].give_shield(shield);
                }
                let thirst = g(self, Gift::Thirst);
                if thirst > 0 {
                    self.heal(None, i, (damage * thirst / 100).max(1));
                }
                if self.heroes[i].has(Relic::MatchBox) && self.heroes[i].attacks.is_multiple_of(4) {
                    self.give_burn(i, t, 50);
                }
                let bite = g(self, Gift::SwarmAttack);
                if bite > 0 && self.rng.below(5) == 0 {
                    self.hatch(i, at, bite);
                }
                if self.heroes[i].has(Relic::FishHook) {
                    let pull = (self.heroes[i].pos - at).with_len(350);
                    self.shove(t, pull);
                    self.slow(t, 20);
                }
            }
            How::Skill => {
                let burn = g(self, Gift::CinderSkill);
                self.give_burn(i, t, burn);
                let chill = g(self, Gift::RimeSkill);
                self.give_chill(i, t, chill);
                let venom = g(self, Gift::RotSkill);
                self.give_venom(i, t, venom);
                let bolt = g(self, Gift::StormSkill);
                if bolt > 0 {
                    self.lightning(i, at + v(0, 1), bolt, 1, &[]);
                }
                let echo = g(self, Gift::HushSkill);
                self.echo(i, t, damage * echo / 100);
            }
            How::Lightning => {
                let burn = g(self, Gift::ForkedFire);
                self.give_burn(i, t, burn);
                let chill = g(self, Gift::Frostbolt);
                self.give_chill(i, t, chill);
                let venom = g(self, Gift::SporeStorm);
                self.give_venom(i, t, venom);
                let fill = 10 * g(self, Gift::Grounding);
                self.heroes[i].fill(fill);
                let stun = g(self, Gift::Paralysis);
                if stun > 0 && (self.rng.below(100) as i32) < stun {
                    self.stun(t, 20);
                }
            }
            How::Grub => {
                let burn = g(self, Gift::Fireflies);
                self.give_burn(i, t, burn);
                let chill = g(self, Gift::FrostMites);
                self.give_chill(i, t, chill);
                let venom = g(self, Gift::Carriers);
                self.give_venom(i, t, venom);
                let jump = g(self, Gift::Glowworms);
                if jump > 0 {
                    self.lightning(i, at, jump, 1, &[t]);
                }
                let drink = g(self, Gift::Bloodsuckers);
                if drink > 0 {
                    self.heal(None, i, drink);
                }
            }
            How::Echo => {
                let burn = g(self, Gift::Afterglow);
                self.give_burn(i, t, burn);
                let venom = g(self, Gift::SlowDeath);
                self.give_venom(i, t, venom);
                let clap = g(self, Gift::Thunderclap);
                if clap > 0 {
                    self.lightning(i, at, clap, 1, &[t]);
                }
            }
            _ => {}
        }
        if matches!(how, How::Attack | How::Skill | How::Ultimate | How::Lightning | How::Grub) {
            let echo = g(self, Gift::Silence);
            self.echo(i, t, damage * echo / 100);
        }
        if critical && how != How::Lightning {
            let burn = g(self, Gift::Fever);
            self.give_burn(i, t, burn);
            let shock = g(self, Gift::NerveShock);
            if shock > 0 {
                self.lightning(i, at, shock, 2, &[t]);
            }
            let feast = g(self, Gift::RedFeast);
            if feast > 0 {
                self.heal(None, i, feast);
            }
        }
    }

    /// Hits everyone in a circle.
    pub(crate) fn blast(&mut self, i: usize, at: V, radius: i32, damage: i32, how: How, paint: Paint) {
        self.events.push(Event::Boom { at, radius, by: Some(i as u8), paint });
        for t in self.foes_within(at, radius) {
            self.hit(i, t, damage, how);
        }
    }

    /// Lightning that starts at `from` and hits `jumps` creatures, one after the other.
    pub(crate) fn lightning(&mut self, i: usize, from: V, damage: i32, jumps: i32, not: &[u16]) {
        let jumps = jumps + (self.heroes[i].gift(Gift::Conductor) > 0) as i32;
        let mut done: Vec<u16> = not.to_vec();
        let mut at = from;
        for _ in 0..jumps {
            let next = self
                .foes
                .iter()
                .filter(|f| f.here() && !done.contains(&f.id))
                .map(|f| (f.pos.dist(at) - f.radius(), f.id, f.pos))
                .filter(|(d, _, _)| *d < 5_200)
                .min_by_key(|(d, id, _)| (*d, *id));
            let Some((_, t, to)) = next else { break };
            self.events.push(Event::Bolt { from: at, to });
            done.push(t);
            at = to;
            self.hit(i, t, damage.max(1), How::Lightning);
        }
    }

    fn echo(&mut self, i: usize, t: u16, damage: i32) {
        if damage > 0 && !self.echoing && self.echoes.len() < 120 {
            self.echoes.push(Echo { ticks: 12, by: i as u8, foe: t, damage });
        }
    }

    fn stronger(&self, i: usize, amount: i32) -> i32 {
        if self.heroes[i].has(Relic::EmberJar) { amount * 5 / 4 } else { amount }
    }

    pub(crate) fn give_burn(&mut self, i: usize, t: u16, amount: i32) {
        if amount <= 0 {
            return;
        }
        let amount = self.stronger(i, amount) * (100 + self.heroes[i].gift(Gift::Tinder)) / 100;
        let damp = self.heroes[i].gift(Gift::Firedamp);
        let Some(f) = self.foe_mut(t) else { return };
        f.burn += amount;
        f.burn_by = i as u8;
        let (at, gas) = (f.pos, f.venom >= 5 && f.damped == 0);
        if damp > 0 && gas {
            f.damped = 30;
            self.blast(i, at, 2_000, damp, How::Gift, Paint::Fire);
        }
    }

    pub(crate) fn give_venom(&mut self, i: usize, t: u16, amount: i32) {
        if amount <= 0 {
            return;
        }
        // A quarter of a small number is a chance of one more.
        let more = self.heroes[i].has(Relic::EmberJar) && self.rng.below(4) < amount as u32 % 4;
        let amount = self.stronger(i, amount) + more as i32;
        let lasts = 120 * (100 + self.heroes[i].gift(Gift::ThickSap)) / 100;
        if let Some(f) = self.foe_mut(t) {
            f.venom = (f.venom + amount).min(60);
            f.venom_by = i as u8;
            f.venom_ticks = lasts as u16;
        }
    }

    pub(crate) fn give_chill(&mut self, i: usize, t: u16, amount: i32) {
        if amount <= 0 {
            return;
        }
        let amount = self.stronger(i, amount);
        let Some(f) = self.foe_mut(t) else { return };
        // Bosses take the cold badly but slowly.
        let amount = if f.kind.boss() { (amount / 4).max(1) } else if f.elite.is_some() { amount * 6 / 10 } else { amount };
        if f.frozen > 0 {
            return;
        }
        f.chill += amount;
        if f.chill >= 100 {
            self.freeze(i, t);
        }
    }

    pub(crate) fn freeze(&mut self, i: usize, t: u16) {
        let lasts = 30 * (100 + self.heroes[i].gift(Gift::StillAir)) / 100;
        let steam = self.heroes[i].gift(Gift::Steam);
        if self.foe(t).is_some_and(|f| !f.kind.boss()) {
            self.land(t);
        }
        let Some(f) = self.foe_mut(t) else { return };
        if f.frozen > 0 {
            return;
        }
        f.chill = 0;
        f.frozen = if f.kind.boss() { lasts / 2 } else { lasts } as u16;
        if !f.kind.boss() {
            f.act = Act::Walk;
        }
        let at = f.pos;
        let burn = f.burn;
        if steam > 0 {
            f.burn = 0;
        }
        self.events.push(Event::Freeze { at });
        let h = &mut self.heroes[i];
        let sooner = h.gift(Gift::ColdBlood);
        h.skill_cd -= h.skill_cd * sooner.min(100) / 100;
        let shield = h.gift(Gift::Glaze);
        if shield > 0 {
            h.give_shield(shield);
        }
        if steam > 0 && burn > 0 {
            self.blast(i, at, 1_600, burn * (100 + steam) / 100, How::Gift, Paint::Fire);
        }
        let spread = self.heroes[i].gift(Gift::AbsoluteZero);
        if spread > 0 {
            for n in self.foes_within(at, 3_000) {
                if n != t {
                    self.give_chill(i, n, spread);
                }
            }
        }
    }

    pub(crate) fn hatch(&mut self, i: usize, at: V, bite: i32) {
        if self.grubs(i) >= 14 {
            return;
        }
        let life = 240 * (100 + self.heroes[i].gift(Gift::LongLife)) / 100;
        let turn = self.rng.below(360) as i32;
        let at = self.room.keep(at + turned(v(500, 0), turn), 250);
        self.helper(HelperKind::Grub, i, at, bite, life as u16);
        self.events.push(Event::Hatch { at });
        let shield = self.heroes[i].gift(Gift::Exoskeleton);
        if shield > 0 {
            self.heroes[i].give_shield(shield);
        }
    }

    /// Someone stopped in the middle of a jump comes down where there is ground.
    pub(crate) fn land(&mut self, t: u16) {
        let Some(f) = self.foe(t) else { return };
        if matches!(f.act, Act::Jump { .. }) {
            let p = self.room.keep(f.pos, f.radius());
            self.foe_mut(t).unwrap().pos = p;
        }
    }

    pub(crate) fn stun(&mut self, t: u16, ticks: u16) {
        if let Some(f) = self.foe_mut(t) {
            // Bosses and elites shake it off.
            let ticks = if f.kind.boss() { 0 } else if f.elite.is_some() { ticks / 2 } else { ticks };
            f.stun = f.stun.max(ticks);
            if ticks > 0 && matches!(f.act, Act::Warn { .. } | Act::Rush { .. }) {
                f.act = Act::Walk;
            }
        }
    }

    /// Keeps a creature from walking. It can still attack.
    pub(crate) fn hold(&mut self, t: u16, ticks: u16) {
        if let Some(f) = self.foe_mut(t) {
            let ticks = if f.kind.boss() { 0 } else if f.elite.is_some() { ticks / 2 } else { ticks };
            f.held = f.held.max(ticks);
        }
    }

    pub(crate) fn slow(&mut self, t: u16, ticks: u16) {
        if let Some(f) = self.foe_mut(t) {
            f.slow = f.slow.max(ticks);
        }
    }

    pub(crate) fn shove(&mut self, t: u16, by: V) {
        let Some(f) = self.foe(t) else { return };
        if f.kind.boss() || f.kind.info().speed == 0 || matches!(f.act, Act::Jump { .. } | Act::Rush { .. }) {
            return;
        }
        let by = if f.elite.is_some() { by.scale(1, 2) } else { by };
        let p = self.room.keep(f.pos + by, f.radius());
        self.foe_mut(t).unwrap().pos = p;
    }

    /// Burn, venom and the rest wear on. Called for each creature every tick.
    pub(crate) fn step_ills(&mut self, t: u16) {
        let tick = self.tick;
        let Some(f) = self.foe_mut(t) else { return };
        f.slow = f.slow.saturating_sub(1);
        f.held = f.held.saturating_sub(1);
        f.hurried = f.hurried.saturating_sub(1);
        f.cursed = f.cursed.saturating_sub(1);
        f.damped = f.damped.saturating_sub(1);
        f.frozen = f.frozen.saturating_sub(1);
        f.venom_ticks = f.venom_ticks.saturating_sub(1);
        if f.venom_ticks == 0 {
            f.venom = 0;
        }
        if !(tick + t as u32).is_multiple_of(10) {
            return;
        }
        f.chill = (f.chill - 2).max(0);
        let (burn, by) = (f.burn, f.burn_by as usize);
        let (venom, venom_by) = (f.venom, f.venom_by as usize);
        if burn > 0 {
            let pyre = self.heroes[by].gift(Gift::Pyre);
            // A quarter of what is left each half second.
            let now = (burn / 4).max(5).min(burn);
            if pyre == 0 {
                self.foe_mut(t).unwrap().burn -= now;
            }
            self.hit(by, t, (now * (100 + pyre) / 100).max(1), How::Slow);
        }
        if venom > 0 {
            let h = &self.heroes[venom_by];
            let damage = venom * 2 * (100 + h.gift(Gift::Bitter)) / 100;
            let (drink, cold) = (h.gift(Gift::BadBlood), h.gift(Gift::Permafrost));
            self.hit(venom_by, t, damage, How::Slow);
            if drink > 0 {
                self.heal(None, venom_by, (damage * drink / 100).max((self.tick / 10 % 2) as i32));
            }
            self.give_chill(venom_by, t, cold);
        }
    }

    pub(crate) fn foe_down(&mut self, i: usize, t: u16, how: How) {
        let Some(n) = self.foes.iter().position(|f| f.id == t) else { return };
        // Stays in the list until the end of the tick, with no health, so nobody counts wrong.
        let f = self.foes[n].clone();
        self.events.push(Event::FoeDown { at: f.pos, kind: f.kind, elite: f.elite.is_some() });
        self.heroes[i].kills += 1;
        self.run.kills += 1;
        if self.omen(Omen::Crowds) {
            self.heroes[i].marrow += 2;
        }
        self.heroes[i].fill(15);
        if self.heroes[i].kind == Kind::Gale && how == How::Skill {
            self.heroes[i].skill_cd = 0;
        }

        // What the creature leaves.
        let mut splits = vec![];
        match f.kind.info().rest {
            Rest::Splits(kind, count) => splits.push((kind, count)),
            Rest::Egg if f.boss.index == 0 => {
                self.appear(Foe::Egg, f.pos, None, 4);
            }
            Rest::Pool => self.zone_of(t, ZoneKind::Acid, f.pos, 1_700, 14, 130, 12 * f.damage / f.kind.info().damage.max(1)),
            Rest::Explodes if !matches!(f.act, Act::Warn { .. }) => {
                self.zone_of(t, ZoneKind::Slam, f.pos, 1_700, 18, 1, f.damage)
            }
            _ => {}
        }
        match f.elite {
            Some(Trait::Splitting) => {
                let kind = [Foe::Mite, Foe::Gnat, Foe::Maggot, Foe::Half][self.run.world.min(3) as usize];
                splits.push((kind, 4));
            }
            Some(Trait::Volatile) => self.zone_of(t, ZoneKind::Slam, f.pos, 3_000, 28, 1, f.damage * 3 / 2),
            _ => {}
        }
        for (kind, count) in splits {
            for n in 0..count {
                let at = self.room.keep(f.pos + turned(v(700, 0), n as i32 * 360 / count as i32), 300);
                self.appear(kind, at, None, 8);
            }
        }

        // Stolen marrow goes back to whom it was taken from.
        if f.pouch() > 0 {
            self.heroes[f.boss.left as usize].marrow += f.pouch();
            self.run.returned += 1;
            self.events.push(Event::Marrow { hero: f.boss.left, amount: f.pouch() });
        }

        // What gifts make of it, for the hero who caused each ill, and for everyone who took part.
        let (at, big) = (f.pos, f.big());
        let i8 = i as u8;
        if f.burn > 0 || how == How::Slow && f.burn_by == i8 && f.venom == 0 {
            let j = f.burn_by as usize;
            let heal = self.heroes[j].gift(Gift::Hearth);
            if heal > 0 {
                self.heal(None, j, heal);
            }
            let flash = self.heroes[j].gift(Gift::Flashpoint);
            if flash > 0 {
                self.blast(j, at, 2_100, flash, How::Gift, Paint::Fire);
            }
        }
        if f.frozen > 0 {
            let burst = self.heroes[i].gift(Gift::Shatter);
            if burst > 0 {
                self.blast(i, at, 2_300, burst, How::Gift, Paint::Ice);
            }
        }
        if f.venom > 0 {
            let j = f.venom_by as usize;
            let pass = f.venom * self.heroes[j].gift(Gift::Contagion) / 100;
            if pass > 0 {
                for n in self.foes_within(at, 3_000) {
                    self.give_venom(j, n, pass);
                }
            }
            let fill = 10 * self.heroes[j].gift(Gift::Compost);
            self.heroes[j].fill(fill);
            let shield = self.heroes[j].gift(Gift::FungalPlate);
            if shield > 0 {
                self.heroes[j].give_shield(shield);
            }
        }
        for j in 0..SEATS {
            let burst = self.heroes[j].art(Art::LastToll);
            if burst > 0 && self.heroes[j].toll > 0 {
                self.blast(j, at, 2_300, burst, How::Gift, Paint::Hero);
            }
        }
        if how == How::Grub {
            let calm = 10 * self.heroes[i].gift(Gift::QuietBrood);
            self.heroes[i].grub_kills += 1;
            if self.heroes[i].grub_kills.is_multiple_of(3) {
                self.calm(calm);
            }
        }
        if self.heroes[i].has(Relic::PowderHorn) && self.rng.below(5) == 0 {
            self.blast(i, at, 2_300, 90, How::Gift, Paint::Fire);
        }
        if big {
            for j in 0..SEATS {
                let trophy = self.heroes[j].gift(Gift::Trophy);
                self.heroes[j].might += trophy;
                if self.heroes[j].has(Relic::BrokenCrown) && f.elite.is_some() {
                    self.earn(j, 25);
                    self.heal(None, j, 60);
                }
            }
            if f.elite.is_some() {
                self.run.elites += 1;
            }
        }
    }

    // ---- what gifts do by themselves ----

    /// After an attack, whether or not it hit someone.
    pub(crate) fn attack_done(&mut self, i: usize) {
        self.heroes[i].walked = 0;
    }

    pub(crate) fn skill_gifts(&mut self, i: usize) {
        if !self.fighting() {
            return;
        }
        let h = &mut self.heroes[i];
        let shield = h.gift(Gift::MarrowSkill);
        if shield > 0 {
            h.give_shield(shield);
            self.events.push(Event::Shield { hero: i as u8 });
        }
        let bite = self.heroes[i].gift(Gift::SwarmSkill);
        if bite > 0 {
            let at = self.heroes[i].pos;
            self.hatch(i, at, bite);
            self.hatch(i, at, bite);
        }
    }

    pub(crate) fn ultimate_gifts(&mut self, i: usize) {
        let at = self.heroes[i].pos;
        let g = |s: &Sim, g: Gift| s.heroes[i].gift(g);
        let near = self.foes_within(at, 5_000);
        let burn = g(self, Gift::CinderUltimate);
        if burn > 0 {
            self.events.push(Event::Boom { at, radius: 5_000, by: Some(i as u8), paint: Paint::Fire });
        }
        let ice = g(self, Gift::RimeUltimate);
        if ice > 0 {
            self.events.push(Event::Boom { at, radius: 5_000, by: Some(i as u8), paint: Paint::Ice });
        }
        let venom = g(self, Gift::RotUltimate);
        if venom > 0 {
            self.events.push(Event::Boom { at, radius: 5_000, by: Some(i as u8), paint: Paint::Spore });
        }
        for t in near {
            self.give_burn(i, t, burn);
            self.give_venom(i, t, venom);
            if ice > 0 {
                self.freeze(i, t);
                self.hit(i, t, ice, How::Gift);
            }
        }
        if g(self, Gift::StormUltimate) > 0 {
            self.heroes[i].thunder = 100;
        }
        let shield = g(self, Gift::MarrowUltimate);
        if shield > 0 {
            for j in 0..SEATS {
                if self.heroes[j].alive() {
                    self.heroes[j].give_shield(shield);
                    self.events.push(Event::Shield { hero: j as u8 });
                }
            }
        }
        if g(self, Gift::BloodUltimate) > 0 {
            let amount = self.heroes[i].max_hp() / 10;
            self.heal(None, i, amount);
        }
        let bite = g(self, Gift::SwarmUltimate);
        if bite > 0 {
            for _ in 0..7 {
                self.hatch(i, at, bite);
            }
        }
        let quiet = g(self, Gift::HushUltimate);
        if quiet > 0 {
            self.hush = 60;
            self.blast(i, at, 7_000, quiet, How::Gift, Paint::Quiet);
        }
        if self.heroes[i].has(Relic::BottledStorm) {
            self.lightning(i, at, 90, 8, &[]);
        }
    }

    /// Gifts that work all the time. Called every tick while the hero stands.
    pub(crate) fn constant_gifts(&mut self, i: usize) {
        let h = &mut self.heroes[i];
        let at = h.pos;
        let beat = self.tick.is_multiple_of(10);
        let walking = h.moving && h.since_walk <= 1;
        if h.walked >= 20 && h.gift(Gift::BloodWalk) > 0 {
            h.charged = true;
        }
        if !walking && h.since_walk > 60 {
            h.walked = 0;
        }
        // Steps.
        let paces = h.steps / 1_000;
        let stepped = paces > h.paces;
        h.paces = paces;
        let (shield, egg, puff, spark) =
            (h.gift(Gift::MarrowWalk), h.gift(Gift::SwarmWalk), h.gift(Gift::RotWalk), h.gift(Gift::StormWalk));
        if stepped && self.fighting() {
            if shield > 0 {
                self.heroes[i].give_shield(shield);
            }
            self.art_step(i, paces);
            if egg > 0 && paces % 9 == 0 {
                self.hatch(i, at, egg);
            }
            if puff > 0 && paces % 4 == 0 {
                self.zone(ZoneKind::Cloud, Some(i as u8), at, 1_600, 0, 41, puff);
            }
            if spark > 0 && paces % 6 == 0 {
                self.lightning(i, at, spark, 3, &[]);
            }
        }
        let trail = self.heroes[i].gift(Gift::CinderWalk);
        if trail > 0 && walking && self.tick.is_multiple_of(6) && self.fighting() {
            self.zone(ZoneKind::Fire, Some(i as u8), at, 900, 0, 51, trail);
        }
        if self.heroes[i].has(Relic::Anchor) && self.heroes[i].still() && self.fighting() {
            for t in self.foes_within(at, 5_000) {
                let Some(away) = self.foe(t).map(|f| at - f.pos).filter(|a| a.len() > 1_600) else { continue };
                self.shove(t, away.with_len(60));
            }
        }
        let halo = self.heroes[i].art(Art::Halo);
        if beat && halo > 0 && self.fighting() {
            for t in self.foes_within(at, 2_000) {
                self.hit(i, t, halo, How::Gift);
            }
        }
        if beat {
            let cold = self.heroes[i].gift(Gift::RimeWalk);
            if cold > 0 && self.heroes[i].since_walk < 20 {
                for t in self.foes_within(at, 2_800) {
                    self.give_chill(i, t, cold);
                }
            }
            let slag = self.heroes[i].gift(Gift::Slag);
            if slag > 0 && self.heroes[i].shield > 0 {
                for t in self.foes_within(at, 2_400) {
                    self.give_burn(i, t, slag);
                }
            }
            let bone = self.heroes[i].gift(Gift::HollowBone);
            if bone > 0 && self.heroes[i].still() && self.fighting() {
                self.heroes[i].give_shield(bone);
            }
        }
        if self.heroes[i].thunder > 0 {
            self.heroes[i].thunder -= 1;
            if self.heroes[i].thunder.is_multiple_of(5) {
                let bolt = self.heroes[i].gift(Gift::StormUltimate);
                let all = self.foes_within(at, 6_500);
                if !all.is_empty() && bolt > 0 {
                    let t = all[self.rng.below(all.len() as u32) as usize];
                    let to = self.foe(t).map_or(at, |f| f.pos);
                    self.events.push(Event::Bolt { from: at, to });
                    self.hit(i, t, bolt, How::Lightning);
                }
            }
        }
        let head = self.heroes[i].gift(Gift::Thunderhead);
        if head > 0 && self.tick.is_multiple_of(40) {
            self.lightning(i, at, head, 3, &[]);
        }
        if self.heroes[i].gift(Gift::Queen) > 0
            && !self.helpers.iter().any(|h| h.by == i as u8 && h.kind == HelperKind::Queen)
        {
            let bite = self.heroes[i].gift(Gift::Queen);
            self.helper(HelperKind::Queen, i, at, bite, 1);
        }
    }

    // ---- hurting heroes ----

    /// A creature or something of theirs hits hero `i`.
    pub(crate) fn hurt(&mut self, i: usize, amount: i32, from: Option<Source>) {
        let h = &self.heroes[i];
        if amount <= 0 || h.down || h.safe > 0 {
            return;
        }
        // Nothing hurts Gale and Thorn during a dash.
        let slips = h.dash.is_some() && matches!(h.kind, Kind::Gale | Kind::Thorn);
        let mut luck = if h.has(Relic::MothDust) { 10 } else { 0 };
        if h.moving {
            luck += h.gift(Gift::HushWalk);
        }
        let first = h.has(Relic::BeetleWing) && !h.blocked;
        if slips || first || (self.rng.below(100) as i32) < luck {
            self.heroes[i].blocked |= first && !slips;
            self.events.push(Event::Dodge { hero: i as u8 });
            return;
        }
        let source = from.and_then(|(t, _)| self.foe(t)).map(|f| f.pos);
        if self.art_guard(i, source) {
            self.events.push(Event::Dodge { hero: i as u8 });
            return;
        }
        let mut k = 100 - self.heroes[i].gift(Gift::Dense) - if self.heroes[i].has(Relic::HeavySoles) { 6 } else { 0 };
        if self.grubs(i) >= 3 {
            k -= self.heroes[i].gift(Gift::Escort);
        }
        if self.wake_stage() >= 3 {
            k += 20;
        }
        if self.heroes[i].has(Relic::GlassEye) {
            k += 20;
        }
        // Whoever stays too long in one room is hurt more and more, so every fight ends.
        k += (self.run.age.saturating_sub(LINGER) / 10) as i32;
        if let Some(f) = from.and_then(|(t, _)| self.foe(t)) {
            if f.chill > 0 {
                k -= self.heroes[i].gift(Gift::Numb);
            }
            let at = f.pos;
            if self.foes.iter().any(|o| o.elite == Some(Trait::Leading) && o.hp > 0 && o.pos.within(at, 6_000)) {
                k += 25;
            }
        }
        let amount = (amount * k.max(20) / 100).max(1);
        let ossify = self.heroes[i].gift(Gift::Ossify);
        let h = &mut self.heroes[i];
        let shielded = h.shield > 0;
        let soaked = amount.min(h.shield);
        h.shield -= soaked;
        let broken = shielded && h.shield == 0;
        h.hp -= amount - soaked;
        h.damage_taken += amount;
        h.since_hurt = 0;
        h.fill(amount / 4);
        let at = h.pos;
        self.run.hurt_in_room = true;
        self.heard(crate::goals::QUIET_HURT);
        self.events.push(Event::Hurt { hero: i as u8, amount });
        self.heroes[i].hurt_by = from.map(|(_, kind)| kind);
        if let Some((t, _)) = from
            && !self.salted()
            && self.foe(t).is_some_and(|f| f.elite == Some(Trait::Thirsty) || f.kind == Foe::Leech)
            && let Some(f) = self.foe_mut(t)
        {
            f.hp = (f.hp + amount * 3).min(f.max);
        }

        let quills = self.heroes[i].art(Art::Prickle);
        if quills > 0 && self.heroes[i].prick_cd == 0 {
            self.heroes[i].prick_cd = 10;
            self.needles(i, quills, 0, How::Gift);
        }
        let splinters = self.heroes[i].gift(Gift::Splinters);
        if splinters > 0 {
            self.blast(i, at, 2_300, splinters, How::Gift, Paint::Bone);
        }
        if shielded {
            let ice = self.heroes[i].gift(Gift::IcePlate);
            if ice > 0 {
                for t in self.foes_within(at, 3_000) {
                    self.give_chill(i, t, ice);
                }
            }
            let rod = self.heroes[i].gift(Gift::LightningRod);
            if rod > 0 {
                self.lightning(i, at, rod, 3, &[]);
            }
        }
        if broken && ossify > 0 {
            self.blast(i, at, 3_400, ossify, How::Gift, Paint::Bone);
        }
        if self.heroes[i].has(Relic::WaspNest) && self.heroes[i].wasp == 0 {
            self.heroes[i].wasp = 20;
            self.hatch(i, at, 16);
        }
        if self.heroes[i].has(Relic::StrawDoll) && !self.heroes[i].doll {
            self.heroes[i].doll = true;
            self.helper(HelperKind::Doll, i, at, 0, 80);
        }
        let h = &mut self.heroes[i];
        if h.has(Relic::FrozenTear) && !h.tear && h.hp > 0 && h.hp * 3 < h.max_hp() {
            h.tear = true;
            for t in self.foes_within(at, 5_000) {
                self.freeze(i, t);
            }
        }
        if self.heroes[i].hp <= 0 {
            self.fall(i);
        }
    }

    fn fall(&mut self, i: usize) {
        let h = &mut self.heroes[i];
        if let Some(n) = h.relics.iter().position(|r| *r == Relic::SpareHeart) {
            h.relics.remove(n);
            return self.get_up(i, 50);
        }
        if h.lives > 0 {
            h.lives -= 1;
            return self.get_up(i, 30);
        }
        h.hp = 0;
        h.down = true;
        h.helped = 0;
        h.falls += 1;
        h.dash = None;
        h.storm = 0;
        h.thunder = 0;
        h.eclipse = 0;
        h.stun = 0;
        h.slow = 0;
        h.shield = 0;
        h.windup = 0;
        h.target = None;
        h.moving = false;
        self.events.push(Event::Down { hero: i as u8 });
    }

    /// `by` is the hero whose skill or ultimate it is, which only heal in a fight.
    pub(crate) fn heal(&mut self, by: Option<usize>, i: usize, amount: i32) {
        if by.is_some() && !self.fighting() || self.fighting() && self.omen(Omen::DryWounds) {
            return;
        }
        let amount = if self.setup.depth >= 6 { (amount * 3 / 4).max(amount.min(1)) } else { amount };
        let amount = if self.heroes[i].has(Relic::WarmScarf) { (amount * 5 + 3) / 4 } else { amount };
        let h = &mut self.heroes[i];
        if !h.alive() {
            return;
        }
        let healed = amount.min(h.max_hp() - h.hp);
        // Healing without room for it.
        let (rest, most) = (amount - healed.max(0), h.art(Art::Overgrowth));
        if rest > 0 && h.shield < most {
            h.shield = (h.shield + rest).min(most);
            h.shield_age = 0;
        }
        if healed <= 0 {
            return;
        }
        h.hp += healed;
        self.events.push(Event::Heal { hero: i as u8, amount: healed });
        if let Some(b) = by {
            self.heroes[b].healing_done += healed;
        }
    }
}
