//! One run: heroes, creatures, shots and everything on the ground, 20 steps a second.

use crate::{arts::*, bot, foes::*, gifts::*, goals::*, hazards::*, heroes::*, math::*, omens::*, rooms::*, run::*};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

pub const TICKS_PER_SECOND: u32 = 20;
pub const TICK_MS: u32 = 1000 / TICKS_PER_SECOND;
pub const ULT_FULL: i32 = 1000;
pub const WAKE_FULL: i32 = 1000;
pub const SEATS: usize = 3;
pub const HERO_RADIUS: i32 = 420;
const CAST_BUFFER: u8 = 8;
/// Ticks a friend has to stand by to get someone up.
pub const HELP_TICKS: u16 = 50;

/// What one player's thumb did. `mv` and `aim` are directions of length up to 100.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Input {
    pub mv: (i8, i8),
    pub act: u8,
    pub aim: (i8, i8),
    /// 1 to 8 takes a card of the offer that is open. `LEAVE` closes it and `REROLL` asks for others.
    pub pick: u8,
    /// The number of the offer that `pick` means. 0 is whichever is open.
    pub offer: u16,
}

impl Input {
    pub const CAST: u8 = 1;
    /// Cast at the nearest creature, without an aim.
    pub const AUTO: u8 = 2;
    pub const ULT: u8 = 4;
    pub const LEAVE: u8 = 14;
    pub const REROLL: u8 = 15;

    /// Adds a newer input to one that hasn't been used yet, keeping both their taps.
    pub fn merge(&mut self, newer: Input) {
        self.mv = newer.mv;
        if newer.act & (Self::CAST | Self::AUTO) != 0 {
            self.act &= !(Self::CAST | Self::AUTO);
            self.aim = newer.aim;
        }
        self.act |= newer.act;
        if newer.pick != 0 {
            (self.pick, self.offer) = (newer.pick, newer.offer);
        }
    }

    /// What is left once a tick has used the taps.
    pub fn held(self) -> Input {
        Input { mv: self.mv, ..Default::default() }
    }
}

/// Everything that decides one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame {
    pub inputs: [Input; SEATS],
    /// One bit for each seat that a bot plays during this tick.
    pub bots: u8,
}

/// Who plays, as chosen before the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pick {
    pub kind: Kind,
    #[serde(default)]
    pub form: u8,
    /// 0 to 2: which colours to draw. The rules never read it.
    #[serde(default)]
    pub skin: u8,
    #[serde(default)]
    pub talents: [u8; TALENTS],
    /// How well a bot plays this hero when no person does: 0 to 2.
    #[serde(default)]
    pub skill: u8,
}

/// All that a run starts from. The same setup and the same frames always give the same run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Setup {
    pub seed: u64,
    pub picks: [Option<Pick>; SEATS],
    /// 0 to 20.
    #[serde(default)]
    pub depth: u8,
    /// Whether the one who opened the run knows every memory, and so the song.
    #[serde(default)]
    pub song: bool,
    /// An omen that is fixed before the run. Without one, two are offered at its start.
    /// In a run with a fixed omen doors don't look at what the heroes have, so everyone who plays it gets the same.
    #[serde(default)]
    pub omen: Option<Omen>,
    /// The first run of a player: no omen, an easy first room, and the first gift after it.
    #[serde(default)]
    pub first: bool,
}

#[derive(Clone, Debug, Hash)]
pub struct Dash {
    pub dir: V,
    pub ticks: u8,
    pub speed: i32,
    pub hit: Vec<u16>,
    pub from: V,
    /// The way back of a roll.
    pub back: bool,
}

#[derive(Clone, Debug, Hash)]
pub struct Hero {
    pub kind: Kind,
    pub form: u8,
    pub talents: [u8; TALENTS],
    /// Nobody sits here.
    pub empty: bool,
    pub skill: u8,
    pub pos: V,
    pub face: V,
    pub moving: bool,
    pub hp: i32,
    /// Out of the fight until a friend helps.
    pub down: bool,
    /// How far a friend has got with helping.
    pub helped: u16,
    pub attack_cd: i32,
    pub windup: i32,
    pub target: Option<u16>,
    pub skill_cd: i32,
    pub ult: i32,
    pub stun: u16,
    pub slow: u16,
    pub shield: i32,
    /// Ticks since the shield last grew.
    pub shield_age: u16,
    pub storm: u16,
    pub thunder: u16,
    /// Hidden, with only critical hits.
    pub eclipse: u16,
    pub safe: u16,
    pub dash: Option<Dash>,
    pub gifts: Vec<Owned>,
    pub relics: Vec<Relic>,
    pub arts: Vec<Art>,
    pub marrow: i32,
    /// Choices still to be made, first one first.
    pub offers: Vec<Offer>,
    /// How many offers there have been, which numbers them.
    pub offered: u16,
    /// How often chance was asked for this hero in this room.
    pub(crate) draws: u32,
    pub rerolls: u8,
    pub lives: u8,
    pub since_hurt: u16,
    pub since_walk: u16,
    pub walked: u16,
    /// Distance walked, for gifts that count steps.
    pub steps: i32,
    pub attacks: u32,
    pub charged: bool,
    pub extra_life: i32,
    pub might: i32,
    /// The omen of the run.
    pub omen: Option<Omen>,
    pub blocked: bool,
    pub tear: bool,
    /// The straw doll of this room is used.
    pub doll: bool,
    /// The second choice at the fire of this room is used.
    pub(crate) jar: bool,
    /// Ticks until the Mirror Shard turns a shot around again.
    pub mirror_cd: u16,
    /// How often the skill was used, and the one that comes again: its ticks and aim.
    pub(crate) casts: u32,
    pub(crate) again: Option<(u8, Input)>,
    pub kills: u16,
    pub(crate) grub_kills: u16,
    pub falls: u16,
    pub damage_done: i32,
    pub damage_taken: i32,
    pub healing_done: i32,
    /// The hardest single hit.
    pub best_hit: i32,
    pub(crate) wasp: u16,
    /// Whole steps already counted by gifts.
    pub(crate) paces: i32,
    /// The kind of creature that last hurt this hero. None for stones and the like.
    pub hurt_by: Option<Foe>,
    /// Ticks in which walking doesn't give up an attack.
    pub nimble: u16,
    /// Ticks until the second dash of Two Wings is back.
    pub spare_cd: u16,
    /// Ticks until Set in Stone or Flinch works again.
    pub guard_cd: u16,
    /// Ticks in which creatures that die burst.
    pub toll: u16,
    /// Stands in water of their own that makes them quick.
    pub wet: u8,
    pub(crate) prick_cd: u8,
    cast: Option<(Input, u8)>,
    pub bot: bot::Memory,
}

impl Hero {
    fn new(pick: Option<Pick>) -> Self {
        let p = pick.unwrap_or(Pick { kind: Kind::Ember, form: 0, skin: 0, talents: [0; TALENTS], skill: 1 });
        let mut talents = p.talents;
        for (t, info) in talents.iter_mut().zip(&TALENT_INFO) {
            *t = (*t).min(info.ranks);
        }
        let mut h = Hero {
            kind: p.kind,
            form: p.form.min(2),
            talents,
            empty: pick.is_none(),
            skill: p.skill.min(2),
            pos: V::ZERO,
            face: v(0, 1000),
            moving: false,
            hp: 1,
            down: pick.is_none(),
            helped: 0,
            attack_cd: 0,
            windup: 0,
            target: None,
            skill_cd: 0,
            ult: 0,
            stun: 0,
            slow: 0,
            shield: 0,
            shield_age: 0,
            storm: 0,
            thunder: 0,
            eclipse: 0,
            safe: 0,
            dash: None,
            gifts: vec![],
            relics: vec![],
            arts: vec![],
            marrow: 0,
            offers: vec![],
            offered: 0,
            draws: 0,
            rerolls: 0,
            lives: 0,
            since_hurt: 1000,
            since_walk: 0,
            walked: 0,
            steps: 0,
            attacks: 0,
            charged: false,
            extra_life: 0,
            might: 0,
            omen: None,
            blocked: false,
            tear: false,
            doll: false,
            jar: false,
            mirror_cd: 0,
            casts: 0,
            again: None,
            kills: 0,
            grub_kills: 0,
            falls: 0,
            damage_done: 0,
            damage_taken: 0,
            healing_done: 0,
            best_hit: 0,
            wasp: 0,
            paces: 0,
            hurt_by: None,
            nimble: 0,
            spare_cd: 0,
            guard_cd: 0,
            toll: 0,
            wet: 0,
            prick_cd: 0,
            cast: None,
            bot: Default::default(),
        };
        h.marrow = h.talent(Talent::Purse);
        h.rerolls = h.talent(Talent::Rerolls) as u8;
        h.lives = h.talent(Talent::SecondWind) as u8;
        h.hp = if h.empty { 0 } else { h.max_hp() };
        h
    }

