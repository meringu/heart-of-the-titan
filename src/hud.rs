//! What the page is told about the run, many times a second.

use crate::game::{Game, goal_name};
use bevy::math::{Vec2, Vec3};
use serde::Serialize;
use sim::{arts::Art, events::EVENTS, goals::*, omens::Omen, feats, foes::*, gifts::*, run::{Place, *}, *};

#[derive(Serialize, Default, Clone)]
pub struct Hud {
    /// A run is on. Everything below `replaying` only means something then.
    pub playing: bool,
    /// Frames still to be played again after a reload.
    pub replaying: usize,
    pub phase: &'static str,
    /// What kind of room this is.
    pub room: &'static str,
    /// Rooms entered, counted from 1.
    pub rooms: u16,
    pub world: u8,
    /// 0 to 5: the place on the way through this world. 5 is the boss.
    pub step: u8,
    /// How awake the Titan is, 0 to 1.
    pub wake: f32,
    pub stage: u8,
    pub depth: u8,
    /// The heartbeat: 1 at a beat, falling to 0, and how many beats a minute.
    pub beat: f32,
    pub pulse: f32,
    /// Waves still to come in this room.
    pub waves: usize,
    pub me: usize,
    pub heroes: Vec<HeroHud>,
    pub ult: f32,
    /// 1 when the skill is ready.
    pub skill: f32,
    pub skill_seconds: f32,
    pub marrow: i32,
    pub rerolls: u8,
    pub gifts: Vec<GiftHud>,
    pub relics: Vec<Relic>,
    pub arts: Vec<Art>,
    pub omen: Option<Omen>,
    /// What this room asks for beside the fight.
    pub task: Option<TaskHud>,
    pub offer: Option<OfferHud>,
    pub boss: Option<BossHud>,
    pub marks: Vec<Mark>,
    /// How far the door is open that someone stands in, 0 to 1.
    pub leaving: f32,
    pub tally: Tally,
    /// Seen once each: things to tell the player.
    pub news: Vec<News>,
    /// Seen once each: name and volume.
    pub sounds: Vec<(String, f32)>,
    /// Damage numbers and the like, seen once each.
    pub numbers: Vec<Number>,
    /// At the foot of the rope, before the first room.
    pub entrance: bool,
    pub waiting: bool,
    pub lost: bool,
    pub paused: bool,
    pub leader: bool,
    pub desyncs: u32,
    pub tick: u32,
    pub at: [i32; 2],
    pub ms: f32,
    pub quality: u8,
}

#[derive(Serialize, Clone)]
pub struct HeroHud {
    pub kind: Kind,
    pub form: u8,
    /// Nobody plays this seat.
    pub empty: bool,
    pub person: bool,
    pub hp: i32,
    pub max: i32,
    pub shield: i32,
    pub down: bool,
    /// How far a friend has got with helping them up, 0 to 1.
    pub helped: f32,
    pub choosing: bool,
    pub kills: u16,
    pub falls: u16,
    pub damage: i32,
    pub taken: i32,
    pub healing: i32,
    pub best_hit: i32,
}

#[derive(Serialize, Clone)]
pub struct TaskHud {
    pub goal: Option<String>,
    /// open, reached or missed.
    pub fate: &'static str,
    /// How far it has got, 0 to 1.
    pub part: f32,
    /// The health of whoever carries the light.
    pub hp: Option<f32>,
    pub seconds: Option<u32>,
}

#[derive(Serialize, Clone)]
pub struct GiftHud {
    pub id: Gift,
    pub rarity: u8,
    pub level: u8,
    pub value: i32,
}

#[derive(Serialize, Clone)]
pub struct OfferHud {
    /// Goes back with the pick as `offer`, so a late tap can't take a card of the next offer.
    pub n: u16,
    /// omen, first, spirit, art, relics, improve, rest, shop, event, nerve, boss or song.
    pub kind: &'static str,
    pub spirit: Option<Spirit>,
    pub event: Option<u8>,
    /// Walking away closes it. Rewards wait until they are chosen instead.
    pub station: bool,
    /// Whether it can be turned down for 15 marrow.
    pub leave: bool,
    pub reroll: bool,
    pub cards: Vec<CardHud>,
}

#[derive(Serialize, Clone, Default)]
pub struct CardHud {
    /// gift, improve, relic, art, omen, heal, life, marrow, calm, nerve, choice, stop or sing.
    pub t: &'static str,
    pub gift: Option<Gift>,
    pub rarity: u8,
    pub level: u8,
    /// The gift's number with this card, and what it is now.
    pub value: i32,
    pub now: i32,
    pub replaces: Option<Gift>,
    pub relic: Option<Relic>,
    pub art: Option<Art>,
    pub omen: Option<Omen>,
    /// Percent of health, health, marrow, or points of 1000 for calm.
    pub amount: i32,
    pub choice: Option<u8>,
    pub price: i32,
    pub can: bool,
}

