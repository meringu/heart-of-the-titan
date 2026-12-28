//! Creatures and bosses: their numbers, texts and what they do.

use crate::math::*;
use serde::Serialize;

/// How a creature fights. Every attack shows itself before it lands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mind {
    /// Walks up and bites the spot in front of it.
    Bite,
    /// Keeps away and shoots this many at once, this many degrees apart.
    Shoot(u8, u8),
    /// Runs in a straight line through whoever is there.
    Charge,
    /// Jumps on someone from a distance.
    Leap,
    /// Never moves. Shoots all around, this many at once.
    Turret(u8),
    /// Stays behind others and heals them.
    Heal,
    /// Stays behind others and shields them.
    Guard,
    /// Goes under the ground and comes up below someone.
    Burrow,
    /// Runs up and explodes.
    Burst,
    /// Keeps away and calls small ones.
    Call(Foe),
    /// Keeps away and throws something heavy where someone stands.
    Lob,
    /// Keeps away and blows everyone back.
    Blow,
    /// Keeps away and throws webs that slow whoever walks in them.
    Web,
    /// Never moves. Shut most of the time, and hard then. Opens to shoot this many.
    Shut(u8),
    /// Throws a thread in a line and pulls whoever it hits to itself.
    Hook,
    /// Never stops flying, and drops something heavy where it is.
    Bomb,
    /// Bites marrow out of a purse and runs away with it.
    Steal,
    /// Keeps away and makes the others attack at once and walk faster.
    Drum,
    /// Three lines, one beside the other, one after the other.
    Sweep,
    /// Never moves. Hatches creatures of the room until it is broken.
    Nest,
    /// Never moves. What is in it comes back after a while.
    Egg,
    Boss,
}

/// What happens where it dies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rest {
    Nothing,
    Splits(Foe, u8),
    /// Leaves acid.
    Pool,
    Explodes,
    /// Leaves an egg, once.
    Egg,
}

pub struct FoeInfo {
    pub name: &'static str,
    pub text: &'static str,
    /// 0 to 3, or 9 for those who aren't in ordinary waves.
    pub world: u8,
    pub hp: i32,
    pub speed: i32,
    pub damage: i32,
    pub radius: i32,
    /// How much of a wave's budget it takes.
    pub cost: i32,
    pub mind: Mind,
    /// How close it wants to be to attack.
    pub reach: i32,
    /// Ticks between attacks.
    pub every: i32,
    /// Ticks of warning.
    pub warn: i32,
    pub rest: Rest,
    /// Percent less damage from the front.
    pub shell: i32,
}

