//! Arts: what a hero learns to do differently. Six for each hero, at most four in a run.

use crate::{foes::turned, gifts::table, heroes::Kind, math::*, run::*, sim::*};
use serde::{Deserialize, Serialize};

pub struct ArtInfo {
    pub hero: Kind,
    /// One bit for each form it works with.
    pub forms: u8,
    pub name: &'static str,
    /// `{}` stands for the art's number. Some have none.
    pub text: &'static str,
    pub value: i32,
}

const fn a(hero: Kind, forms: u8, name: &'static str, text: &'static str, value: i32) -> ArtInfo {
    ArtInfo { hero, forms, name, text, value }
}

/// Every form.
const ALL: u8 = 0b111;
/// The most arts a hero can hold.
pub const ARTS_MOST: usize = 4;

use Kind::*;

table!(Art, ARTS, ArtInfo, [
    FlyingSparks = a(Ember, ALL, "Flying Sparks", "Where your fireball bursts, 5 flames fly out for {} damage each", 38),
    ScorchedGround = a(Ember, ALL, "Scorched Ground", "Your fireball leaves fire on the ground for 4 seconds that does {} damage twice a second", 15),
    LongFlame = a(Ember, ALL, "Long Flame", "Every third attack is one flame that goes through every creature, for {}% of an attack's damage", 170),
    FallingStars = a(Ember, ALL, "Falling Stars", "Two smaller meteors follow the first, for {} damage each", 120),
    Recoil = a(Ember, ALL, "Recoil", "Casting your skill throws you {} steps back, and nothing hurts you on the way", 3),
    FireDance = a(Ember, ALL, "Fire Dance", "For {} seconds after your skill you can attack while you walk", 3),

    StandingStones = a(Cairn, ALL, "Standing Stones", "Your charge leaves a wall behind that stops creatures' shots for {} seconds", 6),
    Landslide = a(Cairn, ALL, "Landslide", "The ground bursts where your charge ends, for {} damage", 75),
    HardPush = a(Cairn, ALL, "Hard Push", "Every third attack knocks a creature back and stuns it for a second. If it can't give way, it takes {} damage too", 90),
    Aftershock = a(Cairn, ALL, "Aftershock", "Your ultimate shakes the ground 2 more times, for {} damage each", 95),
    SetInStone = a(Cairn, ALL, "Set in Stone", "After standing still for a second, the next hit on you does nothing. Works again after {} seconds", 5),
    ThrownStones = a(Cairn, ALL, "Thrown Stones", "Each attack also throws a stone at a creature up to 6 steps away, for {}% of the damage", 45),

    Snare = a(Fern, ALL, "Holding Roots", "Your seed holds creatures where they are for {} seconds. They can still attack", 2),
    ReturningSeed = a(Fern, ALL, "Returning Seed", "Your seed flies back to you and hits and heals again, for {}% of the damage", 60),
    WildFlowers = a(Fern, ALL, "Wild Flowers", "Every {}th attack plants a flower that shoots at creatures for 5 seconds", 8),
    WalkingGarden = a(Fern, ALL, "Walking Garden", "The flowers of your ultimate follow you and last {} seconds longer", 3),
    Overgrowth = a(Fern, 0b101, "Overgrowth", "Healing you have no room for becomes a shield, up to {}", 110),
    ThornPath = a(Fern, ALL, "Thorn Path", "Every 5 steps you leave a thorn bush. The first creature to touch it takes {} damage and is held for a second", 45),

    TwoWings = a(Gale, ALL, "Two Wings", "You can dash twice in a row. The second dash comes back after {} seconds", 6),
    Updraft = a(Gale, ALL, "Updraft", "Your dash carries creatures along to where it ends and stuns them for {} second", 1),
    WindShear = a(Gale, ALL, "Wind Shear", "The spot where a dash began is cut a second later, for {} damage", 75),
    FeatherStorm = a(Gale, ALL, "Feather Storm", "Your ultimate throws feathers in 8 directions twice a second, for {} damage each", 16),
    FullTurn = a(Gale, ALL, "Full Turn", "Every fourth attack cuts every creature within 3 steps, for {}% of an attack's damage", 130),
    Slipstream = a(Gale, ALL, "Slipstream", "Shots near your dash turn around and hit creatures for {} damage", 60),

    Undertow = a(Rill, ALL, "Undertow", "Your wave comes back and carries creatures towards you, for {}% of the damage", 50),
    WashAway = a(Rill, ALL, "Wash Away", "Your wave takes creatures' shots with it and stuns whoever it hits for {} second", 1),
    BubbleTrap = a(Rill, ALL, "Bubble Trap", "Every {}th attack shuts a creature in a bubble for a second and a half", 5),
    Geyser = a(Rill, ALL, "Geyser", "Your whirlpool bursts at its end and throws creatures out, for {} damage", 160),
    WetGround = a(Rill, ALL, "Wet Ground", "Your wave leaves water for 5 seconds. Creatures in it are slow, and you walk {}% faster in it", 35),
    Skipping = a(Rill, 0b101, "Skipping Bubbles", "Your bubbles bounce {} more times", 2),

    CallingBell = a(Knell, ALL, "Calling Bell", "Each ring of the bell you set down pulls creatures up to {} steps towards it", 2),
    CarriedBell = a(Knell, ALL, "Carried Bell", "The bell of your skill comes along with you and rings {} time more", 1),
    Overtone = a(Knell, ALL, "Overtone", "An attack that hits 3 creatures or more rings a second time, for {}% of the damage", 60),
    BronzeWall = a(Knell, ALL, "Bronze Wall", "The bell you set down stops creatures' shots within {} steps of it", 3),
    LastToll = a(Knell, ALL, "Last Toll", "Creatures that die within 5 seconds of your ultimate burst for {} damage", 90),
    Footbell = a(Knell, ALL, "Footbell", "Every 6 steps the bell on your back rings by itself, for {}% of an attack's damage", 80),

    LitLantern = a(Wisp, 0b011, "Lit Lantern", "Your lantern shoots lights at creatures while it stands, for {} damage each", 24),
    LightTrail = a(Wisp, ALL, "Trail of Light", "Your blink hurts every creature you pass, for {} damage", 85),
    ManyLights = a(Wisp, ALL, "Many Lights", "Every {}th attack also sends lights at 3 other creatures", 4),
    NightFlight = a(Wisp, ALL, "Night Flight", "During your ultimate, and for {} seconds after it, you can attack while you walk", 3),
    Flinch = a(Wisp, ALL, "Flinch", "A hit that would hurt you moves you 3 steps away instead. Works again after {} seconds", 12),
    Halo = a(Wisp, ALL, "Halo", "Lights circle you and do {} damage twice a second to creatures within 2 steps", 12),

    NeedleCarpet = a(Thorn, ALL, "Needle Carpet", "Your skill leaves needles on the ground for 5 seconds that do {} damage twice a second", 13),
    Ricochet = a(Thorn, ALL, "Ricochet", "Needles that fly straight bounce off walls and pillars {} time and fly further", 1),
    Burst = a(Thorn, ALL, "Bristle", "Every {}th attack also shoots 8 needles all around", 8),
    Prickle = a(Thorn, ALL, "Prickle", "Being hit shoots {} needles all around, at most twice a second", 10),
    PinnedDown = a(Thorn, ALL, "Pinned Down", "Creatures hit by your ultimate are held for {} second", 1),
    RollBack = a(Thorn, 0b011, "Roll Back", "You roll back to where you began and hit every creature on the way again, for {}% of the damage", 100),
]);