#[derive(Serialize, Clone)]
pub struct BossHud {
    pub foe: Foe,
    pub hp: f32,
    pub shield: f32,
    pub phase: u8,
}

/// A place in the room with a label, as parts of the screen from the top left.
#[derive(Serialize, Clone)]
pub struct Mark {
    pub x: f32,
    pub y: f32,
    /// door, fire, merchant, shrine, nerve, goal or friend.
    pub t: &'static str,
    /// For doors: fight, elite, rest, shop, event or boss.
    pub room: Option<&'static str>,
    /// For doors: gift, relic, marrow, life, improve or art.
    pub reward: Option<&'static str>,
    pub spirit: Option<Spirit>,
    pub foe: Option<Foe>,
    pub hero: Option<usize>,
    pub goal: Option<String>,
    /// A door that doesn't show what is behind it.
    pub hidden: bool,
    /// 0 to 1: someone stands in it.
    pub held: f32,
}

#[derive(Serialize, Clone, Default)]
pub struct Tally {
    /// Seconds of fighting.
    pub fought: u32,
    pub kills: u32,
    pub elites: u16,
    pub nerves: u16,
    pub flawless: u16,
    /// Memories found by anyone in this run.
    pub memories: u8,
    /// 1 stopped the heart, 2 sang.
    pub ending: u8,
    /// What brought the hero down last.
    pub felled: Option<Foe>,
    pub echoes: i32,
    pub score: i32,
    pub feats: Vec<u8>,
    /// Creatures met in this run.
    pub met: Vec<Foe>,
}

#[derive(Serialize, Clone)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum News {
    /// The Titan went up to this stage, or was calmed down to it.
    Stage { stage: u8, calmed: bool },
    World { world: u8 },
    Boss { foe: Foe },
    Clear,
    /// Someone took something. Events give relics and improvements by chance, so they are told too.
    Took { hero: u8, gift: Option<Gift>, relic: Option<Relic>, improved: bool },
    Marrow { amount: i32 },
    Memory,
    Goal { goal: Option<String>, reached: bool },
    Omen { omen: Omen },
    /// A creature took marrow.
    Stolen { amount: i32 },
    Down { hero: u8 },
    Up { hero: u8 },
    Over { won: bool },
}

#[derive(Serialize, Clone)]
pub struct Number {
    pub x: f32,
    pub y: f32,
    pub n: i32,
    /// hit, critical, hurt or heal.
    pub t: &'static str,
}

fn phase(p: Phase) -> &'static str {
    match p {
        Phase::Begin => "begin",
        Phase::Fight => "fight",
        Phase::Clear => "clear",
        Phase::Travel(_) => "travel",
        Phase::Song => "song",
        Phase::Won => "won",
        Phase::Lost => "lost",
    }
}

fn room(k: RoomKind) -> &'static str {
    match k {
        RoomKind::Fight => "fight",
        RoomKind::Elite => "elite",
        RoomKind::Rest => "rest",
        RoomKind::Shop => "shop",
        RoomKind::Event => "event",
        RoomKind::Boss => "boss",
    }
}

fn card(h: &Hero, card: Card, price: i32) -> CardHud {
    let own = |g: Gift| h.gifts.iter().find(|o| o.gift == g).copied();
    let base = CardHud { price, can: h.marrow >= price, ..Default::default() };
    match card {
        Card::Gift(o, old) => CardHud {
            t: "gift",
            gift: Some(o.gift),
            rarity: o.rarity,
            level: o.level,
            value: o.value(),
            replaces: old,
            ..base
        },
        Card::Improve(g) => {
            let o = own(g).unwrap_or(Owned { gift: g, rarity: 0, level: 0 });
            let next = Owned { level: (o.level + 1).min(9), ..o };
            CardHud { t: "improve", gift: Some(g), rarity: o.rarity, level: next.level, value: next.value(), now: o.value(), ..base }
        }
        Card::Relic(r) => CardHud { t: "relic", relic: Some(r), ..base },
        Card::Art(a) => CardHud { t: "art", art: Some(a), ..base },
        Card::Omen(o) => CardHud { t: "omen", omen: Some(o), ..base },
        Card::Heal(n) => CardHud { t: "heal", amount: n, ..base },
        Card::Life(n) => CardHud { t: "life", amount: n, ..base },
        Card::Marrow(n) => CardHud { t: "marrow", amount: n, ..base },
        Card::Calm(n) => CardHud { t: "calm", amount: n, ..base },
        Card::Nerve => CardHud { t: "nerve", amount: NERVE_MARROW, ..base },
        Card::Event(e, n) => {
            debug_assert!((n as usize) < EVENTS[e as usize].choices.len());
            CardHud { t: "choice", choice: Some(n), ..base }
        }
        Card::Stop => CardHud { t: "stop", ..base },
        Card::Sing => CardHud { t: "sing", ..base },
    }
}

