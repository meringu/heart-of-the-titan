//! What spirits give: 80 gifts, 28 bonds between two spirits, and 40 relics. Names, texts and numbers are all here.

use serde::{Deserialize, Serialize};

macro_rules! table {
    ($name:ident, $all:ident, $row:ty, [$($id:ident = $value:expr),* $(,)?]) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[repr(u8)]
        pub enum $name { $($id),* }
        pub const $all: &[$name] = &[$($name::$id),*];
        impl $name {
            pub fn info(self) -> &'static $row {
                const ROWS: &[$row] = &[$($value),*];
                &ROWS[self as usize]
            }
        }
    };
}
pub(crate) use table;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(u8)]
pub enum Spirit {
    Cinder,
    Rime,
    Storm,
    Rot,
    Marrow,
    Blood,
    Swarm,
    Hush,
}
pub const SPIRITS: [Spirit; 8] = [
    Spirit::Cinder,
    Spirit::Rime,
    Spirit::Storm,
    Spirit::Rot,
    Spirit::Marrow,
    Spirit::Blood,
    Spirit::Swarm,
    Spirit::Hush,
];

impl Spirit {
    /// Its name in texts. Marrow is also what merchants are paid with, so the spirit of that id is called Bone.
    pub fn name(self) -> &'static str {
        ["Cinder", "Rime", "Storm", "Rot", "Bone", "Blood", "Swarm", "Hush"][self as usize]
    }

    /// What the page says about it.
    pub fn about(self) -> &'static str {
        match self {
            Spirit::Cinder => "Burns: damage that comes out over a few seconds",
            Spirit::Rime => "Chills: slows, and freezes at 100 chill",
            Spirit::Storm => "Lightning that jumps from one creature to the next",
            Spirit::Rot => "Venom: every stack hurts until it wears off",
            Spirit::Marrow => "Shields that take damage before your health does",
            Spirit::Blood => "More damage, critical hits and healing from hits",
            Spirit::Swarm => "Grubs that hatch and fight beside you",
            Spirit::Hush => "Hits that land a second time, and less noise",
        }
    }
}

/// Where a gift goes. A hero has one gift in each of the first four places.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Place {
    Attack,
    Skill,
    Ultimate,
    Walk,
    Always,
    Legend,
    Bond,
}

pub struct GiftInfo {
    pub spirit: Spirit,
    /// The second spirit of a bond.
    pub other: Option<Spirit>,
    pub place: Place,
    pub name: &'static str,
    /// `{}` stands for the gift's number.
    pub text: &'static str,
    /// The number at the lowest rarity.
    pub base: i32,
}

const fn g(spirit: Spirit, place: Place, name: &'static str, text: &'static str, base: i32) -> GiftInfo {
    GiftInfo { spirit, other: None, place, name, text, base }
}
const fn b(spirit: Spirit, other: Spirit, name: &'static str, text: &'static str, base: i32) -> GiftInfo {
    GiftInfo { spirit, other: Some(other), place: Place::Bond, name, text, base }
}

use Place::*;
use Spirit::{Blood, Cinder, Hush, Marrow, Rime, Rot, Storm, Swarm};