macro_rules! foes {
    ($($id:ident $name:literal $text:literal [$world:literal, $hp:literal, $speed:literal, $damage:literal, $radius:literal, $cost:literal] $mind:expr, [$reach:literal, $every:literal, $warn:literal], $rest:expr, $shell:literal;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
        #[repr(u8)]
        pub enum Foe { $($id),* }
        pub const FOES: &[Foe] = &[$(Foe::$id),*];
        const INFO: &[FoeInfo] = &[$(FoeInfo {
            name: $name, text: $text, world: $world, hp: $hp, speed: $speed, damage: $damage, radius: $radius, cost: $cost,
            mind: $mind, reach: $reach, every: $every, warn: $warn, rest: $rest, shell: $shell,
        }),*];
    };
}

use Mind::*;
use Rest::{Explodes, Nothing, Pool, Splits};

foes! {
    // The Shell. Moss, broken light, things that crawled in from outside.
    Mite "Mite" "Comes in crowds and bites" [0, 85, 150, 14, 340, 2] Bite, [1_100, 26, 11], Nothing, 0;
    Spitter "Spitter" "Spits from a distance" [0, 100, 110, 17, 380, 3] Shoot(1, 0), [6_000, 46, 12], Nothing, 0;
    Tusker "Tusker" "A beetle that runs in a straight line. Its front is hard" [0, 260, 105, 32, 560, 5] Charge, [6_500, 78, 20], Nothing, 45;
    Puffcap "Puffcap" "A mushroom that heals the others" [0, 150, 85, 0, 420, 4] Heal, [5_000, 60, 14], Nothing, 0;
    Digger "Digger" "Goes under and comes up where you stand" [0, 160, 140, 28, 440, 4] Burrow, [9_000, 90, 17], Nothing, 0;
    Barnacle "Barnacle" "Sits still and shoots all around" [0, 230, 0, 14, 520, 4] Turret(6), [9_000, 62, 14], Nothing, 0;
    Webber "Webber" "Throws webs that slow you" [0, 130, 125, 0, 420, 3] Web, [6_500, 84, 14], Nothing, 0;
    Clam "Clam" "Shut, and hard to hurt. Open for 2 seconds when it shoots" [0, 210, 0, 12, 560, 4] Shut(4), [7_500, 96, 16], Nothing, 80;

    // The Lungs. Pale caves where the wind comes and goes.
    Drifter "Drifter" "Floats to you and bursts" [1, 95, 120, 38, 420, 3] Burst, [1_300, 20, 18], Explodes, 0;
    Whistler "Whistler" "Shoots three at once" [1, 125, 115, 13, 390, 4] Shoot(3, 18), [6_200, 54, 13], Nothing, 0;
    Clinger "Clinger" "Jumps from far away" [1, 135, 130, 26, 420, 3] Leap, [5_600, 60, 17], Nothing, 0;
    Bellow "Bellow" "Breathes out hard and pushes everyone away" [1, 240, 80, 12, 600, 5] Blow, [5_200, 92, 18], Nothing, 0;
    Gnat "Gnat" "Small, fast and never alone" [1, 50, 190, 11, 260, 1] Bite, [950, 22, 10], Nothing, 0;
    Veil "Veil" "Shields the others" [1, 170, 95, 0, 440, 4] Guard, [5_200, 84, 14], Nothing, 0;
    Angler "Angler" "Throws a line and pulls you to it" [1, 180, 95, 20, 470, 4] Hook, [6_800, 80, 19], Nothing, 0;
    Kite "Kite" "Never stands still, and drops seeds that burst" [1, 120, 185, 22, 420, 4] Bomb, [6_000, 17, 0], Nothing, 0;

    // The Gut. Acid, and whatever the Titan swallowed.
    Leech "Leech" "Bites, and heals itself with it" [2, 130, 155, 18, 380, 3] Bite, [1_200, 28, 16], Nothing, 0;
    Blister "Blister" "Bursts into acid when it dies" [2, 150, 110, 20, 480, 3] Bite, [1_300, 34, 16], Pool, 0;
    Slinger "Slinger" "Throws acid where you stand" [2, 145, 100, 19, 430, 4] Lob, [7_500, 64, 21], Nothing, 0;
    Stonebelly "Stonebelly" "Slow, heavy, and hard in front" [2, 420, 88, 44, 700, 7] Leap, [4_200, 92, 23], Nothing, 40;
    Brooder "Brooder" "Calls maggots" [2, 230, 75, 0, 560, 6] Call(Foe::Maggot), [7_000, 110, 18], Nothing, 0;
    Maggot "Maggot" "Small and fast. Brooders and the Glutton call them" [9, 40, 165, 11, 260, 1] Bite, [950, 24, 10], Nothing, 0;
    Pilferer "Pilferer" "Takes 12 marrow and runs. Catch it within 9 seconds to get it back" [2, 150, 175, 10, 380, 3] Steal, [1_200, 40, 12], Nothing, 0;
    Moulter "Moulter" "Leaves an egg when it dies. Break the egg, or it is back after 5 seconds" [2, 160, 135, 22, 440, 4] Bite, [1_300, 36, 17], Rest::Egg, 0;
    Egg "Moulter's Egg" "A Moulter comes out of it after 5 seconds" [9, 90, 0, 0, 380, 1] Mind::Egg, [0, 0, 0], Nothing, 0;
    Lasher "Lasher" "A worm that whips in a line" [2, 170, 120, 25, 430, 4] Charge, [5_500, 60, 16], Nothing, 0;

    // The Heart. The Titan's own guards.
    Cell "White Cell" "Splits in two" [3, 170, 135, 20, 520, 4] Bite, [1_400, 30, 16], Splits(Foe::Half, 2), 0;
    Half "Half Cell" "Small and fast. White Cells split into two of them, and Callers call them" [9, 70, 165, 14, 340, 1] Bite, [1_050, 26, 16], Nothing, 0;
    Clot "Clot" "Shields the others" [3, 250, 85, 0, 560, 5] Guard, [5_200, 76, 14], Nothing, 0;
    Lancer "Lancer" "Runs in a straight line, again and again" [3, 200, 140, 30, 450, 5] Charge, [6_800, 52, 17], Nothing, 0;
    Pulser "Pulser" "Shoots all around with every beat" [3, 220, 95, 17, 480, 5] Turret(9), [9_000, 50, 13], Nothing, 0;
    Caller "Caller" "Calls Half Cells" [3, 210, 90, 0, 470, 6] Call(Foe::Half), [7_000, 100, 16], Nothing, 0;
    Volley "Volley" "Shoots five at once" [3, 170, 115, 14, 420, 5] Shoot(5, 14), [6_400, 56, 14], Nothing, 0;
    Drummer "Drummer" "With every beat, creatures near it attack at once and walk faster" [3, 230, 90, 0, 520, 5] Drum, [7_000, 104, 20], Nothing, 0;
    Sweeper "Sweeper" "Strikes along three lines, one after the other" [3, 210, 105, 26, 500, 5] Sweep, [7_500, 84, 22], Nothing, 0;

    // In rooms where nests have to be broken.
    Nest "Nest" "Hatches creatures until it is broken" [9, 420, 0, 0, 900, 0] Mind::Nest, [0, 110, 0], Nothing, 0;

    // Comes when the Titan is awake.
    Antibody "Antibody" "Jumps on you. More keep coming while the Titan is Awake" [9, 200, 165, 34, 560, 0] Leap, [4_600, 50, 18], Nothing, 0;

    // Bosses.
    Hermit "The Hermit" "A crab in a piece of the shell. Charges, strikes the ground under you and calls Mites" [9, 4_000, 120, 35, 1_350, 0] Boss, [0, 0, 0], Nothing, 0;
    RootMother "Root Mother" "Never moves. Strikes in lines, shoots all around and calls creatures" [9, 4_200, 0, 33, 1_500, 0] Boss, [0, 0, 0], Nothing, 0;
    Choir "The Windpipes" "Pulls you in, blows you away and sends rings over the floor. Stand in a ring's gap" [9, 7_600, 105, 36, 1_300, 0] Boss, [0, 0, 0], Nothing, 0;
    Eel "Breath Eel" "Rushes across the room up to five times in a row, and blows you away" [9, 7_200, 170, 42, 1_200, 0] Boss, [0, 0, 0], Nothing, 0;
    Gullet "The Gullet" "Dives and comes up below you, leaves acid and calls Leeches" [9, 11_500, 130, 46, 1_500, 0] Boss, [0, 0, 0], Nothing, 0;
    Glutton "The Glutton" "Jumps on you, throws acid and calls Maggots" [9, 12_500, 100, 48, 1_700, 0] Boss, [0, 0, 0], Nothing, 0;
    Warden "The Warden" "Charges, strikes in lines and calls Half Cells" [9, 11_000, 135, 47, 1_050, 0] Boss, [0, 0, 0], Nothing, 0;
    TheHeart "The Heart" "Never moves. Sends rings, spirals and lines, and calls guards" [9, 25_500, 0, 44, 2_300, 0] Boss, [0, 0, 0], Nothing, 0;
}

impl Foe {
    pub fn info(self) -> &'static FoeInfo {
        &INFO[self as usize]
    }
    pub fn boss(self) -> bool {
        self.info().mind == Boss
    }
}

