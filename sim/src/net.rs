//! Keeps the phones of one match in step.
//!
//! One phone, the leader, collects everyone's inputs and numbers them into frames, 20 a second. Every phone, the leader
//! included, plays the same frames. All phones have the whole match, so when the leader leaves, another carries on from
//! the longest list of frames, and someone who comes back plays the list from the start at full speed.
//!
//! Messages must arrive complete and in order between two phones that are linked, which WebRTC data channels do.

use crate::sim::*;
use serde::{Deserialize, Serialize};

/// Silence after which a bot takes over someone's hero.
const QUIET_MS: u64 = 4_000;
/// Silence of the leader after which the next phone takes over.
const LEADER_QUIET_MS: u64 = 2_500;
const WAIT_MS: u64 = 3_000;
const HASH_EVERY: usize = 100;
/// Frames behind at which a phone stops hurrying smoothly and jumps ahead.
const JUMP: usize = 20;

/// Frames as runs: a frame and how many times it comes in a row. Most frames are like the one before.
pub type Log = Vec<(Frame, u32)>;

pub fn pack(frames: &[Frame]) -> Log {
    let mut out: Log = vec![];
    for f in frames {
        match out.last_mut() {
            Some((last, n)) if last == f => *n += 1,
            _ => out.push((*f, 1)),
        }
    }
    out
}

/// At most as many frames as six hours of play, whatever a broken message says.
pub fn unpack(log: &Log) -> Vec<Frame> {
    let mut out = vec![];
    for (f, n) in log {
        let room = 432_000 - out.len().min(432_000);
        out.extend(std::iter::repeat_n(*f, (*n as usize).min(room)));
    }
    out
}

/// A run to go on with later.
#[derive(Serialize, Deserialize)]
struct Saved {
    setup: Setup,
    log: Log,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Msg {
    Input(Input),
    Frame { epoch: u32, n: u32, frame: Frame },
    /// The sender leads from now on and has this many frames.
    Takeover { epoch: u32, have: u32 },
    /// The answer: how many frames the sender has, and those the new leader hasn't.
    Have { epoch: u32, count: u32, extra: Log },
    Rejoin,
    Welcome { epoch: u32, frames: Log },
    /// The receiver has an old leader or a different match state, and must rejoin.
    Stale { epoch: u32 },
    Hash { tick: u32, hash: u64 },
    Ping,
    Away,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Playing,
    /// Leading, but still collecting frames the others have.
    TakingOver { since: u64, waiting: [bool; SEATS], counts: [u32; SEATS] },
    /// Asked for the whole match.
    Rejoining { since: u64, refused: bool },
    /// The others play on without this phone.
    Lost,
}

pub struct Session {
    setup: Setup,
    pub me: u8,
    /// Phones with an open connection. This one counts as linked.
    linked: [bool; SEATS],
    /// Slots played by a person right now.
    people: [bool; SEATS],
    leader: u8,
    epoch: u32,
    state: State,
    log: Vec<Frame>,
    sim: Sim,
    before: Sim,
    events: Vec<Event>,
    pending: [Input; SEATS],
    last_sent: Input,
    last_update: u64,
    progress: u64,
    heard: [u64; SEATS],
    last_ping: u64,
    hashes: Vec<u64>,
    away: bool,
    /// Only counts while no other phone is here.
    pub paused: bool,
    pub desyncs: u32,
    /// Counts jumps in time, after which pictures shouldn't glide from the old positions.
    pub jumps: u32,
    out: Vec<(u8, Vec<u8>)>,
}

impl Session {
    pub fn new(setup: Setup, me: u8, people: [bool; SEATS], leader: u8, now: u64) -> Self {
        let sim = Sim::new(setup);
        Session {
            setup,
            me,
            linked: people,
            people,
            leader,
            epoch: 0,
            state: State::Playing,
            log: vec![],
            before: sim.clone(),
            sim,
            events: vec![],
            pending: [Input::default(); SEATS],
            last_sent: Input::default(),
            last_update: now,
            progress: 0,
            heard: [now; SEATS],
            last_ping: now,
            hashes: vec![],
            away: false,
            paused: false,
            desyncs: 0,
            jumps: 0,
            out: vec![],
        }
    }

    /// For someone who reloaded the page: gets the match so far from the others.
    pub fn back(setup: Setup, me: u8, linked: [bool; SEATS], now: u64) -> Self {
        let mut s = Self::new(setup, me, linked, me, now);
        s.rejoin(now);
        s
    }

    /// The whole run so far, to go on with after the page was closed.
    pub fn save(&self) -> Vec<u8> {
        postcard::to_stdvec(&Saved { setup: self.setup, log: pack(&self.log) }).expect("runs can always be written")
    }