table!(Gift, GIFTS, GiftInfo, [
    CinderAttack = g(Cinder, Attack, "Kindled Hand", "Attacks burn for {} damage", 26),
    CinderSkill = g(Cinder, Skill, "Wildfire", "Your skill burns for {} damage", 95),
    CinderUltimate = g(Cinder, Ultimate, "Firestorm", "Your ultimate burns every creature within 5 steps for {} damage", 230),
    CinderWalk = g(Cinder, Walk, "Hot Heels", "You leave a trail of fire that does {} damage twice a second", 15),
    Bellows = g(Cinder, Always, "Bellows", "Burning creatures take {}% more damage", 14),
    Tinder = g(Cinder, Always, "Tinder", "Burns do {}% more damage", 40),
    Flashpoint = g(Cinder, Always, "Flashpoint", "Burning creatures explode when they die, for {} damage", 60),
    Hearth = g(Cinder, Always, "Hearth", "Heal {} when a burning creature dies", 4),
    Kiln = g(Cinder, Always, "Kiln", "Attack {}% faster while something near you burns", 20),
    Pyre = g(Cinder, Legend, "Pyre", "Burns no longer run out, and do {}% more damage", 25),

    RimeAttack = g(Rime, Attack, "Cold Hand", "Attacks give {} chill", 34),
    RimeSkill = g(Rime, Skill, "Hailstone", "Your skill gives {} chill", 78),
    RimeUltimate = g(Rime, Ultimate, "Whiteout", "Your ultimate freezes every creature within 5 steps and does {} damage", 130),
    RimeWalk = g(Rime, Walk, "Frost Print", "Walking gives creatures close to you {} chill twice a second", 13),
    Brittle = g(Rime, Always, "Brittle", "Chilled and frozen creatures take {}% more damage", 18),
    Shatter = g(Rime, Always, "Shatter", "Frozen creatures burst when they die, for {} damage", 100),
    Numb = g(Rime, Always, "Numb", "Chilled creatures hit {}% softer", 30),
    ColdBlood = g(Rime, Always, "Cold Blood", "Freezing a creature makes your skill ready {}% sooner", 25),
    Glaze = g(Rime, Always, "Glaze", "Freezing a creature gives you {} shield", 25),
    AbsoluteZero = g(Rime, Legend, "Absolute Zero", "A creature that freezes gives every creature near it {} chill", 60),

    StormAttack = g(Storm, Attack, "Live Wire", "Attacks jump to 2 more creatures for {}% of their damage", 45),
    StormSkill = g(Storm, Skill, "Lightning Strike", "Lightning hits whoever your skill hits, for {} damage", 76),
    StormUltimate = g(Storm, Ultimate, "Thunderstorm", "For 5 seconds, lightning hits a creature near you 4 times a second for {} damage", 34),
    StormWalk = g(Storm, Walk, "Static Step", "Every 6 steps you send out lightning at 3 creatures for {} damage", 48),
    Conductor = g(Storm, Always, "Conductor", "Lightning does {}% more damage and jumps once more", 25),
    Paralysis = g(Storm, Always, "Paralysis", "Lightning has a {}% chance to stun for a second", 16),
    Overload = g(Storm, Always, "Overload", "Lightning has a {}% chance to do double damage", 28),
    Quickening = g(Storm, Always, "Quickening", "Attack {}% faster", 14),
    Grounding = g(Storm, Always, "Grounding", "Each lightning hit fills your ultimate by {}%", 1),
    Thunderhead = g(Storm, Legend, "Thunderhead", "Every 2 seconds lightning hits 3 creatures near you for {} damage", 90),

    RotAttack = g(Rot, Attack, "Rotten Hand", "Attacks give {} venom", 2),
    RotSkill = g(Rot, Skill, "Spore Burst", "Your skill gives {} venom", 7),
    RotUltimate = g(Rot, Ultimate, "Plague", "Your ultimate gives every creature within 5 steps {} venom", 18),
    RotWalk = g(Rot, Walk, "Puffballs", "Every 4 steps you leave a cloud that gives {} venom", 3),
    Contagion = g(Rot, Always, "Contagion", "When a creature dies, {}% of its venom passes to those near it", 50),
    Weakness = g(Rot, Always, "Weakness", "Creatures with venom walk {}% slower", 20),
    Bitter = g(Rot, Always, "Bitter", "Venom does {}% more damage", 35),
    Compost = g(Rot, Always, "Compost", "Each creature that dies with venom fills your ultimate by {}%", 5),
    ThickSap = g(Rot, Always, "Thick Sap", "Venom lasts {}% longer", 60),
    Blight = g(Rot, Legend, "Blight", "Creatures with 15 venom or more take {}% more damage from everything", 30),

    MarrowAttack = g(Marrow, Attack, "Bone Hand", "Attacks give you {} shield", 4),
    MarrowSkill = g(Marrow, Skill, "Rib Cage", "Your skill gives you {} shield", 36),
    MarrowUltimate = g(Marrow, Ultimate, "Ossuary", "Your ultimate gives you and your friends {} shield", 190),
    MarrowWalk = g(Marrow, Walk, "Long Bones", "Walking gives you {} shield each step", 3),
    Splinters = g(Marrow, Always, "Splinters", "When you are hit, every creature close to you takes {} damage", 45),
    Dense = g(Marrow, Always, "Dense", "You take {}% less damage", 11),
    Growth = g(Marrow, Always, "Growth", "{} more health", 110),
    Bulwark = g(Marrow, Always, "Bulwark", "{}% more damage while you have a shield", 16),
    Mending = g(Marrow, Always, "Mending", "Heal {} when a room is clear", 28),
    Ossify = g(Marrow, Legend, "Ossify", "Your shield no longer wears off, and a broken shield does {} damage around you", 220),

    BloodAttack = g(Blood, Attack, "Red Hand", "Attacks do {}% more damage", 54),
    BloodSkill = g(Blood, Skill, "Open Wound", "Your skill does {}% more damage", 60),
    BloodUltimate = g(Blood, Ultimate, "Red Mist", "Your ultimate does {}% more damage and heals you for a tenth of your health", 60),
    BloodWalk = g(Blood, Walk, "Hunt", "After walking for a second, your next attack does {}% more damage", 125),
    Keen = g(Blood, Always, "Keen", "{}% more chance of a critical hit, which does double damage", 11),
    Cruel = g(Blood, Always, "Cruel", "Critical hits do {}% more damage", 45),
    Thirst = g(Blood, Always, "Thirst", "Attacks heal you for {}% of their damage", 5),
    Frenzy = g(Blood, Always, "Frenzy", "{}% more damage while you have less than half your health", 32),
    Trophy = g(Blood, Always, "Trophy", "{}% more damage for each elite and boss taken down from now on", 5),
    RedFeast = g(Blood, Legend, "Red Feast", "Critical hits heal you for {}", 5),

    SwarmAttack = g(Swarm, Attack, "Nest Hand", "One attack in five hatches a grub that bites for {}", 11),
    SwarmSkill = g(Swarm, Skill, "Clutch", "Your skill hatches 2 grubs that bite for {}", 11),
    SwarmUltimate = g(Swarm, Ultimate, "Great Hatching", "Your ultimate hatches 7 grubs that bite for {}", 15),
    SwarmWalk = g(Swarm, Walk, "Egg Trail", "Every 9 steps a grub hatches that bites for {}", 13),
    Brood = g(Swarm, Always, "Brood", "Grubs bite {}% harder", 40),
    LongLife = g(Swarm, Always, "Long Life", "Grubs live {}% longer", 60),
    Escort = g(Swarm, Always, "Escort", "You take {}% less damage while you have 3 grubs", 18),
    LastBite = g(Swarm, Always, "Last Bite", "Grubs explode at the end of their life, for {} damage", 40),
    Frenzied = g(Swarm, Always, "Pack", "You attack {}% faster for each grub, up to 6 grubs", 4),
    Queen = g(Swarm, Legend, "Queen", "A queen stays with you. She bites for {} and never dies", 60),

    HushAttack = g(Hush, Attack, "Second Hand", "Attacks land again after a moment for {}% of their damage", 62),
    HushSkill = g(Hush, Skill, "Second Voice", "Your skill lands again after a moment for {}% of its damage", 110),
    HushUltimate = g(Hush, Ultimate, "Great Silence", "Your ultimate stops every creature and shot for 3 seconds and does {} damage", 130),
    HushWalk = g(Hush, Walk, "Light Step", "{}% chance to take no damage while you walk", 25),
    SoftSteps = g(Hush, Always, "Soft Steps", "The Titan wakes {}% more slowly", 14),
    Lullaby = g(Hush, Always, "Lullaby", "The Titan sleeps {}% deeper after each clear room", 2),
    Stillness = g(Hush, Always, "Stillness", "{}% more damage after standing still for a second", 25),
    Focus = g(Hush, Always, "Focus", "Your skill is ready {}% sooner", 13),
    Ambush = g(Hush, Always, "Ambush", "{}% more damage to creatures that haven't been hurt yet", 60),
    Silence = g(Hush, Legend, "Perfect Silence", "All your hits land again after a moment for {}% of their damage", 40),

    Steam = b(Cinder, Rime, "Steam", "Freezing a burning creature does its burn at once, and {}% more", 100),
    ForkedFire = b(Cinder, Storm, "Forked Fire", "Lightning burns for {} damage", 22),
    Firedamp = b(Cinder, Rot, "Firedamp", "Burning a creature with 5 venom makes an explosion for {} damage", 70),
    Slag = b(Cinder, Marrow, "Slag", "While you have a shield, creatures close to you burn for {} each half second", 14),
    Fever = b(Cinder, Blood, "Fever", "Critical hits burn for {} damage", 60),
    Fireflies = b(Cinder, Swarm, "Fireflies", "Grub bites burn for {} damage", 9),
    Afterglow = b(Cinder, Hush, "Afterglow", "Second hits burn for {} damage", 25),
    Frostbolt = b(Rime, Storm, "Frostbolt", "Lightning gives {} chill", 11),
    Permafrost = b(Rime, Rot, "Permafrost", "Venom gives {} chill each half second", 7),
    IcePlate = b(Rime, Marrow, "Ice Plate", "Being hit while you have a shield gives every creature near you {} chill", 40),
    ColdCut = b(Rime, Blood, "Cold Cut", "{}% more chance of a critical hit on chilled and frozen creatures", 25),
    FrostMites = b(Rime, Swarm, "Frost Mites", "Grub bites give {} chill", 9),
    StillAir = b(Rime, Hush, "Still Air", "Creatures stay frozen {}% longer", 100),
    SporeStorm = b(Storm, Rot, "Spore Storm", "Lightning gives {} venom", 2),
    LightningRod = b(Storm, Marrow, "Lightning Rod", "Being hit while you have a shield sends out lightning for {} damage", 80),
    NerveShock = b(Storm, Blood, "Nerve Shock", "Critical hits send out lightning for {} damage", 38),
    Glowworms = b(Storm, Swarm, "Glowworms", "Grub bites jump to another creature for {} damage", 13),
    Thunderclap = b(Storm, Hush, "Thunderclap", "Second hits send out lightning for {} damage", 28),
    FungalPlate = b(Rot, Marrow, "Fungal Plate", "Each creature that dies with venom gives you {} shield", 28),
    BadBlood = b(Rot, Blood, "Bad Blood", "Venom heals you for {}% of its damage", 5),
    Carriers = b(Rot, Swarm, "Carriers", "Grub bites give {} venom", 1),
    SlowDeath = b(Rot, Hush, "Slow Death", "Second hits give {} venom", 3),
    BoneEdge = b(Marrow, Blood, "Bone Edge", "Attacks do {}% of your shield as extra damage", 14),
    Exoskeleton = b(Marrow, Swarm, "Exoskeleton", "Each grub that hatches gives you {} shield", 18),
    HollowBone = b(Marrow, Hush, "Hollow Bone", "{} shield each half second after standing still for a second", 9),
    Bloodsuckers = b(Blood, Swarm, "Bloodsuckers", "Grub bites heal you for {}", 1),
    FirstBlood = b(Blood, Hush, "First Blood", "The first hit on a creature is always critical and does {}% more damage", 50),
    QuietBrood = b(Swarm, Hush, "Quiet Brood", "Every third creature your grubs take down lets the Titan sleep {}% deeper", 1),
]);

