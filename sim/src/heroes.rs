//! Eight heroes with three forms each, and the talents bought between runs.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Kind {
    Ember,
    Cairn,
    Fern,
    Gale,
    Rill,
    Knell,
    Wisp,
    Thorn,
}

pub const KINDS: [Kind; 8] =
    [Kind::Ember, Kind::Cairn, Kind::Fern, Kind::Gale, Kind::Rill, Kind::Knell, Kind::Wisp, Kind::Thorn];

/// Distances are thousandths of a step, times are ticks (20 a second), speeds are per tick.
#[derive(Clone, Copy)]
pub struct Stats {
    pub hp: i32,
    pub speed: i32,
    pub range: i32,
    pub damage: i32,
    pub attack_every: i32,
    /// Ticks between starting an attack and it landing or leaving the hand.
    pub windup: i32,
    /// 0 for heroes who hit by hand.
    pub bolt_speed: i32,
    pub skill_every: i32,
    pub skill_range: i32,
}

const fn stats(a: [i32; 9]) -> Stats {
    let [hp, speed, range, damage, attack_every, windup, bolt_speed, skill_every, skill_range] = a;
    Stats { hp, speed, range, damage, attack_every, windup, bolt_speed, skill_every, skill_range }
}

impl Kind {
    pub fn stats(self, form: u8) -> Stats {
        let mut s = stats(match self {
            Kind::Ember => [660, 205, 6_000, 56, 17, 4, 620, 90, 8_000],
            Kind::Cairn => [820, 192, 2_100, 59, 19, 5, 0, 120, 5_600],
            Kind::Fern => [590, 205, 5_400, 39, 15, 4, 560, 95, 8_500],
            Kind::Gale => [460, 224, 2_000, 38, 12, 3, 0, 75, 5_000],
            Kind::Rill => [610, 212, 4_800, 42, 16, 4, 520, 100, 6_500],
            Kind::Knell => [720, 196, 2_600, 40, 20, 5, 0, 130, 5_000],
            Kind::Wisp => [540, 218, 5_000, 31, 10, 3, 480, 110, 4_500],
            Kind::Thorn => [385, 208, 5_200, 19, 12, 2, 700, 100, 4_000],
        });
        match (self, form) {
            // Three short bolts in a fan.
            (Kind::Ember, 1) => (s.range, s.damage, s.attack_every) = (4_400, 27, 18),
            (Kind::Ember, 2) => s.skill_every = 110,
            // One slow blow for everyone in front.
            (Kind::Cairn, 1) => (s.damage, s.attack_every, s.windup) = (100, 32, 9),
            (Kind::Cairn, 2) => s.skill_every = 190,
            (Kind::Fern, 1) => (s.damage, s.skill_every) = (43, 85),
            (Kind::Fern, 2) => s.skill_every = 140,
            // Throws feathers.
            (Kind::Gale, 1) => (s.range, s.damage, s.attack_every, s.bolt_speed) = (4_600, 25, 12, 760),
            (Kind::Gale, 2) => s.skill_every = 95,
            (Kind::Rill, 1) => s.damage = 48,
            (Kind::Rill, 2) => s.skill_every = 150,
            (Kind::Knell, 1) => (s.damage, s.attack_every) = (31, 13),
            (Kind::Knell, 2) => s.skill_every = 205,
            (Kind::Wisp, 1) => (s.damage, s.range) = (66, 6_600),
            (Kind::Wisp, 2) => s.skill_every = 70,
            (Kind::Thorn, 1) => (s.range, s.damage) = (3_400, 16),
            (Kind::Thorn, 2) => s.skill_every = 135,
            _ => {}
        }
        if (self, form) == (Kind::Wisp, 1) {
            (s.attack_every, s.windup) = (24, 7);
        }
        s
    }

    pub fn info(self) -> &'static HeroInfo {
        &HEROES[self as usize]
    }
}

