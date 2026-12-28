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
/// Someone else leads but doesn't answer: after this long, the run is lost for this phone.
const LOST_MS: u64 = 12_000;
/// Six hours of frames, more than any run has. Keeps broken messages from filling the memory.
const MOST: usize = 432_000;
/// So many frames more, ten seconds, are clearly more of a match.
const CLEARLY: u32 = 200;
const TIMES_CORRECTED: u32 = 12;
const HASH_EVERY: usize = 100;
/// Frames behind at which a phone stops hurrying smoothly and jumps ahead.
const JUMP: usize = 20;
/// Frames played in one go to catch up. A whole run is some 25,000 frames; this many at a time keep the page responsive.
const AT_ONCE: usize = 250;

/// Frames as bytes. Most are like the one before, so only what changed is written: how many frames stay the same, then
/// a byte that says which seats changed, then for each of those what changed about its input.
pub type Log = Vec<u8>;

const BOTS: u8 = 8;
const MV: u8 = 1;
const ACT: u8 = 2;
const AIM: u8 = 4;
const PICK: u8 = 8;

pub fn pack(frames: &[Frame]) -> Log {
    let mut out: Log = vec![];
    let mut last = Frame::default();
    let mut same = 0u32;
    let count = |out: &mut Log, mut n: u32| {
        while n >= 128 {
            out.push(n as u8 | 128);
            n >>= 7;
        }
        out.push(n as u8);
    };
    for f in frames {
        if *f == last {
            same += 1;
            continue;
        }
        count(&mut out, same);
        same = 0;
        let seats: u8 = (0..SEATS).filter(|i| f.inputs[*i] != last.inputs[*i]).map(|i| 1 << i).sum();
        out.push(seats | if f.bots != last.bots { BOTS } else { 0 });
        if f.bots != last.bots {
            out.push(f.bots);
        }
        for (new, old) in f.inputs.iter().zip(&last.inputs).filter(|(new, old)| new != old) {
            let flag = |yes: bool, bit: u8| if yes { bit } else { 0 };
            out.push(
                flag(new.mv != old.mv, MV) | flag(new.act != old.act, ACT) | flag(new.aim != old.aim, AIM) | flag((new.pick, new.offer) != (old.pick, old.offer), PICK),
            );
            if new.mv != old.mv {
                out.extend([new.mv.0 as u8, new.mv.1 as u8]);
            }
            if new.act != old.act {
                out.push(new.act);
            }
            if new.aim != old.aim {
                out.extend([new.aim.0 as u8, new.aim.1 as u8]);
            }
            if (new.pick, new.offer) != (old.pick, old.offer) {
                out.push(new.pick);
                out.extend(new.offer.to_le_bytes());
            }
        }
        last = *f;
    }
    count(&mut out, same);
    out
}

