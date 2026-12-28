//! Omens: one rule for a whole run, taken at its start. Each gives something and takes something.

use crate::gifts::table;
use serde::{Deserialize, Serialize};

pub struct OmenInfo {
    pub name: &'static str,
    pub text: &'static str,
}

const fn o(name: &'static str, text: &'static str) -> OmenInfo {
    OmenInfo { name, text }
}

table!(Omen, OMENS, OmenInfo, [
    ClosedDoors = o("Closed Doors", "Doors don't show what is behind them. All gifts are one rarity better"),
    PackedChests = o("Packed Chests", "There are no merchants. When you choose a relic, you get another one by chance"),
    HalfAwake = o("Half Awake", "The Titan starts 40% awake and never gets past Waking"),
    TwoVoices = o("Two Voices", "Only two spirits come in this run, chosen now. Their legends and their bond need one gift less of each"),
    GlassBones = o("Glass Bones", "You do 30% more damage and have 30% less health"),
    ShallowSleep = o("Shallow Sleep", "The Titan wakes 60% faster. Each new stage it reaches gives everyone a relic"),
    Crowds = o("Crowds", "Half more creatures come in each wave. Each one taken down leaves 1 marrow"),
    Giants = o("Giants", "Half as many creatures come. Each has 70% more health and hits 30% harder. Bosses stay as they are"),
    DryWounds = o("Dry Wounds", "Nothing heals you in a fight. Each clear room heals 15% of your health"),
    QuickBlood = o("Quick Blood", "Heroes walk 20% faster, and creatures 25% faster"),
    IdleHands = o("Idle Hands", "Your skill is ready 40% sooner. Attacks do 25% less damage"),
    BareHands = o("Bare Hands", "Attacks do 35% more damage. Your skill takes twice as long to be ready"),
    LoudHearts = o("Loud Hearts", "Your ultimate fills twice as fast. Each time you use it, the Titan wakes by 1%"),
    NoRest = o("No Rest", "There are no resting rooms. Each boss heals you fully and leaves you two gifts to improve"),
    HeavyPockets = o("Heavy Pockets", "Start with 2 relics. Elites leave marrow instead of relics"),
    ThinShells = o("Thin Shells", "Creatures have 30% less health and hit 30% harder"),
    ThickShells = o("Thick Shells", "Creatures have 35% more health and hit 30% softer"),
    ManyTasks = o("Many Tasks", "Every fight has a goal. Each goal you reach pays 20 marrow more, and there are no elites behind doors"),
    UneasyGround = o("Uneasy Ground", "Every fight but a boss's has a hazard. Hazards hurt creatures three times as much, and heroes a quarter more"),
    OwnWay = o("Own Way", "Choose an art now. Spirits offer 2 gifts instead of 3"),
]);