/// Common, rare, epic. Bonds and legends are always epic.
pub const RARITY: [i32; 3] = [100, 140, 190];

/// A gift someone has.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Owned {
    pub gift: Gift,
    pub rarity: u8,
    /// Times it was improved.
    pub level: u8,
}

impl Owned {
    pub fn value(self) -> i32 {
        let base = self.gift.info().base;
        let k = if matches!(self.gift.info().place, Bond | Legend) { 100 } else { RARITY[self.rarity.min(2) as usize] };
        let exact = base * k * (100 + 30 * self.level as i32);
        // Rounded up, so small numbers grow too.
        ((exact + 9_999) / 10_000).max(base + self.level as i32)
    }
}

/// Something a gift works with. Without a source of it the gift does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Burn,
    Chill,
    Venom,
    Lightning,
    Grubs,
    Shield,
    /// Hits that land a second time.
    Echo,
}

impl Gift {
    /// What this gift is worth nothing without.
    pub fn needs(self) -> &'static [Need] {
        use Gift::*;
        match self {
            Bellows | Tinder | Flashpoint | Hearth | Kiln | Pyre => &[Need::Burn],
            Brittle | Shatter | Numb | ColdBlood | Glaze | AbsoluteZero | ColdCut | StillAir => &[Need::Chill],
            Conductor | Paralysis | Overload | Grounding | ForkedFire | Frostbolt | SporeStorm => &[Need::Lightning],
            Contagion | Weakness | Bitter | Compost | ThickSap | Blight | Permafrost | FungalPlate | BadBlood => &[Need::Venom],
            Brood | LongLife | Escort | LastBite | Frenzied | Fireflies | FrostMites | Glowworms | Carriers | Exoskeleton
            | Bloodsuckers | QuietBrood => &[Need::Grubs],
            Bulwark | Ossify | Slag | IcePlate | LightningRod | BoneEdge => &[Need::Shield],
            Afterglow | Thunderclap | SlowDeath => &[Need::Echo],
            Steam => &[Need::Burn, Need::Chill],
            Firedamp => &[Need::Burn, Need::Venom],
            _ => &[],
        }
    }

    /// Whether it gives this to whoever has it, by itself.
    pub fn gives(self, what: Need) -> bool {
        use Gift::*;
        let of = |s: Spirit| self.info().spirit == s && matches!(self.info().place, Attack | Skill | Ultimate | Walk);
        match what {
            // Hot Heels does its damage at once.
            Need::Burn => of(Cinder) && self != CinderWalk || matches!(self, ForkedFire | Slag | Fever | Fireflies | Afterglow),
            Need::Chill => of(Rime) || matches!(self, Frostbolt | Permafrost | IcePlate | FrostMites),
            Need::Venom => of(Rot) || matches!(self, SporeStorm | Carriers | SlowDeath),
            Need::Lightning => of(Storm) || matches!(self, Thunderhead | LightningRod | NerveShock | Glowworms | Thunderclap),
            Need::Grubs => of(Swarm) || self == Queen,
            Need::Shield => of(Spirit::Marrow) || matches!(self, Glaze | FungalPlate | Exoskeleton | HollowBone),
            Need::Echo => matches!(self, HushAttack | HushSkill | Silence),
        }
    }
}

