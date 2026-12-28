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
    ClosedDoors = o("Closed Doors", "Doors don't show what's behind them, but all gifts are one rarity better", "All gifts are one rarity better", "Doors don't show what's behind them"),
    PackedChests = o("Packed Chests", "There are no merchants. Whenever you pick a relic, you get a second, random one", "Whenever you pick a relic, you get a second, random one", "There are no merchants"),
    HalfAwake = o("Half Awake", "The Titan starts 35% awake, but never gets past Restless", "The Titan never gets past Restless", "The Titan starts 35% awake"),
    TwoVoices = o("Two Voices", "You only meet two spirits in this run, but you need one less gift to get their legends and their bond", "You need one less gift to get their legends and their bond", "You only meet two spirits in this run"),
    GlassBones = o("Glass Bones", "You deal 30% more damage, but have 30% less health", "You deal 30% more damage", "You have 30% less health"),
    ShallowSleep = o("Shallow Sleep", "The Titan wakes up 45% faster, but everyone gets a relic whenever it reaches a new stage", "Everyone gets a relic whenever the Titan reaches a new stage", "The Titan wakes up 45% faster"),
    Crowds = o("Crowds", "Every wave has a fifth more creatures, but each one you kill drops 3 marrow", "Every creature you kill drops 3 marrow", "Every wave has a fifth more creatures"),
    Giants = o("Giants", "There are half as many creatures, but they have 70% more health and hit 30% harder. Bosses don't change", "There are half as many creatures", "They have 70% more health and hit 30% harder, except bosses"),
    DryWounds = o("Dry Wounds", "You can't heal during fights, but you heal 15% of your health after every room", "You heal 15% of your health after every room", "You can't heal during fights"),
    QuickBlood = o("Quick Blood", "You walk 15% faster, but creatures walk 35% faster", "You walk 15% faster", "Creatures walk 35% faster"),
    IdleHands = o("Idle Hands", "Your skill's cooldown is 40% shorter, but your attacks deal 25% less damage", "Your skill's cooldown is 40% shorter", "Your attacks deal 25% less damage"),
    BareHands = o("Bare Hands", "Your attacks deal 50% more damage, but your skill's cooldown is 40% longer", "Your attacks deal 50% more damage", "Your skill's cooldown is 40% longer"),
    LoudHearts = o("Loud Hearts", "Your ultimate charges twice as fast, but wakes the Titan by 2% every time you use it", "Your ultimate charges twice as fast", "Every time you use your ultimate, it wakes the Titan by 2%"),
    NoRest = o("No Rest", "There are no fires to rest at, but every boss heals you to full and lets you upgrade two gifts", "Every boss heals you to full and lets you upgrade two gifts", "There are no fires to rest at"),
    HeavyPockets = o("Heavy Pockets", "You start with 2 relics, but elites drop marrow instead of relics", "You start with 2 relics", "Elites drop marrow instead of relics"),
    ThinShells = o("Thin Shells", "Creatures have 30% less health, but hit 30% harder", "Creatures have 30% less health", "Creatures hit 30% harder"),
    ThickShells = o("Thick Shells", "Creatures have 35% more health, but deal 30% less damage", "Creatures deal 30% less damage", "Creatures have 35% more health"),
    ManyTasks = o("Many Tasks", "Every fight has a goal, and each one you complete pays 20 extra marrow. You won't find any elite rooms", "Every goal you complete pays 20 extra marrow", "Every fight has a goal, and you won't find any elite rooms"),
    UneasyGround = o("Uneasy Ground", "Every fight has a hazard, except bosses. Hazards deal three times the damage to creatures, and a quarter more to you", "Hazards deal three times the damage to creatures", "Every fight has a hazard, except bosses. Hazards also hurt you a quarter more"),
    OwnWay = o("Own Way", "Pick an art right now, but spirits only offer you 2 gifts instead of 3", "Pick an art right now", "Spirits offer you 2 gifts instead of 3"),
]);

/// What a goal pays on top with Many Tasks.
pub const TASK_MARROW: i32 = 20;

impl Sim {
    pub fn omen(&self, o: Omen) -> bool {
        self.run.omen == Some(o)
    }

    /// Two omens for the one who leads, a few steps into the entrance. The leader takes one for everyone.
    pub(crate) fn offer_omens(&mut self) {
        let leader = (0..SEATS).find(|i| !self.heroes[*i].empty).unwrap_or(0);
        let cards = self.drawn_for(leader, |s| {
            let a = s.rng.below(OMENS.len() as u32) as usize;
            let b = (a + 1 + s.rng.below(OMENS.len() as u32 - 1) as usize) % OMENS.len();
            vec![(Card::Omen(OMENS[a]), 0), (Card::Omen(OMENS[b]), 0)]
        });
        let mut offers = [const { None }; SEATS];
        offers[leader] = Some(Offer { n: self.number(leader), kind: OfferKind::Omen, cards });
        self.put_station(crate::run::Place::Omen, 0, offers);
    }

    /// From now on this omen holds. Everyone's first gift comes next.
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
            Omen::HalfAwake => self.run.wake = self.run.wake.max(350),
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
        self.first_offers();
    }
}
