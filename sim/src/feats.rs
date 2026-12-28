//! What a run is worth, the daily run, and feats: single things to do once.

use crate::{gifts::*, goals::*, heroes::*, math::Rng, omens::*, run::*, sim::*};

pub struct Feat {
    pub name: &'static str,
    pub text: &'static str,
    /// Echoes it pays.
    pub pays: u16,
    done: fn(&Sim, &Hero) -> bool,
}

const fn f(name: &'static str, text: &'static str, pays: u16, done: fn(&Sim, &Hero) -> bool) -> Feat {
    Feat { name, text, pays, done }
}

fn won(s: &Sim) -> bool {
    s.run.phase == Phase::Won
}

fn from(h: &Hero, spirit: Spirit) -> usize {
    h.gifts.iter().filter(|o| o.gift.info().spirit == spirit && o.gift.info().other.is_none()).count()
}

/// Goals reached in this run, of one kind or of all.
fn reached(s: &Sim, goal: Option<Goal>) -> u16 {
    GOALS.iter().zip(&s.run.goals).filter(|(g, _)| goal.is_none_or(|o| o == **g)).map(|(_, n)| n[1]).sum()
}

fn placed(h: &Hero, place: crate::gifts::Place) -> usize {
    h.gifts.iter().filter(|o| o.gift.info().place == place).count()
}

pub const FEATS: &[Feat] = &[
    f("Inside", "Clear your first room", 5, |s, _| s.run.rooms > 1),
    f("Through the shell", "Reach the Lungs", 10, |s, _| s.run.world >= 1),
    f("Out of breath", "Reach the Gut", 15, |s, _| s.run.world >= 2),
    f("Swallowed", "Reach the Heart", 20, |s, _| s.run.world >= 3),
    f("Stopped", "Stop the heart", 40, |s, _| s.run.ending == 1),
    f("Sung", "Sing to the heart", 100, |s, _| s.run.ending == 2),
    f("Sound asleep", "Win with the Titan still Asleep or Stirring", 40, |s, _| won(s) && s.run.stage < 2),
    f("Wide awake", "Win with the Titan fully Awake", 40, |s, _| won(s) && s.run.stage == 4),
    f("Quick work", "Win with less than 10 minutes spent fighting", 40, |s, _| won(s) && s.run.fought < 12_000),
    f("On your feet", "Win without going down once", 40, |s, h| won(s) && h.falls == 0),
    f("Untouched", "Clear a room without anyone getting hit", 10, |s, _| s.run.flawless >= 1),
    f("Not a scratch", "Clear 6 rooms in one run without anyone getting hit", 30, |s, _| s.run.flawless >= 6),
    f("Travels light", "Win with no more than 4 relics", 40, |s, h| won(s) && h.relics.len() <= 4),
    f("Collector", "Have 8 relics at once", 20, |_, h| h.relics.len() >= 8),
    f("Hoarder", "Have 14 relics at once", 40, |_, h| h.relics.len() >= 14),
    f("Rich", "Have 300 marrow at once", 20, |_, h| h.marrow >= 300),
    f("Hard hitter", "Deal 400 damage with one hit", 15, |_, h| h.best_hit >= 400),
    f("One blow", "Deal 1500 damage with one hit", 40, |_, h| h.best_hit >= 1_500),
    f("Thick crowd", "Kill 150 creatures in one run", 15, |_, h| h.kills >= 150),
    f("Exterminator", "Kill 350 creatures in one run", 30, |_, h| h.kills >= 350),
    f("Elite hunter", "Kill 6 elites in one run", 20, |s, _| s.run.elites >= 6),
    f("On its nerves", "Strike 4 nerves in one run", 20, |s, _| s.run.nerves >= 4),
    f("Never quiet", "Strike 4 nerves in one run and win", 40, |s, _| won(s) && s.run.nerves >= 4),
    f("Four hands", "Have gifts for your attack, skill, ultimate and walk", 15, |_, h| {
        use crate::gifts::Place::*;
        [Attack, Skill, Ultimate, Walk].iter().all(|p| placed(h, *p) > 0)
    }),
    f("Legend", "Get a legend", 25, |_, h| placed(h, crate::gifts::Place::Legend) > 0),
    f("Bond", "Get a bond", 20, |_, h| placed(h, crate::gifts::Place::Bond) > 0),
    f("Go-between", "Get 3 bonds in one run", 40, |_, h| placed(h, crate::gifts::Place::Bond) >= 3),
    f("Cinder's own", "Have 6 gifts from Cinder", 20, |_, h| from(h, Spirit::Cinder) >= 6),
    f("Rime's own", "Have 6 gifts from Rime", 20, |_, h| from(h, Spirit::Rime) >= 6),
    f("Storm's own", "Have 6 gifts from Storm", 20, |_, h| from(h, Spirit::Storm) >= 6),
    f("Rot's own", "Have 6 gifts from Rot", 20, |_, h| from(h, Spirit::Rot) >= 6),
    f("Bone's own", "Have 6 gifts from Bone", 20, |_, h| from(h, Spirit::Marrow) >= 6),
    f("Blood's own", "Have 6 gifts from Blood", 20, |_, h| from(h, Spirit::Blood) >= 6),
    f("Swarm's own", "Have 6 gifts from Swarm", 20, |_, h| from(h, Spirit::Swarm) >= 6),
    f("Hush's own", "Have 6 gifts from Hush", 20, |_, h| from(h, Spirit::Hush) >= 6),
    f("Whole choir", "Have a gift from all eight spirits", 25, |_, h| SPIRITS.iter().all(|s| from(h, *s) > 0)),
    f("Polished", "Upgrade the same gift 4 times", 20, |_, h| h.gifts.iter().any(|o| o.level >= 4)),
    f("Ember's fire", "Win as Ember", 25, |s, h| won(s) && h.kind == Kind::Ember),
    f("Cairn's weight", "Win as Cairn", 25, |s, h| won(s) && h.kind == Kind::Cairn),
    f("Fern's garden", "Win as Fern", 25, |s, h| won(s) && h.kind == Kind::Fern),
    f("Gale's wings", "Win as Gale", 25, |s, h| won(s) && h.kind == Kind::Gale),
    f("Rill's tide", "Win as Rill", 25, |s, h| won(s) && h.kind == Kind::Rill),
    f("Knell's last ring", "Win as Knell", 25, |s, h| won(s) && h.kind == Kind::Knell),
    f("Wisp's light", "Win as Wisp", 25, |s, h| won(s) && h.kind == Kind::Wisp),
    f("Thorn's needles", "Win as Thorn", 25, |s, h| won(s) && h.kind == Kind::Thorn),
    f("Deeper", "Win at depth 5", 40, |s, _| won(s) && s.setup.depth >= 5),
    f("Much deeper", "Win at depth 10", 60, |s, _| won(s) && s.setup.depth >= 10),
    f("Bottomless", "Win at depth 20", 150, |s, _| won(s) && s.setup.depth >= 20),
    f("Three of a kind", "Win as a team of three", 25, |s, _| won(s) && s.party() == 3),
    f("A new move", "Learn an art", 10, |_, h| !h.arts.is_empty()),
    f("Four new moves", "Learn 4 arts in one run", 30, |_, h| h.arts.len() >= 4),
    f("Good at it", "Complete 6 goals in one run", 30, |s, _| reached(s, None) >= 6),
    f("Lamplighter", "Get the lantern across without it being hit", 20, |s, _| s.run.unhurt_lights > 0),
    f("Hunter", "Catch 3 marked creatures in one run", 25, |s, _| reached(s, Some(Goal::Hunt)) >= 3),
    f("Not heard", "Keep it quiet in 3 fights in one run", 25, |s, _| reached(s, Some(Goal::Quiet)) >= 3),
    f("Nest breaker", "Break all the nests in 3 rooms in one run", 25, |s, _| reached(s, Some(Goal::Nests)) >= 3),
    f("Mind the ground", "Let hazards kill 10 creatures in one run", 25, |s, _| s.run.scalded >= 10),
    f("Give it back", "Catch a Pilferer that stole your marrow", 10, |s, _| s.run.returned > 0),
    f("Seen before", "Find an event that follows on from an earlier one", 15, |s, _| {
        s.run.seen_events.iter().any(|e| crate::events::EVENTS[*e as usize].after > 0)
    }),
    f("Glass climber", "Win with the omen Glass Bones", 40, |s, _| won(s) && s.omen(Omen::GlassBones)),
    f("Light sleeper", "Win with the omen Shallow Sleep", 40, |s, _| won(s) && s.omen(Omen::ShallowSleep)),
];