    pub fn alive(&self) -> bool {
        !self.down
    }

    pub fn stats(&self) -> Stats {
        self.kind.stats(self.form)
    }

    pub fn talent(&self, t: Talent) -> i32 {
        self.talents[t as usize] as i32 * TALENT_INFO[t as usize].each
    }

    /// A gift's number, or 0 without it.
    pub fn gift(&self, g: Gift) -> i32 {
        self.gifts.iter().find(|o| o.gift == g).map_or(0, |o| o.value())
    }

    /// Whether something this hero has gives what a gift needs.
    pub fn sources(&self, what: Need) -> bool {
        let other = match what {
            Need::Lightning => self.has(Relic::BottledStorm),
            Need::Grubs => self.has(Relic::WaspNest),
            Need::Burn => self.has(Relic::MatchBox),
            Need::Shield => {
                // Quake gives one, and Urchin's Curl.
                self.kind == Kind::Cairn || (self.kind, self.form) == (Kind::Thorn, 2) || self.has(Relic::Thimble) || self.arts.contains(&Art::Overgrowth)
            }
            _ => false,
        };
        other || self.gifts.iter().any(|o| o.gift.gives(what))
    }

    pub fn has(&self, r: Relic) -> bool {
        self.relics.contains(&r)
    }

    pub fn max_hp(&self) -> i32 {
        let base = self.stats().hp * (100 + self.talent(Talent::Health)) / 100;
        let more = self.gift(Gift::Growth) + self.extra_life + if self.has(Relic::RiverStone) { 150 } else { 0 };
        (base + more).max(100)
    }

    /// Whether a tap casts the skill right now.
    pub fn skill_ready(&self) -> bool {
        self.skill_cd == 0 || (self.art(Art::TwoWings) > 0 && self.spare_cd == 0)
    }

    /// Whether they have stood still for a second.
    pub fn still(&self) -> bool {
        self.since_walk >= 20
    }

    pub fn speed(&self) -> i32 {
        let mut k = 100 + self.talent(Talent::Speed) + if self.has(Relic::OldBoot) { 10 } else { 0 };
        if self.storm > 0 {
            k += 30;
        }
        if self.eclipse > 0 {
            k += 15;
        }
        if self.wet > 0 {
            k += self.art(Art::WetGround);
        }
        if self.omen == Some(Omen::QuickBlood) {
            k += 15;
        }
        if self.slow > 0 {
            k = k * 65 / 100;
        }
        self.stats().speed * k / 100
    }

    pub fn attack_every(&self, grubs: i32, warm: bool) -> i32 {
        let mut k = 100 + self.gift(Gift::Quickening) + self.gift(Gift::Frenzied) * grubs.min(6);
        if warm {
            k += self.gift(Gift::Kiln);
        }
        if self.has(Relic::PatientStone) && self.still() {
            k += 30;
        }
        self.stats().attack_every * 100 / k
    }

    pub fn skill_every(&self) -> i32 {
        let less = self.talent(Talent::Skill) + self.gift(Gift::Focus) + if self.has(Relic::Hourglass) { 15 } else { 0 };
        let every = self.stats().skill_every * (100 - less.min(65)) / 100;
        match self.omen {
            Some(Omen::IdleHands) => every * 60 / 100,
            Some(Omen::BareHands) => every * 7 / 5,
            _ => every,
        }
    }

    /// How much wider the skill and ultimate reach.
    pub fn wide(&self, r: i32) -> i32 {
        if self.has(Relic::Lens) { r * 5 / 4 } else { r }
    }

    pub fn fill(&mut self, amount: i32) {
        let k = 100 + self.talent(Talent::Ultimate);
        let k = if self.omen == Some(Omen::LoudHearts) { 2 * k } else { k };
        self.ult = (self.ult + amount * k / 100).min(ULT_FULL);
    }

    pub fn give_shield(&mut self, amount: i32) {
        self.shield = (self.shield + amount).min(self.max_hp() * 6 / 10);
        self.shield_age = 0;
    }
}

#[derive(Clone, Debug, Hash)]
pub enum Act {
    /// Ticks until it is really there; harmless and safe until then.
    Appear(u16),
    Walk,
    /// About to attack in a direction.
    Warn { ticks: i32, aim: V },
    Rush { ticks: i32, dir: V, hit: u8 },
    /// In the air on the way to a spot.
    Jump { ticks: i32, total: i32, from: V, to: V },
    Under { ticks: i32 },
}

#[derive(Clone, Debug, Hash)]
pub struct Creature {
    pub id: u16,
    pub kind: Foe,
    pub pos: V,
    pub face: V,
    pub hp: i32,
    pub max: i32,
    pub damage: i32,
    pub act: Act,
    pub cd: i32,
    pub shield: i32,
    pub elite: Option<Trait>,
    pub burn: i32,
    pub burn_by: u8,
    pub chill: i32,
    pub frozen: u16,
    pub venom: i32,
    pub venom_by: u8,
    pub venom_ticks: u16,
    pub stun: u16,
    pub slow: u16,
    /// Takes more damage while above zero.
    pub cursed: u16,
    /// Can't walk while above zero.
    pub held: u16,
    /// Walks faster while above zero.
    pub hurried: u16,
    /// Never been hurt.
    pub fresh: bool,
    pub turn: i8,
    pub boss: BossMind,
    pub(crate) damped: u16,
}

#[derive(Clone, Copy, Debug, Default, Hash)]
pub struct BossMind {
    pub phase: u8,
    /// The move being made, how many parts are left, and ticks to the next part.
    pub left: u8,
    pub wait: i32,
    pub index: u8,
    pub spin: i32,
}

impl Creature {
    pub fn radius(&self) -> i32 {
        let r = self.kind.info().radius;
        if self.elite.is_some() { r * 13 / 10 } else { r }
    }
    /// How much room it needs between walls. Large ones squeeze through every gap that a way leads through.
    pub fn girth(&self) -> i32 {
        if self.kind.boss() { self.radius() } else { self.radius().min(440) }
    }
    /// Whether it can be hit.
    pub fn here(&self) -> bool {
        self.hp > 0 && !matches!(self.act, Act::Appear(_) | Act::Under { .. })
    }
    /// Whether a clam's lid is up. It can only be hurt well then.
    pub fn open(&self) -> bool {
        matches!(self.kind.info().mind, Mind::Shut(_)) && (matches!(self.act, Act::Warn { .. }) || self.boss.left > 0)
    }
    /// The marrow a pilferer has in its pouch.
    pub fn pouch(&self) -> i32 {
        if self.kind == Foe::Pilferer { self.boss.index as i32 } else { 0 }
    }
    pub fn big(&self) -> bool {
        self.kind.boss() || self.elite.is_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shot {
    /// An attack that follows its target.
    Bolt(u16),
    /// Goes straight: Ember's sparks, Thorn's needles, Gale's feathers.
    Dart,
    /// Goes straight through everyone.
    Beam,
    Fireball,
    Seed,
    Wave,
    /// From a creature.
    Spit,
    /// From a boss: larger.
    Orb,
}

#[derive(Clone, Debug, Hash)]
pub struct Projectile {
    pub id: u32,
    pub shot: Shot,
    /// The hero it came from; creatures' shots have none.
    pub by: Option<u8>,
    pub pos: V,
    pub vel: V,
    pub damage: i32,
    pub life: u16,
    /// Times it can still bounce.
    pub bounces: u8,
    /// The creature it came from.
    pub foe: Option<Source>,
    pub(crate) how: How,
    pub(crate) hit: Vec<u16>,
    /// Shuts whoever it hits in a bubble.
    pub(crate) trap: bool,
    pub(crate) back: Back,
}

/// Whether a seed or a wave comes back to its hero.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Back {
    No,
    Later,
    /// On its way back.
    Now,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZoneKind {
    // Heroes'.
    Meteor,
    Burn,
    Bloom,
    Coal,
    Fire,
    Cloud,
    Whirl,
    Bell,
    Rain,
    Sprout,
    /// Stones in a line from `pos` to `to` that stop creatures' shots.
    Wall,
    /// Bursts once its delay is over.
    Blast,
    /// A thorn bush that holds the first creature to touch it.
    Bush,
    /// Water: creatures in it are slow.
    Water,
    /// Needles on the ground.
    Needles,
    // Creatures'.
    /// A blow on a circle once its delay is over.
    Slam,
    /// A blow on a line from `pos` to `to`, `radius` to each side.
    Line,
    Acid,
    Flame,
    /// Spreads from `pos` up to `radius`, with two gaps towards `to`.
    Ring,
    /// Slows heroes.
    Web,
}

#[derive(Clone, Debug, Hash)]
pub struct Zone {
    pub id: u32,
    pub kind: ZoneKind,
    pub by: Option<u8>,
    pub pos: V,
    pub to: V,
    pub radius: i32,
    /// Ticks until it starts, and the delay it began with.
    pub delay: u16,
    pub total: u16,
    /// Ticks it lasts after that.
    pub ticks: u16,
    pub damage: i32,
    /// The creature it came from.
    pub foe: Option<Source>,
    /// A blow that needs its creature: it doesn't land when that one is stunned, frozen or dead.
    pub bound: bool,
    pub(crate) hit: u8,
}

/// A creature's number and kind. The kind is still known once the creature is gone.
pub type Source = (u16, Foe);

/// Fights beside a hero: a grub, the queen, or Wisp's lantern, which only draws attention.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HelperKind {
    Grub,
    Queen,
    Lantern,
    /// Knell's iron bell.
    Bell,
    /// Made of straw. It only draws attention.
    Doll,
}

#[derive(Clone, Debug, Hash)]
pub struct Helper {
    pub id: u16,
    pub kind: HelperKind,
    pub by: u8,
    pub pos: V,
    pub face: V,
    pub damage: i32,
    pub life: u16,
    pub cd: i32,
}

/// What caused a hit, which decides what follows from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum How {
    Attack,
    Skill,
    Ultimate,
    Lightning,
    Grub,
    Echo,
    /// Burn and venom.
    Slow,
    /// Everything else gifts and relics do.
    Gift,
}