/// The spirit's gift for one of the four places.
pub fn gift_for(spirit: Spirit, place: Place) -> Option<Gift> {
    GIFTS.iter().copied().find(|g| g.info().spirit == spirit && g.info().place == place && place != Bond)
}

pub struct RelicInfo {
    pub name: &'static str,
    pub text: &'static str,
}

const fn r(name: &'static str, text: &'static str) -> RelicInfo {
    RelicInfo { name, text }
}

table!(Relic, RELICS, RelicInfo, [
    CrackedLantern = r("Cracked Lantern", "20% more damage to creatures more than 4 steps away"),
    IronTooth = r("Iron Tooth", "20% more damage to creatures within 2 steps"),
    OldBoot = r("Old Boot", "Walk 10% faster"),
    BeetleWing = r("Beetle Wing", "The first hit you take in each room does nothing"),
    RiverStone = r("River Stone", "150 more health"),
    Honeycomb = r("Honeycomb", "Heal 30 when a room is clear"),
    Hourglass = r("Hourglass", "Your skill is ready 15% sooner"),
    TuningFork = r("Tuning Fork", "Every fifth attack hits twice"),
    Cork = r("Cork", "The Titan wakes 20% more slowly"),
    HeavyPurse = r("Heavy Purse", "75 marrow now, and a quarter more from now on"),
    SpareHeart = r("Spare Heart", "Once, get up with half your health instead of falling"),
    SharpShell = r("Sharp Shell", "12% more chance of a critical hit"),
    LeadWeight = r("Lead Weight", "Critical hits do 60% more damage"),
    CandleStub = r("Candle Stub", "Your ultimate fills by a quarter at the start of each room"),
    WarmScarf = r("Warm Scarf", "You heal a quarter more"),
    FishHook = r("Fish Hook", "Attacks pull creatures towards you and slow them for a second"),
    Lens = r("Lens", "Your skill and ultimate reach a quarter wider"),
    Whetstone = r("Whetstone", "Attacks do 15% more damage"),
    Quill = r("Raven's Quill", "Your skill does 25% more damage"),
    Drumstick = r("Drumstick", "Your ultimate does 35% more damage"),
    Thimble = r("Thimble", "Start each room with 70 shield"),
    MothDust = r("Moth Dust", "10% chance to take no damage"),
    WaspNest = r("Wasp Nest", "Being hit hatches a grub, at most once a second"),
    BottledStorm = r("Bottled Storm", "Your ultimate also sends lightning at 8 creatures for 90 damage"),
    FrozenTear = r("Frozen Tear", "Once in each room, freeze every creature near you when you fall below a third of your health"),
    PowderHorn = r("Powder Horn", "One creature in five explodes when it dies, for 90 damage"),
    Seedling = r("Seedling", "1% more damage for each room cleared from now on"),
    BrassScale = r("Brass Scale", "The merchant asks 30% less"),
    MapScrap = r("Map Scrap", "One more door to choose from"),
    FourthLeaf = r("Fourth Leaf", "Spirits offer you 4 gifts instead of 3"),
    GoldThread = r("Gold Thread", "Better gifts come up more often"),
    TwinBell = r("Twin Bell", "One skill in four is ready again at once"),
    HunterKnot = r("Hunter's Knot", "25% more damage to elites and bosses"),
    BrokenCrown = r("Broken Crown", "Elites leave 25 marrow and heal you for 60"),
    PatientStone = r("Patient Stone", "Attack 30% faster after standing still for a second"),
    RunnersBell = r("Runner's Bell", "20% more damage for 2 seconds after walking"),
    OiledCloak = r("Oiled Cloak", "Acid and fire on the ground don't hurt or slow you"),
    HeavySoles = r("Heavy Soles", "Nothing pushes or pulls you, and you take 6% less damage"),
    StoppedWatch = r("Stopped Watch", "The Titan sleeps on for the first 12 seconds of each room"),
    EmberJar = r("Ember Jar", "Burn, chill and venom you give are a quarter stronger"),
    LoadedDie = r("Loaded Die", "In each room you can ask for other gifts at least once"),
    PaperBoat = r("Paper Boat", "An attack you have begun still lands when you walk on"),
    MirrorShard = r("Mirror Shard", "Every 3 seconds, a shot that would hit you flies back and does 60 damage"),
    SnailShell = r("Snail Shell", "Your shield doesn't wear off between fights, and comes along to the next room"),
    TwoHeadedCoin = r("Two-Headed Coin", "Turning down a reward pays 60 marrow instead of 15"),
    OldKey = r("Old Key", "The merchant has 2 more relics for you"),
    RedThread = r("Red Thread", "Damage beyond what a creature had left goes to the nearest one within 5 steps"),
    Metronome = r("Metronome", "Every third skill is used a second time, half a second later"),
    Nightcap = r("Nightcap", "During a fight the Titan doesn't get to a new stage. It does when the room is clear"),
    Umbrella = r("Umbrella", "Falling stones and hazards don't hurt you"),
    StrawDoll = r("Straw Doll", "Once in each room, being hurt leaves a doll that creatures go for, for 4 seconds"),
    Anchor = r("Anchor", "After standing still for a second, you pull creatures within 5 steps towards you"),
    SaltBag = r("Salt Bag", "Creatures can't heal and get no shields"),
    TallyStick = r("Tally Stick", "Each goal you reach pays you 30 marrow more"),
    WindingKey = r("Winding Key", "Your ultimate is a quarter full again after you use it"),
    MatchBox = r("Match Box", "Every fourth attack burns what it hits for 50 damage"),
    FeatherCape = r("Feather Cape", "Nothing hurts you for half a second after you use your skill"),
    GlassEye = r("Glass Eye", "35% more damage, and you take 20% more"),
    ButterJar = r("Butter Jar", "At a fire you choose twice"),
    TinCup = r("Tin Cup", "8 marrow more for each clear room"),
]);