impl Art {
    /// Whether a hero of this kind and form can use it.
    pub fn fits(self, kind: Kind, form: u8) -> bool {
        let i = self.info();
        i.hero == kind && i.forms & (1 << form.min(2)) != 0
    }
}

impl Hero {
    /// An art's number, or 0 without it.
    pub fn art(&self, a: Art) -> i32 {
        if self.arts.contains(&a) { a.info().value } else { 0 }
    }

    /// Whether this attack is one of every `n`, for those who have the art.
    fn nth(&self, a: Art, n: u32) -> bool {
        self.art(a) > 0 && self.attacks.is_multiple_of(n)
    }
}

impl Sim {
    /// Offers hero `i` three arts. Returns false when there is nothing left to learn.
    pub(crate) fn offer_art(&mut self, i: usize) -> bool {
        let h = &self.heroes[i];
        let mut left: Vec<Art> = ARTS.iter().copied().filter(|a| a.fits(h.kind, h.form) && !h.arts.contains(a)).collect();
        if h.arts.len() >= ARTS_MOST || left.is_empty() {
            return false;
        }
        let mut cards = vec![];
        while cards.len() < 3 && !left.is_empty() {
            let a = left.remove(self.rng.below(left.len() as u32) as usize);
            cards.push((Card::Art(a), 0));
        }
        self.give(i, OfferKind::Art, cards);
        true
    }

