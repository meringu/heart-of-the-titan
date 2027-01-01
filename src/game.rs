//! Turns the state of a run into pictures and sounds.

use crate::{
    Mood, beasts,
    beasts::{BeastPose, Beasts},
    catalog::SPIRIT_COLORS,
    creatures::{Models, Pose},
    hud::{News, Number},
    library::{self, Grain, Ills, Stage},
    props::{Orb, Props},
    shapes::{Paint, *},
    sparks::*,
    story::{Story, Tale},
    world::{self, place},
};
use bevy::{math::Affine3A, prelude::*};
use serde::Deserialize;
use sim::{Creature, Event, foes::*, gifts::Relic, goals::*, hazards::*, net::Session, rooms, run::*, *};
use std::{
    collections::{BTreeMap, BTreeSet},
    f32::consts::{PI, TAU},
};

const DANGER: Paint = rgb(0xff4a30);
const GOLD: Paint = rgb(0xffc060);
/// The edge of everything heroes put on the ground: thin and pale, and never filled like a warning.
const OURS: Paint = rgb(0xc4ecff);
const BONE: Paint = rgb(0xf4e6d0);
const INK: Paint = rgb(0x160d1c);
/// Rings under each seat's hero.
const SEAT: [Paint; SEATS] = [rgb(0xffc65a), rgb(0x62c8ff), rgb(0xb88cff)];

pub const FOV: f32 = 0.66;

/// What the page asks for.
#[derive(Deserialize)]
#[serde(tag = "t", rename_all = "lowercase")]
pub enum Order {
    Menu {
        hero: Kind,
        #[serde(default)]
        form: u8,
        #[serde(default)]
        skin: u8,
    },
    /// Start a run, or with `back` come back to one after reloading the page.
    Play {
        setup: Setup,
        me: u8,
        people: [bool; SEATS],
        leader: u8,
        #[serde(default)]
        back: bool,
    },
    /// `mx`, `my`, `ax` and `ay` are as seen on the screen: right and up, from -1 to 1.
    Input {
        mx: f32,
        my: f32,
        act: u8,
        ax: f32,
        ay: f32,
        pick: u8,
        /// The number of the offer that `pick` means.
        #[serde(default)]
        offer: u16,
    },
    Hide,
    Show,
    Left {
        slot: u8,
    },
    Joined {
        slot: u8,
    },
    Look {
        quality: u8,
        ratio: f32,
        #[serde(default)]
        calm: bool,
        #[serde(default)]
        side: bool,
    },
    Pause {
        on: bool,
    },
    /// Shows one shot of a scene until the next order that begins something else, or goes back to the run.
    Tale {
        tale: String,
        shot: usize,
    },
    Told,
}

/// How someone's picture moves on from frame to frame.
#[derive(Clone, Copy)]
struct Act {
    steps: f32,
    turn: f32,
    swing: f32,
    cast: f32,
    strike: f32,
    flash: f32,
    heal: f32,
    /// Health shown by the pale bar that follows the real one.
    trail: f32,
    speed: f32,
    grow: f32,
    /// A clam's lid, or a pilferer's pouch, 0 to 1.
    lid: f32,
    at: Vec3,
    kind: Option<Foe>,
    ills: Ills,
}

impl Default for Act {
    fn default() -> Self {
        Act {
            steps: 0.0,
            turn: 0.0,
            swing: 0.0,
            cast: 0.0,
            strike: 0.0,
            flash: 0.0,
            heal: 0.0,
            trail: 1.0,
            speed: 0.0,
            grow: 1.0,
            lid: 0.0,
            at: Vec3::ZERO,
            kind: None,
            ills: Ills::default(),
        }
    }
}

struct Wave {
    at: Vec3,
    age: f32,
    life: f32,
    radius: f32,
    paint: Paint,
}

struct Zap {
    from: Vec3,
    to: Vec3,
    age: f32,
}

/// Someone who has just fallen, and falls to pieces.
struct Gone {
    kind: Foe,
    at: Vec3,
    turn: f32,
    size: f32,
    age: f32,
    /// The moment in which its pose stays.
    time: f32,
    ills: Ills,
}

impl Gone {
    fn life(&self) -> f32 {
        if self.kind.boss() { 2.2 } else { 0.75 }
    }
}

/// What a blow or a fire leaves on the ground.
struct Mark {
    at: Vec3,
    size: f32,
    odd: f32,
    paint: Paint,
    /// How it glows at first. Without an alpha it doesn't.
    hot: Paint,
    age: f32,
}
const MARK_LIFE: f32 = 9.0;

/// A wave that bends the picture.
struct Ripple {
    at: Vec3,
    age: f32,
    life: f32,
    /// How strongly, and how far in units of the ground.
    k: f32,
    far: f32,
}

/// Where something fast has been, the newest place first.
struct Trail {
    points: Vec<Vec3>,
    width: f32,
    paint: Paint,
    seen: bool,
}

pub struct Game {
    pub session: Option<Session>,
    /// What this phone saved of the run it is about to come back to.
    pub saved: Vec<u8>,
    menu_hero: (Kind, u8, u8),
    /// The scene that is on, its shot, and when the shot began.
    tale: Option<(Tale, usize, f32)>,
    story: Option<Box<Story>>,
    menu_turn: f32,
    menu_cast: f32,
    acts: [Act; SEATS],
    foes: BTreeMap<u16, Act>,
    helpers: BTreeMap<u16, Act>,
    gone: Vec<Gone>,
    waves: Vec<Wave>,
    zaps: Vec<Zap>,
    marks: Vec<Mark>,
    ripples: Vec<Ripple>,
    /// By what it is, and its number.
    trails: BTreeMap<(u8, u32), Trail>,
    slashes: Vec<(usize, f32)>,
    bell: f32,
    pub sounds: Vec<(String, f32)>,
    pub news: Vec<News>,
    pub numbers: Vec<Number>,
    pub met: BTreeSet<Foe>,
    time: f32,
    focus: Vec3,
    shake: f32,
    /// How freshly the climber with the light was hit.
    bearer_hurt: f32,
    /// No camera shake, for people who asked their device for less motion.
    calm: bool,
    /// A panel covers the right side of a wide screen. `beside` follows it from 0 to 1.
    side: bool,
    beside: f32,
    snap: bool,
    /// Which room the ground was made for.
    built: Option<(u64, u16)>,
    /// The ground and what stands on it, when they are new.
    pub place: Option<(Clay, Clay)>,
    pub mood: Mood,
    want: Mood,
    since_beat: f32,
    pub pulse: f32,
    doors_open: f32,
    models: Models,
    beasts: Beasts,
    props: Props,
    /// All of their models are in the library.
    prepared: bool,
    /// Another run begins, or the last one is over.
    calm_moment: bool,
    pub stage: Stage,
    pub sparks: Sparks,
    dice: Dice,
    pub lamps: [(Vec3, f32, Paint); 12],
    lit: usize,
    pub quality: u8,
    pub ratio: f32,
    pub ms: f32,
    pub aspect: f32,
    /// Camera position and what it looks at.
    pub eye: (Vec3, Vec3),
}

impl Default for Game {
    fn default() -> Self {
        Game {
            session: None,
            saved: vec![],
            menu_hero: (Kind::Ember, 0, 0),
            tale: None,
            story: None,
            menu_turn: 0.0,
            menu_cast: 0.0,
            acts: [Act::default(); SEATS],
            foes: BTreeMap::new(),
            helpers: BTreeMap::new(),
            gone: vec![],
            waves: vec![],
            zaps: vec![],
            marks: vec![],
            ripples: vec![],
            trails: BTreeMap::new(),
            slashes: vec![],
            bell: 0.0,
            sounds: vec![],
            news: vec![],
            numbers: vec![],
            met: BTreeSet::new(),
            time: 0.0,
            focus: Vec3::ZERO,
            shake: 0.0,
            bearer_hurt: 0.0,
            calm: false,
            side: false,
            beside: 0.0,
            snap: true,
            built: None,
            place: None,
            mood: world::mood(0, 0.0),
            want: world::mood(0, 0.0),
            since_beat: 0.0,
            pulse: 44.0,
            doors_open: 0.0,
            models: Models::default(),
            beasts: Beasts::default(),
            props: Props::default(),
            prepared: false,
            calm_moment: false,
            stage: Stage::default(),
            sparks: Sparks::default(),
            dice: Dice(31337),
            lamps: [(Vec3::ZERO, 0.0, [0.0; 4]); 12],
            lit: 0,
            quality: 2,
            ratio: 1.0,
            ms: 0.0,
            aspect: 0.5,
            eye: (vec3(0.0, 3.0, 24.0), Vec3::ZERO),
        }
    }
}

pub fn kind_hex(kind: Kind) -> u32 {
    match kind {
        Kind::Ember => 0xff9440,
        Kind::Cairn => 0x5ce6d8,
        Kind::Fern => 0xa6f070,
        Kind::Gale => 0x90dcff,
        Kind::Rill => 0x5aa8ff,
        Kind::Knell => 0xf2c14e,
        Kind::Wisp => 0xe8d8ff,
        Kind::Thorn => 0xff8fb0,
    }
}

fn kind_glow(kind: Kind) -> Paint {
    rgb(kind_hex(kind))
}

fn kind_name(kind: Kind) -> &'static str {
    ["ember", "cairn", "fern", "gale", "rill", "knell", "wisp", "thorn"][kind as usize]
}

/// A goal as the page knows it.
pub fn goal_name(g: Goal) -> Option<String> {
    (g != Goal::None).then(|| format!("{g:?}"))
}

fn trait_glow(t: Trait) -> Paint {
    rgb(match t {
        Trait::Swift => 0x8ff0ff,
        Trait::Armoured => 0xd8d8e8,
        Trait::Burning => 0xff8030,
        Trait::Splitting => 0xffa0d0,
        Trait::Thirsty => 0xff3050,
        Trait::Thorny => 0xb0e060,
        Trait::Volatile => 0xffd040,
        Trait::Mending => 0x70ff90,
        Trait::Leading => 0xffb050,
        Trait::Stormy => 0xc0a0ff,
    })
}

fn follow(now: f32, want: f32, rate: f32, dt: f32) -> f32 {
    now + (want - now) * (1.0 - (-rate * dt).exp())
}

fn follow_turn(now: f32, want: f32, rate: f32, dt: f32) -> f32 {
    let mut d = (want - now) % TAU;
    if d > PI {
        d -= TAU;
    }
    if d < -PI {
        d += TAU;
    }
    now + d * (1.0 - (-rate * dt).exp())
}

/// The turn that makes a model look along a direction of the rules' axes.
fn turn_to(face: V) -> f32 {
    (face.x as f32).atan2(-face.y as f32)
}

fn stand(at: Vec3, turn: f32, size: f32) -> Affine3A {
    Affine3A::from_scale_rotation_translation(Vec3::splat(size), Quat::from_rotation_y(turn), at)
}

fn between(a: V, b: V, t: f32) -> Vec3 {
    let (a, b) = (place(a), place(b));
    // Someone who was just put somewhere else shouldn't fly there.
    if a.distance_squared(b) > 9.0 { b } else { a.lerp(b, t) }
}

fn flat(a: V) -> Vec3 {
    vec3(a.x as f32, 0.0, -a.y as f32).normalize_or(Vec3::NEG_Z)
}

fn len(v: i32) -> f32 {
    v as f32 / 1000.0
}

impl Game {
    pub fn order(&mut self, order: Order, now: u64) {
        match order {
            Order::Tale { tale, shot } => {
                let tale = match tale.as_str() {
                    "stopped" => Tale::Stopped,
                    "sang" => Tale::Sang,
                    "memory" => Tale::Memory,
                    _ => Tale::Opening,
                };
                if self.tale.is_none_or(|(old, at, _)| (old, at) != (tale, shot)) {
                    self.tale = Some((tale, shot, self.time));
                    self.sparks = Sparks::default();
                }
            }
            Order::Told => {
                self.end_tale();
                self.snap = true;
            }
            Order::Menu { hero, form, skin } => {
                self.end_tale();
                if self.menu_hero != (hero, form, skin) || self.session.is_some() {
                    self.menu_cast = 1.0;
                    self.menu_turn = 2.2;
                }
                self.menu_hero = (hero, form, skin);
                if self.session.take().is_some() {
                    self.reset();
                }
            }
            Order::Play { setup, me, people, leader, back } => {
                self.end_tale();
                self.reset();
                self.session = Some(if back {
                    Session::back(setup, me, people, &std::mem::take(&mut self.saved), now)
                } else {
                    Session::new(setup, me, people, leader, now)
                });
            }
            Order::Input { mx, my, act, ax, ay, pick, offer } => {
                let Some(s) = &mut self.session else { return };
                let part = |v: f32| (v.clamp(-1.0, 1.0) * 100.0).round() as i8;
                s.input(Input { mv: (part(mx), part(my)), act, aim: (part(ax), part(ay)), pick, offer });
            }
            Order::Look { quality, ratio, calm, side } => {
                (self.calm, self.side) = (calm, side);
                self.quality = quality.min(3);
                self.ratio = ratio;
            }
            other => {
                let Some(s) = &mut self.session else { return };
                match other {
                    Order::Hide => s.hide(now),
                    Order::Show => s.show(now),
                    Order::Left { slot } => s.peer_left(slot, now),
                    Order::Joined { slot } => s.peer_joined(slot, now),
                    Order::Pause { on } => s.paused = on,
                    _ => {}
                }
            }
        }
    }