#[derive(Clone, Debug, Hash)]
pub struct Echo {
    pub ticks: u8,
    pub by: u8,
    pub foe: u16,
    pub damage: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Swing { hero: u8 },
    Shoot { hero: u8 },
    /// `how` and whether it was critical.
    Hit { at: V, foe: u16, amount: i32, by: u8, how: How, critical: bool },
    Blocked { at: V },
    Hurt { hero: u8, amount: i32 },
    /// A hit that did nothing.
    Dodge { hero: u8 },
    Heal { hero: u8, amount: i32 },
    Shield { hero: u8 },
    Cast { hero: u8 },
    Ult { hero: u8 },
    /// By a hero, or by a creature.
    Boom { at: V, radius: i32, by: Option<u8>, paint: Paint },
    Bolt { from: V, to: V },
    Freeze { at: V },
    FoeShot { at: V },
    FoeWarn { foe: u16 },
    FoeDown { at: V, kind: Foe, elite: bool },
    FoeAppear { at: V, kind: Foe },
    Hatch { at: V },
    Bell { at: V, radius: i32 },
    Ring { at: V },
    Gust { at: V, out: bool },
    Down { hero: u8 },
    Up { hero: u8 },
    Phase { foe: u16 },
    BossAppears { kind: Foe },
    RoomClear,
    Enter,
    Took { hero: u8, card: Card },
    Marrow { hero: u8, amount: i32 },
    /// The Titan went up to this stage of waking.
    Stage { stage: u8 },
    Calmed,
    Memory { hero: u8 },
    Over { won: bool },
    /// The omen of the run is known.
    Omen { omen: Omen },
    /// A hazard hurt a creature.
    FoeHurt { at: V, foe: u16, amount: i32 },
    /// A creature left without dying: it escaped, or its nest or circle is done.
    FoeGone { at: V, kind: Foe },
    /// Someone stepped on a loose plate.
    Crack { at: V, radius: i32 },
    PlateFalls { at: V, radius: i32 },
    WindBlows { dir: V },
    /// The heart beats hard, and a ring is about to run out from here.
    Beat { at: V },
    /// The goal of the room is reached or missed.
    Goal { goal: Goal, reached: bool },
    /// The bearer of the light was hit.
    LightHurt { at: V, amount: i32 },
    Stolen { hero: u8, amount: i32 },
    /// A shot of a creature stopped at a wall or turned around.
    ShotStopped { at: V },
}

/// What a burst is made of, for its colours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    Hero,
    Fire,
    Ice,
    Spore,
    Bone,
    Foe,
    Quiet,
}

#[derive(Clone, Debug)]
pub struct Sim {
    pub tick: u32,
    pub rng: Rng,
    pub setup: Setup,
    pub heroes: Vec<Hero>,
    pub foes: Vec<Creature>,
    pub shots: Vec<Projectile>,
    pub zones: Vec<Zone>,
    pub helpers: Vec<Helper>,
    pub echoes: Vec<Echo>,
    pub room: Room,
    /// What the ground of this room does.
    pub hazard: Option<Hazard>,
    pub run: Run,
    /// Ticks everything hostile stands still.
    pub hush: u16,
    /// An echo is landing, and what it causes makes no more of them.
    pub(crate) echoing: bool,
    /// Where waves take shots along in this tick.
    washes: Vec<(V, i32)>,
    pub(crate) next_id: u32,
    /// What happened in the last tick, for pictures and sound. Not part of the rules.
    pub events: Vec<Event>,
}

impl Sim {
    pub fn new(mut setup: Setup) -> Self {
        for p in setup.picks.iter_mut().flatten() {
            p.skin = p.skin.min(2);
        }
        let mut s = Sim {
            tick: 0,
            rng: Rng::new(setup.seed),
            setup,
            heroes: setup.picks.iter().map(|p| Hero::new(*p)).collect(),
            foes: vec![],
            shots: vec![],
            zones: vec![],
            helpers: vec![],
            echoes: vec![],
            room: Room::default(),
            hazard: None,
            run: Run::default(),
            hush: 0,
            echoing: false,
            washes: vec![],
            next_id: 1,
            events: vec![],
        };
        s.begin();
        s
    }

    pub fn hash(&self) -> u64 {
        let mut h = StableHasher::default();
        (self.tick, &self.rng, &self.heroes, &self.foes, &self.shots, &self.zones).hash(&mut h);
        (&self.helpers, &self.echoes, &self.room.chambers, &self.hazard, &self.run, self.hush, self.next_id).hash(&mut h);
        h.finish()
    }

    pub fn over(&self) -> bool {
        matches!(self.run.phase, Phase::Won | Phase::Lost)
    }

    pub fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    /// How many people and bots started the run.
    pub fn party(&self) -> i32 {
        self.heroes.iter().filter(|h| !h.empty).count() as i32
    }

    pub fn step(&mut self, frame: &Frame) {
        self.events.clear();
        self.tick += 1;
        if self.over() {
            return;
        }
        self.run.people = (0..SEATS).filter(|i| !self.heroes[*i].empty && frame.bots & (1 << i) == 0).map(|i| 1 << i).sum();
        // Whoever goes first in a tick has a tiny edge, so the order changes.
        for n in 0..SEATS {
            let i = (n + self.tick as usize) % SEATS;
            if self.heroes[i].empty {
                continue;
            }
            let input = if frame.bots & (1 << i) != 0 { bot::think(self, i) } else { frame.inputs[i] };
            self.choose(i, input.pick, input.offer);
            self.step_hero(i, input);
        }
        self.hush = self.hush.saturating_sub(1);
        for i in 0..SEATS {
            if self.heroes[i].alive() {
                let at = self.heroes[i].pos;
                self.room.find_paths(i, at);
            }
        }
        if self.task(Goal::Light) {
            self.room.find_paths(crate::rooms::LIGHT, self.run.task.at);
        }
        self.step_foes();
        self.step_helpers();
        self.step_shots();
        self.step_hazard();
        self.step_zones();
        self.step_echoes();
        self.foes.retain(|f| f.hp > 0);
        self.step_run();
    }

    pub fn foe(&self, id: u16) -> Option<&Creature> {
        self.foes.iter().find(|f| f.id == id && f.hp > 0)
    }

    pub(crate) fn foe_mut(&mut self, id: u16) -> Option<&mut Creature> {
        self.foes.iter_mut().find(|f| f.id == id && f.hp > 0)
    }

    pub fn foes_within(&self, at: V, radius: i32) -> Vec<u16> {
        self.foes.iter().filter(|f| f.here() && f.pos.within(at, radius + f.radius())).map(|f| f.id).collect()
    }

    /// The creature nearest to `at`, seen from its edge.
    pub fn nearest_foe(&self, at: V, radius: i32) -> Option<u16> {
        self.foes
            .iter()
            .filter(|f| f.here())
            .map(|f| (f.pos.dist(at) - f.radius(), f.id))
            .filter(|(d, _)| *d <= radius)
            .min()
            .map(|(_, id)| id)
    }

    pub fn grubs(&self, i: usize) -> i32 {
        self.helpers.iter().filter(|h| h.by == i as u8 && matches!(h.kind, HelperKind::Grub | HelperKind::Queen)).count()
            as i32
    }

    // ---- heroes ----