/// The feats a hero has done in this run so far.
pub fn feats(s: &Sim, hero: usize) -> Vec<u8> {
    let h = &s.heroes[hero];
    (0..FEATS.len()).filter(|n| (FEATS[*n].done)(s, h)).map(|n| n as u8).collect()
}

/// Echoes a run has earned so far.
pub fn echoes(s: &Sim) -> i32 {
    let r = &s.run;
    let cleared = r.rooms.saturating_sub(1) as i32 + (r.phase == Phase::Won) as i32;
    let bosses = r.world as i32 + (r.phase == Phase::Won) as i32;
    let sum = 3 * cleared + 12 * bosses + if r.phase == Phase::Won { 60 } else { 0 };
    sum * (100 + 10 * s.setup.depth as i32) / 100
}

/// Points for the daily run: how far, then how quietly, unhurt and fast.
pub fn score(s: &Sim) -> i32 {
    let r = &s.run;
    let cleared = r.rooms.saturating_sub(1) as i32 + (r.phase == Phase::Won) as i32;
    let mut sum = cleared * 100 + r.world as i32 * 300 + r.kills as i32 * 2 + r.elites as i32 * 40 + r.flawless as i32 * 50;
    if r.phase == Phase::Won {
        sum += 2_000 + (1_000 - r.wake).max(0) + (18_000 - r.fought as i32).max(0) / 12;
    }
    sum
}

/// The same run for everyone on day number `day`: one hero, one omen, no talents.
pub fn daily(day: u32) -> Setup {
    let mut rng = Rng::new(day as u64 * 7_919 + 77);
    let kind = KINDS[rng.below(8) as usize];
    let pick = Pick { kind, form: rng.below(3) as u8, skin: 0, talents: [0; TALENTS], skill: 2 };
    let depth = rng.below(4) as u8;
    let seed = (rng.roll() as u64) << 20 | day as u64;
    let omen = OMENS[rng.below(OMENS.len() as u32) as usize];
    Setup { seed, picks: [Some(pick), None, None], depth, song: false, omen: Some(omen), first: false }
}

/// What the next rank of a talent costs, for each rank.
pub fn talent_prices(t: &TalentInfo) -> Vec<u16> {
    (1..=t.ranks as u16).map(|n| t.price * n).collect()
}
