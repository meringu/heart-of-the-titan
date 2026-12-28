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
            Kind::Cairn => [775, 192, 2_100, 51, 19, 5, 0, 120, 5_600],
            Kind::Fern => [470, 205, 5_400, 31, 15, 4, 560, 95, 8_500],
            Kind::Gale => [480, 224, 2_000, 39, 12, 3, 0, 75, 5_000],
            Kind::Rill => [540, 212, 4_800, 34, 16, 4, 520, 100, 6_500],
            Kind::Knell => [765, 196, 2_600, 45, 20, 5, 0, 130, 5_000],
            Kind::Wisp => [510, 218, 5_000, 26, 10, 3, 480, 110, 4_500],
            Kind::Thorn => [445, 208, 5_200, 22, 12, 2, 700, 100, 4_000],
        });
        match (self, form) {
            // Three short bolts in a fan.
            (Kind::Ember, 1) => (s.range, s.damage, s.attack_every) = (4_400, 26, 18),
            (Kind::Ember, 2) => s.skill_every = 110,
            // One slow blow for everyone in front.
            (Kind::Cairn, 1) => (s.damage, s.attack_every, s.windup) = (90, 32, 9),
            (Kind::Cairn, 2) => s.skill_every = 215,
            (Kind::Fern, 1) => (s.damage, s.skill_every) = (40, 85),
            (Kind::Fern, 2) => s.skill_every = 140,
            // Throws feathers.
            (Kind::Gale, 1) => (s.range, s.damage, s.attack_every, s.bolt_speed) = (4_600, 24, 12, 760),
            (Kind::Gale, 2) => s.skill_every = 95,
            (Kind::Rill, 1) => s.damage = 48,
            (Kind::Rill, 2) => s.skill_every = 185,
            (Kind::Knell, 1) => (s.damage, s.attack_every) = (31, 13),
            (Kind::Knell, 2) => s.skill_every = 205,
            (Kind::Wisp, 1) => (s.damage, s.range) = (66, 6_600),
            (Kind::Wisp, 2) => s.skill_every = 70,
            (Kind::Thorn, 1) => (s.range, s.damage) = (3_400, 15),
            (Kind::Thorn, 2) => s.skill_every = 145,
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
        role: "A fox who fights from a distance with fire",
        attack: "Throws a small flame",
        skill: ["Fireball", "Explodes on the first creature it hits, and hurts everything around it"],
        ultimate: ["Meteor", "Drops on the nearest creature after a second and sets the ground on fire"],
        forms: [
            ["Torch", "Throws one flame at a time, a long way"],
            ["Sparks", "Throws three short flames at once, in a fan"],
            ["Coal", "Fireballs land, wait a second, then explode. The blast is bigger and deals twice the damage"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Cairn",
        role: "A pile of living rocks who likes to get close",
        attack: "Punches",
        skill: ["Charge", "Charges forward, pushing creatures along and stunning them"],
        ultimate: ["Quake", "Stuns and hurts everything around Cairn, and gives Cairn a shield"],
        forms: [
            ["Boulder", "Quick punches that hit one creature at a time"],
            ["Anvil", "Slow, heavy punches that hit everything in front"],
            ["Rampart", "Charge deals less damage, but gives Cairn 60 shield"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Fern",
        role: "A gardener who heals friends and slows creatures down",
        attack: "Throws a thorn",
        skill: ["Seed", "Flies through everyone. It heals friends, hurts and slows creatures, and heals Fern a little for each one it touches"],
        ultimate: ["Bloom", "Flowers grow around you for 5 seconds. They heal you and your friends, and hurt creatures"],
        forms: [
            ["Sower", "Seeds heal friends and slow creatures"],
            ["Briar", "Seeds deal 80% more damage and recharge faster, but don't heal"],
            ["Orchard", "Seeds take root where they land and shoot at creatures for 7 seconds"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Gale",
        role: "A fast owl who cuts straight through crowds",
        attack: "Slashes with a wing",
        skill: ["Dash", "Cuts through everything in the way. If it kills something, you can dash again straight away. Gale can't be hurt while dashing"],
        ultimate: ["Whirlwind", "Gale spins for four seconds, moving faster than usual. Nothing can push Gale around"],
        forms: [
            ["Talon", "Fast slashes up close"],
            ["Feather", "Throws feathers from a distance"],
            ["Cyclone", "Dash ends in a spin that hurts everything around Gale"],
        ],
        price: 0,
    },
    HeroInfo {
        name: "Rill",
        role: "An otter who pushes crowds around with water",
        attack: "Throws a bubble that bounces to a second creature",
        skill: ["Wave", "A wide wave that sweeps creatures away"],
        ultimate: ["Whirlpool", "Sucks creatures in for four seconds"],
        forms: [
            ["Stream", "Bubbles bounce once"],
            ["Tide", "Bubbles don't bounce, but they deal more damage and push creatures back"],
            ["Spring", "Waves go both ways, and heal you and any friends they touch"],
        ],
        price: 60,
    },
    HeroInfo {
        name: "Knell",
        role: "A tough beetle with a very loud bell",
        attack: "Rings a bell that hurts everything around Knell",
        skill: ["Toll", "Puts down a bell that rings three times. Each ring hurts and slows everything near it"],
        ultimate: ["Dirge", "Stuns every creature in the room. They take 40% more damage for 5 seconds"],
        forms: [
            ["Bronze", "Slow, heavy rings"],
            ["Silver", "Rings faster, but deals less damage"],
            ["Iron", "Toll's bell rings six times and attracts creatures"],
        ],
        price: 90,
    },
    HeroInfo {
        name: "Wisp",
        role: "A moth with a lantern who's hard to catch",
        attack: "Shoots small lights that home in on creatures",
        skill: ["Blink", "Teleports a short distance. The lantern Wisp leaves behind distracts creatures until it explodes"],
        ultimate: ["Eclipse", "For five seconds, creatures can't see you or your friends, and all your hits are critical"],
        forms: [
            ["Moth", "Lots of small lights"],
            ["Hawk Moth", "One slow, powerful light that goes straight through creatures"],
            ["Death's-head", "Blink explodes where Wisp lands instead of where Wisp left"],
        ],
        price: 130,
    },
    HeroInfo {
        name: "Thorn",
        role: "A hedgehog with a lot of needles",
        attack: "Shoots needles very fast",
        skill: ["Curl", "Rolls forward, then shoots needles in all directions. Thorn can't be hurt while rolling"],
        ultimate: ["Needle Rain", "Needles rain down on creatures all over the room for four seconds"],
        forms: [
            ["Quill", "One stream of needles with a long reach"],
            ["Burr", "Two needles at once with a short reach"],
            ["Urchin", "Thorn curls up on the spot, shoots needles in all directions three times and gets 60 shield"],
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
    t("Thick Skin", "{}% more health", 2, 3, 50),
    t("Strong Arm", "Deal {}% more damage", 3, 2, 120),
    t("Quick Feet", "Walk {}% faster", 3, 2, 60),
    t("Second Wind", "Get back up with 30% health, once per run", 1, 1, 150),
    t("Deep Pockets", "Start each run with {} marrow", 50, 2, 50),
    t("Picky", "Swap the gifts you're offered {} time(s) per run", 1, 4, 30),
    t("Soft Voice", "The Titan wakes up {}% slower", 8, 2, 100),
    t("Lucky", "{}% more chance to find rare gifts", 8, 2, 115),
    t("Rested", "Heal {} after each room", 4, 2, 85),
    t("Quick Hands", "Your skill's cooldown is {}% shorter", 3, 2, 100),
    t("Rage", "Your ultimate charges {}% faster", 10, 2, 85),
    t("Keepsake", "Start each run with a random relic", 1, 1, 150),
];