    pub(crate) fn step_hero(&mut self, i: usize, input: Input) {
        if self.heroes[i].down {
            return self.step_down(i);
        }
        let ossify = self.heroes[i].gift(Gift::Ossify) > 0;
        let fighting = self.fighting();
        let h = &mut self.heroes[i];
        h.skill_cd = (h.skill_cd - 1).max(0);
        h.attack_cd = (h.attack_cd - 1).max(0);
        h.slow = h.slow.saturating_sub(1);
        h.safe = h.safe.saturating_sub(1);
        h.eclipse = h.eclipse.saturating_sub(1);
        h.wasp = h.wasp.saturating_sub(1);
        h.nimble = h.nimble.saturating_sub(1);
        h.spare_cd = h.spare_cd.saturating_sub(1);
        h.guard_cd = h.guard_cd.saturating_sub(1);
        h.toll = h.toll.saturating_sub(1);
        h.wet = h.wet.saturating_sub(1);
        h.prick_cd = h.prick_cd.saturating_sub(1);
        h.mirror_cd = h.mirror_cd.saturating_sub(1);
        h.since_hurt = h.since_hurt.saturating_add(1);
        h.since_walk = h.since_walk.saturating_add(1);
        h.shield_age = h.shield_age.saturating_add(1);
        // A shield wears off after six seconds.
        if !ossify && h.shield_age > 120 && h.shield > 0 && (fighting || !h.has(Relic::SnailShell)) {
            h.shield = (h.shield - 1 - h.shield / 20).max(0);
        }
        self.constant_gifts(i);

        // A tap just before a skill is ready still counts.
        let h = &mut self.heroes[i];
        if input.act & (Input::CAST | Input::AUTO) != 0 {
            h.cast = Some((input, CAST_BUFFER));
        }
        if h.stun > 0 {
            h.stun -= 1;
            h.moving = false;
            return;
        }
        if h.dash.is_some() {
            return self.step_dash(i);
        }
        if h.storm > 0 {
            h.storm -= 1;
            if h.storm.is_multiple_of(5) {
                let (pos, r) = (h.pos, h.wide(2_700));
                for t in self.foes_within(pos, r) {
                    self.hit(i, t, 29, How::Ultimate);
                }
                let feather = self.heroes[i].art(Art::FeatherStorm);
                if feather > 0 && self.heroes[i].storm.is_multiple_of(10) {
                    let turn = self.heroes[i].storm as i32 * 2;
                    for n in 0..8 {
                        self.shoot(Shot::Dart, i, turned(v(0, 600), n * 45 + turn), feather, How::Ultimate, 12);
                    }
                }
            }
        }
        if input.act & Input::ULT != 0 && self.heroes[i].ult >= ULT_FULL && self.fighting() && self.ultimate(i) {
            self.heroes[i].ult = if self.heroes[i].has(Relic::WindingKey) { ULT_FULL / 4 } else { 0 };
            self.events.push(Event::Ult { hero: i as u8 });
            if self.omen(Omen::LoudHearts) {
                self.rouse(20);
            }
            self.ultimate_gifts(i);
        }
        if let Some((ticks, c)) = self.heroes[i].again {
            self.heroes[i].again = (ticks > 0 && fighting).then(|| (ticks - 1, c));
            if ticks == 0 && fighting {
                // It costs nothing, and doesn't count as a third one itself.
                let (rest, casts) = (self.heroes[i].skill_cd, self.heroes[i].casts);
                self.cast(i, c);
                (self.heroes[i].skill_cd, self.heroes[i].casts) = (rest, casts);
                self.heroes[i].again = None;
                if self.heroes[i].dash.is_some() {
                    return;
                }
            }
        }
        if let Some((c, left)) = self.heroes[i].cast {
            if self.heroes[i].skill_cd == 0 {
                self.heroes[i].cast = None;
                self.cast(i, c);
            } else if self.heroes[i].skill_ready() {
                // The second dash leaves the first one's rest as it is.
                self.heroes[i].cast = None;
                let rest = self.heroes[i].skill_cd;
                self.cast(i, c);
                self.heroes[i].skill_cd = rest;
                self.heroes[i].spare_cd = 20 * self.heroes[i].art(Art::TwoWings) as u16;
            } else {
                self.heroes[i].cast = (left > 0).then(|| (c, left - 1));
            }
        }
        self.move_and_attack(i, input.mv);
    }

    fn step_down(&mut self, i: usize) {
        let at = self.heroes[i].pos;
        let help = self.run.age < crate::run::NO_HELP
            && (0..SEATS).any(|j| j != i && self.heroes[j].alive() && self.heroes[j].pos.within(at, 1_500));
        let h = &mut self.heroes[i];
        h.helped = if help { h.helped + 1 } else { h.helped.saturating_sub(1) };
        if h.helped >= HELP_TICKS {
            self.get_up(i, 40);
        }
    }

    pub(crate) fn get_up(&mut self, i: usize, percent: i32) {
        let h = &mut self.heroes[i];
        if h.empty {
            return;
        }
        h.down = false;
        h.helped = 0;
        h.hp = h.max_hp() * percent / 100;
        h.safe = 40;
        h.since_hurt = 0;
        self.events.push(Event::Up { hero: i as u8 });
    }

    fn move_and_attack(&mut self, i: usize, mv: (i8, i8)) {
        if self.heroes[i].dash.is_some() {
            return;
        }
        let stats = self.heroes[i].stats();
        let mv = v(mv.0 as i32, mv.1 as i32).clamp_len(100);
        let mut step = V::ZERO;
        let walking = mv.len2() > 15 * 15;
        let h = &mut self.heroes[i];
        if walking {
            step = mv.scale(h.speed(), 100);
            h.since_walk = 0;
            h.walked = h.walked.saturating_add(1);
        }
        let boat = h.windup > 0 && h.has(Relic::PaperBoat);
        if walking && h.nimble == 0 && !boat {
            // Walking gives up an attack that hasn't landed yet.
            h.windup = 0;
            h.target = None;
        } else {
            let pos = self.heroes[i].pos;
            let melee = stats.bolt_speed == 0;
            let sight = if melee { stats.range + 1_900 } else { stats.range };
            let busy = self.heroes[i].windup > 0;
            let keep = self.heroes[i].target.filter(|t| {
                busy && self.foe(*t).is_some_and(|f| f.here() && f.pos.within(pos, sight + 400 + f.radius()))
            });
            let target = keep.or_else(|| self.nearest_foe(pos, sight));
            let at = target.and_then(|t| self.foe(t)).map(|f| (f.pos, f.radius()));
            let (grubs, warm) = (self.grubs(i), self.warm(i));
            let h = &mut self.heroes[i];
            h.target = target;
            match at {
                None => h.windup = 0,
                Some((at, r)) => {
                    let away = at - h.pos;
                    if away != V::ZERO {
                        h.face = away.with_len(1000);
                    }
                    if h.windup > 0 {
                        h.windup -= 1;
                        if h.windup == 0 {
                            h.attack_cd = (h.attack_every(grubs, warm) - stats.windup).max(1);
                            self.land_attack(i, target.unwrap(), at);
                        }
                    } else if away.len() - r > stats.range && !walking {
                        // Heroes who hit by hand step up to someone close by.
                        step = away.with_len(h.speed().min(away.len() - r - stats.range + 100));
                    } else if h.attack_cd == 0 && away.len() - r <= stats.range {
                        h.windup = stats.windup;
                        self.events.push(Event::Swing { hero: i as u8 });
                    }
                }
            }
        }
        let h = &mut self.heroes[i];
        h.moving = step != V::ZERO;
        if h.moving {
            h.face = step.with_len(1000);
        }
        self.walk(i, step);
    }

    pub(crate) fn walk(&mut self, i: usize, step: V) {
        let before = self.heroes[i].pos;
        let mut p = before + step;
        if self.heroes[i].dash.is_none() {
            // Creatures are in the way a little, bosses completely.
            for f in &self.foes {
                if f.here() && !matches!(f.act, Act::Jump { .. }) {
                    let q = push_out(p, f.pos, f.radius() + HERO_RADIUS);
                    p = p + if f.kind.boss() { q - p } else { (q - p).scale(1, 4) };
                }
            }
        }
        let p = self.room.keep(p, HERO_RADIUS);
        self.heroes[i].pos = p;
        self.heroes[i].steps += p.dist(before);
    }