    pub(crate) fn shoot_at(&mut self, i: usize, from: V, t: u16, speed: i32, damage: i32, how: How) {
        let Some(at) = self.foe(t).map(|f| f.pos) else { return };
        self.shoot(Shot::Bolt(t), i, (at - from).with_len(speed), damage, how, 60);
        self.shots.last_mut().unwrap().pos = from;
    }

    /// Arts that take the place of an attack. Returns whether one did.
    pub(crate) fn art_attack(&mut self, i: usize, dir: V, damage: i32) -> bool {
        let h = &self.heroes[i];
        let pos = h.pos;
        if h.nth(Art::LongFlame, 3) {
            // The fan is three flames, and this is all of them in one.
            let all = if h.form == 1 { 3 * damage } else { damage };
            self.shoot(Shot::Beam, i, dir.with_len(620), all * h.art(Art::LongFlame) / 100, How::Attack, 13);
            self.events.push(Event::Shoot { hero: i as u8 });
            return true;
        }
        if h.nth(Art::FullTurn, 4) {
            let all = damage * h.art(Art::FullTurn) / 100;
            self.blast(i, pos, 3_000, all, How::Attack, Paint::Hero);
            return true;
        }
        false
    }

    /// Arts that come after an attack at creature `target`.
    pub(crate) fn art_after_attack(&mut self, i: usize, target: u16, damage: i32) {
        let h = &self.heroes[i];
        let (pos, range) = (h.pos, h.stats().range);
        if h.nth(Art::HardPush, 3) {
            let blow = h.art(Art::HardPush);
            let pushed = if h.form == 1 { self.foes_within(pos + h.face.with_len(1_500), 1_900) } else { vec![target] };
            for t in pushed {
                let Some(before) = self.foe(t).filter(|f| f.here()).map(|f| f.pos) else { continue };
                self.shove(t, (before - pos).with_len(1_900));
                self.stun(t, 20);
                if self.foe(t).unwrap().pos.dist(before) < 700 {
                    self.hit(i, t, blow, How::Gift);
                }
            }
        }
        let h = &self.heroes[i];
        let stone = damage * h.art(Art::ThrownStones) / 100;
        let (flower, lights, needles) = (h.nth(Art::WildFlowers, 8), h.nth(Art::ManyLights, 4), h.nth(Art::Burst, 8));
        let others = |s: &Sim, reach: i32, most: usize| {
            let mut all: Vec<(i32, u16)> =
                s.foes.iter().filter(|f| f.here() && f.id != target).map(|f| (f.pos.dist(pos) - f.radius(), f.id)).collect();
            all.retain(|(d, _)| *d <= reach);
            all.sort();
            all.into_iter().take(most).map(|(_, t)| t).collect::<Vec<_>>()
        };
        if stone > 0 {
            // At someone else if there is anyone.
            let t = others(self, 6_000, 1).first().copied().unwrap_or(target);
            self.shoot_at(i, pos, t, 560, stone, How::Gift);
        }
        if lights {
            for t in others(self, range + 1_000, 3) {
                self.shoot_at(i, pos, t, 480, damage, How::Attack);
            }
        }
        if flower {
            self.zone(ZoneKind::Sprout, Some(i as u8), pos, 5_500, 0, 100, 27);
        }
        if needles {
            self.needles(i, 8, 0, How::Gift);
        }
    }