pub struct HeroInfo {
    pub name: &'static str,
    pub role: &'static str,
    pub attack: &'static str,
    pub skill: [&'static str; 2],
    pub ultimate: [&'static str; 2],
    /// The three forms: name and what is different.
    pub forms: [[&'static str; 2]; 3],
    /// Echoes to unlock it; 0 from the start.
    pub price: u16,
}

const HEROES: [HeroInfo; 8] = [
    HeroInfo {
        name: "Ember",
        role: "A fox who throws fire from far away",
        attack: "Throws a small flame",
        skill: ["Fireball", "Bursts on the first creature it meets and hurts every creature near it"],
        ultimate: ["Meteor", "Lands on the nearest creature after a second and leaves the ground burning"],
        forms: [
            ["Torch", "One flame at a time, thrown far"],
            ["Sparks", "Attacks throw three short flames in a fan"],
            ["Coal", "Fireballs stop where they land, wait a second and do twice the damage in a wider burst"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Cairn",
        role: "Living stones that fight up close",
        attack: "Hits by hand",
        skill: ["Charge", "Runs forward, shoves creatures along and stuns them"],
        ultimate: ["Quake", "Stuns and hurts every creature around Cairn and gives a shield"],
        forms: [
            ["Boulder", "Quick fists, one creature at a time"],
            ["Anvil", "Slow blows that hit every creature in front"],
            ["Rampart", "Charge gives Cairn 60 shield and does less damage"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Fern",
        role: "A gardener who heals and slows",
        attack: "Throws a thorn",
        skill: ["Seed", "Flies through everyone: heals friends, hurts and slows creatures, and heals Fern a little for each"],
        ultimate: ["Bloom", "Flowers grow for 5 seconds around the place where you cast it. They heal you and your friends and hurt creatures"],
        forms: [
            ["Sower", "Seeds heal and slow"],
            ["Briar", "Seeds do 80% more damage, come back sooner and don't heal"],
            ["Orchard", "Seeds take root where they land and shoot at creatures for 7 seconds"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Gale",
        role: "A fast owl who cuts through crowds",
        attack: "Cuts with a wing",
        skill: ["Dash", "Cuts through every creature in the way. A creature it takes down makes it ready again. Nothing hurts Gale during a dash"],
        ultimate: ["Whirlwind", "Spins for four seconds, faster than usual, and nothing pushes Gale"],
        forms: [
            ["Talon", "Fast cuts up close"],
            ["Feather", "Throws feathers instead of cutting"],
            ["Cyclone", "Dash ends with a whirl that hurts every creature around"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Rill",
        role: "An otter who moves the crowd with water",
        attack: "Throws a bubble that bounces to a second creature",
        skill: ["Wave", "A wide wave that carries creatures away"],
        ultimate: ["Whirlpool", "Pulls creatures in for four seconds"],
        forms: [
            ["Stream", "Bubbles bounce once"],
            ["Tide", "Attacks don't bounce, do more damage and push"],
            ["Spring", "Waves run both ways and heal you and the friends they touch"],
        ],
        price: 60,
    },
    HeroInfo {
        name: "Knell",
        role: "A beetle whose bell hurts every creature around it",
        attack: "Rings the bell, which hurts every creature around Knell",
        skill: ["Toll", "Sets down a bell that rings three times, hurting and slowing every creature near it"],
        ultimate: ["Dirge", "Stuns every creature in the room and makes them take 40% more damage for 5 seconds"],
        forms: [
            ["Bronze", "Slow, heavy rings"],
            ["Silver", "Rings faster and softer"],
            ["Iron", "Toll's bell stays for six rings and draws creatures to it"],
        ],
        price: 90,
    },
    HeroInfo {
        name: "Wisp",
        role: "A moth with a lantern, hard to catch",
        attack: "Sends out quick small lights that find their way",
        skill: ["Blink", "Moves a short way at once and leaves a lantern that creatures attack instead, until it bursts"],
        ultimate: ["Eclipse", "For five seconds creatures can't see you or your friends, and all your hits are critical"],
        forms: [
            ["Moth", "Many small lights"],
            ["Hawk Moth", "One slow, strong light that goes through creatures"],
            ["Death's-head", "Blink bursts where Wisp lands, not where it left"],
        ],
        price: 130,
    },
    HeroInfo {
        name: "Thorn",
        role: "A hedgehog full of needles",
        attack: "Shoots needles very fast",
        skill: ["Curl", "Rolls forward and shoots needles all around at the end. Nothing hurts Thorn while rolling"],
        ultimate: ["Needle Rain", "Needles fall on creatures all over the room for four seconds"],
        forms: [
            ["Quill", "One stream of needles, from far away"],
            ["Burr", "Two needles at once, from close by"],
            ["Urchin", "Curl doesn't roll. It shoots needles all around three times and gives 60 shield"],
        ],
        price: 180,
    },
];

/// What a form costs; the first of each hero is free.
pub const FORM_PRICE: [u16; 3] = [0, 50, 90];

pub struct TalentInfo {
    pub name: &'static str,
    /// `{}` stands for the amount at the rank shown.
    pub text: &'static str,
    pub each: i32,
    pub ranks: u8,
    pub price: u16,
}

const fn t(name: &'static str, text: &'static str, each: i32, ranks: u8, price: u16) -> TalentInfo {
    TalentInfo { name, text, each, ranks, price }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Talent {
    Health,
    Damage,
    Speed,
    SecondWind,
    Purse,
    Rerolls,
    Quiet,
    Rarity,
    Mend,
    Skill,
    Ultimate,
    Hoard,
}
pub const TALENTS: usize = 12;

pub const TALENT_INFO: [TalentInfo; TALENTS] = [
    t("Thick Skin", "{}% more health", 4, 3, 50),
    t("Strong Arm", "{}% more damage", 5, 2, 120),
    t("Quick Feet", "Walk {}% faster", 3, 2, 60),
    t("Second Wind", "Once in a run, get up again with 30% health", 1, 1, 150),
    t("Deep Pockets", "Start with {} marrow", 50, 2, 50),
    t("Picky", "Ask for other gifts {} time(s) in a run", 1, 4, 30),
    t("Soft Voice", "The Titan wakes {}% more slowly", 8, 2, 100),
    t("Lucky", "{}% more chance of a better gift", 10, 2, 115),
    t("Rested", "Heal {} at the end of each room", 6, 2, 85),
    t("Quick Hands", "Your skill is ready {}% sooner", 4, 2, 100),
    t("Rage", "Your ultimate fills {}% faster", 10, 2, 85),
    t("Keepsake", "Start with a random relic", 1, 1, 150),
];