    fn land_attack(&mut self, i: usize, target: u16, at: V) {
        let h = &mut self.heroes[i];
        h.attacks += 1;
        let (stats, pos, form, kind) = (h.stats(), h.pos, h.form, h.kind);
        let twice = h.has(Relic::TuningFork) && h.attacks.is_multiple_of(5);
        let dir = (at - pos).with_len(1000);
        let hunt = if std::mem::take(&mut h.charged) { h.gift(Gift::BloodWalk) } else { 0 };
        let damage = stats.damage * (100 + hunt) / 100;
        for _ in 0..1 + twice as u8 {
            if self.art_attack(i, dir, damage) {
                continue;
            }
            match (kind, form) {
                (Kind::Knell, _) => {
                    let r = stats.range;
                    self.events.push(Event::Bell { at: pos, radius: r });
                    let all = self.foes_within(pos, r);
                    let more = self.heroes[i].art(Art::Overtone);
                    if more > 0 && all.len() >= 3 {
                        self.zone(ZoneKind::Blast, Some(i as u8), pos, r, 8, 1, damage * more / 100);
                    }
                    for t in all {
                        self.hit(i, t, damage, How::Attack);
                    }
                }
                (Kind::Cairn, 1) => {
                    let front = pos + dir.with_len(1_500);
                    for t in self.foes_within(front, 1_900) {
                        self.hit(i, t, damage, How::Attack);
                    }
                    let boom = Event::Boom { at: front, radius: 1_900, by: Some(i as u8), paint: Paint::Hero };
                    self.events.push(boom);
                }
                _ if stats.bolt_speed == 0 => {
                    if self.foe(target).is_some_and(|f| pos.within(f.pos, stats.range + 700 + f.radius())) {
                        self.hit(i, target, damage, How::Attack);
                    }
                }
                (Kind::Ember, 1) | (Kind::Thorn, 1) => {
                    let fan: &[i32] = if kind == Kind::Ember { &[-16, 0, 16] } else { &[-6, 6] };
                    for a in fan {
                        let vel = turned(dir, *a).with_len(stats.bolt_speed);
                        self.shoot(Shot::Dart, i, vel, damage, How::Attack, 9);
                    }
                    self.events.push(Event::Shoot { hero: i as u8 });
                }
                (Kind::Wisp, 1) => {
                    self.shoot(Shot::Beam, i, dir.with_len(620), damage, How::Attack, 13);
                    self.events.push(Event::Shoot { hero: i as u8 });
                }
                _ => {
                    self.shoot(Shot::Bolt(target), i, dir.with_len(stats.bolt_speed), damage, How::Attack, 60);
                    if kind == Kind::Rill && form != 1 {
                        self.shots.last_mut().unwrap().bounces = 1 + self.heroes[i].art(Art::Skipping) as u8;
                    }
                    let trap = self.heroes[i].art(Art::BubbleTrap) as u32;
                    self.shots.last_mut().unwrap().trap = trap > 0 && self.heroes[i].attacks.is_multiple_of(trap);
                    self.events.push(Event::Shoot { hero: i as u8 });
                }
            }
        }
        self.art_after_attack(i, target, damage);
        self.attack_done(i);
    }

    pub(crate) fn shoot(&mut self, shot: Shot, i: usize, vel: V, damage: i32, how: How, life: u16) {
        let pos = self.heroes[i].pos;
        let id = self.id();
        let h = &self.heroes[i];
        let back = match shot {
            Shot::Seed => h.art(Art::ReturningSeed) > 0,
            Shot::Wave => h.art(Art::Undertow) > 0,
            _ => false,
        };
        let back = if back { Back::Later } else { Back::No };
        // Needles that bounce fly further.
        let bounces = if shot == Shot::Dart { h.art(Art::Ricochet) as u8 } else { 0 };
        let life = life + 6 * bounces as u16;
        self.shots.push(Projectile { id, shot, by: Some(i as u8), pos, vel, damage, life, bounces, foe: None, how, hit: vec![], trap: false, back });
    }

    pub(crate) fn zone(&mut self, kind: ZoneKind, by: Option<u8>, pos: V, radius: i32, delay: u16, ticks: u16, damage: i32) {
        let id = self.id();
        self.zones.push(Zone { id, kind, by, pos, to: pos, radius, delay, total: delay, ticks, damage, foe: None, bound: false, hit: 0 });
    }

    /// A zone that comes from creature `t`.
    pub(crate) fn zone_of(&mut self, t: u16, kind: ZoneKind, pos: V, radius: i32, delay: u16, ticks: u16, damage: i32) {
        self.zone(kind, None, pos, radius, delay, ticks, damage);
        let foe = self.foes.iter().find(|f| f.id == t).map(|f| (t, f.kind));
        self.zones.last_mut().unwrap().foe = foe;
    }

    fn cast(&mut self, i: usize, input: Input) {
        let h = &self.heroes[i];
        let (pos, stats, kind, form) = (h.pos, h.stats(), h.kind, h.form);
        let mut dir = v(input.aim.0 as i32, input.aim.1 as i32);
        if input.act & Input::AUTO != 0 || dir == V::ZERO {
            // Fern's seed also looks for a hurt friend.
            let friend = (kind == Kind::Fern && form != 1)
                .then(|| {
                    self.heroes.iter().enumerate().find(|(j, f)| {
                        *j != i && f.alive() && f.hp * 10 < f.max_hp() * 7 && f.pos.within(pos, stats.skill_range)
                    })
                })
                .flatten()
                .map(|(_, f)| f.pos);
            let at = friend
                .or_else(|| self.nearest_foe(pos, stats.skill_range + 1_000).and_then(|t| self.foe(t)).map(|f| f.pos));
            dir = at.map_or(h.face, |p| p - pos);
        }
        let dir = if dir == V::ZERO { v(0, 1000) } else { dir.with_len(1000) };
        let me = Some(i as u8);
        let mut free = false;
        let dash = |ticks, speed| Dash { dir, ticks, speed, hit: vec![], from: pos, back: false };
        match (kind, form) {
            (Kind::Ember, _) => self.shoot(Shot::Fireball, i, dir.with_len(560), 95, How::Skill, 15),
            (Kind::Fern, 1) => self.shoot(Shot::Seed, i, dir.with_len(540), 120, How::Skill, 17),
            (Kind::Fern, _) => self.shoot(Shot::Seed, i, dir.with_len(500), 66, How::Skill, 17),
            (Kind::Cairn, _) => {
                self.heroes[i].dash = Some(dash(9, 620));
                if form == 2 && self.fighting() {
                    self.heroes[i].give_shield(60);
                }
            }
            (Kind::Gale, _) => self.heroes[i].dash = Some(dash(6, 830)),
            (Kind::Rill, _) => {
                let damage = if form == 2 { 50 } else { 66 };
                self.shoot(Shot::Wave, i, dir.with_len(430), damage, How::Skill, 16);
                if form == 2 {
                    self.shoot(Shot::Wave, i, -dir.with_len(430), damage, How::Skill, 16);
                }
            }
            (Kind::Knell, _) => {
                let at = self.room.keep(pos + dir.with_len(1_800), 500);
                let (r, rings) = (self.heroes[i].wide(3_300), if form == 2 { 6 } else { 3 } + self.heroes[i].art(Art::CarriedBell) as u16);
                self.zone(ZoneKind::Bell, me, at, r, 0, (rings - 1) * 20 + 1, if form == 2 { 50 } else { 70 });
                if form == 2 {
                    self.helper(HelperKind::Bell, i, at, 0, (rings - 1) * 20 + 1);
                }
            }
            (Kind::Wisp, _) => {
                let mut to = pos;
                for n in 1..=9 {
                    let p = pos + dir.with_len(n * 500);
                    if self.room.inside(p, HERO_RADIUS) {
                        to = p;
                    }
                }
                self.heroes[i].pos = to;
                self.heroes[i].safe = 8;
                if form == 2 {
                    let r = self.heroes[i].wide(2_600);
                    self.blast(i, to, r, 180, How::Skill, Paint::Hero);
                } else {
                    self.helper(HelperKind::Lantern, i, pos, 95, 50);
                }
            }
            (Kind::Thorn, 2) => {
                if self.fighting() {
                    self.heroes[i].give_shield(60);
                }
                self.needles(i, 14, 0, How::Skill);
                for n in 1..3 {
                    self.zone(ZoneKind::Coal, me, pos, -1, n * 7, 1, 0);
                }
            }
            (Kind::Thorn, _) => self.heroes[i].dash = Some(dash(7, 640)),
        }
        if self.heroes[i].has(Relic::TwinBell) && self.rng.below(4) == 0 {
            free = true;
        }
        let h = &mut self.heroes[i];
        h.face = dir;
        h.windup = 0;
        h.skill_cd = if free { 0 } else { h.skill_every() };
        h.casts += 1;
        if h.has(Relic::Metronome) && h.casts.is_multiple_of(3) {
            h.again = Some((10, input));
        }
        if h.has(Relic::FeatherCape) {
            h.safe = h.safe.max(10);
        }
        self.events.push(Event::Cast { hero: i as u8 });
        self.skill_gifts(i);
        self.art_cast(i, pos, dir);
    }

    pub(crate) fn needles(&mut self, i: usize, count: i32, turn: i32, how: How) {
        for n in 0..count {
            let vel = turned(v(0, 640), n * 360 / count + turn);
            self.shoot(Shot::Dart, i, vel, 17, how, 9);
        }
    }