    pub fn load(&mut self, bytes: &[u8], me: u8, now: u64) -> bool {
        let session = Session::load(bytes, me, now);
        let good = session.is_some();
        if good {
            self.reset();
            self.session = session;
        }
        good
    }

    fn end_tale(&mut self) {
        if self.tale.take().is_some() {
            self.sparks = Sparks::default();
            self.built = None;
        }
    }

    /// One moment of a scene. A run that is over goes on in the background, so friends still hear from this phone.
    fn tell(&mut self, (tale, shot, since): (Tale, usize, f32), now: u64, dt: f32) {
        if self.built != Some((u64::MAX, 0)) {
            self.built = Some((u64::MAX, 0));
            self.place = Some(default());
        }
        if let Some(session) = &mut self.session {
            session.update(now);
            session.take_events();
        }
        // Whoever finished the run is in its last scene.
        let run = self.session.as_ref().and_then(|s| s.sim().setup.picks[s.me as usize]);
        let hero = run.map_or(self.menu_hero, |p| (p.kind, p.form, p.skin));
        self.time += dt;
        self.sparks.step(dt, self.quality);
        // The sparks face where the camera was a frame ago, or on the first frame where it is about to be.
        let story = self.story.get_or_insert_with(|| Box::new(Story::new()));
        let t = self.time - since;
        for first in [true, false] {
            if first && t > dt {
                continue;
            }
            self.stage.clear();
            self.stage.grain = Grain::Stone;
            let view = story.draw(&mut self.stage, &mut self.sparks, &mut self.dice, &self.models, &self.props, hero, tale, shot, t, self.aspect);
            let shake = if self.calm { 0.0 } else { view.shake * 0.1 };
            let jolt = vec3((self.time * 61.0).sin(), (self.time * 53.0).cos(), 0.0) * shake;
            self.mood = view.mood;
            self.want = view.mood;
            for (n, lamp) in view.lamps.iter().take(self.lamps.len()).enumerate() {
                self.lamps[n] = *lamp;
            }
            let (eye, at) = (view.eye + jolt, view.at);
            let ahead = (at - eye).normalize();
            self.eye = (eye, at);
            self.sparks.eye = eye;
            self.sparks.right = ahead.cross(Vec3::Y).normalize();
            self.sparks.up = self.sparks.right.cross(ahead);
            if first {
                self.sparks.forget();
            }
        }
        self.snap = true;
    }

    fn reset(&mut self) {
        self.acts = [Act::default(); SEATS];
        self.foes.clear();
        self.helpers.clear();
        self.gone.clear();
        self.waves.clear();
        self.zaps.clear();
        self.leave_room();
        self.slashes.clear();
        self.sounds.clear();
        self.news.clear();
        self.numbers.clear();
        self.met.clear();
        self.snap = true;
        self.shake = 0.0;
        self.built = None;
        self.calm_moment = true;
    }

    /// How far the colours part at the edges of the picture, more when the ground shakes.
    pub fn parting(&self) -> f32 {
        if self.calm { 0.0 } else { 0.0010 + 0.008 * self.shake }
    }

    fn leave_room(&mut self) {
        self.marks.clear();
        self.ripples.clear();
        self.trails.clear();
    }

    fn stain(&mut self, at: Vec3, size: f32, paint: Paint, hot: Paint) {
        if self.marks.len() >= [0, 8, 16, 30][self.quality.min(3) as usize] {
            if self.marks.is_empty() {
                return;
            }
            self.marks.remove(0);
        }
        let odd = self.dice.unit();
        self.marks.push(Mark { at: at.with_y(0.115), size, odd, paint, hot, age: 0.0 });
    }

    fn ripple(&mut self, at: Vec3, life: f32, far: f32, k: f32) {
        if self.ripples.len() == 4 {
            self.ripples.remove(0);
        }
        self.ripples.push(Ripple { at, age: 0.0, life, k, far });
    }

    /// The waves that bend the picture now: their middle on the screen, how far they have come, and their strength.
    pub fn bends(&self) -> [Vec4; 4] {
        let mut out = [Vec4::ZERO; 4];
        if self.calm {
            return out;
        }
        for (o, r) in out.iter_mut().zip(&self.ripples) {
            let t = r.age / r.life;
            let (Some(p), Some(q)) = (self.on_screen(r.at), self.on_screen(r.at + self.sparks.up)) else { continue };
            let far = r.far * (1.0 - (1.0 - t).powi(2)) * (p.y - q.y).abs();
            *o = vec4(p.x, p.y, far, 0.016 * r.k * (1.0 - t) * (1.0 - t));
        }
        out
    }

    /// Remembers that something fast is here now, and draws where it has been.
    fn trail(&mut self, key: (u8, u32), at: Vec3, width: f32, paint: Paint) {
        if self.quality == 0 {
            return;
        }
        let t = self.trails.entry(key).or_insert(Trail { points: vec![], width, paint, seen: true });
        (t.seen, t.width, t.paint) = (true, width, paint);
        if t.points.first().is_none_or(|p| p.distance(at) > 0.10) {
            t.points.insert(0, at);
            t.points.truncate(14);
        } else {
            t.points[0] = at;
        }
    }

    fn draw_trails(&mut self) {
        self.trails.retain(|_, t| {
            if !t.seen {
                t.points.truncate(t.points.len().saturating_sub(2));
            }
            t.seen = false;
            t.points.len() > 1
        });
        for t in self.trails.values() {
            self.sparks.ribbon(&t.points, t.width, t.paint);
        }
    }

    fn sound(&mut self, name: impl Into<String>, at: Vec3, volume: f32) {
        let far = ((self.focus.distance(at) - 7.0) / 14.0).clamp(0.0, 1.0);
        let v = volume * (1.0 - far);
        if v > 0.03 && self.sounds.len() < 40 {
            self.sounds.push((name.into(), v));
        }
    }

    fn wave(&mut self, at: Vec3, life: f32, radius: f32, paint: Paint) {
        self.waves.push(Wave { at: at.with_y(0.16), age: 0.0, life, radius, paint });
    }

    fn lamp(&mut self, at: Vec3, radius: f32, paint: Paint) {
        // The last lamps are shared by everything short-lived.
        let n = if self.lit < 12 { self.lit } else { 6 + self.lit % 6 };
        self.lamps[n] = (at, radius, paint);
        self.lit += 1;
    }

    /// Brings in a few models with every frame, so that nothing has to wait when they first appear.
    fn prepare(&mut self) {
        if self.prepared {
            return;
        }
        let mut left = 9_000;
        for clay in self.models.all().chain(self.beasts.all()).chain(self.props.all()) {
            left -= library::prepare(clay) as i32;
            if left <= 0 {
                return;
            }
        }
        self.prepared = true;
    }

    /// `aspect` is width divided by height.
    pub fn frame(&mut self, now: u64, dt: f32, aspect: f32) {
        self.stage.clear();
        if library::tidy(std::mem::take(&mut self.calm_moment)) {
            self.prepared = false;
        }
        self.prepare();
        self.aspect = aspect;
        self.lamps = [(Vec3::ZERO, 0.0, [0.0; 4]); 12];
        self.lit = 0;
        if let Some(tale) = self.tale {
            return self.tell(tale, now, dt);
        }
        let Some(mut session) = self.session.take() else {
            self.time += dt;
            self.sparks.step(dt, self.quality);
            self.menu(dt, aspect);
            self.air(0, dt);
                return;
        };
        let jumps = session.jumps;
        session.update(now);
        self.snap |= session.jumps != jumps;
        let events = session.take_events();
        // Paused, the picture stands still too.
        let dt = if session.paused { 0.0 } else { dt };
        self.time += dt;
        self.sparks.step(dt, self.quality);
        self.shake = (self.shake - dt * 2.2).max(0.0);
        self.bell = (self.bell - dt * 1.4).max(0.0);
        for w in &mut self.waves {
            w.age += dt;
        }
        self.waves.retain(|w| w.age < w.life);
        for z in &mut self.zaps {
            z.age += dt;
        }
        self.zaps.retain(|z| z.age < 0.22);
        for g in &mut self.gone {
            g.age += dt;
        }
        self.gone.retain(|g| g.age < g.life());
        for m in &mut self.marks {
            m.age += dt;
        }
        self.marks.retain(|m| m.age < MARK_LIFE);
        for r in &mut self.ripples {
            r.age += dt;
        }
        self.ripples.retain(|r| r.age < r.life);
        if session.behind() < 100 {
            self.ground(session.sim());
        }
        self.camera(&session, dt, aspect);
        self.heart(session.sim(), dt);
        for e in events {
            self.event(e, &session);
        }
        self.scene(&session, dt);
        self.air(session.sim().run.world as usize, dt);
        let mut near: Vec<(Vec3, f32)> = session.sim().heroes.iter().zip(&self.acts).filter(|(h, _)| !h.empty).map(|(_, a)| (a.at, 1.1)).collect();
        near.extend(self.foes.values().filter(|a| a.kind.is_some()).map(|a| (a.at, 1.0)));
        near.sort_by(|a, b| a.0.distance_squared(self.focus).total_cmp(&b.0.distance_squared(self.focus)));
        for (to, (at, r)) in self.mood.push.iter_mut().zip(near) {
            *to = at.extend(r);
        }
        self.session = Some(session);
        self.snap = false;
    }

    /// Makes the ground when the room is another one.
    fn ground(&mut self, s: &Sim) {
        let key = (s.setup.seed, s.run.rooms);
        if self.built == Some(key) {
            return;
        }
        self.built = Some(key);
        let world = s.run.world.min(3) as usize;
        let doors: Vec<Vec3> = s.room.doors.iter().map(|d| place(*d)).collect();
        self.place = Some(world::build(&s.room, world, s.setup.seed as u32 ^ (s.run.rooms as u32 * 977), &doors));
        self.foes.clear();
        self.gone.clear();
        self.waves.clear();
        self.leave_room();
        self.snap = true;
        self.doors_open = 0.0;
    }

    /// The Titan's heartbeat: faster as it wakes.
    fn heart(&mut self, s: &Sim, dt: f32) {
        let wake = s.run.wake as f32 / WAKE_FULL as f32;
        let boss = s.run.kind == RoomKind::Boss && s.fighting();
        self.want = world::mood(s.run.world.min(3) as usize, if s.run.stage >= 3 { wake } else { wake * 0.5 });
        self.pulse = follow(self.pulse, 42.0 + 74.0 * wake + if boss { 18.0 } else { 0.0 }, 1.0, dt);
        self.beat(dt, 0.35 + 0.5 * wake, wake);
    }

    fn beat(&mut self, dt: f32, volume: f32, wake: f32) {
        self.since_beat += dt;
        if self.since_beat > 60.0 / self.pulse {
            self.since_beat = 0.0;
            self.sounds.push(("beat".into(), volume));
        }
        let t = self.since_beat;
        let thump = |at: f32, k: f32| if t < at { 0.0 } else { (-(t - at) * 7.0).exp() * k };
        let beat = thump(0.0, 1.0).max(thump(0.24, 0.65));
        let k = if self.snap { 1.0 } else { 1.0 - (-1.5 * dt).exp() };
        let m = |a: Vec4, b: Vec4| a + (b - a) * k;
        let (now, want) = (self.mood, self.want);
        self.mood = Mood {
            sun: m(now.sun, want.sun),
            sky: m(now.sky, want.sky),
            low: m(now.low, want.low),
            haze: m(now.haze, want.haze),
            vein: m(now.vein, want.vein),
            grade: m(now.grade, want.grade),
            beat: vec4(beat, wake, t, 0.0),
            focus: self.focus.extend(1.0),
            ..want
        };
        // A surface can't be half of one and half of another.
        self.mood.low.w = want.low.w;
    }

    fn look(&mut self, eye: Vec3, at: Vec3) {
        self.eye = (eye, at);
        let ahead = (at - eye).normalize();
        self.sparks.eye = eye;
        self.sparks.right = ahead.cross(Vec3::Y).normalize();
        self.sparks.up = self.sparks.right.cross(ahead);
    }

    /// The hero waits in a chamber just inside the shell.
    fn menu(&mut self, dt: f32, aspect: f32) {
        if self.built != Some((0, 0)) {
            self.built = Some((0, 0));
            let room = rooms::nook(&mut math::Rng::new(5));
            self.place = Some(world::build(&room, 0, 12, &[]));
            self.snap = true;
            self.want = world::mood(0, 0.0);
            self.pulse = 42.0;
        }
        self.menu_turn = follow(self.menu_turn, 0.0, 3.0, dt);
        self.menu_cast = (self.menu_cast - dt * 1.1).max(0.0);
        let t = self.time;
        let hero_at = place(math::v(0, 1_500));
        // Tall screens have the hero above the buttons, wide ones have it to the left.
        let tall = aspect < 1.0;
        let back = if tall { 9.4 } else { 6.8 };
        let drift = (t * 0.25).sin() * 0.3;
        let (dx, dy) = if tall { (0.0, -1.15) } else { (1.7, 0.15) };
        self.look(hero_at + vec3(dx + drift, 3.6, back), hero_at + vec3(dx + drift * 0.3, dy + 0.75, 0.0));
        self.focus = hero_at;
        self.beat(dt, 0.25, 0.0);
        self.snap = false;
        let (kind, form, skin) = self.menu_hero;
        let pose = Pose { time: t, cast: ease(self.menu_cast), ..default() };
        let root = stand(hero_at, self.menu_turn + 0.18 + (t * 0.5).sin() * 0.08, 1.2);
        self.models.hero_in(&mut self.stage, kind, form, skin, root, pose, [0.0; 4]);
        let tint = kind_glow(kind);
        self.sparks.lying(hero_at.with_y(0.14), 1.15, Vec3::NEG_Z, Shape::Dashes(0.05), light(tint, 0.9));
        self.sparks.facing(hero_at + vec3(0.0, 1.0, -0.8), 2.0, Shape::Glow, light(tint, 0.14));
        self.lamp(hero_at + vec3(0.6, 1.3, 1.0), 4.5, light(tint, 1.0));
    }