/// At most as many frames as six hours of play, whatever a broken message says. Stops where the bytes make no sense.
pub fn unpack(log: &[u8]) -> Vec<Frame> {
    let mut out = vec![];
    let mut last = Frame::default();
    let mut bytes = log.iter().copied();
    let mut read = || -> Option<bool> {
        let (mut same, mut shift) = (0u64, 0);
        loop {
            let b = bytes.next()?;
            same |= ((b & 127) as u64) << shift;
            shift += 7;
            if b < 128 || shift > 28 {
                break;
            }
        }
        out.extend(std::iter::repeat_n(last, (same as usize).min(MOST - out.len())));
        let what = bytes.next()?;
        if what & BOTS != 0 {
            last.bots = bytes.next()?;
        }
        for i in (0..SEATS).filter(|i| what & (1 << i) != 0) {
            let input = &mut last.inputs[i];
            let changed = bytes.next()?;
            if changed & MV != 0 {
                input.mv = (bytes.next()? as i8, bytes.next()? as i8);
            }
            if changed & ACT != 0 {
                input.act = bytes.next()?;
            }
            if changed & AIM != 0 {
                input.aim = (bytes.next()? as i8, bytes.next()? as i8);
            }
            if changed & PICK != 0 {
                input.pick = bytes.next()?;
                input.offer = u16::from_le_bytes([bytes.next()?, bytes.next()?]);
            }
        }
        if out.len() < MOST {
            out.push(last);
        }
        Some(out.len() < MOST)
    };
    while read() == Some(true) {}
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
    /// The match so far, in parts: this one starts at frame `n`. The first part starts the receiver's match anew.
    /// `total` is how many frames there are in all.
    Welcome { epoch: u32, n: u32, total: u32, frames: Log },
    /// The receiver has an old leader or a different match state, and must rejoin.
    Stale { epoch: u32, have: u32 },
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
    /// How often this phone was told that its match is wrong.
    corrected: u32,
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
            corrected: 0,
            jumps: 0,
            out: vec![],
        }
    }

    /// For someone who reloaded the page: gets the match so far from the others. What this phone saved of the same run
    /// counts when nobody has more.
    pub fn back(setup: Setup, me: u8, linked: [bool; SEATS], saved: &[u8], now: u64) -> Self {
        let mut s = Self::new(setup, me, linked, me, now);
        if let Ok(old) = postcard::from_bytes::<Saved>(saved)
            && old.setup == setup
        {
            s.log = unpack(&old.log);
        }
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

    /// Channels between phones only take messages up to a certain size, so a long match goes in parts.
    fn send_log(&mut self, to: u8) {
        const PART: usize = 2_000;
        let mut n = 0;
        while n == 0 || n < self.log.len() {
            let end = (n + PART).min(self.log.len());
            let frames = pack(&self.log[n..end]);
            self.send(to, &Msg::Welcome { epoch: self.epoch, n: n as u32, total: self.log.len() as u32, frames });
            n += PART;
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

    fn have(&self) -> u32 {
        self.log.len() as u32
    }

    /// Whether this phone has clearly more of the match than one with `have` frames.
    fn longer_than(&self, have: u32) -> bool {
        self.have() > have.saturating_add(CLEARLY)
    }

    /// After a broken connection two phones may lead, each with a match of its own. Clearly more of a match wins, then
    /// the later epoch, then the lower slot.
    fn yields_to(&self, from: u8, epoch: u32, have: u32) -> bool {
        if self.longer_than(have) {
            return false;
        }
        have > self.have().saturating_add(CLEARLY) || (epoch, SEATS as u8 - from) > (self.epoch, SEATS as u8 - self.leader)
    }

    /// Tells a phone with another match to take this one.
    fn correct(&mut self, from: u8, epoch: u32) {
        if self.leader == self.me {
            self.epoch = self.epoch.max(epoch.saturating_add(1));
        }
        self.send(from, &Msg::Stale { epoch: self.epoch, have: self.have() });
    }

    pub fn receive(&mut self, from: u8, bytes: &[u8], now: u64) {
        let Ok(msg) = postcard::from_bytes::<Msg>(bytes) else { return };
        if from as usize >= SEATS || from == self.me || self.state == State::Lost {
            return;
        }
        let f = from as usize;
        // A leader that asks for the match doesn't lead any more, which counts as silence.
        if !(from == self.leader && matches!(msg, Msg::Rejoin)) {
            self.heard[f] = now;
        }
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
                if self.state != State::Playing {
                    // Whoever leads is settled by the messages of the takeover.
                } else if from == self.leader && epoch == self.epoch {
                    if n > self.have() {
                        self.rejoin(now);
                    } else if n == self.have() && self.log.len() < MOST {
                        self.log.push(frame);
                    }
                } else if self.yields_to(from, epoch, n.saturating_add(1)) {
                    self.rejoin(now);
                } else {
                    self.correct(from, epoch);
                }
            }
            Msg::Takeover { epoch, have } => {
                let led = self.leader == self.me;
                if led && self.longer_than(have) && matches!(self.state, State::Rejoining { .. }) {
                    // Nobody here has more of the match than this phone.
                    self.epoch = self.epoch.max(epoch);
                    return self.take_over(now);
                }
                // Those who only followed the last leader have the same match, and hand over what is missing.
                let later = epoch > self.epoch || (epoch == self.epoch && from < self.leader);
                if !(if led { self.yields_to(from, epoch, have) } else { later }) {
                    return self.correct(from, epoch);
                }
                self.epoch = self.epoch.max(epoch);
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
                    self.log.truncate(MOST);
                }
            }
            Msg::Rejoin => {
                if leading && self.state == State::Playing {
                    self.people[f] = true;
                    self.pending[f] = Input::default();
                    self.send_log(from);
                } else if self.leader == from {
                    self.people[f] = false;
                    self.leader_gone(now, 0);
                } else if self.leader != self.me && self.state == State::Playing {
                    // Someone else leads; that phone answers if the two are linked.
                    self.send(from, &Msg::Stale { epoch: 0, have: 0 });
                }
            }
            Msg::Welcome { epoch, n, frames, .. } if n > 0 => {
                if self.state == State::Playing && from == self.leader && epoch == self.epoch && n as usize == self.log.len() {
                    self.log.extend(unpack(&frames));
                    self.log.truncate(MOST);
                }
            }
            Msg::Welcome { epoch, total, frames, .. } => {
                if !matches!(self.state, State::Rejoining { .. }) {
                    return;
                }
                if self.leader == self.me && self.longer_than(total) {
                    self.epoch = self.epoch.max(epoch);
                    return self.take_over(now);
                }
                if epoch >= self.epoch || total > self.have().saturating_add(CLEARLY) {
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
            Msg::Stale { epoch, have } => {
                if let State::Rejoining { refused, .. } = &mut self.state {
                    *refused = true;
                } else if !self.longer_than(have) && (epoch >= self.epoch || have > self.have()) {
                    self.epoch = self.epoch.max(epoch);
                    self.corrected += 1;
                    if self.corrected > TIMES_CORRECTED {
                        // Something is wrong that playing it all again doesn't cure.
                        self.state = State::Lost;
                    } else {
                        self.rejoin(now);
                    }
                }
            }
            Msg::Hash { tick, hash } => {
                let n = tick as usize / HASH_EVERY;
                if leading && n > 0 && self.hashes.get(n - 1).is_some_and(|h| *h != hash) {
                    self.desyncs += 1;
                    self.send(from, &Msg::Stale { epoch: self.epoch, have: self.have() });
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
            if self.paused && self.behind() <= JUMP {
                return;
            }
            return self.lead(gap.min(100));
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
                let waited = now.saturating_sub(since);
                if !refused && waited > WAIT_MS {
                    self.take_over(now);
                } else if waited > LOST_MS {
                    self.state = State::Lost;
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
                self.lead(gap.min(250));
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

    fn lead(&mut self, gap: u64) {
        if self.behind() > JUMP {
            // After taking over or loading, there may be a lot to play first.
            return self.follow(gap);
        }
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
            for _ in 0..(behind - 2).min(AT_ONCE) {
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
