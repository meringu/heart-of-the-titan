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
            Spirit::Cinder => "Sets creatures on fire, which hurts them for a few seconds",
            Spirit::Rime => "Chill slows creatures down, and freezes them at 100",
            Spirit::Storm => "Lightning that jumps from one creature to the next",
            Spirit::Rot => "Venom that builds up with every hit",
            Spirit::Marrow => "Shields that soak up damage before you get hurt",
            Spirit::Blood => "More damage, critical hits, and healing when you hit",
            Spirit::Swarm => "Grubs that hatch and fight for you",
            Spirit::Hush => "Echoes that hit a second time, and a quieter Titan",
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
    CinderAttack = g(Cinder, Attack, "Kindled Hand", "Your attacks set creatures on fire for {} damage", 26),
    CinderSkill = g(Cinder, Skill, "Wildfire", "Your skill sets creatures on fire for {} damage", 95),
    CinderUltimate = g(Cinder, Ultimate, "Firestorm", "Your ultimate sets everything within 5 steps on fire for {} damage", 230),
    CinderWalk = g(Cinder, Walk, "Hot Heels", "You leave a trail of fire behind you. It deals {} damage twice a second", 15),
    Bellows = g(Cinder, Always, "Bellows", "Burning creatures take {}% more damage", 14),
    Tinder = g(Cinder, Always, "Tinder", "Your fire deals {}% more damage", 40),
    Flashpoint = g(Cinder, Always, "Flashpoint", "Burning creatures explode when they die, for {} damage", 60),
    Hearth = g(Cinder, Always, "Hearth", "Heal {} whenever a burning creature dies", 4),
    Kiln = g(Cinder, Always, "Kiln", "You attack {}% faster while something near you is on fire", 20),
    Pyre = g(Cinder, Legend, "Pyre", "Creatures you set on fire keep burning until they die, and take {}% more fire damage", 25),

    RimeAttack = g(Rime, Attack, "Cold Hand", "Your attacks add {} chill", 34),
    RimeSkill = g(Rime, Skill, "Hailstone", "Your skill adds {} chill", 78),
    RimeUltimate = g(Rime, Ultimate, "Whiteout", "Your ultimate freezes everything within 5 steps and deals {} damage", 130),
    RimeWalk = g(Rime, Walk, "Frost Print", "While you walk, creatures close to you get {} chill twice a second", 13),
    Brittle = g(Rime, Always, "Brittle", "Chilled and frozen creatures take {}% more damage", 18),
    Shatter = g(Rime, Always, "Shatter", "Frozen creatures shatter when they die and deal {} damage around them", 100),
    Numb = g(Rime, Always, "Numb", "Chilled creatures deal {}% less damage", 30),
    ColdBlood = g(Rime, Always, "Cold Blood", "Freezing a creature takes {}% off your skill's cooldown", 25),
    Glaze = g(Rime, Always, "Glaze", "You get {} shield when you freeze a creature", 25),
    AbsoluteZero = g(Rime, Legend, "Absolute Zero", "When a creature freezes, everything near it gets {} chill", 60),

    StormAttack = g(Storm, Attack, "Live Wire", "Your attacks jump to 2 more creatures for {}% damage", 56),
    StormSkill = g(Storm, Skill, "Lightning Strike", "Lightning strikes everything your skill hits for {} damage", 76),
    StormUltimate = g(Storm, Ultimate, "Thunderstorm", "For 5 seconds after your ultimate, lightning strikes near you 4 times a second for {} damage", 34),
    StormWalk = g(Storm, Walk, "Static Step", "Every 6 steps you walk, lightning hits 3 creatures for {} damage", 48),
    Conductor = g(Storm, Always, "Conductor", "Lightning deals {}% more damage and jumps one more time", 25),
    Paralysis = g(Storm, Always, "Paralysis", "Lightning has a {}% chance to stun for a second", 16),
    Overload = g(Storm, Always, "Overload", "Lightning has a {}% chance to deal double damage", 28),
    Quickening = g(Storm, Always, "Quickening", "You attack {}% faster", 14),
    Grounding = g(Storm, Always, "Grounding", "Every lightning hit charges your ultimate by {}%", 1),
    Thunderhead = g(Storm, Legend, "Thunderhead", "Lightning strikes 3 creatures near you every 2 seconds for {} damage", 90),

    RotAttack = g(Rot, Attack, "Rotten Hand", "Your attacks add {} venom", 2),
    RotSkill = g(Rot, Skill, "Spore Burst", "Your skill adds {} venom", 7),
    RotUltimate = g(Rot, Ultimate, "Plague", "Your ultimate adds {} venom to everything within 5 steps", 18),
    RotWalk = g(Rot, Walk, "Puffballs", "You leave a cloud of spores every 4 steps. It adds {} venom", 3),
    Contagion = g(Rot, Always, "Contagion", "When a creature dies, {}% of its venom spreads to the ones near it", 50),
    Weakness = g(Rot, Always, "Weakness", "Poisoned creatures walk {}% slower", 20),
    Bitter = g(Rot, Always, "Bitter", "Venom deals {}% more damage", 35),
    Compost = g(Rot, Always, "Compost", "Every poisoned creature that dies charges your ultimate by {}%", 5),
    ThickSap = g(Rot, Always, "Thick Sap", "Venom lasts {}% longer", 60),
    Blight = g(Rot, Legend, "Blight", "Creatures with 15 or more venom take {}% more damage from everything", 30),

    MarrowAttack = g(Marrow, Attack, "Bone Hand", "Every attack gives you {} shield", 4),
    MarrowSkill = g(Marrow, Skill, "Rib Cage", "Your skill gives you {} shield", 36),
    MarrowUltimate = g(Marrow, Ultimate, "Ossuary", "Your ultimate gives your whole team {} shield", 190),
    MarrowWalk = g(Marrow, Walk, "Long Bones", "You get {} shield for every step you walk", 3),
    Splinters = g(Marrow, Always, "Splinters", "When you're hit, everything close to you takes {} damage", 45),
    Dense = g(Marrow, Always, "Dense", "You take {}% less damage", 11),
    Growth = g(Marrow, Always, "Growth", "You have {} more health", 110),
    Bulwark = g(Marrow, Always, "Bulwark", "You deal {}% more damage while you have a shield", 16),
    Mending = g(Marrow, Always, "Mending", "Heal {} after every room you clear", 28),
    Ossify = g(Marrow, Legend, "Ossify", "Your shield doesn't fade any more. When it breaks, it deals {} damage around you", 220),

    BloodAttack = g(Blood, Attack, "Red Hand", "Your attacks deal {}% more damage", 54),
    BloodSkill = g(Blood, Skill, "Open Wound", "Your skill deals {}% more damage", 60),
    BloodUltimate = g(Blood, Ultimate, "Red Mist", "Your ultimate deals {}% more damage and heals a tenth of your health", 60),
    BloodWalk = g(Blood, Walk, "Hunt", "Walk for a second and your next attack deals {}% more damage", 125),
    Keen = g(Blood, Always, "Keen", "{}% more chance to land a critical hit, which deals double damage", 11),
    Cruel = g(Blood, Always, "Cruel", "Critical hits deal {}% more damage", 45),
    Thirst = g(Blood, Always, "Thirst", "Your attacks heal you for {}% of the damage they deal", 5),
    Frenzy = g(Blood, Always, "Frenzy", "You deal {}% more damage while you're below half health", 32),
    Trophy = g(Blood, Always, "Trophy", "From now on, every elite and boss you kill gives you {}% more damage", 5),
    RedFeast = g(Blood, Legend, "Red Feast", "Critical hits heal you for {}", 5),

    SwarmAttack = g(Swarm, Attack, "Nest Hand", "One in five attacks hatches a grub that bites for {} damage", 11),
    SwarmSkill = g(Swarm, Skill, "Clutch", "Your skill hatches 2 grubs that bite for {} damage", 11),
    SwarmUltimate = g(Swarm, Ultimate, "Great Hatching", "Your ultimate hatches 7 grubs that bite for {} damage", 15),
    SwarmWalk = g(Swarm, Walk, "Egg Trail", "A grub hatches every 9 steps you walk. It bites for {} damage", 13),
    Brood = g(Swarm, Always, "Brood", "Grubs bite {}% harder", 40),
    LongLife = g(Swarm, Always, "Long Life", "Grubs live {}% longer", 60),
    Escort = g(Swarm, Always, "Escort", "You take {}% less damage while you have at least 3 grubs", 18),
    LastBite = g(Swarm, Always, "Last Bite", "Grubs explode when they die and deal {} damage", 40),
    Frenzied = g(Swarm, Always, "Pack", "You attack {}% faster for each grub you have, up to 6", 4),
    Queen = g(Swarm, Legend, "Queen", "You get a queen. She bites for {} damage and never dies", 60),

    HushAttack = g(Hush, Attack, "Second Hand", "Your attacks echo and hit a second time for {}% damage", 78),
    HushSkill = g(Hush, Skill, "Second Voice", "Your skill echoes and hits a second time for {}% damage", 122),
    HushUltimate = g(Hush, Ultimate, "Great Silence", "Your ultimate stops every creature and shot for 3 seconds and deals {} damage", 130),
    HushWalk = g(Hush, Walk, "Light Step", "{}% chance to dodge a hit while you're walking", 25),
    SoftSteps = g(Hush, Always, "Soft Steps", "The Titan wakes up {}% slower", 14),
    Lullaby = g(Hush, Always, "Lullaby", "Every room you clear calms the Titan by {}%", 2),
    Stillness = g(Hush, Always, "Stillness", "Stand still for a second to deal {}% more damage", 25),
    Focus = g(Hush, Always, "Focus", "Your skill's cooldown is {}% shorter", 13),
    Ambush = g(Hush, Always, "Ambush", "You deal {}% more damage to creatures at full health", 60),
    Silence = g(Hush, Legend, "Perfect Silence", "Everything you do echoes and hits a second time for {}% damage", 40),

    Steam = b(Cinder, Rime, "Steam", "Freezing a burning creature deals all of its fire damage at once, plus {}%", 100),
    ForkedFire = b(Cinder, Storm, "Forked Fire", "Lightning sets creatures on fire for {} damage", 22),
    Firedamp = b(Cinder, Rot, "Firedamp", "Setting fire to a creature with 5 venom blows it up for {} damage", 70),
    Slag = b(Cinder, Marrow, "Slag", "While you have a shield, creatures close to you take {} fire damage twice a second", 14),
    Fever = b(Cinder, Blood, "Fever", "Critical hits set creatures on fire for {} damage", 60),
    Fireflies = b(Cinder, Swarm, "Fireflies", "Grub bites set creatures on fire for {} damage", 9),
    Afterglow = b(Cinder, Hush, "Afterglow", "Echoes set creatures on fire for {} damage", 25),
    Frostbolt = b(Rime, Storm, "Frostbolt", "Lightning adds {} chill", 11),
    Permafrost = b(Rime, Rot, "Permafrost", "Venom adds {} chill twice a second", 7),
    IcePlate = b(Rime, Marrow, "Ice Plate", "When you're hit while you have a shield, creatures near you get {} chill", 40),
    ColdCut = b(Rime, Blood, "Cold Cut", "{}% more chance to land a critical hit on chilled and frozen creatures", 25),
    FrostMites = b(Rime, Swarm, "Frost Mites", "Grub bites add {} chill", 9),
    StillAir = b(Rime, Hush, "Still Air", "Creatures stay frozen {}% longer", 100),
    SporeStorm = b(Storm, Rot, "Spore Storm", "Lightning adds {} venom", 2),
    LightningRod = b(Storm, Marrow, "Lightning Rod", "When you're hit while you have a shield, lightning strikes back for {} damage", 80),
    NerveShock = b(Storm, Blood, "Nerve Shock", "Critical hits set off lightning for {} damage", 38),
    Glowworms = b(Storm, Swarm, "Glowworms", "Grub bites jump to another creature for {} damage", 13),
    Thunderclap = b(Storm, Hush, "Thunderclap", "Echoes set off lightning for {} damage", 28),
    FungalPlate = b(Rot, Marrow, "Fungal Plate", "You get {} shield when a poisoned creature dies", 28),
    BadBlood = b(Rot, Blood, "Bad Blood", "Your venom heals you for {}% of the damage it deals", 5),
    Carriers = b(Rot, Swarm, "Carriers", "Grub bites add {} venom", 1),
    SlowDeath = b(Rot, Hush, "Slow Death", "Echoes add {} venom", 3),
    BoneEdge = b(Marrow, Blood, "Bone Edge", "Your attacks deal extra damage equal to {}% of your shield", 14),
    Exoskeleton = b(Marrow, Swarm, "Exoskeleton", "You get {} shield whenever a grub hatches", 18),
    HollowBone = b(Marrow, Hush, "Hollow Bone", "Stand still for a second and you get {} shield twice a second", 9),
    Bloodsuckers = b(Blood, Swarm, "Bloodsuckers", "Grub bites heal you for {}", 1),
    FirstBlood = b(Blood, Hush, "First Blood", "Your first hit on a creature is always critical and deals {}% more damage", 50),
    QuietBrood = b(Swarm, Hush, "Quiet Brood", "Every third creature your grubs kill calms the Titan by {}%", 1),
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
    CrackedLantern = r("Cracked Lantern", "Deal 20% more damage to creatures more than 4 steps away"),
    IronTooth = r("Iron Tooth", "Deal 20% more damage to creatures within 2 steps"),
    OldBoot = r("Old Boot", "You walk 10% faster"),
    BeetleWing = r("Beetle Wing", "Blocks the first hit you take in each room"),
    RiverStone = r("River Stone", "You have 150 more health"),
    Honeycomb = r("Honeycomb", "Heal 30 after every room you clear"),
    Hourglass = r("Hourglass", "Your skill's cooldown is 15% shorter"),
    TuningFork = r("Tuning Fork", "Every fifth attack hits twice"),
    Cork = r("Cork", "The Titan wakes up 20% slower"),
    HeavyPurse = r("Heavy Purse", "Get 75 marrow now, and a quarter more from now on"),
    SpareHeart = r("Spare Heart", "Saves you once when you would go down, and leaves you with half your health"),
    SharpShell = r("Sharp Shell", "12% more chance to land a critical hit"),
    LeadWeight = r("Lead Weight", "Critical hits deal 60% more damage"),
    CandleStub = r("Candle Stub", "Your ultimate charges by a quarter at the start of each room"),
    WarmScarf = r("Warm Scarf", "All healing is a quarter stronger"),
    FishHook = r("Fish Hook", "Your attacks pull creatures towards you and slow them for a second"),
    Lens = r("Lens", "Your skill and ultimate cover a quarter more space"),
    Whetstone = r("Whetstone", "Your attacks deal 15% more damage"),
    Quill = r("Raven's Quill", "Your skill deals 25% more damage"),
    Drumstick = r("Drumstick", "Your ultimate deals 35% more damage"),
    Thimble = r("Thimble", "You start each room with 70 shield"),
    MothDust = r("Moth Dust", "10% chance to dodge a hit"),
    WaspNest = r("Wasp Nest", "A grub hatches when you're hit, up to once a second"),
    BottledStorm = r("Bottled Storm", "Your ultimate also strikes 8 creatures with lightning for 90 damage"),
    FrozenTear = r("Frozen Tear", "Once per room, freezes everything near you when you drop below a third of your health"),
    PowderHorn = r("Powder Horn", "One in five creatures explodes when it dies, dealing 90 damage"),
    Seedling = r("Seedling", "You deal 1% more damage for every room you clear from now on"),
    BrassScale = r("Brass Scale", "Everything at the merchant is 30% off"),
    MapScrap = r("Map Scrap", "You get one more door to choose from"),
    FourthLeaf = r("Fourth Leaf", "Spirits offer you 4 gifts instead of 3"),
    GoldThread = r("Gold Thread", "You find rare gifts more often"),
    TwinBell = r("Twin Bell", "One in four times, your skill recharges straight away"),
    HunterKnot = r("Hunter's Knot", "Deal 25% more damage to elites and bosses"),
    BrokenCrown = r("Broken Crown", "Elites drop 25 marrow and heal you for 60 when they die"),
    PatientStone = r("Patient Stone", "Stand still for a second to attack 30% faster"),
    RunnersBell = r("Runner's Bell", "Deal 20% more damage for 2 seconds after you stop walking"),
    OiledCloak = r("Oiled Cloak", "Acid and fire on the ground can't hurt you or slow you down"),
    HeavySoles = r("Heavy Soles", "Nothing can push or pull you, and you take 6% less damage"),
    StoppedWatch = r("Stopped Watch", "The Titan doesn't wake up any further during the first 12 seconds of each room"),
    EmberJar = r("Ember Jar", "Your fire, chill and venom are a quarter stronger"),
    LoadedDie = r("Loaded Die", "You can swap the gifts you're offered at least once per room"),
    PaperBoat = r("Paper Boat", "Walking away no longer cancels an attack"),
    MirrorShard = r("Mirror Shard", "Every 3 seconds, sends back a shot that would have hit you. It deals 60 damage"),
    SnailShell = r("Snail Shell", "You keep your shield between fights, even in the next room"),
    TwoHeadedCoin = r("Two-Headed Coin", "You get 60 marrow for turning down a reward, instead of 15"),
    OldKey = r("Old Key", "The merchant has 2 extra relics for you"),
    RedThread = r("Red Thread", "When you kill a creature, any damage left over hits the nearest one within 5 steps"),
    Metronome = r("Metronome", "Every third time you use your skill, it goes off again half a second later"),
    Nightcap = r("Nightcap", "The Titan can't reach a new stage during a fight. It has to wait until the room is clear"),
    Umbrella = r("Umbrella", "Falling stones and hazards can't hurt you"),
    StrawDoll = r("Straw Doll", "Once per room, you drop a doll when you're hurt. Creatures attack it for 4 seconds"),
    Anchor = r("Anchor", "Stand still for a second to pull in creatures within 5 steps"),
    SaltBag = r("Salt Bag", "Creatures can't heal or get shields"),
    TallyStick = r("Tally Stick", "Every goal you complete pays you 30 extra marrow"),
    WindingKey = r("Winding Key", "Your ultimate starts a quarter charged after you use it"),
    MatchBox = r("Match Box", "Every fourth attack sets creatures on fire for 50 damage"),
    FeatherCape = r("Feather Cape", "You can't be hurt for half a second after using your skill"),
    GlassEye = r("Glass Eye", "You deal 35% more damage, but take 20% more too"),
    ButterJar = r("Butter Jar", "You can pick two things at every fire"),
    TinCup = r("Tin Cup", "Get 8 extra marrow for every room you clear"),
]);