/// One thing a boss can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Move {
    /// Circles under heroes, one after another: how many, and the radius.
    Slams(u8, i32),
    /// Circles all over the room: how many.
    Rain(u8),
    /// Lines from the boss through the heroes: how many, in a fan.
    Lines(u8),
    /// Shots all around: how many.
    Burst(u8),
    /// Shots in a turning spiral: arms.
    Spiral(u8),
    /// Shots in a fan at someone: how many.
    Fan(u8),
    /// Rings that spread over the floor with two gaps: how many.
    Rings(u8),
    /// Runs across the room: how many times.
    Charges(u8),
    /// Jumps on someone, with a ring.
    Jump,
    /// Goes under and comes up below someone: how many times.
    Dive(u8),
    /// Calls creatures: which and how many.
    Call(Foe, u8),
    /// Acid thrown around: how many pools.
    Pools(u8),
    /// Pulls everyone in, then a blow around itself.
    Inhale,
    /// Pushes everyone away.
    Exhale,
}

/// What a boss does in each of its phases: from full health, from two thirds, from one third.
pub fn moves(boss: Foe, phase: usize) -> &'static [Move] {
    use Move::*;
    let all: [&[Move]; 3] = match boss {
        Foe::Hermit => [
            &[Slams(3, 1_900), Charges(1), Fan(5)],
            &[Slams(4, 2_000), Charges(2), Call(Foe::Mite, 4), Fan(7)],
            &[Charges(3), Slams(5, 2_100), Rain(9), Fan(9), Call(Foe::Mite, 5)],
        ],
        Foe::RootMother => [
            &[Lines(3), Burst(12), Call(Foe::Mite, 3)],
            &[Lines(5), Spiral(3), Call(Foe::Spitter, 2), Slams(4, 1_800)],
            &[Lines(7), Spiral(4), Rain(12), Burst(18), Call(Foe::Digger, 2)],
        ],
        Foe::Choir => [
            &[Fan(5), Rings(1), Exhale],
            &[Fan(7), Rings(2), Spiral(3), Inhale],
            &[Spiral(5), Rings(3), Inhale, Call(Foe::Gnat, 6), Burst(16)],
        ],
        Foe::Eel => [
            &[Charges(2), Fan(5), Exhale],
            &[Charges(3), Burst(14), Slams(4, 1_800), Exhale],
            &[Charges(5), Spiral(4), Rain(11), Inhale],
        ],
        Foe::Gullet => [
            &[Dive(1), Pools(4), Fan(5)],
            &[Dive(2), Inhale, Pools(5), Call(Foe::Leech, 3)],
            &[Dive(3), Inhale, Pools(6), Spiral(4), Call(Foe::Leech, 3)],
        ],
        Foe::Glutton => [
            &[Jump, Pools(3), Lines(1)],
            &[Jump, Lines(3), Call(Foe::Maggot, 5), Pools(5)],
            &[Jump, Lines(5), Inhale, Rain(12), Call(Foe::Maggot, 6)],
        ],
        Foe::Warden => [
            &[Lines(1), Charges(1), Slams(2, 1_900)],
            &[Lines(3), Charges(2), Rings(1), Call(Foe::Half, 3)],
            &[Charges(3), Lines(5), Rings(2), Slams(5, 1_900)],
        ],
        _ => [
            &[Rings(2), Burst(16), Lines(4), Call(Foe::Cell, 2)],
            &[Rings(3), Spiral(4), Rain(11), Lines(6), Call(Foe::Lancer, 2)],
            &[Rings(4), Spiral(6), Rain(16), Lines(8), Inhale, Call(Foe::Half, 5)],
        ],
    };
    all[phase.min(2)]
}