fn offer(s: &Sim, me: usize) -> Option<OfferHud> {
    let h = &s.heroes[me];
    let o = s.offer(me)?;
    let station = h.offers.is_empty();
    let (mut spirit, mut event) = (None, None);
    let kind = match o.kind {
        OfferKind::Spirit(s) => {
            spirit = Some(s);
            "spirit"
        }
        OfferKind::First => "first",
        OfferKind::Relics => "relics",
        OfferKind::Improve => "improve",
        OfferKind::Rest => "rest",
        OfferKind::Shop => "shop",
        OfferKind::Event(e) => {
            event = Some(e);
            "event"
        }
        OfferKind::Nerve => "nerve",
        OfferKind::Boss => "boss",
        OfferKind::Song => "song",
        OfferKind::Art => "art",
        OfferKind::Omen => "omen",
    };
    Some(OfferHud {
        n: o.n,
        kind,
        spirit,
        event,
        station,
        leave: !station && matches!(kind, "spirit" | "relics" | "improve" | "boss" | "art"),
        reroll: !station && kind == "spirit" && h.rerolls > 0,
        cards: o.cards.iter().map(|(c, price)| card(h, *c, *price)).collect(),
    })
}

impl Game {
    fn mark(&self, at: V, high: f32, t: &'static str) -> Option<Mark> {
        let p = self.on_screen(crate::world::place(at) + Vec3::Y * high)?;
        Some(Mark { x: p.x, y: p.y, t, room: None, reward: None, spirit: None, foe: None, hero: None, goal: None, hidden: false, held: 0.0 })
    }

    /// Where a point is on the screen, from (0, 0) at the top left to (1, 1), or nothing behind the camera.
    pub fn on_screen(&self, p: Vec3) -> Option<Vec2> {
        let ahead = (self.eye.1 - self.eye.0).normalize();
        let d = p - self.eye.0;
        let deep = d.dot(ahead);
        if deep < 0.5 {
            return None;
        }
        let k = (crate::game::FOV / 2.0).tan() * deep;
        Some(Vec2::new(0.5 + d.dot(self.sparks.right) / (k * self.aspect) / 2.0, 0.5 - d.dot(self.sparks.up) / k / 2.0))
    }