    /// Goes on with a saved run alone. Plays all of it again, which takes a moment.
    pub fn load(bytes: &[u8], me: u8, now: u64) -> Option<Self> {
        let saved: Saved = postcard::from_bytes(bytes).ok()?;
        saved.setup.picks.get(me as usize)?.as_ref()?;
        let mut people = [false; SEATS];
        people[me as usize] = true;
        let mut s = Self::new(saved.setup, me, people, me, now);
        s.log = unpack(&saved.log);
        Some(s)
    }

    /// Frames still to be played again before the run goes on.
    pub fn behind(&self) -> usize {
        self.log.len() - self.sim.tick as usize
    }

    pub fn setup(&self) -> &Setup {
        &self.setup
    }

    pub fn alone_here(&self) -> bool {
        self.alone()
    }

    pub fn sim(&self) -> &Sim {
        &self.sim
    }

    /// The state one tick earlier, and how far between the two the picture should be, from 0 to 1.
    pub fn before(&self) -> (&Sim, f32) {
        (&self.before, (self.progress as f32 / TICK_MS as f32).min(1.0))
    }

    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    pub fn take_messages(&mut self) -> Vec<(u8, Vec<u8>)> {
        std::mem::take(&mut self.out)
    }

    pub fn is_person(&self, slot: u8) -> bool {
        self.people[slot as usize]
    }

    pub fn is_leader(&self) -> bool {
        self.leader == self.me && self.state == State::Playing
    }

    pub fn lost(&self) -> bool {
        self.state == State::Lost
    }

    pub fn waiting(&self) -> bool {
        !matches!(self.state, State::Playing | State::Lost)
    }

    fn alone(&self) -> bool {
        (0..SEATS).all(|i| i == self.me as usize || !self.linked[i])
    }

    fn send(&mut self, to: u8, msg: &Msg) {
        if to != self.me && self.linked[to as usize] {
            self.out.push((to, postcard::to_stdvec(msg).expect("messages can always be written")));
        }
    }

    fn send_all(&mut self, msg: &Msg) {
        for i in 0..SEATS as u8 {
            self.send(i, msg);
        }
    }

    /// What this phone's player did since the last call.
    pub fn input(&mut self, input: Input) {
        self.away = false;
        if self.leader == self.me {
            self.pending[self.me as usize].merge(input);
        } else if input != self.last_sent || input.act != 0 || input.pick != 0 {
            self.last_sent = input;
            self.send(self.leader, &Msg::Input(input));
        }
    }

    /// The page is hidden, so this phone will stop running at any moment.
    pub fn hide(&mut self, now: u64) {
        if self.alone() || self.state == State::Lost {
            return;
        }
        self.away = true;
        self.send_all(&Msg::Away);
        if self.leader == self.me {
            // The others carry on at once. This phone catches up with them when it is back.
            self.state = State::Rejoining { since: now, refused: false };
        }
    }

    pub fn show(&mut self, now: u64) {
        self.away = false;
        self.heard = [now; SEATS];
        if matches!(self.state, State::Rejoining { .. }) {
            self.rejoin(now);
        }
    }

    fn rejoin(&mut self, now: u64) {
        self.state = State::Rejoining { since: now, refused: false };
        self.send_all(&Msg::Rejoin);
    }

    pub fn peer_left(&mut self, slot: u8, now: u64) {
        self.linked[slot as usize] = false;
        self.people[slot as usize] = false;
        self.pending[slot as usize] = Input::default();
        if let State::TakingOver { waiting, .. } = &mut self.state {
            waiting[slot as usize] = false;
        }
        if slot == self.leader {
            self.leader_gone(now, 0);
        }
    }

    pub fn peer_joined(&mut self, slot: u8, now: u64) {
        self.linked[slot as usize] = true;
        self.heard[slot as usize] = now;
        if matches!(self.state, State::Rejoining { .. }) {
            self.send(slot, &Msg::Rejoin);
        }
    }

    /// The first person still here takes over. Later ones wait longer, in case the first is gone too.
    fn leader_gone(&mut self, now: u64, quiet: u64) {
        if self.state != State::Playing || self.away {
            return;
        }
        let ahead = (0..self.me as usize).filter(|i| self.linked[*i] && *i != self.leader as usize).count() as u64;
        if quiet >= ahead * LEADER_QUIET_MS {
            self.take_over(now);
        }
    }