    fn camera(&mut self, session: &Session, dt: f32, aspect: f32) {
        let s = session.sim();
        let (before, t) = session.before();
        let me = session.me as usize;
        // Watching a friend while lying on the ground.
        let who = if s.heroes[me].down { s.heroes.iter().position(|h| h.alive()).unwrap_or(me) } else { me };
        let mut want = between(before.heroes[who].pos, s.heroes[who].pos, t).with_y(0.0);
        // Leaning towards the fight shows more of it, and a boss needs the most room.
        let boss = s.run.kind == sim::run::RoomKind::Boss;
        let near: Vec<Vec3> = s.foes.iter().map(|f| place(f.pos)).filter(|p| p.distance(want) < 9.0).collect();
        if !near.is_empty() {
            let mid = near.iter().sum::<Vec3>() / near.len() as f32;
            want += (mid - want).with_y(0.0) * if boss { 0.42 } else { 0.22 };
        }
        want.z += 0.9;
        // Not further down than the room goes.
        let low = s.room.chambers.iter().map(|c| len(c.r - c.at.y)).fold(f32::MIN, f32::max);
        want.z = want.z.min(low - 5.0);
        if self.snap {
            self.focus = want;
        }
        self.focus += (want - self.focus) * (1.0 - (-6.0 * dt).exp());
        // 12.5 units across on a phone, and 15.5 units of height on a wide screen.
        let (wide, high) = if boss { (13.5, 18.5) } else { (12.5, 15.5) };
        let zoom = (wide / aspect).max(high) / (2.0 * (FOV / 2.0).tan());
        let pitch = 1.0f32;
        let mut eye = self.focus + vec3(0.0, pitch.sin(), pitch.cos()) * zoom;
        if self.shake > 0.0 && !self.calm {
            let k = self.shake * self.shake * 0.4;
            eye += vec3((self.time * 61.0).sin(), (self.time * 53.0).cos(), 0.0) * k;
        }
        self.beside = follow(self.beside, if self.side && aspect > 1.0 { 1.0 } else { 0.0 }, 8.0, dt);
        let aside = Vec3::X * high * aspect * 0.2 * self.beside;
        let to = self.focus + aside;
        self.look(eye + aside, to);
    }

    fn number(&mut self, at: Vec3, n: i32, t: &'static str) {
        if self.numbers.len() < 24
            && let Some(p) = self.on_screen(at)
        {
            self.numbers.push(Number { x: p.x, y: p.y, n, t });
        }
    }

    fn event(&mut self, e: Event, session: &Session) {
        let (s, me) = (session.sim(), session.me);
        let at_hero = |h: u8| place(s.heroes[h as usize].pos);
        let glow_of = |h: u8| kind_glow(s.heroes[h as usize].kind);
        let name_of = |h: u8| kind_name(s.heroes[h as usize].kind);
        match e {
            Event::Swing { hero } => {
                self.acts[hero as usize].swing = 0.001;
                let h = &s.heroes[hero as usize];
                if h.stats().bolt_speed == 0 && h.kind != Kind::Knell {
                    self.slashes.push((hero as usize, 0.0));
                    self.sound("swing", at_hero(hero), 0.5);
                }
            }
            Event::Shoot { hero } => self.sound(format!("shoot-{}", name_of(hero)), at_hero(hero), 0.4),
            Event::Hit { at, foe, amount, by, how, critical } => {
                let p = place(at) + Vec3::Y * 0.7;
                let paint = match how {
                    How::Lightning => rgb(0xf4e04d),
                    How::Grub => rgb(0xe08ad8),
                    How::Echo => rgb(0x9d8cff),
                    _ => glow_of(by),
                };
                let slow = matches!(how, How::Slow);
                if !slow {
                    self.sparks.burst(&mut self.dice, p, if critical { 8 } else { 3 }, 3.2, 0.15, light(paint, 1.4));
                    self.sparks.mote(p, Vec3::ZERO, 0.14, if critical { 1.1 } else { 0.6 }, light(paint, 0.8), 0.0, Shape::Glow);
                    self.foes.entry(foe).or_default().flash = 1.0;
                    self.sound(if critical { "crit" } else { "hit" }, p, if critical { 0.6 } else { 0.3 });
                }
                if by == me && amount > 0 {
                    self.number(p + Vec3::Y * 0.5, amount, if critical { "critical" } else if slow { "slow" } else { "hit" });
                }
            }
            Event::Blocked { at } => {
                let p = place(at) + Vec3::Y * 0.8;
                self.sparks.burst(&mut self.dice, p, 4, 3.0, 0.14, light(BONE, 1.4));
                self.sound("block", p, 0.5);
            }
            Event::Hurt { hero, amount } => {
                self.acts[hero as usize].flash = 1.0;
                let p = at_hero(hero) + Vec3::Y;
                self.sparks.burst(&mut self.dice, p, 7, 3.6, 0.17, light(DANGER, 1.5));
                if hero == me {
                    self.shake = self.shake.max((amount as f32 / 140.0).clamp(0.25, 0.7));
                    self.number(p + Vec3::Y, amount, "hurt");
                }
                self.sound("hurt", p, if hero == me { 0.9 } else { 0.4 });
            }
            Event::Dodge { hero } => self.sound("dodge", at_hero(hero), 0.4),
            Event::Heal { hero, amount } => {
                if amount >= 10 {
                    self.acts[hero as usize].heal = 1.0;
                    for _ in 0..5 {
                        let p = at_hero(hero) + self.dice.flat() * 0.6 + Vec3::Y * 0.3;
                        let v = Vec3::Y * self.dice.range(1.2, 2.6);
                        self.sparks.mote(p, v, 0.9, 0.12, light(rgb(0x9dff8a), 1.3), 0.0, Shape::Glow);
                    }
                    self.sound("heal", at_hero(hero), 0.4);
                    if hero == me {
                        self.number(at_hero(hero) + Vec3::Y * 2.0, amount, "heal");
                    }
                }
            }
            Event::Shield { hero } => self.sound("shield", at_hero(hero), 0.35),
            Event::Cast { hero } => {
                self.acts[hero as usize].cast = 1.0;
                self.sound(format!("cast-{}", name_of(hero)), at_hero(hero), 0.8);
            }
            Event::Ult { hero } => {
                let at = at_hero(hero);
                self.acts[hero as usize].cast = 1.0;
                self.wave(at, 0.7, 5.0, light(glow_of(hero), 1.3));
                self.ripple(at + Vec3::Y, 0.8, 8.0, 1.2);
                self.sparks.burst(&mut self.dice, at + Vec3::Y, 24, 6.0, 0.2, light(glow_of(hero), 1.6));
                self.sound(format!("ult-{}", name_of(hero)), at, 1.0);
            }
            Event::Boom { at, radius, by, paint } => {
                let (p, r) = (place(at), len(radius));
                let c = match paint {
                    sim::Paint::Hero => by.map_or(BONE, glow_of),
                    sim::Paint::Fire => rgb(0xff8a3a),
                    sim::Paint::Ice => rgb(0x9fe0ff),
                    sim::Paint::Spore => rgb(0xa6e060),
                    sim::Paint::Bone => BONE,
                    sim::Paint::Foe => DANGER,
                    sim::Paint::Quiet => rgb(0x9d8cff),
                };
                let small = by.is_none();
                self.wave(p, if small { 0.3 } else { 0.45 }, r * 1.05, light(c, if small { 1.1 } else { 1.6 }));
                self.sparks.mote(p + Vec3::Y * 0.4, Vec3::ZERO, 0.24, r * 1.3, light(c, if small { 0.5 } else { 0.9 }), 0.0, Shape::Glow);
                self.sparks.burst(&mut self.dice, p + Vec3::Y * 0.2, 4 + (r * 4.0) as u32, 1.6 + r * 1.4, 0.18, light(c, 1.4));
                match paint {
                    sim::Paint::Ice => self.stain(p, r, rgb(0x9fc8e8), light(rgb(0x6ab8ff), 0.4)),
                    sim::Paint::Spore | sim::Paint::Quiet => {}
                    _ if r > 0.9 => self.stain(p, r, INK, [c[0], c[1] * 0.6, c[2] * 0.4, 1.0]),
                    _ => {}
                }
                if r > 1.8 {
                    self.ripple(p, 0.5, r * 1.6, (r / 4.0).min(1.0));
                }
                if self.focus.distance(p) < 11.0 && r > 1.3 {
                    self.shake = self.shake.max((r / 6.0).min(0.7));
                }
                self.sound(if r > 2.2 { "boom" } else { "pop" }, p, if small { 0.45 } else { 0.8 });
            }
            Event::Bolt { from, to } => {
                let (from, to) = (place(from) + Vec3::Y * 0.8, place(to) + Vec3::Y * 0.6);
                if self.zaps.len() < 24 {
                    // From the ceiling when it comes from nowhere.
                    let from = if from.distance(to) < 0.4 { to + vec3(0.6, 7.0, -1.0) } else { from };
                    self.zaps.push(Zap { from, to, age: 0.0 });
                }
                self.sparks.burst(&mut self.dice, to, 4, 3.0, 0.14, light(rgb(0xf4e04d), 1.6));
                self.sound("zap", to, 0.4);
            }
            Event::Freeze { at } => {
                let p = place(at) + Vec3::Y * 0.5;
                self.sparks.burst(&mut self.dice, p, 10, 2.4, 0.16, light(rgb(0xbfeaff), 1.5));
                self.sound("freeze", p, 0.5);
            }
            Event::FoeShot { at } => self.sound("foe-shot", place(at), 0.4),
            Event::FoeWarn { foe } => {
                if let Some(f) = s.foe(foe) {
                    self.sound("foe-warn", place(f.pos), if f.kind.boss() { 0.8 } else { 0.25 });
                }
            }
            Event::FoeDown { at, kind, elite } => {
                let p = place(at);
                let r = len(kind.info().radius);
                let c = beasts::color(kind);
                let boss = kind.boss();
                self.sparks.burst(&mut self.dice, p + Vec3::Y * 0.5, if boss { 60 } else { 9 }, if boss { 8.0 } else { 3.2 }, 0.14 + r * 0.12, light(c, 1.2));
                // It falls as it stood.
                let was = self.foes.values().filter(|a| a.kind == Some(kind)).min_by(|a, b| a.at.distance(p).total_cmp(&b.at.distance(p)));
                let (turn, ills) = was.filter(|a| a.at.distance(p) < 1.5).map_or((0.3, Ills::default()), |a| (a.turn, a.ills));
                self.gone.push(Gone { kind, at: p, turn, size: if elite { 1.3 } else { 1.0 }, age: 0.0, time: self.time, ills });
                self.stain(p, r * 1.5, mix(c, INK, 0.75), [0.0; 4]);
                if boss {
                    self.ripple(p + Vec3::Y, 1.3, 11.0, 1.6);
                    self.shake = 1.0;
                    self.wave(p, 1.2, 9.0, light(BONE, 1.6));
                }
                self.sound(if boss { "boss-down" } else if elite { "elite-down" } else { "foe-down" }, p, if boss { 1.0 } else { 0.5 });
            }
            Event::FoeAppear { at, kind } => {
                self.met.insert(kind);
                self.sound("appear", place(at), 0.2);
            }
            Event::Hatch { at } => {
                let p = place(at) + Vec3::Y * 0.3;
                self.sparks.burst(&mut self.dice, p, 6, 2.0, 0.13, light(rgb(0xe08ad8), 1.3));
                self.sound("hatch", p, 0.35);
            }
            Event::Bell { at, radius } => {
                let p = place(at);
                self.wave(p, 0.5, len(radius), light(rgb(0xf2c14e), 1.3));
                self.bell = 1.0;
                self.sound("bell", p, if radius > 3_000 { 0.8 } else { 0.4 });
            }
            Event::Ring { at } => {
                self.wave(place(at), 0.5, 3.0, light(rgb(0xb0c8ff), 1.0));
                self.sound("ring", place(at), 0.6);
            }
            Event::Gust { at, out } => {
                let p = place(at) + Vec3::Y * 0.6;
                for n in 0..26 {
                    let d = self.dice.flat();
                    let (from, v) = if out { (0.6, d * 11.0) } else { (6.0, -d * 9.0) };
                    let size = 0.14 + 0.02 * (n % 4) as f32;
                    self.sparks.mote(p + d * from, v, 0.6, size, light(rgb(0xdfe8ff), 1.0), 0.0, Shape::Glow);
                }
                self.sound("gust", p, 0.9);
            }
            Event::Down { hero } => {
                let p = at_hero(hero) + Vec3::Y * 0.7;
                self.sparks.burst(&mut self.dice, p, 34, 5.5, 0.24, light(glow_of(hero), 1.6));
                self.wave(p, 0.8, 3.0, light(BONE, 0.8));
                self.sound("down", p, 1.0);
                self.news.push(News::Down { hero });
            }
            Event::Up { hero } => {
                self.wave(at_hero(hero), 0.7, 2.4, light(glow_of(hero), 1.4));
                self.sound("up", at_hero(hero), 0.8);
                self.news.push(News::Up { hero });
            }
            Event::Phase { foe } => {
                if let Some(f) = s.foe(foe) {
                    let p = place(f.pos);
                    self.wave(p, 0.9, 7.0, light(DANGER, 1.6));
                    self.ripple(p + Vec3::Y, 1.0, 10.0, 1.5);
                    self.sparks.burst(&mut self.dice, p + Vec3::Y, 40, 7.0, 0.24, light(DANGER, 1.4));
                }
                self.shake = 0.9;
                self.sound("phase", self.focus, 1.0);
            }
            Event::BossAppears { kind } => {
                self.news.push(News::Boss { foe: kind });
                self.sound("boss", self.focus, 1.0);
            }
            Event::RoomClear => {
                self.news.push(News::Clear);
                self.sound("clear", self.focus, 0.8);
            }
            Event::Enter => {
                self.sound("enter", self.focus, 0.6);
                if s.run.step == 0 {
                    self.news.push(News::World { world: s.run.world });
                }
            }
            Event::Took { hero, card } => {
                self.wave(at_hero(hero), 0.8, 1.9, light(GOLD, 1.4));
                self.sound("take", at_hero(hero), 0.7);
                let (mut gift, mut relic, mut improved) = (None, None, false);
                match card {
                    Card::Gift(o, _) => gift = Some(o.gift),
                    Card::Improve(g) => (gift, improved) = (Some(g), true),
                    Card::Relic(r) => relic = Some(r),
                    _ => {}
                }
                if gift.is_some() || relic.is_some() {
                    self.news.push(News::Took { hero, gift, relic, improved });
                }
            }
            Event::Marrow { hero, amount } => {
                if hero == me && amount > 0 {
                    self.news.push(News::Marrow { amount });
                    self.sound("marrow", self.focus, 0.5);
                }
            }
            Event::Stage { stage } => {
                self.news.push(News::Stage { stage, calmed: false });
                self.shake = 0.8;
                self.sound("stage", self.focus, 1.0);
            }
            Event::Calmed => {
                self.news.push(News::Stage { stage: s.run.stage, calmed: true });
                self.sound("calm", self.focus, 0.7);
            }
            Event::Memory { .. } => {
                self.news.push(News::Memory);
                self.sound("memory", self.focus, 0.8);
            }
            Event::Omen { omen } => {
                self.news.push(News::Omen { omen });
                self.sound("memory", self.focus, 0.8);
            }
            Event::FoeHurt { at, foe, amount } => {
                let p = place(at) + Vec3::Y * 0.7;
                self.sparks.burst(&mut self.dice, p, 3, 2.6, 0.13, light(DANGER, 1.2));
                self.foes.entry(foe).or_default().flash = 1.0;
                self.number(p + Vec3::Y * 0.5, amount, "slow");
            }
            Event::FoeGone { at, kind } => {
                let p = place(at) + Vec3::Y * 0.5;
                for _ in 0..8 {
                    let v = self.dice.flat() * 1.2 + Vec3::Y * self.dice.range(0.5, 1.8);
                    self.sparks.mote(p, v, 0.7, 0.4, cover(mix(beasts::color(kind), INK, 0.6), 0.35), -0.5, Shape::Glow);
                }
                self.sound("veil", p, 0.3);
            }
            Event::Crack { at, radius } => {
                let p = place(at);
                self.dust(p, len(radius), 5);
                self.sound("crack", p, 0.5);
            }
            Event::PlateFalls { at, radius } => {
                let p = place(at);
                self.dust(p, len(radius), 14);
                self.sound("fall", p, 0.6);
            }
            Event::WindBlows { .. } => self.sound("wind", self.focus, 0.8),
            Event::Beat { at } => {
                let p = place(at);
                self.wave(p, 0.5, 3.0, light(DANGER, 1.4));
                self.shake = self.shake.max(0.3);
                self.sound("drum", p, 0.9);
            }
            Event::Goal { goal, reached } => {
                self.news.push(News::Goal { goal: goal_name(goal), reached });
                self.sound(if reached { "goal" } else { "missed" }, self.focus, 0.9);
                if reached {
                    let p = place(s.run.task.at);
                    self.wave(p, 0.8, 5.0, light(GOLD, 1.4));
                }
            }
            Event::LightHurt { at, amount } => {
                let p = place(at) + Vec3::Y;
                self.sparks.burst(&mut self.dice, p, 6, 3.0, 0.16, light(rgb(0xffe8b0), 1.5));
                self.number(p + Vec3::Y, amount, "hurt");
                self.sound("hurt", p, 0.6);
            }
            Event::Stolen { hero, amount } => {
                let p = at_hero(hero) + Vec3::Y;
                self.sparks.burst(&mut self.dice, p, 6, 3.0, 0.14, light(BONE, 1.4));
                if hero == me {
                    self.news.push(News::Stolen { amount });
                }
                self.sound("stolen", p, 0.7);
            }
            Event::ShotStopped { at } => {
                let p = place(at) + Vec3::Y * 0.8;
                self.sparks.burst(&mut self.dice, p, 4, 2.4, 0.12, light(BONE, 1.3));
                self.sound("stone", p, 0.3);
            }
            Event::Over { won } => {
                self.news.push(News::Over { won });
                self.sound(if won { "win" } else { "lose" }, self.focus, 1.0);
            }
        }
    }