    fn step_dash(&mut self, i: usize) {
        let h = &mut self.heroes[i];
        let Some(mut dash) = h.dash.take() else { return };
        let (kind, form, before) = (h.kind, h.form, h.pos);
        h.dash = Some(dash.clone());
        h.moving = true;
        h.face = dash.dir;
        h.since_walk = 0;
        self.walk(i, dash.dir.with_len(dash.speed));
        let pos = self.heroes[i].pos;
        let damage = match (kind, form) {
            (Kind::Cairn, 2) => 45,
            (Kind::Cairn, _) => 80,
            (Kind::Thorn, _) => 40,
            _ => 76,
        };
        let width = self.heroes[i].wide(1_150);
        // Ember is only thrown back.
        let met = if kind == Kind::Ember { vec![] } else { self.foes_within(before + (pos - before).scale(1, 2), width) };
        for t in met {
            if dash.hit.contains(&t) {
                continue;
            }
            dash.hit.push(t);
            if kind == Kind::Cairn {
                self.shove(t, dash.dir.with_len(1_900));
                self.stun(t, 16);
            }
            self.hit(i, t, damage, How::Skill);
        }
        self.art_dash(i, &dash);
        dash.ticks -= 1;
        // Running into a wall ends the dash.
        let stuck = pos.dist(before) < dash.speed / 5;
        if dash.ticks > 0 && !stuck {
            // A creature taken down makes Gale's dash ready, which is noted on the hero meanwhile.
            self.heroes[i].dash = Some(dash);
            return;
        }
        self.heroes[i].dash = self.art_dash_end(i, &dash);
        self.heroes[i].safe = self.heroes[i].safe.max(4);
        match (kind, form) {
            (Kind::Gale, 2) => {
                let r = self.heroes[i].wide(2_500);
                self.blast(i, pos, r, 40, How::Skill, Paint::Hero);
            }
            (Kind::Thorn, _) if !dash.back => self.needles(i, 16, 0, How::Skill),
            _ => {}
        }
    }

    /// Returns false when there is nothing to aim at, which keeps the ultimate for later.
    fn ultimate(&mut self, i: usize) -> bool {
        let (pos, me) = (self.heroes[i].pos, Some(i as u8));
        let near = self.nearest_foe(pos, 11_000).and_then(|t| self.foe(t)).map(|f| f.pos);
        let Some(near) = near else { return false };
        match self.heroes[i].kind {
            Kind::Ember => {
                let r = self.heroes[i].wide(3_200);
                self.zone(ZoneKind::Meteor, me, near, r, 18, 1, 260);
                let more = self.heroes[i].art(Art::FallingStars);
                if more > 0 {
                    let (turn, r) = (self.rng.below(360) as i32, self.heroes[i].wide(2_200));
                    for n in 0..2 {
                        let at = self.room.keep(near + turned(v(1_900, 0), turn + n * 180), 300);
                        self.zone(ZoneKind::Meteor, me, at, r, 28 + 10 * n as u16, 1, more);
                    }
                }
            }
            Kind::Cairn => {
                let r = self.heroes[i].wide(4_400);
                for t in self.foes_within(pos, r) {
                    self.stun(t, 34);
                }
                self.blast(i, pos, r, 190, How::Ultimate, Paint::Hero);
                self.heroes[i].give_shield(260);
                let more = self.heroes[i].art(Art::Aftershock);
                for n in 1..3 {
                    if more > 0 {
                        self.zone(ZoneKind::Blast, me, pos, r, n * 14, 1, more);
                    }
                }
            }
            Kind::Fern => {
                let r = self.heroes[i].wide(4_200);
                let longer = 20 * self.heroes[i].art(Art::WalkingGarden) as u16;
                self.zone(ZoneKind::Bloom, me, pos, r, 0, 100 + longer, 22);
            }
            Kind::Gale => self.heroes[i].storm = 80,
            Kind::Rill => {
                let r = self.heroes[i].wide(5_200);
                self.zone(ZoneKind::Whirl, me, near, r, 0, 80, 30);
            }
            Kind::Knell => {
                for t in self.foes_within(pos, 40_000) {
                    self.stun(t, 30);
                    if let Some(f) = self.foe_mut(t) {
                        f.cursed = f.cursed.max(100);
                    }
                    self.hit(i, t, 80, How::Ultimate);
                }
                self.heroes[i].toll = if self.heroes[i].art(Art::LastToll) > 0 { 100 } else { 0 };
                self.events.push(Event::Bell { at: pos, radius: 12_000 });
            }
            Kind::Wisp => {
                for h in self.heroes.iter_mut().filter(|h| h.alive()) {
                    h.eclipse = 100;
                }
                let after = self.heroes[i].art(Art::NightFlight) as u16;
                if after > 0 {
                    self.heroes[i].nimble = 100 + 20 * after;
                }
            }
            Kind::Thorn => self.zone(ZoneKind::Rain, me, pos, 9_500, 0, 80, 30),
        }
        true
    }

    pub(crate) fn helper(&mut self, kind: HelperKind, i: usize, pos: V, damage: i32, life: u16) {
        let id = self.id() as u16;
        let face = self.heroes[i].face;
        self.helpers.push(Helper { id, kind, by: i as u8, pos, face, damage, life, cd: 6 });
    }

    // ---- shots, zones and helpers ----

    fn step_shots(&mut self) {
        let shots = std::mem::take(&mut self.shots);
        let mut keep = Vec::with_capacity(shots.len());
        for mut s in shots {
            let done = match s.by {
                Some(i) => self.step_shot(&mut s, i as usize),
                None if self.hush > 0 => false,
                None => self.step_spit(&mut s),
            };
            if !done {
                keep.push(s);
            }
        }
        // Whatever was fired meanwhile goes last.
        keep.append(&mut self.shots);
        for (at, width) in std::mem::take(&mut self.washes) {
            let taken = |s: &Projectile| s.by.is_none() && s.pos.within(at, width);
            self.events.extend(keep.iter().filter(|s| taken(s)).map(|s| Event::ShotStopped { at: s.pos }));
            keep.retain(|s| !taken(s));
        }
        self.shots = keep;
    }

    /// A hero's shot. Returns whether it is done.
    fn step_shot(&mut self, s: &mut Projectile, i: usize) -> bool {
        s.life = s.life.saturating_sub(1);
        let done = s.life == 0;
        match s.shot {
            Shot::Bolt(t) => {
                let Some((at, r)) = self.foe(t).filter(|f| f.here()).map(|f| (f.pos, f.radius())) else { return true };
                let speed = s.vel.len().max(1);
                s.vel = (at - s.pos).with_len(speed);
                if !s.pos.within(at, speed + r) {
                    s.pos += s.vel;
                    return done;
                }
                s.pos = at;
                self.hit(i, t, s.damage, s.how);
                if std::mem::take(&mut s.trap) {
                    self.stun(t, 30);
                }
                if self.heroes[i].kind == Kind::Rill && self.heroes[i].form == 1 {
                    self.shove(t, s.vel.with_len(600));
                }
                if s.bounces == 0 {
                    return true;
                }
                s.bounces -= 1;
                s.hit.push(t);
                let next = self.foes_within(at, 4_200).into_iter().find(|n| !s.hit.contains(n));
                let Some(n) = next else { return true };
                s.shot = Shot::Bolt(n);
                s.damage = s.damage * 8 / 10;
                false
            }
            Shot::Dart | Shot::Beam => {
                let from = s.pos;
                s.pos += s.vel;
                let middle = from + s.vel.scale(1, 2);
                for t in self.foes_within(middle, s.vel.len() / 2 + 150) {
                    if s.hit.contains(&t) {
                        continue;
                    }
                    s.hit.push(t);
                    self.hit(i, t, s.damage, s.how);
                    if s.shot == Shot::Dart {
                        return true;
                    }
                }
                if !done && !self.room.inside(s.pos, 0) && s.bounces > 0 {
                    s.bounces -= 1;
                    s.vel = self.room.bounce(s.pos, s.vel);
                    s.pos = from;
                    s.hit.clear();
                    return false;
                }
                done || !self.room.inside(s.pos, 0)
            }
            Shot::Fireball => {
                s.pos += s.vel;
                let wall = !self.room.inside(s.pos, 0);
                if !(done || wall || !self.foes_within(s.pos, 450).is_empty()) {
                    return false;
                }
                let at = self.room.keep(s.pos, 100);
                if self.heroes[i].form == 2 {
                    let r = self.heroes[i].wide(3_000);
                    self.zone(ZoneKind::Coal, s.by, at, r, 20, 1, s.damage * 2);
                } else {
                    let r = self.heroes[i].wide(2_300);
                    self.blast(i, at, r, s.damage, How::Skill, Paint::Hero);
                    self.art_burst(i, at);
                }
                true
            }
            Shot::Seed => {
                s.pos += s.vel;
                let width = self.heroes[i].wide(650);
                for t in self.foes_within(s.pos, width) {
                    if !s.hit.contains(&t) {
                        s.hit.push(t);
                        self.slow(t, 40);
                        self.hold(t, 20 * self.heroes[i].art(Art::Snare) as u16);
                        self.hit(i, t, s.damage, How::Skill);
                        if self.heroes[i].form != 1 {
                            self.heal(Some(i), i, 7);
                        }
                    }
                }
                for j in 0..SEATS {
                    // Heroes are remembered far above creatures' numbers.
                    let mark = u16::MAX - j as u16;
                    let near = self.heroes[j].pos.within(s.pos, 1_100) && self.heroes[j].alive();
                    if j != i && near && self.heroes[i].form != 1 && !s.hit.contains(&mark) {
                        s.hit.push(mark);
                        self.heal(Some(i), j, 14);
                    }
                }
                let wall = !self.room.inside(s.pos, 0);
                if (done || wall) && self.heroes[i].form == 2 && s.back != Back::Now {
                    let at = self.room.keep(s.pos, 400);
                    self.zone(ZoneKind::Sprout, s.by, at, 5_500, 0, 140, 22);
                }
                self.flies_on(s, i, done || wall, Art::ReturningSeed)
            }
            Shot::Wave => {
                s.pos += s.vel;
                let width = self.heroes[i].wide(1_500);
                let wash = self.heroes[i].art(Art::WashAway) as u16;
                if wash > 0 {
                    // Creatures' shots of this tick are in another list, those left over are here.
                    self.washes.push((s.pos, width));
                }
                if self.heroes[i].art(Art::WetGround) > 0 && s.life.is_multiple_of(3) && self.room.inside(s.pos, 0) {
                    self.zone(ZoneKind::Water, s.by, s.pos, width, 0, 100, 0);
                }
                for t in self.foes_within(s.pos, width) {
                    if !s.hit.contains(&t) {
                        s.hit.push(t);
                        self.hit(i, t, s.damage, How::Skill);
                        self.stun(t, 20 * wash);
                    }
                    self.shove(t, s.vel.scale(8, 10));
                }
                for j in 0..SEATS {
                    let mark = u16::MAX - j as u16;
                    let near = self.heroes[j].pos.within(s.pos, width) && self.heroes[j].alive();
                    if near && self.heroes[i].form == 2 && !s.hit.contains(&mark) {
                        s.hit.push(mark);
                        self.heal(Some(i), j, 7);
                    }
                }
                let wall = !self.room.inside(s.pos, 0);
                self.flies_on(s, i, done || wall, Art::Undertow)
            }
            Shot::Spit | Shot::Orb => true,
        }
    }