    fn take_over(&mut self, now: u64) {
        if self.leader != self.me {
            self.people[self.leader as usize] = false;
        }
        self.people[self.me as usize] = true;
        self.epoch += 1;
        let old = std::mem::replace(&mut self.leader, self.me);
        let mut waiting = self.linked;
        waiting[self.me as usize] = false;
        waiting[old as usize] = false;
        self.state = State::TakingOver { since: now, waiting, counts: [u32::MAX; SEATS] };
        self.pending = [Input::default(); SEATS];
        self.heard = [now; SEATS];
        self.send_all(&Msg::Takeover { epoch: self.epoch, have: self.log.len() as u32 });
    }

    pub fn receive(&mut self, from: u8, bytes: &[u8], now: u64) {
        let Ok(msg) = postcard::from_bytes::<Msg>(bytes) else { return };
        if from as usize >= SEATS || from == self.me || self.state == State::Lost {
            return;
        }
        let f = from as usize;
        self.heard[f] = now;
        let leading = self.leader == self.me && !matches!(self.state, State::Rejoining { .. });
        match msg {
            Msg::Input(input) => {
                if leading {
                    self.people[f] = true;
                    self.pending[f].merge(input);
                }
            }
            Msg::Ping => {
                if leading {
                    self.people[f] = true;
                }
            }
            Msg::Away => {
                self.people[f] = false;
                self.pending[f] = Input::default();
                if from == self.leader {
                    self.leader_gone(now, 0);
                }
            }
            Msg::Frame { epoch, n, frame } => {
                // After a broken connection both sides may lead. The later epoch wins, then the lower slot.
                let both = self.leader == self.me && epoch == self.epoch && self.me < from;
                if epoch < self.epoch || (both && self.state == State::Playing) {
                    self.send(from, &Msg::Stale { epoch: self.epoch });
                } else if epoch > self.epoch || from != self.leader || n as usize > self.log.len() {
                    if self.state == State::Playing {
                        self.rejoin(now);
                    }
                } else if n as usize == self.log.len() && self.state == State::Playing {
                    self.log.push(frame);
                }
            }
            Msg::Takeover { epoch, have } => {
                if epoch < self.epoch || (epoch == self.epoch && from >= self.leader) {
                    self.send(from, &Msg::Stale { epoch: self.epoch });
                    return;
                }
                let led = self.leader == self.me;
                self.epoch = epoch;
                self.people[self.leader as usize] &= led;
                self.leader = from;
                self.last_sent = Input::default();
                if led || matches!(self.state, State::Rejoining { .. }) {
                    // Frames only this phone has would lead to a different match.
                    self.rejoin(now);
                    return;
                }
                let extra = self.log.get(have as usize..).unwrap_or_default().to_vec();
                let extra = pack(&extra);
                self.send(from, &Msg::Have { epoch, count: self.log.len() as u32, extra });
            }
            Msg::Have { epoch, count, extra } => {
                let State::TakingOver { waiting, counts, .. } = &mut self.state else { return };
                if epoch != self.epoch {
                    return;
                }
                let extra = unpack(&extra);
                waiting[f] = false;
                counts[f] = count;
                let start = count as usize - extra.len().min(count as usize);
                if start <= self.log.len() {
                    let known = self.log.len() - start;
                    self.log.extend(extra.into_iter().skip(known));
                }
            }
            Msg::Rejoin => {
                if leading && self.state == State::Playing {
                    self.people[f] = true;
                    self.pending[f] = Input::default();
                    self.send(from, &Msg::Welcome { epoch: self.epoch, frames: pack(&self.log) });
                } else if self.leader != self.me && self.leader != from && self.state == State::Playing {
                    // Someone else leads; that phone answers if the two are linked.
                    self.send(from, &Msg::Stale { epoch: 0 });
                }
            }
            Msg::Welcome { epoch, frames } => {
                if matches!(self.state, State::Rejoining { .. }) && epoch >= self.epoch {
                    self.epoch = epoch;
                    self.leader = from;
                    self.state = State::Playing;
                    self.last_sent = Input::default();
                    self.sim = Sim::new(self.setup);
                    self.before = self.sim.clone();
                    self.log = unpack(&frames);
                    self.hashes.clear();
                    self.progress = 0;
                }
            }
            Msg::Stale { epoch } => match &mut self.state {
                State::Rejoining { refused, .. } => *refused = true,
                _ if epoch >= self.epoch => {
                    self.epoch = epoch;
                    self.rejoin(now);
                }
                _ => {}
            },
            Msg::Hash { tick, hash } => {
                let n = tick as usize / HASH_EVERY;
                if leading && n > 0 && self.hashes.get(n - 1).is_some_and(|h| *h != hash) {
                    self.desyncs += 1;
                    self.send(from, &Msg::Stale { epoch: self.epoch });
                }
            }
        }
    }

