//! Arts: what a hero learns to do differently. Six for each hero, at most four in a run.

use crate::{gifts::table, heroes::Kind};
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
    HardPush = a(Cairn, ALL, "Hard Push", "Every third attack knocks a creature back and stuns it for a second. If something is in the way, it takes {} damage too", 90),
    Aftershock = a(Cairn, ALL, "Aftershock", "Your ultimate shakes the ground 2 more times, for {} damage each", 95),
    SetInStone = a(Cairn, ALL, "Set in Stone", "After standing still for a second, the next hit on you does nothing. Works again after {} seconds", 5),
    ThrownStones = a(Cairn, ALL, "Thrown Stones", "Each attack also throws a stone at a creature up to 6 steps away, for {}% of the damage", 45),

    Snare = a(Fern, ALL, "Holding Roots", "Your seed holds creatures where they are for {} seconds. They can still attack", 2),
    ReturningSeed = a(Fern, ALL, "Returning Seed", "Your seed flies back to you and does everything again, for {}% of the damage", 60),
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
    RollBack = a(Thorn, 0b011, "Roll Back", "Your roll goes back again to where it began, for {}% of the damage", 100),
]);

impl Art {
    /// Whether a hero of this kind and form can use it.
    pub fn fits(self, kind: Kind, form: u8) -> bool {
        let i = self.info();
        i.hero == kind && i.forms & (1 << form.min(2)) != 0
    }
}