    /// The end of a seed's or wave's flight, or the start of its way back. Returns whether it is done.
    fn flies_on(&self, s: &mut Projectile, i: usize, done: bool, art: Art) -> bool {
        let home = self.heroes[i].pos - s.pos;
        let speed = s.vel.len();
        match s.back {
            Back::No => done,
            Back::Later => {
                if done {
                    s.back = Back::Now;
                    s.damage = s.damage * self.heroes[i].art(art) / 100;
                    s.life = 40;
                    s.pos = self.room.keep(s.pos, 100);
                    // Creatures can be hit again.
                    s.hit.clear();
                    s.vel = home.with_len(speed);
                }
                false
            }
            Back::Now => {
                if home.len() > speed {
                    s.vel = home.with_len(speed);
                }
                s.life == 0 || home.len() <= speed
            }
        }
    }

    fn step_spit(&mut self, s: &mut Projectile) -> bool {
        s.life = s.life.saturating_sub(1);
        s.pos += s.vel;
        if self.shot_stopped(s.pos) {
            self.events.push(Event::ShotStopped { at: s.pos });
            return true;
        }
        let r = if s.shot == Shot::Orb { 420 } else { 260 };
        for i in 0..SEATS {
            if self.heroes[i].alive() && self.heroes[i].pos.within(s.pos, r + HERO_RADIUS) {
                if self.heroes[i].has(Relic::MirrorShard) && self.heroes[i].mirror_cd == 0 {
                    self.heroes[i].mirror_cd = 60;
                    self.events.push(Event::ShotStopped { at: s.pos });
                    self.shoot(Shot::Dart, i, -s.vel.with_len(500), 60, How::Gift, 24);
                    return true;
                }
                self.hurt(i, s.damage, s.foe);
                return true;
            }
        }
        self.light_hurt(s.damage, |p| p.within(s.pos, r + HERO_RADIUS)) || s.life == 0 || !self.room.inside(s.pos, 0)
    }

    fn step_zones(&mut self) {
        let zones = std::mem::take(&mut self.zones);
        let mut keep = Vec::with_capacity(zones.len());
        for mut z in zones {
            if z.by.is_none() && self.hush > 0 {
                keep.push(z);
                continue;
            }
            let gone = |s: &Sim, t| s.foe(t).is_none_or(|f| !matches!(f.act, Act::Warn { .. } | Act::Jump { .. }));
            if z.bound && z.foe.is_some_and(|(t, _)| gone(self, t)) {
                continue;
            }
            if z.delay > 0 {
                z.delay -= 1;
                if z.delay > 0 {
                    keep.push(z);
                    continue;
                }
            }
            match z.by {
                Some(i) => self.hero_zone(&mut z, i as usize),
                None => self.foe_zone(&mut z),
            }
            z.ticks = z.ticks.saturating_sub(1);
            if z.ticks > 0 {
                keep.push(z);
            }
        }
        keep.append(&mut self.zones);
        self.zones = keep;
    }

    fn hero_zone(&mut self, z: &mut Zone, i: usize) {
        // What comes along with its hero.
        let h = &self.heroes[i];
        let along = match z.kind {
            ZoneKind::Bell => h.art(Art::CarriedBell) > 0,
            ZoneKind::Bloom => h.art(Art::WalkingGarden) > 0,
            _ => false,
        };
        if along && h.alive() {
            z.pos = h.pos;
        }
        match z.kind {
            ZoneKind::Meteor => {
                self.blast(i, z.pos, z.radius, z.damage, How::Ultimate, Paint::Fire);
                // Only the first of several leaves fire.
                if z.total == 18 {
                    self.zone(ZoneKind::Burn, z.by, z.pos, z.radius, 0, 80, 20);
                }
            }
            // Thorn's urchin uses it to shoot again later.
            ZoneKind::Coal if z.radius < 0 => {
                if self.heroes[i].alive() {
                    self.needles(i, 14, z.total as i32 * 2, How::Skill);
                }
            }
            ZoneKind::Coal => {
                self.blast(i, z.pos, z.radius, z.damage, How::Skill, Paint::Fire);
                self.art_burst(i, z.pos);
            }
            ZoneKind::Blast => {
                let how = if self.heroes[i].kind == Kind::Cairn { How::Ultimate } else { How::Gift };
                self.blast(i, z.pos, z.radius, z.damage, how, Paint::Hero);
            }
            ZoneKind::Bush => {
                if let Some(t) = self.foes_within(z.pos, z.radius).first() {
                    self.hold(*t, 20);
                    self.hit(i, *t, z.damage, How::Gift);
                    z.ticks = 0;
                }
            }
            ZoneKind::Water => {
                for t in self.foes_within(z.pos, z.radius) {
                    self.slow(t, 4);
                }
                if self.heroes[i].pos.within(z.pos, z.radius) {
                    self.heroes[i].wet = 3;
                }
            }
            ZoneKind::Burn if z.ticks % 10 == 0 => {
                for t in self.foes_within(z.pos, z.radius) {
                    self.hit(i, t, z.damage, How::Gift);
                }
            }
            ZoneKind::Fire | ZoneKind::Needles if z.ticks % 10 == 0 => {
                for t in self.foes_within(z.pos, z.radius) {
                    self.hit(i, t, z.damage, How::Gift);
                }
            }
            ZoneKind::Cloud if z.ticks % 10 == 0 => {
                for t in self.foes_within(z.pos, z.radius) {
                    self.give_venom(i, t, z.damage);
                }
            }
            ZoneKind::Bloom if z.ticks % 10 == 0 => {
                for j in 0..SEATS {
                    if self.heroes[j].alive() && self.heroes[j].pos.within(z.pos, z.radius) {
                        self.heal(Some(i), j, if j == i { 14 } else { 5 });
                    }
                }
                for t in self.foes_within(z.pos, z.radius) {
                    self.slow(t, 14);
                    self.hit(i, t, z.damage, How::Ultimate);
                }
            }
            ZoneKind::Whirl => {
                for t in self.foes_within(z.pos, z.radius) {
                    let Some(f) = self.foe(t) else { continue };
                    let away = z.pos - f.pos;
                    if away.len() > 700 {
                        self.shove(t, away.with_len(170));
                    }
                    if z.ticks % 10 == 0 {
                        self.hit(i, t, z.damage, How::Ultimate);
                    }
                }
                let burst = self.heroes[i].art(Art::Geyser);
                if burst > 0 && z.ticks == 1 {
                    self.blast(i, z.pos, z.radius, burst, How::Ultimate, Paint::Hero);
                    for t in self.foes_within(z.pos, z.radius) {
                        let away = self.foe(t).unwrap().pos - z.pos;
                        self.shove(t, (if away == V::ZERO { v(0, 1) } else { away }).with_len(3_000));
                    }
                }
            }
            ZoneKind::Bell if z.ticks % 20 == 1 => {
                self.events.push(Event::Bell { at: z.pos, radius: z.radius });
                let pull = 1_000 * self.heroes[i].art(Art::CallingBell);
                for t in self.foes_within(z.pos, z.radius) {
                    let Some(away) = self.foe(t).map(|f| z.pos - f.pos) else { continue };
                    if pull > 0 && away.len() > 700 {
                        self.shove(t, away.with_len(pull.min(away.len() - 700)));
                    }
                    self.slow(t, 24);
                    self.hit(i, t, z.damage, How::Skill);
                }
            }
            ZoneKind::Rain if z.ticks % 4 == 0 => {
                let all = self.foes_within(z.pos, z.radius);
                if !all.is_empty() {
                    let t = all[self.rng.below(all.len() as u32) as usize];
                    if let Some(at) = self.foe(t).map(|f| f.pos) {
                        self.blast(i, at, 1_300, z.damage, How::Ultimate, Paint::Hero);
                        let hold = 20 * self.heroes[i].art(Art::PinnedDown) as u16;
                        for t in self.foes_within(at, 1_300) {
                            self.hold(t, hold);
                        }
                    }
                }
            }
            ZoneKind::Sprout if z.ticks % 14 == 0 => {
                if let Some(t) = self.nearest_foe(z.pos, z.radius)
                    && let Some(at) = self.foe(t).map(|f| f.pos)
                {
                    self.shoot(Shot::Bolt(t), i, (at - z.pos).with_len(560), z.damage, How::Skill, 40);
                    self.shots.last_mut().unwrap().pos = z.pos;
                }
            }
            _ => {}
        }
    }