    /// Where Ember's skill bursts.
    pub(crate) fn art_burst(&mut self, i: usize, at: V) {
        let (sparks, fire) = (self.heroes[i].art(Art::FlyingSparks), self.heroes[i].art(Art::ScorchedGround));
        if sparks > 0 {
            for n in 0..5 {
                self.shoot(Shot::Dart, i, turned(v(0, 520), n * 72 + 20), sparks, How::Gift, 9);
                self.shots.last_mut().unwrap().pos = at;
            }
        }
        if fire > 0 {
            let r = self.heroes[i].wide(2_000);
            self.zone(ZoneKind::Fire, Some(i as u8), at, r, 0, 81, fire);
        }
    }

    /// After hero `i` has cast their skill from `from` in direction `dir`.
    pub(crate) fn art_cast(&mut self, i: usize, from: V, dir: V) {
        let me = Some(i as u8);
        let h = &mut self.heroes[i];
        if h.art(Art::Recoil) > 0 {
            h.dash = Some(Dash { dir: -dir, ticks: 4, speed: h.art(Art::Recoil) * 250, hit: vec![], from, back: false });
            h.safe = h.safe.max(5);
        }
        h.nimble = h.nimble.max(20 * h.art(Art::FireDance) as u16);
        let (shear, trail, carpet) = (h.art(Art::WindShear), h.art(Art::LightTrail), h.art(Art::NeedleCarpet));
        let (to, still) = (h.pos, h.dash.is_none());
        if shear > 0 {
            let r = self.heroes[i].wide(2_100);
            self.zone(ZoneKind::Blast, me, from, r, 20, 1, shear);
        }
        if trail > 0 {
            self.events.push(Event::Bolt { from, to });
            let on: Vec<u16> =
                self.foes.iter().filter(|f| f.here() && off_line(f.pos, from, to) < 900 + f.radius()).map(|f| f.id).collect();
            for t in on {
                self.hit(i, t, trail, How::Gift);
            }
        }
        if carpet > 0 && still {
            self.carpet(i, to, carpet);
        }
    }

    fn carpet(&mut self, i: usize, at: V, damage: i32) {
        let r = self.heroes[i].wide(2_300);
        self.zone(ZoneKind::Needles, Some(i as u8), at, r, 0, 101, damage);
    }

    /// During a dash, every tick.
    pub(crate) fn art_dash(&mut self, i: usize, dash: &Dash) {
        let pos = self.heroes[i].pos;
        if self.heroes[i].art(Art::Updraft) > 0 {
            for t in &dash.hit {
                let Some(f) = self.foe(*t) else { continue };
                if !f.kind.boss() && f.kind.info().speed > 0 && !matches!(f.act, Act::Jump { .. }) {
                    let p = self.room.keep(pos + dash.dir.with_len(300), f.radius());
                    self.foe_mut(*t).unwrap().pos = p;
                }
            }
        }
        let turn = self.heroes[i].art(Art::Slipstream);
        if turn > 0 {
            for s in self.shots.iter_mut().filter(|s| s.by.is_none() && s.pos.within(pos, 1_700)) {
                s.by = Some(i as u8);
                s.shot = Shot::Dart;
                s.vel = -s.vel.with_len(420);
                (s.damage, s.life, s.how, s.foe) = (turn, 30, How::Gift, None);
                self.events.push(Event::ShotStopped { at: s.pos });
            }
        }
    }