/// What makes an elite different.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[repr(u8)]
pub enum Trait {
    Swift,
    Armoured,
    Burning,
    Splitting,
    Thirsty,
    Thorny,
    Volatile,
    Mending,
    Leading,
    Stormy,
}
pub const TRAITS: [(Trait, &str, &str); 10] = [
    (Trait::Swift, "Swift", "Walks and attacks faster"),
    (Trait::Armoured, "Armoured", "Has a shield that comes back"),
    (Trait::Burning, "Burning", "Leaves fire where it walks"),
    (Trait::Splitting, "Splitting", "Leaves small ones when it dies"),
    (Trait::Thirsty, "Thirsty", "Heals when it hurts you"),
    (Trait::Thorny, "Thorny", "Answers hits with a ring of shots"),
    (Trait::Volatile, "Volatile", "Explodes when it dies"),
    (Trait::Mending, "Healing", "Heals all the time"),
    (Trait::Leading, "Leading", "Creatures near it hit harder"),
    (Trait::Stormy, "Stormy", "The ground around you bursts from time to time"),
];

/// The names of the worlds.
pub const WORLDS: [&str; 4] = ["The Shell", "The Lungs", "The Gut", "The Heart"];

pub const BOSSES: [[Foe; 2]; 4] = [
    [Foe::Hermit, Foe::RootMother],
    [Foe::Choir, Foe::Eel],
    [Foe::Gullet, Foe::Glutton],
    [Foe::TheHeart, Foe::TheHeart],
];

/// A direction `degrees` further round, in whole numbers.
pub fn turned(dir: V, degrees: i32) -> V {
    let (s, c) = sin_cos(degrees);
    let (x, y) = (dir.x as i64, dir.y as i64);
    v(((x * c - y * s) / 1000) as i32, ((x * s + y * c) / 1000) as i32)
}

/// How many degrees `dir` is turned from straight up, to the nearest five.
pub fn angle(dir: V) -> i32 {
    let dir = dir.with_len(1000);
    (0..72).map(|n| n * 5).max_by_key(|a| (turned(v(0, 1000), *a).dot(dir), -a)).unwrap()
}

/// Sine and cosine in thousandths.
pub fn sin_cos(degrees: i32) -> (i64, i64) {
    // Bhaskara's approximation, good to a fifth of a percent.
    let half = |d: i64| 4_000 * d * (180 - d) / (40_500 - d * (180 - d));
    let sin = |d: i32| {
        let d = d.rem_euclid(360) as i64;
        if d <= 180 { half(d) } else { -half(d - 180) }
    };
    (sin(degrees), sin(degrees + 90))
}