    fn foe_zone(&mut self, z: &mut Zone) {
        let near = |h: &Hero, z: &Zone| h.alive() && h.pos.within(z.pos, z.radius + HERO_RADIUS / 2);
        match z.kind {
            ZoneKind::Slam => {
                self.events.push(Event::Boom { at: z.pos, radius: z.radius, by: None, paint: Paint::Foe });
                if z.foe.is_some() {
                    self.light_hurt(z.damage, |p| p.within(z.pos, z.radius + HERO_RADIUS / 2));
                }
                for i in 0..SEATS {
                    let dry = z.foe.is_none() && self.heroes[i].has(Relic::Umbrella);
                    if near(&self.heroes[i], z) && !dry {
                        let before = self.heroes[i].damage_taken;
                        self.hurt(i, z.damage, z.foe);
                        if let Some((t, Foe::Pilferer)) = z.foe
                            && self.heroes[i].damage_taken > before
                        {
                            self.steal(t, i);
                        }
                    }
                }
            }
            ZoneKind::Web => {
                for h in self.heroes.iter_mut().filter(|h| near(h, z) && h.dash.is_none()) {
                    h.slow = h.slow.max(4);
                }
            }
            ZoneKind::Line => {
                self.events.push(Event::Boom { at: z.to, radius: z.radius, by: None, paint: Paint::Foe });
                self.light_hurt(z.damage, |p| off_line(p, z.pos, z.to) < z.radius + HERO_RADIUS / 2);
                for i in 0..SEATS {
                    let h = &self.heroes[i];
                    if h.alive() && off_line(h.pos, z.pos, z.to) < z.radius + HERO_RADIUS / 2 {
                        let before = self.heroes[i].damage_taken;
                        self.hurt(i, z.damage, z.foe);
                        if let Some((t, Foe::Angler)) = z.foe
                            && self.heroes[i].damage_taken > before
                            && let Some(at) = self.foe(t).map(|f| f.pos)
                        {
                            let away = at - self.heroes[i].pos;
                            self.push_hero(i, away.with_len((away.len() - 1_100).clamp(0, 3_600)));
                        }
                    }
                }
            }
            ZoneKind::Acid | ZoneKind::Flame if z.ticks % 10 == 0 => {
                self.light_hurt(z.damage, |p| p.within(z.pos, z.radius + HERO_RADIUS / 2));
                for i in 0..SEATS {
                    let h = &self.heroes[i];
                    if near(h, z) && h.dash.is_none() && !h.has(Relic::OiledCloak) {
                        if z.kind == ZoneKind::Acid {
                            self.heroes[i].slow = self.heroes[i].slow.max(12);
                        }
                        self.hurt(i, z.damage, z.foe);
                    }
                }
            }
            ZoneKind::Ring => {
                // One without a creature is the heart's own beat.
                let beat = z.foe.is_none();
                if beat {
                    self.ring_scalds(z);
                }
                let (now, band) = (ring_at(z), 520);
                for i in 0..SEATS {
                    let h = &self.heroes[i];
                    let away = h.pos - z.pos;
                    let there = (away.len() - now).abs() < band;
                    if h.alive() && z.hit & (1 << i) == 0 && there && !in_gap(away, z.to) {
                        z.hit |= 1 << i;
                        if beat {
                            self.hazard_hurts(i, z.damage);
                        } else {
                            self.hurt(i, z.damage, z.foe);
                        }
                    }
                }
            }
            _ => {}
        }
    }

    fn step_echoes(&mut self) {
        for e in &mut self.echoes {
            e.ticks -= 1;
        }
        let now: Vec<Echo> = self.echoes.iter().filter(|e| e.ticks == 0).cloned().collect();
        self.echoes.retain(|e| e.ticks > 0);
        self.echoing = true;
        for e in now {
            self.hit(e.by as usize, e.foe, e.damage, How::Echo);
        }
        self.echoing = false;
    }

    fn step_helpers(&mut self) {
        let mut helpers = std::mem::take(&mut self.helpers);
        for h in &mut helpers {
            let i = h.by as usize;
            if h.kind != HelperKind::Queen {
                h.life = h.life.saturating_sub(1);
            } else if self.heroes[i].gift(Gift::Queen) == 0 {
                h.life = 0;
            }
            h.cd = (h.cd - 1).max(0);
            if matches!(h.kind, HelperKind::Lantern | HelperKind::Bell | HelperKind::Doll) {
                if h.kind == HelperKind::Bell && self.heroes[i].art(Art::CarriedBell) > 0 {
                    h.pos = self.heroes[i].pos;
                }
                let light = self.heroes[i].art(Art::LitLantern);
                if light > 0
                    && h.cd == 0
                    && h.kind == HelperKind::Lantern
                    && let Some(at) = self.nearest_foe(h.pos, 6_500)
                {
                    h.cd = 8;
                    self.shoot_at(i, h.pos, at, 480, light, How::Gift);
                }
                if h.life == 0 && h.kind == HelperKind::Lantern {
                    let r = self.heroes[i].wide(2_400);
                    self.blast(i, h.pos, r, h.damage, How::Skill, Paint::Hero);
                }
                continue;
            }
            let speed = if h.kind == HelperKind::Queen { 210 } else { 240 };
            match self.nearest_foe(h.pos, 8_000).and_then(|t| self.foe(t)).map(|f| (f.id, f.pos, f.radius())) {
                Some((t, at, r)) => {
                    let away = at - h.pos;
                    if away != V::ZERO {
                        h.face = away.with_len(1000);
                    }
                    if away.len() > r + 500 {
                        h.pos += away.with_len(speed);
                    } else if h.cd == 0 {
                        h.cd = 18;
                        self.hit(i, t, h.damage, How::Grub);
                    }
                }
                None => {
                    let around = turned(v(1_300, 0), h.id as i32 * 137);
                    let away = self.heroes[i].pos + around - h.pos;
                    if away.len() > 500 {
                        h.pos += away.with_len(speed.min(away.len()));
                        h.face = away.with_len(1000);
                    }
                }
            }
            h.pos = self.room.keep(h.pos, 250);
            let bite = self.heroes[i].gift(Gift::LastBite);
            if h.life == 0 && bite > 0 && h.kind == HelperKind::Grub {
                self.blast(i, h.pos, 1_700, bite, How::Gift, Paint::Spore);
            }
        }
        helpers.retain(|h| h.life > 0);
        helpers.append(&mut self.helpers);
        self.helpers = helpers;
    }
}

/// How far a spreading ring has got.
pub fn ring_at(z: &Zone) -> i32 {
    z.radius - z.ticks as i32 * RING_SPEED
}
pub const RING_SPEED: i32 = 190;

/// Whether someone stands in one of a ring's two gaps, which lie towards `gap` and opposite.
pub fn in_gap(away: V, gap: V) -> bool {
    let (a, g) = (away.with_len(1000), gap.with_len(1000));
    // 24 degrees to each side.
    a.dot(g).abs() > 913_000
}

/// The distance from `p` to the stretch from `a` to `b`.
pub fn off_line(p: V, a: V, b: V) -> i32 {
    let along = b - a;
    let l = along.len2();
    if l == 0 {
        return p.dist(a);
    }
    let t = (p - a).dot(along).clamp(0, l);
    p.dist(a + v((along.x as i64 * t / l) as i32, (along.y as i64 * t / l) as i32))
}