    /// A dash is over. Returns the dash that follows, if one does.
    pub(crate) fn art_dash_end(&mut self, i: usize, dash: &Dash) -> Option<Dash> {
        let h = &self.heroes[i];
        let (pos, me) = (h.pos, Some(i as u8));
        let (wall, slide, carpet, back) =
            (h.art(Art::StandingStones), h.art(Art::Landslide), h.art(Art::NeedleCarpet), h.art(Art::RollBack));
        if h.art(Art::Updraft) > 0 {
            for t in &dash.hit {
                self.stun(*t, 20);
            }
        }
        if wall > 0 && pos != dash.from {
            self.zone(ZoneKind::Wall, me, dash.from, 500, 0, 20 * wall as u16, 0);
            self.zones.last_mut().unwrap().to = pos;
        }
        if slide > 0 {
            let r = self.heroes[i].wide(2_500);
            self.blast(i, pos, r, slide, How::Gift, Paint::Hero);
        }
        if carpet > 0 && !dash.back {
            self.carpet(i, pos, carpet);
        }
        if back > 0 && !dash.back && pos != dash.from {
            let way = dash.from - pos;
            let ticks = (way.len() / dash.speed).clamp(1, 7) as u8;
            return Some(Dash { dir: way.with_len(1000), ticks, speed: dash.speed, hit: vec![], from: pos, back: true });
        }
        None
    }

    /// Every whole step in a fight.
    pub(crate) fn art_step(&mut self, i: usize, paces: i32) {
        let h = &self.heroes[i];
        let (at, bush, bell) = (h.pos, h.art(Art::ThornPath), h.art(Art::Footbell));
        if bush > 0 && paces % 5 == 0 {
            self.zone(ZoneKind::Bush, Some(i as u8), at, 700, 0, 240, bush);
        }
        if bell > 0 && paces % 6 == 0 {
            let s = self.heroes[i].stats();
            self.events.push(Event::Bell { at, radius: s.range });
            for t in self.foes_within(at, s.range) {
                self.hit(i, t, s.damage * bell / 100, How::Gift);
            }
        }
    }

    /// Something is about to hurt hero `i`. Returns whether an art kept it off.
    pub(crate) fn art_guard(&mut self, i: usize, from: Option<V>) -> bool {
        let h = &mut self.heroes[i];
        if h.art(Art::SetInStone) > 0 && h.still() && h.guard_cd == 0 {
            h.guard_cd = 20 * h.art(Art::SetInStone) as u16;
            return true;
        }
        if h.art(Art::Flinch) > 0 && h.guard_cd == 0 {
            h.guard_cd = 20 * h.art(Art::Flinch) as u16;
            h.safe = h.safe.max(6);
            let away = from.map_or(-h.face, |f| h.pos - f);
            let away = if away == V::ZERO { -h.face } else { away };
            let pos = h.pos;
            // The straightest way that leads somewhere.
            let ways = [0, 30, -30, 60, -60, 90, -90, 135, -135, 180].map(|a| pos + turned(away.with_len(3_000), a));
            if let Some(p) = ways.into_iter().find(|p| self.room.inside(*p, HERO_RADIUS)) {
                self.heroes[i].pos = p;
            }
            return true;
        }
        false
    }

    /// Whether a creature's shot at `at` meets something that stops it.
    pub(crate) fn shot_stopped(&self, at: V) -> bool {
        self.zones.iter().any(|z| match (z.kind, z.by) {
            (ZoneKind::Wall, _) => off_line(at, z.pos, z.to) < z.radius,
            (ZoneKind::Bell, Some(i)) => {
                let wall = self.heroes[i as usize].art(Art::BronzeWall);
                wall > 0 && at.within(z.pos, wall * 1_000)
            }
            _ => false,
        })
    }
}