    fn dust(&mut self, p: Vec3, r: f32, n: usize) {
        for _ in 0..n {
            let q = p + self.dice.flat() * r * self.dice.unit().sqrt() + Vec3::Y * 0.1;
            let v = self.dice.flat() * 0.5 + Vec3::Y * self.dice.range(0.6, 1.8);
            self.sparks.mote(q, v, 0.6, 0.35, cover(rgb(0xb09a86), 0.35), 1.0, Shape::Glow);
        }
    }

    /// What the ground does by itself.
    fn hazard_scene(&mut self, s: &Sim, t: f32) {
        let Some(h) = &s.hazard else { return };
        let time = self.time;
        for (n, spot) in h.spots.iter().enumerate() {
            let p = place(spot.at).with_y(0.13);
            let r = len(spot.radius);
            let odd = (n as f32 * 0.37).fract();
            let root = stand(p.with_y(0.03), odd * 6.0, 1.0);
            if h.kind == HazardKind::Tides {
                // The line shows how far the acid comes, the puddle where it is.
                let (old, new) = (len(h.reach_at(spot, h.clock.saturating_sub(1))), len(h.reach(spot)));
                let now = old + (new - old) * t;
                self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Dashes(0.05), light(rgb(0xd8f040), 0.9));
                self.sparks.lying(p, now * 1.08, Vec3::NEG_Z, Shape::Puddle(odd), cover(rgb(0xb8d020), 0.8));
                if self.dice.unit() < 0.2 {
                    let q = p + self.dice.flat() * now * 0.8 * self.dice.unit();
                    self.sparks.mote(q, Vec3::Y * 0.9, 0.6, 0.14, light(rgb(0xd8f040), 1.0), 0.0, Shape::Disc);
                }
                self.lamp(p + Vec3::Y * 0.4, now + 1.4, light(rgb(0xb8d020), 0.6));
                continue;
            }
            match spot.plate {
                Plate::Whole => self.props.plate(&mut self.stage, root, r, 0.0, n as u32),
                Plate::Cracked(left) => {
                    let k = 1.0 - (left as f32 - t).max(0.0) / PLATE_CRACKS as f32;
                    self.props.plate(&mut self.stage, root, r, k, n as u32);
                    self.sparks.lying(p.with_y(0.18), r, Vec3::NEG_Z, Shape::Warning(k), light(DANGER, 0.75 + 0.5 * k));
                }
                Plate::Gone(left) => {
                    let back = 1.0 - (left as f32 / 14.0).min(1.0);
                    self.sparks.lying(p, r * (1.0 - back), Vec3::NEG_Z, Shape::Glow, cover(rgb(0x04030a), 1.0));
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Disc, cover(rgb(0x05040a), 0.96 * (1.0 - back)));
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.05), light(rgb(0xb09a86), 0.6));
                }
            }
        }
        match h.wind() {
            Wind::Calm => {}
            Wind::Soon(dir, left) => {
                // Arrows run over the ground in the direction it will blow.
                let d = flat(dir);
                let side = d.cross(Vec3::Y);
                let k = 1.0 - left as f32 / WIND[1] as f32;
                for n in 0..15 {
                    let (a, b) = ((n % 5) as f32 - 2.0, (n / 5) as f32 - 1.0);
                    let run = (time * 1.6 + a * 0.13).fract();
                    let p = (self.focus + side * a * 2.6 + d * (b * 4.0 + run * 2.0 - 1.0)).with_y(0.15);
                    if s.room.inside(math::v((p.x * 1000.0) as i32, (p.z * -1000.0) as i32), 300) {
                        let fade = (run * PI).sin() * (0.4 + 0.6 * k);
                        self.sparks.lying(p, 0.42, d, Shape::Arrow, light(rgb(0xcfe0ff), 1.2 * fade));
                    }
                }
            }
            Wind::Blows(dir, _) => {
                let d = flat(dir);
                for _ in 0..3 {
                    let p = self.focus - d * 3.0 + self.dice.flat() * 8.0 * self.dice.unit().sqrt() + Vec3::Y * self.dice.range(0.3, 1.8);
                    self.sparks.mote(p, d * self.dice.range(11.0, 15.0), 0.45, 0.10, light(rgb(0xe6eeff), 1.2), 0.0, Shape::Glow);
                }
                let side = d.cross(Vec3::Y);
                for n in 0..7 {
                    let a = n as f32 - 3.0;
                    let run = (time * 1.9 + a * 0.37).rem_euclid(1.0);
                    let p = self.focus + side * a * 1.9 + d * (run * 14.0 - 7.0) + Vec3::Y * 0.9;
                    self.sparks.quad(p, side * 0.05, d * 1.5, Shape::Petal, light(rgb(0xdfe8ff), 0.9 * (run * PI).sin()));
                }
            }
        }
    }

    /// What the room asks for beside the fight.
    fn goal_scene(&mut self, s: &Sim, before: &Sim, t: f32, dt: f32) {
        let k = &s.run.task;
        if k.fate != Fate::Open || s.run.phase != Phase::Fight {
            return;
        }
        let time = self.time;
        match k.goal {
            Goal::Hold => {
                let p = place(k.at).with_y(0.14);
                let r = len(k.radius);
                let part = k.progress as f32 / k.full.max(1) as f32;
                let inside = s.heroes.iter().any(|h| h.alive() && !h.empty && place(h.pos).distance(place(k.at)) < r);
                let glow = if inside { 1.4 } else { 0.7 + 0.3 * (time * 4.0).sin() };
                self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Warning(part), light(GOLD, 0.8 * glow));
                self.sparks.lying(p, r * 1.05, Vec3::NEG_Z, Shape::Dashes(0.03), light(GOLD, glow));
                if inside && self.dice.unit() < 0.5 {
                    let d = self.dice.flat() * r;
                    self.sparks.mote(p + d, Vec3::Y * 2.0, 0.8, 0.14, light(GOLD, 1.4), 0.0, Shape::Glow);
                }
                self.lamp(p + Vec3::Y, r + 2.0, light(GOLD, 0.6 + 0.6 * part));
            }
            Goal::Light => {
                let old = &before.run.task;
                let at = if old.goal == Goal::Light { between(old.at, k.at, t) } else { place(k.at) };
                let face = turn_to(k.face);
                let hurt = (old.hp - k.hp).max(0) as f32 / k.max.max(1) as f32;
                self.bearer_hurt = (self.bearer_hurt - dt * 4.0).max(if hurt > 0.0 { 1.0 } else { 0.0 });
                self.props.bearer(&mut self.stage, stand(at, face, 1.0), time, k.progress as f32 / 1000.0, self.bearer_hurt);
                let hp = k.hp as f32 / k.max.max(1) as f32;
                self.sparks.facing(at + Vec3::Y * 1.3, 1.6, Shape::Glow, light(rgb(0xffe0a0), 0.35));
                self.sparks.lying(at.with_y(0.14), 0.8, Vec3::NEG_Z, Shape::Dashes(0.10), light(rgb(0xffe0a0), 1.2));
                let up = self.sparks.up;
                let p = at + Vec3::Y * 1.9 + up * 0.2;
                self.sparks.bar(p, 0.62, 0.17, (0.0, 1.0), cover(INK, 0.82));
                self.sparks.bar(p, 0.55, 0.10, (0.0, hp.clamp(0.03, 1.0)), cover(rgb(0xffd77a), 1.0));
                self.lamp(at + Vec3::Y * 1.3, 6.5, light(rgb(0xffd890), 1.0));
            }
            Goal::Hunt => {
                if let Some(f) = s.foes.iter().find(|f| Some(f.id) == k.foe) {
                    let p = place(f.pos);
                    let pulse = 0.8 + 0.4 * (time * 6.0).sin();
                    self.sparks.lying(p.with_y(0.15), len(f.radius()) + 0.6, Vec3::NEG_Z, Shape::Dashes(0.12), light(GOLD, 1.3 * pulse));
                    let over = p + Vec3::Y * (beasts::height(f.kind) + 1.0 + 0.12 * (time * 5.0).sin());
                    self.sparks.facing(over, 0.8, Shape::Glow, light(GOLD, 0.9));
                    let (right, up) = (self.sparks.right, self.sparks.up);
                    self.sparks.quad(over, right * 0.26, up * -0.30, Shape::Arrow, light(GOLD, 1.8));
                    self.lamp(p + Vec3::Y, 3.0, light(GOLD, 0.8));
                }
            }
            _ => {}
        }
    }

    fn scene(&mut self, session: &Session, dt: f32) {
        let s = session.sim();
        let (before, t) = session.before();
        self.hero_scene(session, dt);
        self.stage.grain = Grain::Stone;
        self.room_scene(s, session.me as usize, dt);
        self.hazard_scene(s, t);
        self.goal_scene(s, before, t, dt);
        self.zone_scene(s, t);
        self.foe_scene(s, before, t, dt);
        self.stage.grain = Grain::Stone;
        self.helper_scene(s, before, t, dt);
        self.shot_scene(s, before, t);
        self.draw_trails();
        self.stage.grain = Grain::of(s.run.world as usize);
        for g in std::mem::take(&mut self.gone) {
            let t = g.age / g.life();
            // It swells for a moment, then falls to pieces.
            let k = 1.0 + 0.10 * (t * 6.0).min(1.0) * (1.0 - t);
            let root = Affine3A::from_scale_rotation_translation(Vec3::splat(k * g.size), Quat::from_rotation_y(g.turn), g.at);
            self.stage.ills = Ills { crumble: t, ..g.ills };
            self.beasts.draw(&mut self.stage, g.kind, root, BeastPose { time: g.time, ..default() }, [1.0, 0.9, 0.8, 0.6 * (1.0 - t * 4.0).max(0.0)]);
            if g.kind.boss() {
                self.lamp(g.at + Vec3::Y * 1.5, 9.0, light(rgb(0xff8a40), 2.0 * (1.0 - t)));
            }
            self.gone.push(g);
        }
        self.stage.ills = Ills::default();
        self.stage.grain = Grain::Stone;
        for m in &self.marks {
            let k = (1.0 - m.age / MARK_LIFE).min(0.35) / 0.35;
            self.sparks.lying(m.at, m.size, Vec3::NEG_Z, Shape::Mark(m.odd), cover(m.paint, 0.55 * k));
            if m.age < 1.6 && m.hot[3] > 0.0 {
                let heat = (1.0 - m.age / 1.6).powi(2);
                self.sparks.lying(m.at, m.size * 0.8, Vec3::NEG_Z, Shape::Mark(m.odd), light(m.hot, 0.9 * heat));
            }
        }
        for w in std::mem::take(&mut self.waves) {
            let k = w.age / w.life;
            let r = w.radius * (1.0 - (1.0 - k).powi(3));
            let fade = (1.0 - k) * (1.0 - k);
            self.sparks.lying(w.at, r, Vec3::NEG_Z, Shape::Ring(((0.12 + 0.35 * (1.0 - k)) / r.max(0.2)).min(0.5)), w.paint.map(|c| c * fade));
            self.waves.push(w);
        }
        for z in std::mem::take(&mut self.zaps) {
            let (mid, along) = ((z.from + z.to) / 2.0, z.to - z.from);
            let across = along.cross(self.sparks.eye - mid).normalize_or(Vec3::X);
            let k = 1.0 - z.age / 0.22;
            self.sparks.quad(mid, across * 0.5, along / 2.0, Shape::Zap((z.to.x * 7.3).fract().abs()), light(rgb(0xfff3a0), 2.0 * k));
            self.lamp(z.to, 3.0, light(rgb(0xf4e04d), 1.2 * k));
            self.zaps.push(z);
        }
    }

    fn hero_scene(&mut self, session: &Session, dt: f32) {
        let s = session.sim();
        let (before, t) = session.before();
        let time = self.time;
        for i in 0..SEATS {
            let (h, old) = (&s.heroes[i], &before.heroes[i]);
            if h.empty {
                continue;
            }
            let at = between(old.pos, h.pos, t);
            let a = &mut self.acts[i];
            if self.snap {
                a.turn = turn_to(h.face);
                a.trail = h.hp as f32 / h.max_hp() as f32;
            }
            let v = old.pos.dist(h.pos).min(900) as f32 / 1000.0 * TICKS_PER_SECOND as f32;
            a.at = at;
            a.speed = follow(a.speed, (v / 3.6).min(1.0), 12.0, dt);
            a.steps += v * dt;
            a.turn = follow_turn(a.turn, turn_to(h.face), 16.0, dt);
            a.flash = (a.flash - dt * 6.0).max(0.0);
            a.heal = (a.heal - dt * 2.0).max(0.0);
            a.cast = (a.cast - dt * 2.6).max(0.0);
            if a.swing > 0.0 {
                a.swing += dt * 2.8;
                if a.swing >= 1.0 {
                    a.swing = 0.0;
                }
            }
            let hp = h.hp as f32 / h.max_hp() as f32;
            a.trail = if a.trail < hp { hp } else { (a.trail - dt * 0.55).max(hp) };
            let a = *a;
            let pose = Pose {
                time: time + i as f32 * 1.7,
                steps: a.steps,
                speed: if h.down { 0.0 } else { a.speed },
                swing: a.swing,
                cast: ease(a.cast),
                storm: (h.storm > 0 && h.kind == Kind::Gale) as u32 as f32,
                dash: h.dash.is_some(),
                down: h.down,
                curl: h.kind == Kind::Thorn && h.dash.is_some(),
            };
            let flash = if a.flash > 0.0 {
                [1.0, 0.35, 0.25, a.flash * 0.7]
            } else if h.eclipse > 0 {
                [0.35, 0.3, 0.6, 0.45]
            } else {
                [0.6, 1.0, 0.5, a.heal * 0.25]
            };
            let wobble = if h.stun > 0 { (time * 22.0).sin() * 0.12 } else { 0.0 };
            let skin = s.setup.picks[i].as_ref().map_or(0, |p| p.skin);
            self.models.hero_in(&mut self.stage, h.kind, h.form, skin, stand(at, a.turn + wobble, 1.22), pose, flash);
            self.sparks.lying(at.with_y(0.12), 0.95, Vec3::NEG_Z, Shape::Shade, cover(INK, 0.55));

            let mine = i == session.me as usize;
            let paint = SEAT[i];
            let foot = at.with_y(0.13);
            let g = kind_glow(h.kind);
            if h.down {
                // A ring that fills while a friend helps.
                self.sparks.lying(foot, 1.5, Vec3::NEG_Z, Shape::Dashes(0.05), light(GOLD, 0.9));
                self.sparks.lying(foot, 1.5, Vec3::NEG_Z, Shape::Warning(h.helped as f32 / HELP_TICKS as f32), light(GOLD, 0.8));
                continue;
            }
            self.sparks.lying(foot, 0.80, Vec3::NEG_Z, Shape::Ring(if mine { 0.16 } else { 0.11 }), cover(paint, if mine { 1.0 } else { 0.7 }));
            self.sparks.lying(foot, 1.3, Vec3::NEG_Z, Shape::Glow, light(paint, 0.35));
            if mine {
                let ahead = flat(h.face);
                self.sparks.lying(foot + ahead * 1.06, 0.20, ahead, Shape::Arrow, cover(paint, 1.0));
            }
            self.lamp(at + Vec3::Y * 1.2, 4.2 + a.cast * 2.0, light(mix(g, BONE, 0.4), 0.55 + a.cast * 1.2));
            if h.shield > 0 {
                let k = 0.35 + 0.3 * (h.shield as f32 / h.max_hp() as f32).min(1.0) + 0.1 * (time * 6.0).sin();
                self.sparks.facing(at + Vec3::Y * 0.9, 1.25, Shape::Disc, light(rgb(0xf0e6d2), k * 0.7));
            }
            if h.storm > 0 && h.kind == Kind::Gale {
                for n in 0..3 {
                    let turn = time * 15.0 + n as f32 * 2.1;
                    let d = vec3(turn.sin(), 0.0, turn.cos());
                    let p = at + Vec3::Y * (0.4 + 0.35 * n as f32);
                    self.sparks.lying(p, 2.7 - 0.3 * n as f32, d, Shape::Slash(0.15), light(rgb(0xa8ecff), 1.4));
                }
            }
            if h.thunder > 0 && self.dice.unit() < 0.4 {
                let p = at + self.dice.flat() * 0.9 + Vec3::Y * self.dice.range(0.4, 1.8);
                self.sparks.mote(p, Vec3::Y, 0.2, 0.3, light(rgb(0xf4e04d), 1.6), 0.0, Shape::Glow);
            }
            if h.charged {
                self.sparks.facing(at + Vec3::Y * 0.9, 1.0, Shape::Glow, light(rgb(0xf4e04d), 0.3 + 0.2 * (time * 20.0).sin()));
            }
            if h.dash.is_some() {
                self.trail((0, i as u32 * 2), at + Vec3::Y * 0.45, 0.75, light(g, 0.9));
                self.trail((0, i as u32 * 2 + 1), at + Vec3::Y * 1.15, 0.45, light(mix(g, BONE, 0.5), 0.9));
                self.sparks.mote(at + Vec3::Y * 0.7, Vec3::ZERO, 0.35, 0.9, light(g, 0.6), 0.0, Shape::Glow);
            }
            if h.stun > 0 {
                self.stars(at + Vec3::Y * 2.05, 0.45);
            }
            if h.slow > 0 && self.dice.unit() < 0.3 {
                let p = at + self.dice.flat() * 0.6 + Vec3::Y * 0.2;
                self.sparks.mote(p, Vec3::Y * 0.6, 0.7, 0.10, light(rgb(0xb8d050), 0.9), 0.0, Shape::Petal);
            }

            // The health bar: a mark for every 200 health.
            let p = at + Vec3::Y * if h.kind == Kind::Cairn { 2.5 } else { 2.3 };
            let (w, tall) = (1.55, 0.22);
            self.sparks.bar(p, w + 0.10, tall + 0.10, (0.0, 1.0), cover(INK, 0.82));
            self.sparks.bar(p, w, tall, (0.0, a.trail), cover(rgb(0xffe9d8), 0.9));
            let fill = if hp < 0.33 { rgb(0xff5a4a) } else if mine { rgb(0x6fe88a) } else { paint };
            self.sparks.bar(p, w, tall, (0.0, hp.clamp(0.03, 1.0)), cover(fill, 1.0));
            if h.shield > 0 {
                let k = (h.shield as f32 / h.max_hp() as f32).min(1.0);
                self.sparks.bar(p + self.sparks.up * 0.09, w, 0.09, (0.0, k), cover(rgb(0xfff4dc), 1.0));
            }
            for m in 1..=h.max_hp() / 200 {
                let k = (m * 200) as f32 / h.max_hp() as f32;
                if k < 0.98 {
                    self.sparks.bar(p, w, tall * 0.8, (k - 0.008, k + 0.008), cover(INK, 0.55));
                }
            }
        }
        for (hero, age) in &mut self.slashes {
            *age += dt * 3.6;
            let a = &self.acts[*hero];
            let d = vec3(a.turn.sin(), 0.0, a.turn.cos());
            let paint = kind_glow(s.heroes[*hero].kind);
            if *age > 0.25 {
                self.sparks.lying(a.at + Vec3::Y * 0.75, 2.1, d, Shape::Slash((*age - 0.25) / 0.75), light(paint, 1.8));
            }
        }
        self.slashes.retain(|(h, age)| *age < 1.0 && s.heroes[*h].alive());
    }

    fn stars(&mut self, at: Vec3, wide: f32) {
        for n in 0..3 {
            let k = self.time * 5.0 + n as f32 * 2.09;
            self.sparks.facing(at + vec3(k.sin() * wide, 0.0, k.cos() * wide), 0.17, Shape::Glow, light(rgb(0xffe27a), 2.2));
        }
    }

    fn foe_scene(&mut self, s: &Sim, before: &Sim, t: f32, dt: f32) {
        let time = self.time;
        self.foes.retain(|id, _| s.foes.iter().any(|c| c.id == *id));
        for f in &s.foes {
            let old = before.foes.iter().find(|o| o.id == f.id).unwrap_or(f);
            let mut at = between(old.pos, f.pos, t);
            let info = f.kind.info();
            let r = len(f.radius());
            let boss = f.kind.boss();
            let fresh = !self.foes.contains_key(&f.id);
            let a = self.foes.entry(f.id).or_default();
            if fresh {
                (a.turn, a.grow) = (turn_to(f.face), 0.0);
            }
            let v = old.pos.dist(f.pos).min(900) as f32 / 1000.0 * TICKS_PER_SECOND as f32;
            let still = f.frozen > 0 || s.hush > 0;
            a.speed = follow(a.speed, (v / 2.6).min(1.0), 8.0, dt);
            a.steps += v * dt;
            if !still {
                a.turn = follow_turn(a.turn, turn_to(f.face), 10.0, dt);
            }
            a.flash = (a.flash - dt * 7.0).max(0.0);
            a.strike = (a.strike - dt * 3.5).max(0.0);
            let hp = f.hp as f32 / f.max.max(1) as f32;
            a.trail = if a.trail < hp { hp } else { (a.trail - dt * 0.6).max(hp) };
            let here = !matches!(f.act, sim::Act::Appear(_));
            if here {
                a.grow = (a.grow + dt * 2.2).min(1.0);
            }
            let mut warn = 0.0;
            let mut air = 0.0;
            match f.act {
                sim::Act::Appear(left) => {
                    // A shadow gathers where it will stand.
                    let p = place(f.pos).with_y(0.14);
                    let k = 1.0 - (left as f32 - t).max(0.0) / 26.0;
                    self.sparks.lying(p, r * 1.2, Vec3::NEG_Z, Shape::Glow, cover(INK, 0.85 * k.clamp(0.2, 1.0)));
                    self.sparks.lying(p, r * (1.9 - 0.8 * k), Vec3::NEG_Z, Shape::Dashes(0.10), light(DANGER, 0.7));
                    if self.dice.unit() < 0.4 {
                        let q = p + self.dice.flat() * r;
                        self.sparks.mote(q, Vec3::Y * 2.0, 0.5, 0.13, light(DANGER, 1.0), 0.0, Shape::Glow);
                    }
                    continue;
                }
                sim::Act::Under { .. } => {
                    let p = place(f.pos).with_y(0.1);
                    if self.dice.unit() < 0.7 {
                        let q = p + self.dice.flat() * r * 0.8;
                        self.sparks.mote(q, Vec3::Y * 2.2, 0.5, 0.2, cover(rgb(0x6a5a50), 0.8), 5.0, Shape::Disc);
                    }
                    a.grow = 0.0;
                    continue;
                }
                sim::Act::Warn { ticks, aim } => {
                    let all = if boss { 24.0 } else { info.warn as f32 };
                    warn = (1.0 - (ticks as f32 - t) / all).clamp(0.05, 1.0);
                    a.strike = 1.0;
                    if !boss {
                        self.aim(f, at, aim, warn, r);
                    }
                }
                sim::Act::Jump { ticks, total, .. } => {
                    let k = 1.0 - (ticks as f32 - t) / total.max(1) as f32;
                    air = (k.clamp(0.0, 1.0) * PI).sin();
                    let ground = at;
                    at.y += air * (1.6 + r);
                    self.sparks.lying(ground.with_y(0.14), r, Vec3::NEG_Z, Shape::Glow, cover(INK, 0.7));
                }
                sim::Act::Rush { .. } => {
                    let p = at + self.dice.flat() * r * 0.6 + Vec3::Y * 0.15;
                    self.sparks.mote(p, Vec3::Y * 0.8, 0.45, 0.28, cover(rgb(0x9a8a80), 0.45), 0.0, Shape::Disc);
                }
                sim::Act::Walk => {}
            }
            let a = self.foes.get_mut(&f.id).unwrap();
            let ill = |now: f32, on: f32| follow(now, on, 7.0, dt);
            a.ills = Ills {
                // It comes together out of pieces.
                crumble: if self.quality > 0 { 1.0 - ease(a.grow) } else { 0.0 },
                frost: ill(a.ills.frost, if f.frozen > 0 { 1.0 } else { (f.chill as f32 / 100.0).min(1.0) * 0.55 }),
                burn: ill(a.ills.burn, if f.burn > 0 { 1.0 } else { 0.0 }),
                venom: ill(a.ills.venom, if f.venom > 0 { 0.55 + 0.03 * f.venom.min(15) as f32 } else { 0.0 }),
            };
            (a.at, a.kind) = (at, Some(f.kind));
            a.lid = follow(a.lid, if f.open() || f.pouch() > 0 { 1.0 } else { 0.0 }, 9.0, dt);
            let a = *a;
            let mut flash = if a.flash > 0.35 { [1.0, 0.95, 0.9, a.flash * 0.7] } else { [0.0; 4] };
            if f.frozen > 0 {
                // The better pictures show the ice itself.
                flash = [0.55, 0.85, 1.0, if self.quality > 0 { 0.12 } else { 0.75 }];
            } else if f.chill > 0 && flash[3] == 0.0 {
                flash = [0.45, 0.75, 1.0, 0.12 + 0.25 * (f.chill as f32 / 100.0)];
            } else if s.hush > 0 {
                flash = [0.45, 0.4, 0.75, 0.55];
            }
            let frozen_time = if still { f.id as f32 } else { time + f.id as f32 * 0.7 };
            let pose = BeastPose {
                open: a.lid,
                full: a.lid,
                time: frozen_time,
                steps: a.steps,
                speed: a.speed,
                warn,
                strike: if warn > 0.0 { 0.0 } else { a.strike },
                rush: matches!(f.act, sim::Act::Rush { .. }),
                air,
                beat: self.mood.beat.x,
                phase: f.boss.phase,
            };
            let wobble = if f.stun > 0 { (time * 24.0).sin() * 0.1 } else { 0.0 };
            let size = (if f.elite.is_some() { 1.3 } else { 1.0 }) * if self.quality > 0 { 1.0 } else { 0.25 + 0.75 * ease(a.grow) };
            self.stage.grain = Grain::of(s.run.world as usize);
            self.stage.ills = a.ills;
            self.beasts.draw(&mut self.stage, f.kind, stand(at, a.turn + wobble, size), pose, flash);
            self.stage.ills = Ills::default();
            self.sparks.lying(at.with_y(0.12), r * 1.45, Vec3::NEG_Z, Shape::Shade, cover(INK, 0.6 * ease(a.grow)));
            if matches!(f.act, sim::Act::Rush { .. }) {
                self.trail((1, f.id as u32), at + Vec3::Y * 0.5, r * 1.3, light(DANGER, 0.7));
            }
            self.ills(f, at, r);

            let high = beasts::height(f.kind) * size;
            if boss {
                self.lamp(at + Vec3::Y * high * 0.7, r + 4.0, light(beasts::color(f.kind), 0.5 + 0.5 * self.mood.beat.x));
                continue;
            }
            if let Some(way) = f.elite {
                let c = trait_glow(way);
                self.sparks.lying(at.with_y(0.13), r * 1.35, Vec3::NEG_Z, Shape::Dashes(0.12), light(c, 1.3));
                self.sparks.facing(at + Vec3::Y * high * 0.5, r * 2.2, Shape::Glow, light(c, 0.22));
                if self.dice.unit() < 0.25 {
                    let p = at + self.dice.flat() * r + Vec3::Y * 0.2;
                    self.sparks.mote(p, Vec3::Y * 1.8, 0.7, 0.12, light(c, 1.3), 0.0, Shape::Glow);
                }
            }
            if f.hp < f.max || f.elite.is_some() || f.shield > 0 {
                let p = at + Vec3::Y * (high + 0.35);
                let (w, tall) = if f.elite.is_some() { (1.3, 0.16) } else { ((r * 1.7).clamp(0.55, 1.1), 0.10) };
                self.sparks.bar(p, w + 0.07, tall + 0.07, (0.0, 1.0), cover(INK, 0.75));
                self.sparks.bar(p, w, tall, (0.0, a.trail), cover(rgb(0xffe9d8), 0.9));
                let fill = f.elite.map_or(rgb(0xff6248), trait_glow);
                self.sparks.bar(p, w, tall, (0.0, hp), cover(fill, 1.0));
                if f.shield > 0 {
                    let k = (f.shield as f32 / f.max as f32).min(1.0);
                    self.sparks.bar(p + self.sparks.up * 0.1, w, 0.06, (0.0, k), cover(rgb(0xcfe0ff), 1.0));
                }
            }
        }
    }

    /// Shows the attacks that have no circle on the ground: runs, shots and gusts.
    fn aim(&mut self, f: &Creature, at: Vec3, aim: V, warn: f32, r: f32) {
        let ahead = flat(aim);
        let p = at.with_y(0.15);
        let mut strip = |long: f32, wide: f32, k: f32| {
            let right = ahead.cross(Vec3::Y);
            self.sparks.quad(p + ahead * long / 2.0, right * wide, ahead * long / 2.0, Shape::Strip(warn), light(DANGER, k));
        };
        match f.kind.info().mind {
            Mind::Charge => strip(7.3, r + 0.3, 0.75),
            Mind::Shoot(count, apart) => {
                let c = light(DANGER, 0.5 + 0.7 * warn);
                for n in 0..count as i32 {
                    let turn = ((2 * n - count as i32 + 1) * apart as i32) as f32 / 2.0;
                    let d = Quat::from_rotation_y(turn.to_radians()) * ahead;
                    self.sparks.lying(p + d * (r + 0.55), 0.26, d, Shape::Arrow, c);
                }
            }
            Mind::Turret(_) => self.sparks.lying(p, r + 0.7 * warn, Vec3::NEG_Z, Shape::Ring(0.12), light(DANGER, 0.9)),
            Mind::Blow => self.sparks.lying(p, 6.0, Vec3::NEG_Z, Shape::Warning(warn), light(rgb(0xc8d8ff), 0.45)),
            Mind::Heal | Mind::Guard | Mind::Call(_) => {
                self.sparks.lying(p, r + 0.3 + 0.5 * warn, Vec3::NEG_Z, Shape::Dashes(0.10), light(rgb(0xb8ffb0), 0.9));
            }
            _ => {}
        }
    }

    /// Burn, venom, chill and stun on a creature.
    fn ills(&mut self, f: &Creature, at: Vec3, r: f32) {
        let mut puff = |chance: f32, paint: Paint, size: f32, up: f32| {
            if self.dice.unit() < chance {
                let p = at + self.dice.flat() * r * 0.7 + Vec3::Y * self.dice.range(0.2, 0.9);
                self.sparks.mote(p, Vec3::Y * up, 0.5, size, paint, 0.0, Shape::Glow);
            }
        };
        if f.burn > 0 {
            puff(0.45, light(rgb(0xff8a3a), 1.3), 0.26, 2.0);
        }
        if f.venom > 0 {
            puff(0.15 + 0.02 * f.venom.min(15) as f32, light(rgb(0xa6d94a), 1.0), 0.17, 0.7);
        }
        if f.frozen > 0 {
            puff(0.15, light(rgb(0xdff4ff), 1.2), 0.14, 0.3);
        }
        if f.cursed > 0 {
            puff(0.2, light(rgb(0xf2c14e), 1.2), 0.16, 1.2);
        }
        if f.stun > 0 && f.frozen == 0 {
            self.stars(at + Vec3::Y * (beasts::height(f.kind) + 0.2), r * 0.7);
        }
    }

    fn helper_scene(&mut self, s: &Sim, before: &Sim, t: f32, dt: f32) {
        let time = self.time;
        self.helpers.retain(|id, _| s.helpers.iter().any(|h| h.id == *id));
        for h in &s.helpers {
            let old = before.helpers.iter().find(|o| o.id == h.id).unwrap_or(h);
            let at = between(old.pos, h.pos, t);
            let a = self.helpers.entry(h.id).or_insert(Act { turn: turn_to(h.face), grow: 0.0, ..default() });
            a.turn = follow_turn(a.turn, turn_to(h.face), 12.0, dt);
            a.grow = (a.grow + dt * 5.0).min(1.0);
            // Fades as its life ends.
            let size = ease(a.grow) * if h.kind == HelperKind::Queen { 1.0 } else { (h.life as f32 / 8.0).min(1.0) };
            let root = stand(at, a.turn, size.max(0.05));
            let time = time + h.id as f32;
            match h.kind {
                HelperKind::Grub => self.props.grub(&mut self.stage, root, time),
                HelperKind::Queen => self.props.queen(&mut self.stage, root, time),
                HelperKind::Lantern => {
                    self.props.lantern(&mut self.stage, root, time);
                    self.sparks.facing(at + Vec3::Y * 0.9, 1.5, Shape::Glow, light(rgb(0xffe8b0), 0.7));
                    self.sparks.lying(at.with_y(0.14), 2.4, Vec3::NEG_Z, Shape::Dashes(0.03), light(rgb(0xe8d8ff), 0.8));
                    self.lamp(at + Vec3::Y, 4.0, light(rgb(0xffe8b0), 1.0));
                }
                // Its zone draws the bell.
                HelperKind::Bell => {}
                HelperKind::Doll => self.props.doll(&mut self.stage, root, time, 0.0),
            }
        }
    }

    fn shot_scene(&mut self, s: &Sim, before: &Sim, t: f32) {
        let time = self.time;
        for p in &s.shots {
            let old = before.shots.iter().find(|o| o.id == p.id).unwrap_or(p);
            let at = between(old.pos, p.pos, t) + Vec3::Y * 0.8;
            let Some(by) = p.by else {
                // Everything hostile looks the same: a dark core in a hot ring.
                let r = if p.shot == Shot::Orb { 0.46 } else { 0.30 };
                self.sparks.lying(at.with_y(0.14), r * 1.1, Vec3::NEG_Z, Shape::Glow, cover(INK, 0.6));
                self.sparks.facing(at, r * 2.6, Shape::Glow, light(DANGER, 0.9));
                self.sparks.facing(at, r * 1.15, Shape::Disc, cover(rgb(0xff6a48), 1.0));
                self.sparks.facing(at, r * 0.75, Shape::Glow, light(rgb(0xfff0d0), 2.2));
                self.trail((2, p.id), at, r * 1.5, light(DANGER, 0.8));
                continue;
            };
            let kind = s.heroes[by as usize].kind;
            let paint = kind_glow(kind);
            let ahead = flat(p.vel);
            let wide = match p.shot {
                Shot::Bolt(_) => 0.34,
                Shot::Dart => 0.22,
                Shot::Beam => 0.6,
                Shot::Fireball => 0.9,
                Shot::Seed => 0.5,
                _ => 0.0,
            };
            if wide > 0.0 {
                self.trail((2, p.id), at, wide, light(paint, 1.1));
            }
            match p.shot {
                Shot::Bolt(_) if kind == Kind::Rill => {
                    self.sparks.facing(at, 0.34 + 0.03 * (time * 14.0).sin(), Shape::Disc, light(rgb(0x9fd4ff), 1.5));
                    self.sparks.facing(at + vec3(-0.08, 0.1, 0.0), 0.12, Shape::Glow, light(BONE, 2.0));
                }
                Shot::Bolt(_) => {
                    self.sparks.facing(at, 0.55, Shape::Glow, light(paint, 1.5));
                    self.sparks.facing(at, 0.20, Shape::Glow, light([1.0, 1.0, 0.9, 0.0], 3.0));
                    self.sparks.mote(at, Vec3::ZERO, 0.20, 0.26, light(paint, 0.7), 0.0, Shape::Glow);
                }
                Shot::Dart => {
                    self.lamp(at, 2.0, light(paint, 0.5));
                    let right = ahead.cross(Vec3::Y);
                    self.sparks.quad(at, right * 0.10, ahead * 0.5, Shape::Petal, light(mix(paint, BONE, 0.4), 1.8));
                    self.sparks.facing(at, 0.35, Shape::Glow, light(paint, 0.8));
                }
                Shot::Beam => {
                    let right = ahead.cross(Vec3::Y);
                    self.sparks.quad(at, right * 0.35, ahead * 0.9, Shape::Petal, light(paint, 1.6));
                    self.sparks.facing(at, 1.0, Shape::Glow, light(paint, 0.9));
                    self.sparks.mote(at, Vec3::ZERO, 0.3, 0.5, light(paint, 0.6), 0.0, Shape::Glow);
                }
                Shot::Fireball => {
                    self.stage.draw(&self.models.meteor, stand(at, time * 9.0, 0.42), [1.0, 0.55, 0.15, 0.9]);
                    self.sparks.facing(at, 1.5, Shape::Glow, light(paint, 1.3));
                    let v = self.dice.flat() * 0.5 + Vec3::Y * 0.8;
                    self.sparks.mote(at, v, 0.45, 0.42, light(paint, 0.9), 0.0, Shape::Glow);
                    self.lamp(at, 4.5, light(paint, 1.8));
                }
                Shot::Seed => {
                    for n in 0..5 {
                        let a = time * 11.0 + n as f32 * 1.256;
                        let d = vec3(a.sin(), 0.0, a.cos());
                        self.stage.draw(&self.models.sprout, stand(at + d * 0.42, a, 0.9), [0.0; 4]);
                    }
                    self.sparks.facing(at, 1.1, Shape::Glow, light(paint, 0.9));
                }
                Shot::Wave => {
                    let wide = len(s.heroes[by as usize].wide(1_500));
                    let p = at.with_y(0.35);
                    self.sparks.lying(p - ahead * 0.6, wide * 1.15, ahead, Shape::Slash(0.0), light(rgb(0x6ab8ff), 1.7));
                    self.sparks.lying(p - ahead * 1.1, wide * 0.95, ahead, Shape::Slash(0.25), light(rgb(0xcfeaff), 1.4));
                    for _ in 0..2 {
                        let q = p + ahead.cross(Vec3::Y) * self.dice.range(-wide, wide) * 0.8;
                        let v = Vec3::Y * self.dice.range(1.5, 3.5) + ahead * 2.0;
                        self.sparks.mote(q, v, 0.5, 0.14, light(rgb(0xcfeaff), 1.2), 8.0, Shape::Glow);
                    }
                }
                Shot::Spit | Shot::Orb => {}
            }
        }
    }

    fn zone_scene(&mut self, s: &Sim, t: f32) {
        let time = self.time;
        for z in &s.zones {
            let p = place(z.pos).with_y(0.14);
            let r = len(z.radius);
            let near = |total: f32| (1.0 - (z.delay as f32 - t).max(0.0) / total).clamp(0.0, 1.0);
            let k = near(z.total.max(1) as f32);
            let end = (z.ticks as f32 / 12.0).min(1.0);
            let odd = (z.id as f32 * 0.37).fract();
            match z.kind {
                // Creatures' things on the ground are all in one colour.
                ZoneKind::Slam => {
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Warning(k), light(DANGER, 0.75 + 0.5 * k * k));
                }
                ZoneKind::Line => {
                    let to = place(z.to).with_y(0.14);
                    let along = (to - p).with_y(0.0) / 2.0;
                    let right = along.normalize_or(Vec3::X).cross(Vec3::Y) * r;
                    self.sparks.quad(p + along, right, along, Shape::Strip(k), light(DANGER, 0.75 + 0.5 * k * k));
                }
                ZoneKind::Ring => {
                    let gap = flat(z.to);
                    if z.delay > 0 {
                        self.sparks.lying(p, 1.4, gap, Shape::Gaps(0.3), light(DANGER, 0.5 + k));
                        self.sparks.lying(p, 1.4, gap, Shape::Warning(k), light(DANGER, 0.5));
                    } else {
                        let now = len(ring_at(z)) + t * len(RING_SPEED);
                        let out = now + 0.5;
                        self.sparks.lying(p, out, gap, Shape::Gaps((1.0 / out).min(0.9)), light(DANGER, 1.3));
                    }
                }
                ZoneKind::Acid if z.delay > 0 => {}
                ZoneKind::Acid => {
                    self.sparks.lying(p, r * 1.1, Vec3::NEG_Z, Shape::Puddle(odd), cover(rgb(0xb8d020), 0.75 * end));
                    if self.dice.unit() < 0.1 {
                        let q = p + self.dice.flat() * r * 0.7;
                        self.sparks.mote(q, Vec3::Y, 0.6, 0.13, light(rgb(0xd8f040), 1.0), 0.0, Shape::Disc);
                    }
                    self.lamp(p + Vec3::Y * 0.4, r + 1.2, light(rgb(0xb8d020), 0.5 * end));
                }
                ZoneKind::Flame => self.fire(p, r, end, DANGER, true),
                ZoneKind::Fire => self.fire(p, r, end * 0.8, rgb(0xffb050), false),
                ZoneKind::Burn => {
                    self.fire(p, r, end, rgb(0xff8a3a), false);
                    self.fire(p, r * 0.7, end, rgb(0xffb050), false);
                }
                ZoneKind::Meteor => {
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.03), light(OURS, 1.3));
                    let at = p + vec3(-2.5, 11.0, -2.5) * (1.0 - k);
                    self.stage.draw(&self.models.meteor, stand(at, time * 6.0, 1.5), [0.0; 4]);
                    self.sparks.facing(at, 3.0, Shape::Glow, light(rgb(0xff8a3a), 1.2));
                    self.trail((3, z.id), at, 1.5, light(rgb(0xff7a30), 1.3));
                    self.sparks.mote(at, Vec3::ZERO, 0.5, 1.0, light(rgb(0xff8a3a), 0.8), 0.0, Shape::Glow);
                    self.lamp(at.with_y(1.5), 6.0, light(rgb(0xff8a3a), 2.0 * k));
                }
                ZoneKind::Coal if z.radius > 0 => {
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.03), light(OURS, 0.6 + 0.8 * k));
                    let size = 0.4 + 0.25 * k + 0.04 * (time * 30.0).sin() * k;
                    self.stage.draw(&self.models.meteor, stand(p + Vec3::Y * 0.4, time, size), [1.0, 0.5, 0.15, k]);
                    self.sparks.facing(p + Vec3::Y * 0.4, 1.0 + k, Shape::Glow, light(rgb(0xff8a3a), 0.6 + k));
                    self.lamp(p + Vec3::Y, 4.0, light(rgb(0xff8a3a), k * 1.5));
                }
                ZoneKind::Coal => {}
                ZoneKind::Bloom => {
                    let k = ease((100.0 - z.ticks as f32 + t) / 8.0) * end;
                    self.sparks.lying(p, r * k, Vec3::NEG_Z, Shape::Ring(0.03), light(rgb(0x8af06a), 1.4));
                    self.sparks.lying(p, r * k, Vec3::NEG_Z, Shape::Glow, light(rgb(0x8af06a), 0.5));
                    for n in 0..20 {
                        let a = n as f32 * 2.399;
                        let d = vec3(a.sin(), 0.0, a.cos()) * r * (n as f32 / 20.0).sqrt() * 0.94;
                        let size = k * (0.9 + 0.3 * (time * 3.0 + n as f32).sin());
                        self.stage.draw(&self.models.sprout, stand(p + d, a, size), [0.0; 4]);
                    }
                    if self.dice.unit() < 0.5 {
                        let at = p + self.dice.flat() * r * self.dice.unit();
                        self.sparks.mote(at, Vec3::Y * 1.6, 1.1, 0.12, light(rgb(0xb8ff8a), 1.2), 0.0, Shape::Glow);
                    }
                    self.lamp(p + Vec3::Y, r * 1.2, light(rgb(0x8af06a), 0.8 * k));
                }
                ZoneKind::Sprout => {
                    for n in 0..4 {
                        let a = n as f32 * 1.571 + time * 0.3;
                        self.stage.draw(&self.models.sprout, stand(p, a, 1.7 * end), [0.0; 4]);
                    }
                    self.sparks.facing(p + Vec3::Y * 0.7, 0.5, Shape::Glow, light(rgb(0xb8ff8a), 1.3 * end));
                    self.sparks.lying(p, 0.7, Vec3::NEG_Z, Shape::Dashes(0.10), light(rgb(0xa6f070), 0.9));
                }
                ZoneKind::Cloud => {
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Glow, light(rgb(0xa6d94a), 0.5 * end));
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Dashes(0.04), light(rgb(0xa6d94a), 0.6 * end));
                    if self.dice.unit() < 0.25 {
                        let q = p + self.dice.flat() * r * 0.8 + Vec3::Y * 0.2;
                        self.sparks.mote(q, Vec3::Y * 0.5, 1.0, 0.35, light(rgb(0xa6d94a), 0.4), 0.0, Shape::Glow);
                    }
                }
                ZoneKind::Whirl => {
                    for n in 0..5 {
                        let a = time * (3.0 + n as f32) + n as f32 * 1.3;
                        let d = vec3(a.sin(), 0.0, a.cos());
                        let size = r * (1.0 - 0.17 * n as f32);
                        self.sparks.lying(p + Vec3::Y * 0.02 * n as f32, size, d, Shape::Slash(0.2), light(rgb(0x5aa8ff), 1.0 * end));
                    }
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.02), light(rgb(0xbfe0ff), 0.9 * end));
                    self.sparks.lying(p, 1.0, Vec3::NEG_Z, Shape::Glow, cover(rgb(0x0a1a3a), 0.8 * end));
                    self.lamp(p + Vec3::Y, r, light(rgb(0x5aa8ff), 0.8 * end));
                }
                ZoneKind::Wall => {
                    let to = place(z.to).with_y(0.14);
                    let n = ((to - p).length() / 0.62).round().max(1.0) as usize;
                    let along = turn_to(z.to - z.pos);
                    for i in 0..=n {
                        let at = p.lerp(to, i as f32 / n as f32).with_y(0.0);
                        let size = end * (1.0 + 0.3 * ((i * 7 + z.id as usize) % 5) as f32 / 4.0);
                        self.props.wall_stone(&mut self.stage, stand(at, along + PI / 2.0, size.max(0.05)), i as u32 + z.id);
                    }
                    self.sparks.quad((p + to) / 2.0, (to - p).with_y(0.0).normalize_or(Vec3::X).cross(Vec3::Y) * 0.6, (to - p) / 2.0, Shape::Strip(0.0), light(rgb(0x54e0d0), 0.6 * end));
                }
                ZoneKind::Blast => {
                    let c = z.by.map_or(GOLD, |i| kind_glow(s.heroes[i as usize].kind));
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.03), light(OURS, 0.6 + 0.8 * k));
                    self.sparks.lying(p, r * k, Vec3::NEG_Z, Shape::Glow, light(c, 0.8 * k));
                }
                ZoneKind::Bush => {
                    self.props.bush(&mut self.stage, stand(p.with_y(0.0), odd * 6.0, 1.0), time, (r * end).max(0.05));
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.03), light(OURS, 0.9 * end));
                }
                ZoneKind::Water => {
                    self.sparks.lying(p, r * 1.08, Vec3::NEG_Z, Shape::Puddle(odd), cover(rgb(0x3f8fe0), 0.55 * end));
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.03), light(rgb(0xbfe0ff), 0.25 * end));
                }
                ZoneKind::Needles => {
                    for n in 0..9 {
                        let a = n as f32 * 2.4 + odd * 6.0;
                        let q = p + vec3(a.sin(), 0.0, a.cos()) * r * ((n as f32 + 0.5) / 9.0).sqrt();
                        self.sparks.quad(q + Vec3::Y * 0.16, Vec3::X * 0.05, vec3(a.cos() * 0.1, 0.2, 0.0), Shape::Petal, light(rgb(0xff9ab8), 1.5 * end));
                    }
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Dashes(0.05), light(rgb(0xff7aa0), 0.7 * end));
                }
                ZoneKind::Web => {
                    for n in 0..4 {
                        let a = n as f32 * 0.785 + odd;
                        let d = vec3(a.sin(), 0.0, a.cos()) * r;
                        self.sparks.quad(p, d.cross(Vec3::Y).normalize() * 0.035, d, Shape::Petal, cover(rgb(0xf0ecff), 0.8 * end));
                    }
                    for n in 1..4 {
                        self.sparks.lying(p, r * n as f32 / 3.0, Vec3::NEG_Z, Shape::Ring(0.10 / n as f32), cover(rgb(0xf0ecff), 0.6 * end));
                    }
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Dashes(0.04), light(DANGER, 0.6 * end));
                }
                ZoneKind::Bell => {
                    let iron = z.by.is_some_and(|i| s.heroes[i as usize].form == 2);
                    self.props.bell(&mut self.stage, stand(p.with_y(0.0), 0.0, 1.0), time, self.bell, iron);
                    self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.02), light(OURS, 0.9));
                    self.lamp(p + Vec3::Y, 3.5, light(rgb(0xf2c14e), 0.4 + self.bell));
                }
                ZoneKind::Rain => {
                    for _ in 0..3 {
                        let q = self.focus + self.dice.flat() * 8.0 * self.dice.unit().sqrt() + Vec3::Y * 7.0;
                        self.sparks.mote(q, Vec3::NEG_Y * 20.0, 0.32, 0.16, light(rgb(0xffb0c8), 1.4), 0.0, Shape::Glow);
                    }
                }
            }
        }
    }

    fn fire(&mut self, p: Vec3, r: f32, k: f32, paint: Paint, hostile: bool) {
        if hostile {
            self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Disc, light(DANGER, 0.7 * k));
            self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.08), light(DANGER, 0.9 * k));
        } else {
            self.sparks.lying(p, r, Vec3::NEG_Z, Shape::Ring(0.03), light(OURS, 0.28 * k));
        }
        self.sparks.lying(p, r * 1.2, Vec3::NEG_Z, Shape::Glow, light(paint, 0.7 * k));
        if self.dice.unit() < 0.25 + r * 0.25 {
            let q = p + self.dice.flat() * r * self.dice.range(0.0, 0.9);
            let v = Vec3::Y * self.dice.range(0.8, 2.0);
            self.sparks.mote(q, v, 0.5, 0.24, light(paint, 1.0 * k), 0.0, Shape::Glow);
        }
        self.lamp(p + Vec3::Y * 0.6, r + 1.6, light(paint, 0.6 * k));
    }

    /// Doors, and what there is to walk up to.
    fn room_scene(&mut self, s: &Sim, me: usize, dt: f32) {
        let time = self.time;
        let r = &s.run;
        let open = !r.doors.is_empty();
        self.doors_open = (self.doors_open + if open { dt * 1.6 } else { -dt * 4.0 }).clamp(0.0, 1.0);
        let centre = {
            let n = s.room.chambers.len().max(1) as f32;
            s.room.chambers.iter().map(|c| place(c.at)).sum::<Vec3>() / n
        };
        // On the way out a door stays where the hero went.
        for (n, d) in r.doors.iter().enumerate() {
            let at = place(d.at);
            let face = (centre - at).with_y(0.0).normalize_or(Vec3::Z);
            let turn = face.x.atan2(face.z) * 0.6;
            let (orb, paint) = match (d.kind, d.reward) {
                _ if d.hidden => (Orb::Hidden, rgb(0x9a90a8)),
                (RoomKind::Fight, Reward::Gift(s)) => (Orb::Spirit(s as u8), rgb(SPIRIT_COLORS[s as usize])),
                (RoomKind::Fight, Reward::Relic) => (Orb::Relic, GOLD),
                (RoomKind::Fight, Reward::Life) => (Orb::Life, rgb(0x7fe88a)),
                (RoomKind::Fight, Reward::Art) => (Orb::Art, rgb(0xffe0a0)),
                (RoomKind::Fight, Reward::Improve) => (Orb::Improve, rgb(0xfff0c0)),
                (RoomKind::Fight, _) => (Orb::Marrow, rgb(0xe8d8b0)),
                (RoomKind::Elite, _) => (Orb::Elite, rgb(0xff6a4a)),
                (RoomKind::Rest, _) => (Orb::Rest, rgb(0xffa050)),
                (RoomKind::Shop, _) => (Orb::Shop, GOLD),
                (RoomKind::Event, _) => (Orb::Event, rgb(0xb0a0ff)),
                (RoomKind::Boss, _) => (Orb::Boss, rgb(0xff3a3a)),
            };
            let back = at - face * 0.75;
            let k = ease(self.doors_open);
            self.props.door(&mut self.stage, stand(back, turn, 1.0), time, k, paint, r.world.min(3));
            self.props.orb(&mut self.stage, stand(back + Vec3::Y * (1.35 + 0.08 * (time * 2.0 + n as f32).sin()), turn + (time * 0.8).sin() * 0.3, k.max(0.05)), time, orb);
            // What the fight asks for hangs above what it pays.
            let goal = match d.goal {
                _ if d.hidden => None,
                Goal::None => None,
                Goal::Hold => Some(Orb::Hold),
                Goal::Nests => Some(Orb::Nests),
                Goal::Light => Some(Orb::Light),
                Goal::Hunt => Some(Orb::Hunt),
                Goal::Quiet => Some(Orb::Quiet),
            };
            if let Some(goal) = goal {
                self.props.orb(&mut self.stage, stand(back + Vec3::Y * 2.75, turn, (0.7 * k).max(0.05)), time, goal);
            }
            self.sparks.facing(back + Vec3::Y * 1.3, 1.5, Shape::Glow, light(paint, 0.35 * k));
            let p = at.with_y(0.14);
            self.sparks.lying(p, 1.0, Vec3::NEG_Z, Shape::Dashes(0.09), light(paint, 1.0 * k));
            if r.leaving.0 == n as u8 && r.leaving.1 > 0 {
                self.sparks.lying(p, 1.0, Vec3::NEG_Z, Shape::Warning((r.leaving.1 as f32 / 16.0).min(1.0)), light(paint, 1.2));
            }
            self.lamp(at + Vec3::Y * 1.2, 3.8, light(paint, 1.0 * k));
        }
        if r.entrance {
            self.props.rope(&mut self.stage, stand(place(s.room.start) + vec3(-2.3, 0.0, 0.3), 0.4, 1.0), time);
        }
        for station in &r.stations {
            let at = place(station.at);
            let used = station.offers[me].is_none();
            let root = stand(at, 0.0, 1.0);
            match station.place {
                Place::Fire => {
                    self.props.fire(&mut self.stage, root, time);
                    if self.dice.unit() < 0.5 {
                        let p = at + self.dice.flat() * 0.2 + Vec3::Y * 0.4;
                        let v = Vec3::Y * self.dice.range(1.0, 2.2);
                        self.sparks.mote(p, v, 0.7, 0.22, light(rgb(0xff9a40), 1.1), 0.0, Shape::Glow);
                    }
                    self.lamp(at + Vec3::Y * 0.8, 6.5, light(rgb(0xff9a40), 1.5 + 0.15 * (time * 9.0).sin()));
                }
                Place::Merchant => {
                    self.props.merchant(&mut self.stage, root, time);
                    self.lamp(at + vec3(0.6, 1.6, 0.6), 5.0, light(GOLD, 1.2));
                }
                Place::Shrine(e) => {
                    self.props.shrine(&mut self.stage, root, time, e);
                    self.lamp(at + Vec3::Y * 1.4, 5.0, light(rgb(0xc8b8ff), 0.9));
                }
                Place::Nerve => {
                    if used {
                        continue;
                    }
                    let beat = self.mood.beat.x;
                    self.props.nerve(&mut self.stage, root, time, beat);
                    self.lamp(at + Vec3::Y * 0.8, 3.5, light(rgb(0xffb0e0), 0.6 + beat));
                }
                Place::Omen => {
                    self.props.omen(&mut self.stage, root, time);
                    self.lamp(at + Vec3::Y * 1.4, 5.0, light(rgb(0xc8b8ff), if used { 0.3 } else { 1.1 }));
                }
                Place::Gift => {
                    // The spirit of the first card waits for whoever hasn't chosen yet.
                    let offer = station.offers.iter().skip(me).chain(&station.offers).flatten().next();
                    let Some(spirit) = offer.and_then(|o| o.cards.iter().find_map(|c| match c.0 {
                        Card::Gift(g, _) => Some(g.gift.info().spirit),
                        _ => None,
                    })) else {
                        continue;
                    };
                    self.props.spirit(&mut self.stage, root, time, spirit as u8);
                    self.lamp(at + Vec3::Y * 1.4, 5.0, light(rgb(SPIRIT_COLORS[spirit as usize]), 1.1));
                }
            }
            if !used && matches!(r.phase, Phase::Begin | Phase::Clear) {
                self.sparks.lying(at.with_y(0.13), 2.0, Vec3::NEG_Z, Shape::Dashes(0.035), light(BONE, 0.8));
            }
        }
        // Point the way when no door is in sight.
        let h = &s.heroes[me];
        if matches!(r.phase, Phase::Begin | Phase::Clear) && h.alive() && h.offers.is_empty() && !r.doors.is_empty() {
            let here = self.acts[me].at;
            let to = r.doors.iter().map(|d| place(d.at)).sum::<Vec3>() / r.doors.len() as f32;
            let away = (to - here).with_y(0.0);
            if away.length() > 7.0 {
                let d = away.normalize();
                let k = 0.7 + 0.3 * (time * 5.0).sin();
                self.sparks.lying(here.with_y(0.16) + d * 1.8, 0.4, d, Shape::Arrow, light(GOLD, k * 1.2));
            }
        }
        // The heart opens after the last fight.
        if matches!(r.phase, Phase::Song | Phase::Won) {
            let p = place(math::v(0, 2_500)) + Vec3::Y * 1.5;
            let c = if r.ending == 2 { rgb(0xffe0a0) } else { rgb(0xff6a60) };
            self.sparks.facing(p, 5.0, Shape::Glow, light(c, 0.8));
            self.lamp(p, 10.0, light(c, 1.6));
            if self.dice.unit() < 0.6 {
                let v = self.dice.flat() * 0.8 + Vec3::Y * 1.2;
                self.sparks.mote(p, v, 2.2, 0.16, light(c, 1.6), -0.3, Shape::Glow);
            }
        }
        if s.heroes.iter().any(|h| h.has(Relic::CrackedLantern)) && self.quality > 0 {
            // It is carried lit.
            let at = self.acts[me].at;
            self.lamp(at + Vec3::Y * 1.5, 5.5, light(GOLD, 0.25));
        }
    }

    /// What floats in the air of each world.
    fn air(&mut self, world: usize, dt: f32) {
        let (paint, count, size) = match world {
            0 => (rgb(0xffe08a), 22, 0.11),
            1 => (rgb(0xe8e0ff), 34, 0.09),
            2 => (rgb(0xd0e060), 18, 0.15),
            _ => (rgb(0xff7060), 26, 0.13),
        };
        let beat = self.mood.beat.x;
        let (count, size) = [(count, size), (count, size), (count * 2, size * 0.85), (count * 4, size * 0.7)][self.quality.min(3) as usize];
        for n in 0..count {
            let k = n as f32;
            let (sx, sz) = ((k * 12.9898).sin() * 43758.547 % 1.0, (k * 78.233).sin() * 12543.123 % 1.0);
            let wander = self.time * 0.25;
            // The wind in the Lungs goes back and forth like breath.
            let wind = if world == 1 { (self.time * 0.55).sin() * 2.2 } else { 0.0 };
            // They belong to the room, not to the camera, so they wrap around it.
            let wrap = |v: f32, span: f32, c: f32| (v - c).rem_euclid(span) + c - span / 2.0;
            let x = wrap(sx * 9.0 + (wander + k).sin() * 1.2 + wind, 18.0, self.focus.x);
            let z = wrap(sz * 13.0 + (wander * 0.8 + k * 1.3).cos() * 1.2, 26.0, self.focus.z);
            let y = 1.1 + 0.8 * (wander * 1.7 + k * 2.0).sin();
            let blink = (self.time * 1.4 + k * 2.7).sin().max(0.0) + if world == 3 { beat * 0.6 } else { 0.0 };
            self.sparks.facing(vec3(x, y, z), size, Shape::Glow, light(paint, 1.2 * blink));
        }
        // Daylight falls through the cracks of the shell. Further in it is light from the veins above.
        if self.quality > 0 {
            let (paint, strong) = [(rgb(0xffe8b8), 0.30), (rgb(0xb8c8ff), 0.24), (rgb(0xd8e070), 0.16), (rgb(0xff7a68), 0.20)][world.min(3)];
            for n in 0..[0, 3, 4, 6][self.quality.min(3) as usize] {
                let k = n as f32;
                let x = (self.focus.x / 9.0).round() * 9.0 + (k - 1.5) * 5.5 - if n > 3 { 19.0 } else { 0.0 };
                let z = (self.focus.z / 11.0).round() * 11.0 + ((k * 2.7).sin()) * 5.0 - 3.0;
                let lean = vec3(0.35, 1.0, -0.25) * 4.2;
                let c = light(paint, strong * (0.85 + 0.15 * (self.time * 0.5 + k).sin() + if world == 3 { 0.5 * beat } else { 0.0 }));
                self.sparks.quad(vec3(x, 3.4, z), self.sparks.right * (1.2 + 0.5 * (k * 1.9).sin()), lean, Shape::Shaft((k * 0.37).fract()), c);
            }
        }
        let _ = dt;
    }
}
