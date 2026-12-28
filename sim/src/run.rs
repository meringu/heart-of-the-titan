//! The way down: worlds, rooms, doors, what heroes are offered, and how awake the Titan is.

use crate::{arts::*, events::*, foes::*, gifts::*, goals::*, math::*, omens::*, rooms, sim::*};

/// Rooms before each boss.
pub const ROOMS: u8 = 5;
/// Ticks in one room after which creatures hit 2% harder every second.
pub const LINGER: u32 = 3_600;
/// After six minutes in one room nobody can be helped up, so two who only stand there don't go on for ever.
pub const NO_HELP: u32 = 7_200;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Before the first fight, until everyone has chosen a gift.
    #[default]
    Begin,
    Fight,
    /// The doors are open.
    Clear,
    /// Between two rooms, for this many ticks more.
    Travel(u16),
    /// The heart is beaten, and someone who knows the song decides.
    Song,
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RoomKind {
    #[default]
    Fight,
    Elite,
    Rest,
    Shop,
    Event,
    Boss,
}

/// What a fight pays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Reward {
    #[default]
    None,
    Gift(Spirit),
    Relic,
    Marrow,
    Life,
    Improve,
    /// A choice of arts.
    Art,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Door {
    pub at: V,
    pub kind: RoomKind,
    pub reward: Reward,
    pub goal: Goal,
    /// What is behind it isn't shown.
    pub hidden: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Card {
    /// A gift, and the one it takes the place of.
    Gift(Owned, Option<Gift>),
    Improve(Gift),
    Relic(Relic),
    Art(Art),
    Omen(Omen),
    /// Percent of full health.
    Heal(i32),
    Life(i32),
    Marrow(i32),
    Calm(i32),
    Nerve,
    /// A choice of an event.
    Event(u8, u8),
    /// The end: stop the heart, or sing.
    Stop,
    Sing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OfferKind {
    Spirit(Spirit),
    First,
    Relics,
    Improve,
    Rest,
    Shop,
    Event(u8),
    Nerve,
    Boss,
    Song,
    Art,
    /// The first choice of a run, for one hero.
    Omen,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Offer {
    /// No two offers of a hero have the same number.
    pub n: u16,
    pub kind: OfferKind,
    /// Cards and their price in marrow.
    pub cards: Vec<(Card, i32)>,
}

/// Something in a room to walk up to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    Fire,
    Merchant,
    Shrine(u8),
    Nerve,
    /// In the entrance: the omens for the one who leads.
    Omen,
    /// In the entrance: everyone's first gift.
    Gift,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Station {
    pub place: Place,
    pub at: V,
    /// What each hero can still have here.
    pub offers: [Option<Offer>; SEATS],
}

#[derive(Clone, Debug, Default, Hash)]
pub struct Run {
    pub world: u8,
    pub step: u8,
    pub phase: Phase,
    /// They are in the entrance, or on the way out of it. It isn't one of the `rooms`, which are 0 until the first.
    pub entrance: bool,
    pub kind: RoomKind,
    pub reward: Reward,
    /// The goal of this room and how far it has got.
    pub task: Task,
    pub omen: Option<Omen>,
    /// The only spirits of the run, with the omen of Two Voices.
    pub voices: Option<[Spirit; 2]>,
    pub doors: Vec<Door>,
    pub stations: Vec<Station>,
    /// Creatures still to come, wave by wave.
    pub waves: Vec<Vec<(Foe, Option<Trait>)>>,
    /// Ticks since the room began.
    pub age: u32,
    /// Ticks a person has waited in the entrance for the choice of another.
    pub waited: u32,
    /// 0 to 1000.
    pub wake: i32,
    wake_rest: i32,
    pub stage: u8,
    /// The highest stage so far.
    pub highest: u8,
    /// The boss of each world.
    pub bosses: [u8; 4],
    pub rooms: u16,
    pub kills: u32,
    pub elites: u16,
    pub nerves: u16,
    /// Someone was hurt in this room.
    pub hurt_in_room: bool,
    /// Rooms cleared without anyone being hurt.
    pub flawless: u16,
    /// Ticks spent fighting.
    pub fought: u32,
    pub memories: u8,
    /// The first relic anyone found on the way down brought a memory.
    relic_memory: bool,
    /// Ticks someone has stood in a door, and which.
    pub leaving: (u8, u16),
    /// 1 stopped the heart, 2 sang.
    pub ending: u8,
    pub ambush: bool,
    /// How often each of `GOALS` was missed and reached.
    pub goals: [[u16; 2]; 5],
    /// Seats people play right now, one bit each.
    pub people: u8,
    /// The first choice of arts was given.
    first_art: bool,
    /// The goal on the door they left through.
    pub(crate) next_goal: Goal,
    /// The last place with a door that leads to an art: world and step.
    art_door: (u8, u8),
    /// What later events remember of the choices so far.
    marks: Vec<u8>,
    pub(crate) seen_events: Vec<u8>,
    /// Lights that got across without a hit.
    pub unhurt_lights: u16,
    /// Creatures the ground took down.
    pub scalded: u16,
    /// Pilferers that had to give back what they took.
    pub returned: u16,
}

/// One more rule for each depth.
pub const DEPTHS: [&str; 20] = [
    "Creatures have 12% more health",
    "Creatures hit 12% harder",
    "The Titan wakes up 15% faster",
    "More elites",
    "Bosses have 25% more health",
    "Healing is a quarter weaker",
    "The merchant charges a quarter more",
    "Creatures attack 10% faster",
    "One extra creature in every wave",
    "Elites have 30% more health",
    "The Titan starts 15% awake",
    "Creatures walk 10% faster",
    "Bosses take shorter breaks between attacks",
    "Resting heals you a third less",
    "Creatures hit another 25% harder",
    "Rare gifts are harder to find",
    "The Titan wakes up by 8% each time you reach a new world",
    "Creatures have another 25% more health",
    "Bosses call in an elite",
    "Heroes have a fifth less health",
];

pub const STAGES: [&str; 5] = ["Asleep", "Stirring", "Restless", "Waking", "Awake"];

/// What each stage adds to the ones before it.
pub const STAGE_TEXTS: [&str; 5] = [
    "The Titan is fast asleep",
    "Creatures are 8% faster",
    "Every wave has one extra creature, and stones fall from above",
    "Creatures hit 20% harder, and there are more elites",
    "Antibodies attack you in every fight",
];

/// What a door to an art pays a hero who can't learn more.
pub const ART_MARROW: i32 = 60;
/// What striking a nerve pays each hero.
pub const NERVE_MARROW: i32 = 45;

/// What a struck nerve wakes the Titan by, of 1000.
pub const NERVE_WAKES: i32 = 60;
/// What turning a reward down pays.
pub const TURN_DOWN: i32 = 15;

/// Ticks a person waits in the entrance until the first card is taken for whoever is still choosing.
/// It begins again once the omen is taken.
pub const WAIT_MOST: u32 = 900;

/// Where each hero comes in, from the start of a room.
const BESIDE: [V; SEATS] = [v(0, 300), v(-1_100, -200), v(1_100, -200)];

impl Sim {
    /// Everything about the way down is drawn from a source of its own for each place, so it doesn't matter how the
    /// fights before it went.
    pub(crate) fn drawn<T>(&mut self, what: u32, f: impl FnOnce(&mut Sim) -> T) -> T {
        let place = (self.run.world as u64) << 40 | (self.run.step as u64) << 32 | what as u64;
        let mut own = Rng::new(self.setup.seed ^ (place + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93));
        own.roll();
        own.roll();
        std::mem::swap(&mut self.rng, &mut own);
        let out = f(self);
        std::mem::swap(&mut self.rng, &mut own);
        out
    }

    /// The same for what hero `i` is offered: the first cards of a room, the second, and so on.
    pub(crate) fn drawn_for<T>(&mut self, i: usize, f: impl FnOnce(&mut Sim) -> T) -> T {
        self.heroes[i].draws += 1;
        self.drawn(1_000 * (i as u32 + 1) + self.heroes[i].draws, f)
    }

    /// 0 asleep to 4 awake.
    pub fn wake_stage(&self) -> u8 {
        self.run.stage
    }

    pub fn fighting(&self) -> bool {
        self.run.phase == Phase::Fight
    }

    pub(crate) fn begin(&mut self) {
        for w in 0..4 {
            self.run.bosses[w] = self.rng.below(2) as u8;
        }
        if self.setup.depth >= 11 {
            self.run.wake = 150;
        }
        if self.setup.depth >= 20 {
            for h in &mut self.heroes {
                h.extra_life = -h.max_hp() / 5;
                h.hp = if h.empty { 0 } else { h.max_hp() };
            }
        }
        self.run.kind = RoomKind::Fight;
        self.run.reward = Reward::Gift(self.random_spirit());
        self.run.entrance = true;
        self.run.phase = Phase::Begin;
        self.room = rooms::entrance();
        for i in 0..SEATS {
            let h = &mut self.heroes[i];
            h.face = v(0, 1000);
            h.pos = self.room.keep(self.room.start + BESIDE[i], HERO_RADIUS);
        }
        match self.setup.omen {
            Some(o) => self.take_omen(o),
            // Nothing to choose before a player has walked and fought for the first time.
            None if self.setup.first => {}
            None => self.offer_omens(),
        }
    }

    /// Whether hero `i` still has something to choose in the entrance.
    fn choosing(&self, i: usize) -> bool {
        !self.heroes[i].offers.is_empty() || self.run.stations.iter().any(|s| s.offers[i].is_some())
    }

    /// First the omen, then the gifts, then the door opens.
    fn step_entrance(&mut self) {
        if !(0..SEATS).any(|i| self.choosing(i)) {
            if self.run.doors.is_empty() {
                let hidden = self.omen(Omen::ClosedDoors);
                self.run.doors.push(Door { at: self.room.doors[1], kind: self.run.kind, reward: self.run.reward, goal: self.run.next_goal, hidden });
            }
            return self.step_doors();
        }
        // Bots don't mind waiting.
        let waiting = (0..SEATS).any(|i| self.run.people & (1 << i) != 0 && !self.choosing(i));
        self.run.waited += waiting as u32;
        if self.run.waited < WAIT_MOST {
            return;
        }
        // An omen brings new things to choose, which aren't late yet.
        for i in (0..SEATS).filter(|i| self.choosing(*i)).collect::<Vec<_>>() {
            if !self.heroes[i].offers.is_empty() {
                self.choose(i, 1, 0);
            } else if let Some(o) = self.run.stations.iter_mut().find_map(|s| s.offers[i].take()) {
                self.took(i, o.kind, o.cards[0].0);
            }
        }
    }

    /// The first room of a player's first run: few creatures, and they hit for half.
    pub(crate) fn easy_room(&self) -> bool {
        self.setup.first && self.run.rooms == 1
    }

    /// Everyone's first gift: in the entrance once the omen is known, or after the first room of a player's first run.
    pub(crate) fn first_offers(&mut self) {
        let mut offers = [const { None }; SEATS];
        for i in 0..SEATS {
            if self.heroes[i].empty {
                continue;
            }
            if self.heroes[i].talent(crate::heroes::Talent::Hoard) > 0 {
                let r = self.drawn_for(i, |s| s.random_relic(i, &[]));
                self.take_relic(i, r);
            }
            let cards = self.drawn_for(i, |s| s.first_gifts(i));
            if self.run.entrance {
                offers[i] = Some(Offer { n: self.number(i), kind: OfferKind::First, cards });
            } else {
                self.give(i, OfferKind::First, cards);
            }
        }
        if self.run.entrance {
            self.put_station(Place::Gift, self.run.stations.len(), offers);
            self.run.waited = 0;
        }
    }

    // ---- waking ----

    pub(crate) fn calm(&mut self, by: i32) {
        if by > 0 {
            self.run.wake = (self.run.wake - by).max(0);
        }
    }

    pub(crate) fn noise(&mut self, by: i32) {
        // The quietest hero decides how much of it the Titan hears.
        let softer = |h: &Hero| {
            h.gift(Gift::SoftSteps) + h.talent(crate::heroes::Talent::Quiet) + if h.has(Relic::Cork) { 20 } else { 0 }
        };
        let less = self.heroes.iter().filter(|h| !h.empty).map(softer).max().unwrap_or(0);
        let more = if self.setup.depth >= 3 { 115 } else { 100 };
        let more = if self.omen(Omen::ShallowSleep) { more * 29 / 20 } else { more };
        self.run.wake_rest += by * (100 - less.min(70)) * more / 100;
        self.run.wake = (self.run.wake + self.run.wake_rest / 100).min(self.wake_most());
        self.run.wake_rest %= 100;
    }

    /// Wakes the Titan by exactly this much, however quiet the heroes are.
    pub(crate) fn rouse(&mut self, by: i32) {
        self.run.wake = (self.run.wake + by).min(self.wake_most());
    }

    fn wake_most(&self) -> i32 {
        if self.omen(Omen::HalfAwake) { 599 } else { WAKE_FULL }
    }

    fn check_stage(&mut self) {
        let stage = (self.run.wake / 200).min(4) as u8;
        // It has to be calmed a little below a stage to leave it.
        let capped = self.fighting() && self.heroes.iter().any(|h| h.has(Relic::Nightcap));
        if stage > self.run.stage && !capped {
            self.run.stage = stage;
            self.events.push(Event::Stage { stage });
            let new = stage.saturating_sub(self.run.highest);
            self.run.highest = self.run.highest.max(stage);
            if self.omen(Omen::ShallowSleep) {
                for i in (0..SEATS).cycle().take(SEATS * new as usize) {
                    if !self.heroes[i].empty {
                        self.relic_by_chance(i);
                    }
                }
            }
        } else if stage < self.run.stage && ((self.run.wake + 30) / 200) < self.run.stage as i32 {
            self.run.stage = stage;
            self.events.push(Event::Calmed);
        }
    }

    // ---- rooms ----

    pub(crate) fn enter_room(&mut self) {
        self.drawn(1, |s| s.new_room());
    }

    fn new_room(&mut self) {
        self.foes.clear();
        self.shots.clear();
        self.zones.clear();
        self.echoes.clear();
        self.helpers.retain(|h| matches!(h.kind, HelperKind::Queen | HelperKind::Grub));
        self.hush = 0;
        self.hazard = None;
        let mut rng = self.rng.clone();
        self.room = match self.run.kind {
            RoomKind::Boss => {
                let kind = self.boss_kind();
                let side = |x, y| rooms::Disc { at: v(x, y), r: 1_000 };
                let pillars: &[rooms::Disc] = match kind {
                    Foe::Hermit | Foe::Warden => &[side(-5_500, 3_500), side(5_500, 3_500), side(-5_500, -4_000), side(5_500, -4_000)],
                    Foe::Eel => &[side(-4_000, 0), side(4_000, 0)],
                    _ => &[],
                };
                rooms::hall(pillars)
            }
            RoomKind::Rest | RoomKind::Shop | RoomKind::Event => rooms::nook(&mut rng),
            _ => rooms::fight(&mut rng),
        };
        self.rng = rng;
        let start = self.room.start;
        for (i, h) in self.heroes.iter_mut().enumerate() {
            h.pos = start + BESIDE[i];
            h.face = v(0, 1000);
            h.dash = None;
            h.windup = 0;
            h.target = None;
            h.blocked = false;
            h.tear = false;
            h.doll = false;
            h.jar = false;
            if h.has(Relic::LoadedDie) {
                h.rerolls = h.rerolls.max(1);
            }
            h.again = None;
            h.stun = 0;
            h.slow = 0;
            if !h.has(Relic::SnailShell) {
                h.shield = 0;
            }
            h.since_walk = 0;
            h.nimble = 0;
            h.toll = 0;
            // What the entrance offered came from the same place.
            h.draws = if self.run.rooms == 0 { 100 } else { 0 };
            if h.has(Relic::Thimble) {
                h.give_shield(70);
            }
            if h.has(Relic::CandleStub) && !h.empty {
                h.ult = (h.ult + ULT_FULL / 4).min(ULT_FULL);
            }
        }
        for i in 0..SEATS {
            let p = self.room.keep(self.heroes[i].pos, HERO_RADIUS);
            self.heroes[i].pos = p;
        }
        for h in &mut self.helpers {
            h.pos = start;
        }
        let run = &mut self.run;
        run.doors.clear();
        run.stations.clear();
        run.waves.clear();
        run.age = 0;
        run.entrance = false;
        run.leaving = (0, 0);
        run.hurt_in_room = false;
        run.ambush = false;
        run.task = Task::default();
        run.rooms += 1;
        run.phase = Phase::Fight;
        self.events.push(Event::Enter);
        match self.run.kind {
            RoomKind::Fight | RoomKind::Elite => {
                if self.easy_room() {
                    self.plan_easy_waves();
                } else {
                    self.plan_waves();
                    if self.run.kind == RoomKind::Fight {
                        let goal = self.run.next_goal;
                        self.set_goal(goal);
                    }
                    if self.rng.below(3) == 0 {
                        self.add_station(Place::Nerve, 0);
                    }
                    self.lay_hazard();
                }
            }
            RoomKind::Boss => {
                let kind = self.boss_kind();
                self.appear(kind, v(0, if kind.info().speed == 0 { 2_500 } else { 4_500 }), None, 30);
                self.events.push(Event::BossAppears { kind });
            }
            RoomKind::Rest => self.add_station(Place::Fire, 0),
            RoomKind::Shop => self.add_station(Place::Merchant, 0),
            RoomKind::Event => {
                let mut left = events_for(self.run.world, &self.run.marks, &self.run.seen_events);
                if left.is_empty() {
                    // Everything here has been seen: it begins again, without what was remembered.
                    self.run.seen_events.retain(|e| EVENTS[*e as usize].after > 0);
                    left = events_for(self.run.world, &self.run.marks, &self.run.seen_events);
                }
                let e = left[self.rng.below(left.len() as u32) as usize];
                self.run.seen_events.push(e);
                self.add_station(Place::Shrine(e), 0);
            }
        }
        if !matches!(self.run.kind, RoomKind::Fight | RoomKind::Elite | RoomKind::Boss) {
            self.run.phase = Phase::Clear;
            self.first_art();
            self.open_doors();
        }
    }

    /// Everyone's first choice of arts comes with the third room.
    fn first_art(&mut self) {
        if self.run.first_art || self.run.world > 0 || self.run.step != 2 {
            return;
        }
        self.run.first_art = true;
        self.art_for_all();
    }

    pub(crate) fn art_for_all(&mut self) {
        for i in 0..SEATS {
            if !self.heroes[i].empty {
                self.drawn_for(i, |s| s.offer_art(i));
            }
        }
    }

    pub fn boss_kind(&self) -> Foe {
        let w = self.run.world.min(3) as usize;
        // The last world's fourth room has the Warden.
        if w == 3 && self.run.step < ROOMS { Foe::Warden } else { BOSSES[w][self.run.bosses[w] as usize] }
    }

    pub(crate) fn random_foe(&mut self, world: u8) -> Foe {
        let of = |w: u8| -> Vec<Foe> { FOES.iter().copied().filter(|f| f.info().world == w).collect() };
        // One in seven comes from the world above.
        let w = if world > 0 && self.rng.below(7) == 0 { world - 1 } else { world };
        let all = of(w);
        all[self.rng.below(all.len() as u32) as usize]
    }

    pub(crate) fn random_trait(&mut self) -> Trait {
        TRAITS[self.rng.below(TRAITS.len() as u32) as usize].0
    }

    pub(crate) fn plan_waves(&mut self) {
        let (world, step) = (self.run.world as i32, self.run.step as i32);
        let party = [100, 175, 250][(self.party() - 1).clamp(0, 2) as usize];
        let budget = (12 + 3 * world + 2 * step) * party / 100;
        let crowds = self.omen(Omen::Crowds);
        let budget = if crowds { budget * 6 / 5 } else { budget };
        let count = if world == 0 && step < 2 { 2 } else { 3 };
        let depth = self.setup.depth;
        // Each room is about two or three kinds, which makes rooms different from each other.
        let mut kinds: Vec<Foe> = vec![];
        for _ in 0..12 {
            let k = self.random_foe(self.run.world);
            if !kinds.contains(&k) && kinds.len() < 3 {
                kinds.push(k);
            }
        }
        // Somebody has to do the biting.
        if kinds.iter().all(|k| k.info().damage == 0) {
            kinds.push([Foe::Mite, Foe::Gnat, Foe::Leech, Foe::Cell][world.min(3) as usize]);
        }
        for w in 0..count {
            let mut left = budget * (80 + 20 * w) / 100;
            let mut wave = vec![];
            while left > 0 && wave.len() < if crowds { 21 } else { 15 } {
                let k = kinds[self.rng.below(kinds.len() as u32) as usize];
                let helpers = wave.iter().filter(|(f, _): &&(Foe, _)| f.info().damage == 0).count();
                if k.info().damage == 0 && helpers >= 2 {
                    left -= 1;
                    continue;
                }
                left -= k.info().cost;
                wave.push((k, None));
            }
            for _ in 0..(self.run.stage >= 2) as u8 + (depth >= 9) as u8 {
                wave.push((kinds[0], None));
            }
            if self.omen(Omen::Giants) {
                wave.truncate(((wave.len() + w as usize % 2) / 2).max(1));
            }
            self.run.waves.push(wave);
        }
        // Elites.
        let mut elites = (self.run.kind == RoomKind::Elite) as u32;
        let chance = 4 + 3 * world as u32 + if depth >= 4 { 10 } else { 0 } + if self.run.stage >= 3 { 12 } else { 0 };
        if (world > 0 || step > 2) && self.rng.below(100) < chance {
            elites += 1;
        }
        if self.run.kind == RoomKind::Elite && self.party() > 1 {
            elites += 1;
        }
        for _ in 0..elites {
            let way = self.random_trait();
            // The heaviest kind of the room.
            let k = *kinds.iter().filter(|k| !matches!(k.info().mind, Mind::Burst)).max_by_key(|k| k.info().cost).unwrap_or(&kinds[0]);
            let giants = self.omen(Omen::Giants);
            let last = self.run.waves.last_mut().unwrap();
            last.truncate(last.len().max(5) - if giants { 1 } else { 2 });
            last.push((k, Some(way)));
        }
        // The first wave is taken first.
        self.run.waves.reverse();
    }

    /// Two waves of slow ones, taken from the back.
    fn plan_easy_waves(&mut self) {
        let more = self.party() as usize - 1;
        for last in [Foe::Tusker, Foe::Spitter] {
            let mut wave = vec![(Foe::Spitter, None); 1 + more];
            wave.push((last, None));
            self.run.waves.push(wave);
        }
    }

    fn next_wave(&mut self) {
        let Some(wave) = self.run.waves.pop() else { return };
        let from: Vec<V> = self.heroes.iter().filter(|h| h.alive()).map(|h| h.pos).collect();
        let mut rng = self.rng.clone();
        for (n, (kind, elite)) in wave.into_iter().enumerate() {
            let at = self.room.anywhere(&mut rng, &from, 4_600);
            self.rng = rng;
            self.appear(kind, at, elite, 16 + 3 * n as u16);
            rng = self.rng.clone();
        }
        self.rng = rng;
    }

    pub(crate) fn step_run(&mut self) {
        self.run.age += 1;
        self.check_stage();
        // Nobody left standing.
        if !self.over() && self.heroes.iter().all(|h| h.down) {
            self.run.phase = Phase::Lost;
            self.events.push(Event::Over { won: false });
            return;
        }
        match self.run.phase {
            Phase::Begin => self.step_entrance(),
            Phase::Fight => self.step_fight(),
            Phase::Clear => self.step_doors(),
            Phase::Travel(left) => {
                self.run.phase = Phase::Travel(left.saturating_sub(1));
                if left <= 1 {
                    self.enter_room();
                }
            }
            Phase::Song => {
                if self.run.ending != 0 {
                    self.run.phase = Phase::Won;
                    self.events.push(Event::Over { won: true });
                }
            }
            Phase::Won | Phase::Lost => {}
        }
    }

    fn step_fight(&mut self) {
        self.run.fought += 1;
        let late = self.heroes.iter().any(|h| h.has(Relic::StoppedWatch)) && self.run.age < 240;
        if self.run.age.is_multiple_of(20) && !late {
            self.noise(1);
        }
        let hunting = self.foes.iter().filter(|f| f.kind == Foe::Antibody).count();
        if self.run.stage >= 4 && self.run.age % 200 == 100 && hunting < 2 + self.party() as usize {
            let from: Vec<V> = self.heroes.iter().map(|h| h.pos).collect();
            let mut rng = self.rng.clone();
            let at = self.room.anywhere(&mut rng, &from, 5_000);
            self.rng = rng;
            self.appear(Foe::Antibody, at, None, 26);
        }
        // Loose stones fall while it is restless.
        if self.run.stage >= 2 && self.run.age % 110 == 60 && self.run.kind != RoomKind::Boss {
            let near: Vec<V> = self.heroes.iter().filter(|h| h.alive()).map(|h| h.pos).collect();
            for p in near {
                let off = v(self.rng.range(-1_800, 1_800), self.rng.range(-1_800, 1_800));
                let at = self.room.keep(p + off, 300);
                let damage = 16 + 5 * self.run.world as i32;
                self.zone(ZoneKind::Slam, None, at, 1_200, 26, 1, damage);
            }
        }
        self.step_task();
        // Antibodies go when the others are gone.
        let left = self.foes.iter().filter(|f| f.hp > 0 && f.kind != Foe::Antibody).count();
        if self.run.kind == RoomKind::Boss {
            if !self.foes.iter().any(|f| f.kind.boss() && f.hp > 0) {
                self.room_clear();
            }
            return;
        }
        if self.run.age < 14 {
            return;
        }
        if !self.run.waves.is_empty() {
            // Nests don't count for the next wave.
            if left <= if self.easy_room() { 0 } else { 2 } + self.foes.iter().filter(|f| f.kind == Foe::Nest && f.hp > 0).count() {
                self.next_wave();
            }
        } else if left == 0 && !self.task(Goal::Light) {
            self.room_clear();
        }
    }

    fn room_clear(&mut self) {
        self.end_task();
        self.events.push(Event::RoomClear);
        self.foes.clear();
        self.hazard = None;
        self.shots.retain(|s| s.by.is_some());
        self.zones.retain(|z| z.by.is_some());
        if !self.run.hurt_in_room {
            self.run.flawless += 1;
        }
        let boss = self.run.kind == RoomKind::Boss;
        let last = boss && self.run.world == 3 && self.run.step >= ROOMS;
        if last {
            self.run.phase = Phase::Song;
            // Everyone decides, also those who were down.
            for i in 0..SEATS {
                if self.heroes[i].down {
                    self.get_up(i, 30);
                }
            }
            if self.setup.song {
                for i in 0..SEATS {
                    if !self.heroes[i].empty {
                        self.heroes[i].offers.clear();
                        self.give(i, OfferKind::Song, vec![(Card::Stop, 0), (Card::Sing, 0)]);
                    }
                }
            } else {
                self.run.ending = 1;
            }
            return;
        }
        // What heals from here on heals after the fight.
        self.run.phase = Phase::Clear;
        for i in 0..SEATS {
            if self.heroes[i].empty {
                continue;
            }
            if self.heroes[i].down {
                self.get_up(i, 30);
            }
            let h = &self.heroes[i];
            let mut heal = h.gift(Gift::Mending) + h.talent(crate::heroes::Talent::Mend);
            if h.has(Relic::Honeycomb) {
                heal += 30;
            }
            if boss {
                heal += h.max_hp() * 35 / 100;
            }
            if self.omen(Omen::DryWounds) {
                heal += h.max_hp() * 15 / 100;
            }
            self.heal(None, i, heal);
            if boss && self.omen(Omen::NoRest) {
                self.heroes[i].hp = self.heroes[i].max_hp();
                for _ in 0..2 {
                    self.drawn_for(i, |s| s.offer_improve(i));
                }
            }
            if self.heroes[i].has(Relic::Seedling) {
                self.heroes[i].might += 1;
            }
            if self.heroes[i].has(Relic::TinCup) {
                self.earn(i, 8);
            }
            let calm = 10 * self.heroes[i].gift(Gift::Lullaby);
            self.calm(calm);
            let pay = 8 + 2 * self.run.world as i32 + self.rng.below(6) as i32 + if boss { 40 } else { 0 };
            self.earn(i, pay);
        }
        if self.easy_room() {
            // The room's own reward comes after the first gift, so it fits beside it.
            self.first_offers();
        } else {
            let reward = self.run.reward;
            for i in 0..SEATS {
                if !self.heroes[i].empty {
                    self.drawn_for(i, |s| s.pay(i, reward));
                }
            }
        }
        if boss && self.run.step >= ROOMS && !self.setup.song {
            // The boss of a world leaves a memory.
            let first = (0..SEATS).find(|i| !self.heroes[*i].empty).unwrap_or(0);
            self.remember(first);
        }
        self.first_art();
        if boss && self.run.world < 2 {
            self.art_for_all();
        }
        if boss || self.run.ambush {
            for i in 0..SEATS {
                if self.heroes[i].empty {
                    continue;
                }
                let cards = self.drawn_for(i, |s| s.relic_cards(i, 3));
                self.give(i, if boss { OfferKind::Boss } else { OfferKind::Relics }, cards);
            }
        }
        self.run.ambush = false;
        self.open_doors();
    }

    fn pay(&mut self, i: usize, reward: Reward) {
        match reward {
            Reward::None => {}
            Reward::Gift(s) => {
                let caught = self.run.task.goal == Goal::Hunt && self.run.task.fate == Fate::Reached;
                let cards = self.gift_cards(i, s, caught as u8);
                self.give(i, OfferKind::Spirit(s), cards);
            }
            Reward::Relic => {
                let cards = self.relic_cards(i, 3);
                self.give(i, OfferKind::Relics, cards);
            }
            Reward::Marrow => self.earn(i, 55 + 10 * self.run.world as i32),
            Reward::Life => {
                self.give_life(i, 55);
                self.heal(None, i, 55);
            }
            Reward::Improve => self.offer_improve(i),
            Reward::Art => {
                if !self.offer_art(i) {
                    self.earn(i, ART_MARROW);
                }
            }
        }
    }

    /// The number of hero `i`'s next offer.
    pub(crate) fn number(&mut self, i: usize) -> u16 {
        let h = &mut self.heroes[i];
        // 0 means any offer.
        h.offered = h.offered.wrapping_add(1).max(1);
        h.offered
    }

    /// Something for hero `i` to choose from, after what is still waiting.
    pub(crate) fn give(&mut self, i: usize, kind: OfferKind, cards: Vec<(Card, i32)>) {
        let n = self.number(i);
        self.heroes[i].offers.push(Offer { n, kind, cards });
    }

    fn offer_improve(&mut self, i: usize) {
        let mut all: Vec<Gift> = self.heroes[i].gifts.iter().map(|o| o.gift).collect();
        let mut cards = vec![];
        while cards.len() < 3 && !all.is_empty() {
            let g = all.remove(self.rng.below(all.len() as u32) as usize);
            cards.push((Card::Improve(g), 0));
        }
        if !cards.is_empty() {
            self.give(i, OfferKind::Improve, cards);
        }
    }

    pub(crate) fn earn(&mut self, i: usize, amount: i32) {
        let h = &mut self.heroes[i];
        let amount = if h.has(Relic::HeavyPurse) { amount * 5 / 4 } else { amount };
        h.marrow = (h.marrow + amount).max(0);
        self.events.push(Event::Marrow { hero: i as u8, amount });
    }

    fn give_life(&mut self, i: usize, amount: i32) {
        let h = &mut self.heroes[i];
        h.extra_life += amount;
        if h.alive() {
            h.hp = (h.hp + amount.max(0)).min(h.max_hp()).max(1);
        }
    }

    // ---- doors ----

    fn open_doors(&mut self) {
        self.drawn(2, |s| s.new_doors());
    }

    fn new_doors(&mut self) {
        let next = self.run.step + 1;
        let mut out: Vec<(RoomKind, Reward)> = vec![];
        if self.run.kind == RoomKind::Boss && self.run.step >= ROOMS {
            let s = self.random_spirit();
            out.push((RoomKind::Fight, Reward::Gift(s)));
        } else if next == ROOMS {
            out.push((RoomKind::Boss, Reward::None));
        } else if self.run.world == 3 && next == 3 {
            // The Warden stands before the heart.
            let s = self.random_spirit();
            out.push((RoomKind::Boss, Reward::Gift(s)));
        } else {
            let more = self.heroes.iter().any(|h| h.has(Relic::MapScrap)) as usize;
            let count = 2 + self.rng.below(2) as usize + more;
            if next == ROOMS - 1 {
                // The last room before a boss: always somewhere to rest or to spend.
                if !self.omen(Omen::NoRest) {
                    out.push((RoomKind::Rest, Reward::None));
                }
                if !self.omen(Omen::PackedChests) {
                    out.push((RoomKind::Shop, Reward::None));
                }
            }
            // Once in each world after the first, a door leads to an art.
            let here = (self.run.world, self.run.step);
            let learns = self.same_for_all() || self.heroes.iter().any(|h| !h.empty && h.arts.len() < ARTS_MOST);
            let last = next == if self.run.world == 3 { 2 } else { 3 };
            let now = self.run.world > self.run.art_door.0 && (last || self.rng.below(3) == 0) && next < 4;
            if (now || self.run.art_door == here) && learns {
                self.run.art_door = here;
                out.push((RoomKind::Fight, Reward::Art));
            }
            let mut tries = 0;
            while out.len() < count.max(2) + (next == ROOMS - 1) as usize && tries < 40 {
                tries += 1;
                let d = self.random_door(next);
                if self.easy_room() && d.0 != RoomKind::Fight {
                    continue;
                }
                // No two doors with the same behind them.
                let same = |o: &(RoomKind, Reward)| *o == d || (o.0 == d.0 && !matches!(d.0, RoomKind::Fight));
                if !out.iter().any(same) {
                    out.push(d);
                }
            }
        }
        // One in the middle, two at the sides, and so on.
        let places: &[usize] = match out.len() {
            1 => &[1],
            2 => &[0, 2],
            3 => &[0, 1, 2],
            4 => &[3, 0, 2, 4],
            _ => &[3, 0, 1, 2, 4],
        };
        self.run.doors.clear();
        for (k, ((kind, reward), n)) in out.into_iter().zip(places).enumerate() {
            // From a source of its own, so one more door doesn't change the others.
            let goal = self.drawn(10 + k as u32, |s| s.random_goal(reward));
            let goal = if kind == RoomKind::Fight && !self.easy_room() { goal } else { Goal::None };
            self.run.doors.push(Door { at: self.room.doors[*n], kind, reward, goal, hidden: self.run.omen == Some(Omen::ClosedDoors) });
        }
    }

    /// A third of the fights have a goal.
    pub(crate) fn random_goal(&mut self, reward: Reward) -> Goal {
        if self.rng.below(3) > 0 && !self.omen(Omen::ManyTasks) {
            return Goal::None;
        }
        // The prize of a hunt is a better gift.
        let all = if matches!(reward, Reward::Gift(_)) { &GOALS[..] } else { &[Goal::Hold, Goal::Nests, Goal::Light, Goal::Quiet] };
        all[self.rng.below(all.len() as u32) as usize]
    }

    fn random_door(&mut self, next: u8) -> (RoomKind, Reward) {
        let elite = if (next >= 2 || self.run.world > 0) && !self.omen(Omen::ManyTasks) { 13 } else { 0 };
        let roll = self.rng.below(100);
        if roll < elite {
            return (RoomKind::Elite, if self.omen(Omen::HeavyPockets) { Reward::Marrow } else { Reward::Relic });
        }
        if roll < elite + 15 {
            return (RoomKind::Event, Reward::None);
        }
        if roll < elite + 21 && next >= 2 && !self.omen(Omen::PackedChests) {
            return (RoomKind::Shop, Reward::None);
        }
        let reward = match self.rng.below(100) {
            0..=63 => Reward::Gift(self.random_spirit()),
            64..=74 => Reward::Marrow,
            75..=85 => Reward::Life,
            _ if self.same_for_all() || self.heroes.iter().any(|h| h.gifts.len() >= 2) => Reward::Improve,
            _ => Reward::Marrow,
        };
        (RoomKind::Fight, reward)
    }

    /// The door the heroes stand in, if any, opens after a second.
    fn step_doors(&mut self) {
        let waiting = |h: &Hero| h.alive() && h.offers.is_empty();
        let door = self.run.doors.iter().position(|d| {
            self.heroes.iter().any(|h| waiting(h) && h.pos.within(d.at, 1_000))
        });
        let Some(n) = door else {
            self.run.leaving = (0, 0);
            return;
        };
        let held = if self.run.leaving.0 == n as u8 { self.run.leaving.1 + 1 } else { 1 };
        self.run.leaving = (n as u8, held);
        // Friends get more time to choose their gifts.
        let busy = self.heroes.iter().any(|h| !h.empty && !h.offers.is_empty());
        if held < if busy { 200 } else { 16 } {
            return;
        }
        let d = self.run.doors[n];
        if self.run.entrance {
            // The first room is where the count begins.
        } else if self.run.kind == RoomKind::Boss && self.run.step >= ROOMS {
            self.run.world += 1;
            self.run.step = 0;
            if self.setup.depth >= 17 {
                self.rouse(80);
            }
        } else {
            self.run.step += 1;
        }
        self.run.kind = d.kind;
        self.run.reward = d.reward;
        self.run.next_goal = d.goal;
        self.run.phase = Phase::Travel(12);
    }

    // ---- stations ----

    fn add_station(&mut self, place: Place, spot: usize) {
        let mut offers = [const { None }; SEATS];
        for (i, offer) in offers.iter_mut().enumerate() {
            if !self.heroes[i].empty {
                *offer = Some(self.station_offer(i, place));
            }
        }
        self.put_station(place, spot, offers);
    }

    pub(crate) fn put_station(&mut self, place: Place, spot: usize, offers: [Option<Offer>; SEATS]) {
        let at = self.room.spots[spot.min(self.room.spots.len() - 1)];
        self.run.stations.push(Station { place, at, offers });
    }

    fn station_offer(&mut self, i: usize, place: Place) -> Offer {
        let (kind, cards) = self.station_cards(i, place);
        Offer { n: self.number(i), kind, cards }
    }

    fn station_cards(&mut self, i: usize, place: Place) -> (OfferKind, Vec<(Card, i32)>) {
        match place {
            Place::Fire => {
                let heal = if self.setup.depth >= 14 { 30 } else { 45 };
                let mut cards = vec![(Card::Heal(heal), 0), (Card::Calm(180), 0)];
                // The gift that is improved is drawn now, so it can be shown.
                let n = self.heroes[i].gifts.len() as u32;
                if n > 0 {
                    let g = self.heroes[i].gifts[self.rng.below(n) as usize].gift;
                    cards.push((Card::Improve(g), 0));
                }
                (OfferKind::Rest, cards)
            }
            Place::Merchant => {
                let mut cards = vec![];
                let relics = if self.heroes[i].has(Relic::OldKey) { 4 } else { 2 };
                for (c, _) in self.relic_cards(i, relics) {
                    cards.push((c, 95));
                }
                let s = self.random_spirit();
                for (c, _) in self.gift_cards(i, s, 1).into_iter().take(2) {
                    cards.push((c, 65));
                }
                cards.push((Card::Heal(35), 40));
                cards.push((Card::Calm(110), 45));
                let mut k = if self.heroes[i].has(Relic::BrassScale) { 70 } else { 100 };
                if self.setup.depth >= 7 {
                    k = k * 5 / 4;
                }
                for c in &mut cards {
                    c.1 = (c.1 + self.rng.range(-5, 10)) * k / 100;
                }
                (OfferKind::Shop, cards)
            }
            Place::Shrine(e) => {
                let choices = EVENTS[e as usize].choices;
                let cards = (0..choices.len()).map(|n| (Card::Event(e, n as u8), choices[n].price)).collect();
                (OfferKind::Event(e), cards)
            }
            Place::Nerve => (OfferKind::Nerve, vec![(Card::Nerve, 0)]),
            Place::Omen | Place::Gift => unreachable!("they are laid out with their cards"),
        }
    }

    /// What hero `i` is offered right now: a reward, or something they stand at.
    pub fn offer(&self, i: usize) -> Option<&Offer> {
        let h = &self.heroes[i];
        if let Some(o) = h.offers.first() {
            return Some(o);
        }
        // Not while creatures are about.
        if !matches!(self.run.phase, Phase::Begin | Phase::Clear) || h.down {
            return None;
        }
        self.run.stations.iter().filter(|s| h.pos.within(s.at, 2_000)).find_map(|s| s.offers[i].as_ref())
    }

    pub(crate) fn choose(&mut self, i: usize, pick: u8, meant: u16) {
        if pick == 0 {
            return;
        }
        let from_reward = !self.heroes[i].offers.is_empty();
        let Some(offer) = self.offer(i).cloned() else { return };
        // A late second tap doesn't take a card of the next offer.
        if meant != 0 && meant != offer.n {
            return;
        }
        if pick == Input::REROLL {
            let OfferKind::Spirit(s) = offer.kind else { return };
            if self.heroes[i].rerolls > 0 && from_reward {
                self.heroes[i].rerolls -= 1;
                self.heroes[i].offers[0].cards = self.drawn_for(i, |sim| sim.gift_cards(i, s, 0));
                self.heroes[i].offers[0].n = self.number(i);
            }
            return;
        }
        if pick == Input::LEAVE {
            // Turning a reward down pays a little.
            let may = matches!(offer.kind, OfferKind::Spirit(_) | OfferKind::Relics | OfferKind::Improve | OfferKind::Boss | OfferKind::Art);
            if from_reward && may {
                self.heroes[i].offers.remove(0);
                let pay = if self.heroes[i].has(Relic::TwoHeadedCoin) { 60 } else { TURN_DOWN };
                self.earn(i, pay);
            }
            return;
        }
        let Some(&(card, price)) = offer.cards.get(pick as usize - 1) else { return };
        if self.heroes[i].marrow < price {
            return;
        }
        self.heroes[i].marrow -= price;
        if from_reward {
            self.heroes[i].offers.remove(0);
        } else {
            let at = self.heroes[i].pos;
            let n = self.number(i);
            let station = self.run.stations.iter_mut().find(|s| at.within(s.at, 2_000) && s.offers[i].is_some()).unwrap();
            let twice = offer.kind == OfferKind::Rest && self.heroes[i].has(Relic::ButterJar) && !self.heroes[i].jar;
            if twice {
                self.heroes[i].jar = true;
            }
            if offer.kind == OfferKind::Shop || twice {
                // The cards that are left move up, so they are a new offer.
                let left = station.offers[i].as_mut().unwrap();
                left.cards.remove(pick as usize - 1);
                left.n = n;
            } else if offer.kind == OfferKind::Nerve {
                // One nerve for everyone.
                station.offers = [const { None }; SEATS];
            } else {
                station.offers[i] = None;
            }
        }
        self.took(i, offer.kind, card);
    }

    fn took(&mut self, i: usize, kind: OfferKind, card: Card) {
        self.events.push(Event::Took { hero: i as u8, card });
        self.drawn_for(i, |s| s.take(i, card));
        if kind == OfferKind::First {
            if self.omen(Omen::OwnWay) {
                self.drawn_for(i, |s| s.offer_art(i));
            }
            if self.setup.first && !self.run.entrance {
                let reward = self.run.reward;
                self.drawn_for(i, |s| s.pay(i, reward));
            }
        }
    }

    pub(crate) fn take(&mut self, i: usize, card: Card) {
        match card {
            Card::Gift(o, old) => {
                let before = self.heroes[i].max_hp();
                if let Some(old) = old {
                    self.heroes[i].gifts.retain(|g| g.gift != old);
                }
                self.heroes[i].gifts.retain(|g| g.gift != o.gift);
                self.heroes[i].gifts.push(o);
                self.keep_wounds(i, before);
            }
            Card::Improve(g) => self.improve(i, g),
            Card::Relic(r) => {
                self.take_relic(i, r);
                if self.omen(Omen::PackedChests) {
                    self.relic_by_chance(i);
                }
            }
            Card::Heal(k) => {
                let amount = self.heroes[i].max_hp() * k / 100;
                self.heal(None, i, amount);
            }
            Card::Life(n) => self.give_life(i, n),
            Card::Marrow(n) => self.earn(i, n),
            Card::Calm(n) => self.calm(n),
            Card::Nerve => {
                self.run.nerves += 1;
                self.rouse(NERVE_WAKES);
                for j in 0..SEATS {
                    if !self.heroes[j].empty {
                        self.earn(j, NERVE_MARROW);
                    }
                }
            }
            Card::Event(e, n) => {
                for o in EVENTS[e as usize].choices[n as usize].does {
                    self.outcome(i, *o);
                }
            }
            Card::Art(a) => {
                let arts = &mut self.heroes[i].arts;
                if arts.len() < ARTS_MOST && !arts.contains(&a) {
                    arts.push(a);
                }
            }
            Card::Omen(o) => self.take_omen(o),
            Card::Stop | Card::Sing => {
                // One singer is enough.
                let sing = card == Card::Sing;
                if self.run.ending != 2 {
                    self.run.ending = 1 + sing as u8;
                }
                for h in &mut self.heroes {
                    h.offers.clear();
                }
            }
        }
    }

    /// After full health changed from `before`: the hero lacks as much as before it. Those who are down stay at 0.
    fn keep_wounds(&mut self, i: usize, before: i32) {
        let h = &mut self.heroes[i];
        if h.alive() {
            h.hp = (h.hp + h.max_hp() - before).max(1);
        }
    }

    fn improve(&mut self, i: usize, g: Gift) {
        let before = self.heroes[i].max_hp();
        if let Some(o) = self.heroes[i].gifts.iter_mut().find(|o| o.gift == g) {
            o.level = (o.level + 1).min(9);
        }
        self.keep_wounds(i, before);
    }

    fn take_relic(&mut self, i: usize, r: Relic) {
        if self.heroes[i].has(r) {
            return;
        }
        let before = self.heroes[i].max_hp();
        self.heroes[i].relics.push(r);
        self.keep_wounds(i, before);
        if r == Relic::HeavyPurse {
            self.earn(i, 60);
        }
        // Those from the start of a run don't count.
        if self.run.rooms > 0 && !self.run.relic_memory && !self.setup.song {
            self.run.relic_memory = true;
            self.remember(i);
        }
    }

    fn remember(&mut self, i: usize) {
        self.run.memories += 1;
        self.events.push(Event::Memory { hero: i as u8 });
    }

    /// A relic nobody chose.
    pub(crate) fn relic_by_chance(&mut self, i: usize) {
        let r = self.drawn_for(i, |s| s.random_relic(i, &[]));
        self.take_relic(i, r);
        self.events.push(Event::Took { hero: i as u8, card: Card::Relic(r) });
    }

    fn outcome(&mut self, i: usize, o: Outcome) {
        match o {
            Outcome::Nothing => {}
            Outcome::Heal(k) => self.take(i, Card::Heal(k)),
            Outcome::Hurt(k) => {
                let h = &mut self.heroes[i];
                h.hp = (h.hp - h.max_hp() * k / 100).max(1);
            }
            Outcome::Life(n) => {
                self.give_life(i, n);
                let h = &mut self.heroes[i];
                h.hp = h.hp.min(h.max_hp());
            }
            Outcome::Marrow(n) => self.earn(i, n),
            Outcome::Wake(n) if n < 0 => self.calm(-n),
            Outcome::Wake(n) => self.rouse(n),
            Outcome::Relic => self.relic_by_chance(i),
            Outcome::Gifts | Outcome::RareGifts => {
                let s = self.random_spirit();
                let cards = self.gift_cards(i, s, (o == Outcome::RareGifts) as u8);
                self.give(i, OfferKind::Spirit(s), cards);
            }
            Outcome::Improve => {
                let n = self.heroes[i].gifts.len() as u32;
                if n > 0 {
                    let g = self.heroes[i].gifts[self.rng.below(n) as usize].gift;
                    self.improve(i, g);
                    self.events.push(Event::Took { hero: i as u8, card: Card::Improve(g) });
                }
            }
            Outcome::LoseGift => {
                let n = self.heroes[i].gifts.len() as u32;
                if n > 0 {
                    let at = self.rng.below(n) as usize;
                    self.heroes[i].gifts.remove(at);
                    let h = &mut self.heroes[i];
                    h.hp = h.hp.min(h.max_hp());
                }
            }
            Outcome::Memory if self.setup.song => self.earn(i, MEMORY_MARROW),
            Outcome::Memory => self.remember(i),
            Outcome::Ambush => {
                if self.run.phase == Phase::Clear {
                    self.run.phase = Phase::Fight;
                    self.run.doors.clear();
                    self.run.stations.clear();
                    self.run.reward = Reward::None;
                    self.run.task = Task::default();
                    self.run.ambush = true;
                    self.run.age = 0;
                    self.plan_waves();
                    self.run.waves.truncate(2);
                }
            }
            Outcome::Might(n) => self.heroes[i].might += n,
            Outcome::Art => self.pay(i, Reward::Art),
            Outcome::Mark(n) => self.run.marks.push(n),
        }
    }

    // ---- what is offered ----

    /// A daily run or a trial, which people compare.
    fn same_for_all(&self) -> bool {
        self.setup.omen.is_some()
    }

    fn random_spirit(&mut self) -> Spirit {
        // Spirits someone already has gifts from come more often, so builds come together.
        let mut weights = [10u32; 8];
        if let Some(two) = self.run.voices {
            weights = SPIRITS.map(|s| if two.contains(&s) { 10 } else { 0 });
        }
        for h in self.heroes.iter().filter(|_| !self.same_for_all()) {
            for o in &h.gifts {
                let w = &mut weights[o.gift.info().spirit as usize];
                *w += if *w > 0 { 5 } else { 0 };
            }
        }
        let mut n = self.rng.below(weights.iter().sum());
        for (w, s) in weights.iter().zip(SPIRITS) {
            if n < *w {
                return s;
            }
            n -= w;
        }
        Spirit::Cinder
    }

    fn rarity(&mut self, i: usize) -> u8 {
        let h = &self.heroes[i];
        let mut luck = 24 + 5 * self.run.world as i32 + h.talent(crate::heroes::Talent::Rarity);
        if h.has(Relic::GoldThread) {
            luck += 25;
        }
        if self.setup.depth >= 16 {
            luck -= 12;
        }
        let roll = self.rng.below(100) as i32;
        let rarity = if roll < luck / 4 { 2 } else if roll < luck { 1 } else { 0 };
        if self.omen(Omen::ClosedDoors) { 2.min(rarity + 1) } else { rarity }
    }

    /// Gifts of one spirit that hero `i` can use.
    pub(crate) fn gift_cards(&mut self, i: usize, s: Spirit, least: u8) -> Vec<(Card, i32)> {
        let h = &self.heroes[i];
        let has = |g: Gift| h.gifts.iter().any(|o| o.gift == g);
        let of = |s: Spirit| h.gifts.iter().filter(|o| o.gift.info().spirit == s && o.gift.info().other.is_none()).count();
        // Nothing that would do nothing.
        let works = |g: Gift| g.needs().iter().all(|n| h.sources(*n));
        let mut pool: Vec<Gift> = GIFTS
            .iter()
            .copied()
            .filter(|g| !has(*g) && g.info().spirit == s)
            .filter(|g| !matches!(g.info().place, crate::gifts::Place::Bond | crate::gifts::Place::Legend) && works(*g))
            .collect();
        // Those that need others first: a legend four of its spirit, a bond two of each. One less with Two Voices.
        let less = self.omen(Omen::TwoVoices) as usize;
        let mut special: Vec<Gift> = GIFTS
            .iter()
            .copied()
            .filter(|g| !has(*g) && works(*g))
            .filter(|g| match (g.info().place, g.info().other) {
                (crate::gifts::Place::Legend, _) => g.info().spirit == s && of(s) >= 4 - less,
                (_, Some(o)) => (g.info().spirit == s || o == s) && of(g.info().spirit) >= 2 - less && of(o) >= 2 - less,
                _ => false,
            })
            .collect();
        let count = if h.has(Relic::FourthLeaf) { 4 } else { 3 } - self.omen(Omen::OwnWay) as usize;
        let places: Vec<(crate::gifts::Place, Gift)> =
            h.gifts.iter().map(|o| (o.gift.info().place, o.gift)).collect();
        let mut out = vec![];
        if !special.is_empty() && self.rng.below(100) < 65 {
            let g = special.remove(self.rng.below(special.len() as u32) as usize);
            out.push((Card::Gift(Owned { gift: g, rarity: 2, level: 0 }, None), 0));
        }
        while out.len() < count && !pool.is_empty() {
            let g = pool.remove(self.rng.below(pool.len() as u32) as usize);
            let place = g.info().place;
            let slot = !matches!(place, crate::gifts::Place::Always);
            let old = places.iter().find(|(p, _)| slot && *p == place).map(|(_, g)| *g);
            // A gift for a place that is taken comes up less often.
            if old.is_some() && self.rng.below(100) < 55 && pool.len() + out.len() >= count {
                continue;
            }
            let rarity = self.rarity(i).max(least);
            out.push((Card::Gift(Owned { gift: g, rarity, level: 0 }, old), 0));
        }
        if out.is_empty() {
            out.push((Card::Marrow(60), 0));
        }
        out
    }

    /// Attack and skill gifts from different spirits.
    fn first_gifts(&mut self, i: usize) -> Vec<(Card, i32)> {
        let own = self.omen(Omen::OwnWay);
        let two = self.run.voices.map(|v| v.to_vec());
        let mut left = two.clone().unwrap_or(SPIRITS.to_vec());
        let mut out = vec![];
        for n in 0..if own { 2 } else { 3 } {
            if left.is_empty() {
                left = two.clone().unwrap();
            }
            let s = left.remove(self.rng.below(left.len() as u32) as usize);
            let place = if n == 2 || own && n == 1 { crate::gifts::Place::Skill } else { crate::gifts::Place::Attack };
            let gift = gift_for(s, place).unwrap();
            let rarity = self.rarity(i);
            out.push((Card::Gift(Owned { gift, rarity, level: 0 }, None), 0));
        }
        out
    }

    /// Whether a relic would do something for hero `i` in this run.
    fn useful(&self, i: usize, r: Relic) -> bool {
        match r {
            Relic::SnailShell => self.heroes[i].sources(Need::Shield),
            Relic::BrassScale | Relic::OldKey => !self.omen(Omen::PackedChests),
            Relic::ButterJar => !self.omen(Omen::NoRest),
            _ => true,
        }
    }

    pub(crate) fn random_relic(&mut self, i: usize, not: &[Relic]) -> Relic {
        let left: Vec<Relic> = RELICS
            .iter()
            .copied()
            .filter(|r| !self.heroes[i].has(*r) && !not.contains(r) && self.useful(i, *r))
            .collect();
        if left.is_empty() { Relic::RiverStone } else { left[self.rng.below(left.len() as u32) as usize] }
    }

    fn relic_cards(&mut self, i: usize, count: usize) -> Vec<(Card, i32)> {
        let mut out = vec![];
        for _ in 0..count {
            let r = self.random_relic(i, &out);
            out.push(r);
        }
        out.into_iter().map(|r| (Card::Relic(r), 0)).collect()
    }
}