    pub fn update(&mut self, now: u64) {
        let gap = now.saturating_sub(self.last_update);
        self.last_update = now;
        if self.away {
            return;
        }
        if self.alone() {
            // Nobody to wait for. A pause of this phone pauses the match.
            if !matches!(self.state, State::Playing | State::Lost) {
                self.epoch += 1;
                self.state = State::Playing;
            }
            self.leader = self.me;
            self.people = [false; SEATS];
            self.people[self.me as usize] = true;
            if self.behind() > JUMP {
                self.follow(gap);
                return;
            }
            if self.paused {
                return;
            }
            return self.lead(gap.min(100), now);
        }
        if gap > 1_500 {
            // This phone was asleep, so silence from the others means nothing yet.
            self.heard = [now; SEATS];
            if self.leader == self.me && self.state == State::Playing {
                self.rejoin(now);
            }
        }
        if now.saturating_sub(self.last_ping) >= 1_000 {
            self.last_ping = now;
            let asking = matches!(self.state, State::Rejoining { .. });
            self.send_all(if asking { &Msg::Rejoin } else { &Msg::Ping });
        }
        match self.state {
            State::Lost => {}
            State::Rejoining { since, refused } => {
                if now.saturating_sub(since) > WAIT_MS {
                    if refused {
                        self.state = State::Lost;
                    } else {
                        self.take_over(now);
                    }
                }
            }
            State::TakingOver { since, waiting, counts } => {
                if waiting != [false; SEATS] && now.saturating_sub(since) < 1_000 {
                    return;
                }
                self.state = State::Playing;
                for (i, count) in counts.into_iter().enumerate() {
                    for n in count as usize..self.log.len() {
                        self.send(i as u8, &Msg::Frame { epoch: self.epoch, n: n as u32, frame: self.log[n] });
                    }
                }
            }
            State::Playing if self.leader == self.me => {
                for i in 0..SEATS {
                    if i != self.me as usize && now.saturating_sub(self.heard[i]) > QUIET_MS {
                        self.people[i] = false;
                    }
                }
                self.lead(gap.min(250), now);
            }
            State::Playing => {
                self.follow(gap);
                let quiet = now.saturating_sub(self.heard[self.leader as usize]);
                if quiet > LEADER_QUIET_MS && !self.sim.over() {
                    self.leader_gone(now, quiet - LEADER_QUIET_MS);
                }
            }
        }
    }

    fn lead(&mut self, gap: u64, _now: u64) {
        self.progress += gap;
        while self.progress >= TICK_MS as u64 && !self.sim.over() {
            // After a takeover there may be frames this phone hasn't played yet.
            if self.sim.tick as usize == self.log.len() {
                let mut frame = Frame::default();
                for i in 0..SEATS {
                    if self.people[i] {
                        frame.inputs[i] = self.pending[i];
                    } else {
                        frame.bots |= 1 << i;
                    }
                    self.pending[i] = self.pending[i].held();
                }
                let n = self.log.len() as u32;
                self.log.push(frame);
                self.send_all(&Msg::Frame { epoch: self.epoch, n, frame });
            }
            self.play_next();
            self.progress -= TICK_MS as u64;
        }
        self.progress = self.progress.min(TICK_MS as u64);
    }

    fn follow(&mut self, gap: u64) {
        let behind = self.log.len() - self.sim.tick as usize;
        if behind > JUMP {
            // A whole run is some 25,000 frames; some hundreds at a time keep the page responsive.
            for _ in 0..(behind - 2).min(500) {
                self.play_next();
                self.events.clear();
            }
            self.events.clear();
            self.jumps += 1;
            self.progress = 0;
            return;
        }
        // One frame in hand smooths out uneven arrival. With more, play a little faster.
        self.progress += gap + gap * behind.saturating_sub(2) as u64 / 8;
        while self.progress >= TICK_MS as u64 && (self.sim.tick as usize) < self.log.len() {
            self.play_next();
            self.progress -= TICK_MS as u64;
        }
        self.progress = self.progress.min(TICK_MS as u64);
    }

    fn play_next(&mut self) {
        let frame = self.log[self.sim.tick as usize];
        self.before.clone_from(&self.sim);
        self.sim.step(&frame);
        self.events.extend_from_slice(&self.sim.events);
        for i in 0..SEATS {
            if self.leader != self.me {
                self.people[i] = frame.bots & (1 << i) == 0;
            }
        }
        if (self.sim.tick as usize).is_multiple_of(HASH_EVERY) {
            let hash = self.sim.hash();
            self.hashes.push(hash);
            if self.leader != self.me {
                self.send(self.leader, &Msg::Hash { tick: self.sim.tick, hash });
            }
        }
    }
}
