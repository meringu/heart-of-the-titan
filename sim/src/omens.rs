//! Omens: one rule for a whole run, taken at its start. Each gives something and takes something.

use crate::{gifts::*, run::*, sim::*};
use serde::{Deserialize, Serialize};

pub struct OmenInfo {
    pub name: &'static str,
    pub text: &'static str,
    /// The same in two halves: what is good about it, and what isn't.
    pub gives: &'static str,
    pub takes: &'static str,
}

const fn o(name: &'static str, text: &'static str, gives: &'static str, takes: &'static str) -> OmenInfo {
    OmenInfo { name, text, gives, takes }
}

table!(Omen, OMENS, OmenInfo, [
    ClosedDoors = o("Closed Doors", "Doors don't show what is behind them. All gifts are one rarity better", "All gifts are one rarity better", "Doors don't show what is behind them"),
    PackedChests = o("Packed Chests", "There are no merchants. When you choose a relic, you get another one by chance", "When you choose a relic, you get another one by chance", "There are no merchants"),
    HalfAwake = o("Half Awake", "The Titan starts 40% awake and never gets past Restless", "The Titan never gets past Restless", "The Titan starts 40% awake"),
    TwoVoices = o("Two Voices", "Only two spirits come in this run, chosen now. Their legends and their bond need one gift less of each", "Legends and the bond of the two spirits need one gift less of each", "Only two spirits come in this run, chosen now"),
    GlassBones = o("Glass Bones", "You do 30% more damage and have 30% less health", "You do 30% more damage", "You have 30% less health"),
    ShallowSleep = o("Shallow Sleep", "The Titan wakes 60% faster. Each new stage it reaches gives everyone a relic", "Each new stage the Titan reaches gives everyone a relic", "The Titan wakes 60% faster"),
    Crowds = o("Crowds", "A quarter more creatures come in each wave. Each one taken down leaves 2 marrow", "Each creature taken down leaves 2 marrow", "A quarter more creatures come in each wave"),
    Giants = o("Giants", "Half as many creatures come. Each has 70% more health and hits 30% harder. Bosses stay as they are", "Half as many creatures come", "Each has 70% more health and hits 30% harder, except bosses"),
    DryWounds = o("Dry Wounds", "Nothing heals you in a fight. Each clear room heals 15% of your health", "Each clear room heals 15% of your health", "Nothing heals you in a fight"),
    QuickBlood = o("Quick Blood", "Heroes walk 15% faster, and creatures 30% faster", "Heroes walk 15% faster", "Creatures walk 30% faster"),
    IdleHands = o("Idle Hands", "Your skill is ready 40% sooner. Attacks do 25% less damage", "Your skill is ready 40% sooner", "Attacks do 25% less damage"),
    BareHands = o("Bare Hands", "Attacks do 50% more damage. Your skill takes 50% longer to be ready", "Attacks do 50% more damage", "Your skill takes 50% longer to be ready"),
    LoudHearts = o("Loud Hearts", "Your ultimate fills twice as fast. Each time you use it, the Titan wakes by 2%", "Your ultimate fills twice as fast", "Each time you use your ultimate, the Titan wakes by 2%"),
    NoRest = o("No Rest", "There are no resting rooms. Each boss heals you fully and leaves you two gifts to improve", "Each boss heals you fully and leaves you two gifts to improve", "There are no resting rooms"),
    HeavyPockets = o("Heavy Pockets", "Start with 2 relics. Elites leave marrow instead of relics", "Start with 2 relics", "Elites leave marrow instead of relics"),
    ThinShells = o("Thin Shells", "Creatures have 30% less health and hit 30% harder", "Creatures have 30% less health", "Creatures hit 30% harder"),
    ThickShells = o("Thick Shells", "Creatures have 35% more health and hit 30% softer", "Creatures hit 30% softer", "Creatures have 35% more health"),
    ManyTasks = o("Many Tasks", "Every fight has a goal. Each goal you reach pays 20 marrow more, and there are no elites behind doors", "Each goal you reach pays 20 marrow more", "Every fight has a goal, and there are no elites behind doors"),
    UneasyGround = o("Uneasy Ground", "Every fight but a boss's has a hazard. Hazards hurt creatures three times as much, and heroes a quarter more", "Hazards hurt creatures three times as much", "Every fight but a boss's has a hazard, and hazards hurt heroes a quarter more"),
    OwnWay = o("Own Way", "Choose an art now. Spirits offer 2 gifts instead of 3", "Choose an art now", "Spirits offer 2 gifts instead of 3"),
]);

/// What a goal pays on top with Many Tasks.
pub const TASK_MARROW: i32 = 20;

impl Sim {
    pub fn omen(&self, o: Omen) -> bool {
        self.run.omen == Some(o)
    }

    /// Two omens for the one who leads, who takes one for everyone.
    pub(crate) fn offer_omens(&mut self) {
        let leader = (0..SEATS).find(|i| !self.heroes[*i].empty).unwrap_or(0);
        let cards = self.drawn_for(leader, |s| {
            let a = s.rng.below(OMENS.len() as u32) as usize;
            let b = (a + 1 + s.rng.below(OMENS.len() as u32 - 1) as usize) % OMENS.len();
            vec![(Card::Omen(OMENS[a]), 0), (Card::Omen(OMENS[b]), 0)]
        });
        self.give(leader, OfferKind::Omen, cards);
    }

    /// From now on this omen holds. The first room is laid out again by its rule, and everyone chooses a first gift.
    pub(crate) fn take_omen(&mut self, o: Omen) {
        self.run.omen = Some(o);
        self.events.push(Event::Omen { omen: o });
        for h in &mut self.heroes {
            h.omen = Some(o);
        }
        match o {
            Omen::GlassBones => {
                for h in self.heroes.iter_mut().filter(|h| !h.empty) {
                    h.extra_life -= h.max_hp() * 30 / 100;
                    h.might += 30;
                    h.hp = h.max_hp();
                }
            }
            Omen::HalfAwake => self.run.wake = self.run.wake.max(400),
            Omen::TwoVoices => {
                let two = self.drawn(7, |s| {
                    let a = s.rng.below(8) as usize;
                    [SPIRITS[a], SPIRITS[(a + 1 + s.rng.below(7) as usize) % 8]]
                });
                self.run.voices = Some(two);
                self.run.reward = Reward::Gift(two[0]);
            }
            Omen::ManyTasks => {
                let reward = self.run.reward;
                self.run.next_goal = self.drawn(8, |s| s.random_goal(reward));
            }
            Omen::HeavyPockets => {
                for i in 0..2 * SEATS {
                    if !self.heroes[i % SEATS].empty {
                        self.relic_by_chance(i % SEATS);
                    }
                }
            }
            _ => {}
        }
        self.run.rooms -= 1;
        self.enter_room();
        self.run.phase = Phase::Begin;
        self.first_offers();
        if o == Omen::OwnWay {
            self.art_for_all();
        }
    }
}