    pub fn hud(&mut self) -> Hud {
        let base = Hud {
            sounds: std::mem::take(&mut self.sounds),
            news: std::mem::take(&mut self.news),
            numbers: std::mem::take(&mut self.numbers),
            ms: self.ms,
            quality: self.quality,
            beat: self.mood.beat.x,
            pulse: self.pulse,
            ..Default::default()
        };
        let Some(session) = &self.session else { return base };
        let s = session.sim();
        let me = session.me as usize;
        let h = &s.heroes[me];
        let r = &s.run;
        let mut marks = vec![];
        for (n, d) in r.doors.iter().enumerate() {
            let Some(mut m) = self.mark(d.at, 2.9, "door") else { continue };
            if d.hidden {
                m.hidden = true;
                m.held = if r.leaving.0 == n as u8 { (r.leaving.1 as f32 / 16.0).min(1.0) } else { 0.0 };
                marks.push(m);
                continue;
            }
            m.goal = goal_name(d.goal);
            m.room = Some(room(d.kind));
            m.reward = match d.reward {
                Reward::None => None,
                Reward::Gift(s) => {
                    m.spirit = Some(s);
                    Some("gift")
                }
                Reward::Relic => Some("relic"),
                Reward::Marrow => Some("marrow"),
                Reward::Life => Some("life"),
                Reward::Improve => Some("improve"),
                Reward::Art => Some("art"),
            };
            if d.kind == RoomKind::Boss {
                let w = r.world.min(3) as usize;
                m.foe = Some(if w == 3 && r.step < 3 { Foe::Warden } else { BOSSES[w][r.bosses[w] as usize] });
            }
            if r.leaving.0 == n as u8 {
                m.held = (r.leaving.1 as f32 / 16.0).min(1.0);
            }
            marks.push(m);
        }
        for t in &r.stations {
            if t.offers[me].is_none() {
                continue;
            }
            let (name, high) = match t.place {
                Place::Fire => ("fire", 1.7),
                Place::Merchant => ("merchant", 2.6),
                Place::Shrine(_) => ("shrine", 2.8),
                Place::Nerve => ("nerve", 1.9),
                Place::Omen => ("omen", 2.2),
                Place::Gift => ("gift", 2.2),
            };
            marks.extend(self.mark(t.at, high, name));
        }
        let task = &r.task;
        if task.goal != Goal::None && task.fate == Fate::Open && r.phase == Phase::Fight {
            let mut places = vec![];
            match task.goal {
                Goal::Hold => places.push((task.at, 0.4)),
                Goal::Light => places.push((task.at, 2.3)),
                Goal::Nests => places.extend(s.foes.iter().filter(|f| f.kind == Foe::Nest).map(|f| (f.pos, 1.6))),
                Goal::Hunt => places.extend(s.foes.iter().filter(|f| Some(f.id) == task.foe).map(|f| (f.pos, 1.8))),
                Goal::Quiet | Goal::None => {}
            }
            for (at, high) in places {
                if let Some(mut m) = self.mark(at, high, "goal") {
                    m.goal = goal_name(task.goal);
                    marks.push(m);
                }
            }
        }
        for (i, o) in s.heroes.iter().enumerate() {
            if i != me && !o.empty && let Some(mut m) = self.mark(o.pos, 1.0, "friend") {
                m.hero = Some(i);
                marks.push(m);
            }
        }
        let boss = s.foes.iter().filter(|f| f.kind.boss()).max_by_key(|f| f.max).map(|_| {
            // The Choir may be several.
            let all = || s.foes.iter().filter(|f| f.kind.boss());
            let max: i32 = all().map(|f| f.max).sum::<i32>().max(1);
            BossHud {
                foe: s.foes.iter().find(|f| f.kind.boss()).unwrap().kind,
                hp: all().map(|f| f.hp).sum::<i32>() as f32 / max as f32,
                shield: all().map(|f| f.shield).sum::<i32>() as f32 / max as f32,
                phase: all().map(|f| f.boss.phase).max().unwrap_or(0),
            }
        });
        Hud {
            playing: true,
            replaying: if session.behind() > 40 { session.behind() } else { 0 },
            phase: phase(r.phase),
            room: room(r.kind),
            rooms: r.rooms,
            world: r.world,
            step: r.step,
            wake: r.wake as f32 / WAKE_FULL as f32,
            stage: r.stage,
            depth: s.setup.depth,
            waves: r.waves.len(),
            me,
            heroes: s
                .heroes
                .iter()
                .enumerate()
                .map(|(i, o)| HeroHud {
                    kind: o.kind,
                    form: o.form,
                    empty: o.empty,
                    person: session.is_person(i as u8),
                    hp: o.hp,
                    max: o.max_hp(),
                    shield: o.shield,
                    down: o.down,
                    helped: o.helped as f32 / HELP_TICKS as f32,
                    choosing: !o.offers.is_empty() || r.entrance && r.stations.iter().any(|p| p.offers[i].is_some()),
                    kills: o.kills,
                    falls: o.falls,
                    damage: o.damage_done,
                    taken: o.damage_taken,
                    healing: o.healing_done,
                    best_hit: o.best_hit,
                })
                .collect(),
            ult: h.ult as f32 / ULT_FULL as f32,
            skill: 1.0 - h.skill_cd as f32 / h.skill_every().max(1) as f32,
            skill_seconds: h.skill_cd as f32 / TICKS_PER_SECOND as f32,
            marrow: h.marrow,
            rerolls: h.rerolls,
            gifts: h
                .gifts
                .iter()
                .map(|o| GiftHud { id: o.gift, rarity: o.rarity, level: o.level, value: o.value() })
                .collect(),
            relics: h.relics.clone(),
            arts: h.arts.clone(),
            omen: r.omen,
            task: (task.goal != Goal::None).then(|| TaskHud {
                goal: goal_name(task.goal),
                fate: match task.fate {
                    Fate::Open => "open",
                    Fate::Reached => "reached",
                    Fate::Missed => "missed",
                },
                part: (task.progress as f32 / task.full.max(1) as f32).clamp(0.0, 1.0),
                hp: (task.goal == Goal::Light).then(|| task.hp as f32 / task.max.max(1) as f32),
                seconds: (task.goal == Goal::Hunt).then(|| task.left.div_ceil(TICKS_PER_SECOND)),
            }),
            offer: offer(s, me),
            boss,
            marks,
            leaving: (r.leaving.1 as f32 / 16.0).min(1.0),
            tally: Tally {
                fought: r.fought / TICKS_PER_SECOND,
                kills: r.kills,
                elites: r.elites,
                nerves: r.nerves,
                flawless: r.flawless,
                memories: r.memories,
                ending: r.ending,
                felled: h.hurt_by,
                echoes: feats::echoes(s),
                score: feats::score(s),
                feats: feats::feats(s, me),
                met: self.met.iter().copied().collect(),
            },
            entrance: r.entrance,
            waiting: session.waiting(),
            lost: session.lost(),
            paused: session.paused,
            leader: session.is_leader(),
            desyncs: session.desyncs,
            tick: s.tick,
            at: [h.pos.x, h.pos.y],
            ..base
        }
    }
}
