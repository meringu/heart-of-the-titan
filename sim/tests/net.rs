//! Several phones play one run over links with delays, while phones hide, vanish and come back.

use sim::{heroes::*, math::Rng, net::*, *};

const STEP: u64 = 16;

struct Phone {
    session: Session,
    /// The page runs: neither hidden nor closed.
    runs: bool,
    here: bool,
}

struct Net {
    setup: Setup,
    phones: Vec<Phone>,
    /// Messages under way: when they arrive, from, to, what. In order between two phones.
    way: Vec<(u64, u8, u8, Vec<u8>)>,
    delay: u64,
    now: u64,
    rng: Rng,
    thumbs: Vec<Input>,
}

fn setup(seed: u64, people: usize) -> Setup {
    let kinds = [Kind::Cairn, Kind::Thorn, Kind::Fern];
    let mut picks = [None; SEATS];
    for (p, kind) in picks.iter_mut().zip(kinds).take(people) {
        *p = Some(Pick { kind, form: 0, skin: 0, talents: [2; TALENTS], skill: 1 });
    }
    Setup { seed, picks, depth: 0, song: false, omen: None, first: false }
}

impl Net {
    fn new(seed: u64, count: usize, delay: u64) -> Self {
        let setup = setup(seed, count);
        let people = [0, 1, 2].map(|i| i < count);
        let phones =
            (0..count).map(|i| Phone { session: Session::new(setup, i as u8, people, 0, 0), runs: true, here: true }).collect();
        Net { setup, phones, way: vec![], delay, now: 0, rng: Rng::new(seed + 5), thumbs: vec![Input::default(); count] }
    }

    fn run(&mut self, ms: u64) {
        for _ in 0..ms / STEP {
            self.now += STEP;
            for i in 0..self.phones.len() {
                if !self.phones[i].runs {
                    continue;
                }
                // What a person does: a thumb that wanders, taps and picks.
                let t = &mut self.thumbs[i];
                *t = Input { mv: t.mv, ..Default::default() };
                match self.rng.below(24) {
                    0 => t.mv = (0, 0),
                    1..=6 => {
                        let n = |now: i8, by: i32| (now as i32 + by).clamp(-100, 100) as i8;
                        t.mv = (n(t.mv.0, self.rng.range(-40, 40)), n(t.mv.1, self.rng.range(-30, 45)));
                    }
                    7 => (t.act, t.aim) = (Input::CAST, (self.rng.range(-99, 99) as i8, 50)),
                    8 => t.act = Input::ULT,
                    9 => t.pick = 1 + self.rng.below(3) as u8,
                    _ => {}
                }
                let input = *t;
                let now = self.now;
                self.phones[i].session.input(input);
                self.phones[i].session.update(now);
                self.post(i);
            }
            let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.way).into_iter().partition(|m| m.0 <= self.now);
            self.way = later;
            for (_, from, to, bytes) in due {
                let p = &mut self.phones[to as usize];
                if p.here && p.runs {
                    p.session.receive(from, &bytes, self.now);
                    self.post(to as usize);
                } else if p.here {
                    // A hidden page gets its messages when it is shown.
                    self.way.push((self.now + STEP, from, to, bytes));
                }
            }
        }
    }

    fn post(&mut self, from: usize) {
        for (to, bytes) in self.phones[from].session.take_messages() {
            assert!(bytes.len() < 64_000, "a message of {} bytes", bytes.len());
            let at = self.now + self.delay + self.rng.below(30) as u64;
            // Not before the ones sent earlier.
            let before = self.way.iter().filter(|m| (m.1, m.2) == (from as u8, to)).map(|m| m.0).max().unwrap_or(0);
            self.way.push((at.max(before), from as u8, to, bytes));
        }
        self.way.sort_by_key(|m| m.0);
    }

    fn hide(&mut self, i: usize) {
        self.phones[i].session.hide(self.now);
        self.post(i);
        self.phones[i].runs = false;
    }

    fn show(&mut self, i: usize) {
        self.phones[i].runs = true;
        self.phones[i].session.show(self.now);
        self.post(i);
    }

    /// The page is closed. The others may notice at once, or only by the silence.
    fn close(&mut self, i: usize, noticed: bool) {
        (self.phones[i].runs, self.phones[i].here) = (false, false);
        self.way.retain(|m| m.1 != i as u8 && m.2 != i as u8);
        for j in 0..self.phones.len() {
            if noticed && self.phones[j].here {
                self.phones[j].session.peer_left(i as u8, self.now);
                self.post(j);
            }
        }
    }

    fn reload(&mut self, i: usize) {
        self.reload_with(i, &[]);
    }

    /// The link between two phones breaks, or comes back, while their pages stay open.
    fn link(&mut self, a: usize, b: usize, on: bool) {
        self.way.retain(|m| (m.1, m.2) != (a as u8, b as u8) && (m.1, m.2) != (b as u8, a as u8));
        for (i, j) in [(a, b), (b, a)] {
            if self.phones[i].runs {
                let s = &mut self.phones[i].session;
                if on { s.peer_joined(j as u8, self.now) } else { s.peer_left(j as u8, self.now) }
                self.post(i);
            }
        }
    }

    /// With what the phone had saved.
    fn reload_with(&mut self, i: usize, saved: &[u8]) {
        let mut linked = [false; SEATS];
        for (l, p) in linked.iter_mut().zip(&self.phones) {
            *l = p.here;
        }
        linked[i] = true;
        self.phones[i] = Phone { session: Session::back(self.setup, i as u8, linked, saved, self.now), runs: true, here: true };
        self.post(i);
        for j in (0..self.phones.len()).filter(|j| *j != i) {
            if self.phones[j].here {
                self.phones[j].session.peer_joined(i as u8, self.now);
                self.post(j);
            }
        }
    }

    /// All phones that are here play the same run, go on, and one of them leads.
    fn agree(&mut self) {
        self.run(9_000);
        let mut at = std::collections::BTreeMap::new();
        let from: Vec<u32> = self.phones.iter().map(|p| p.session.sim().tick).collect();
        let mut same = 0;
        for _ in 0..150 {
            self.run(STEP);
            for p in self.phones.iter().filter(|p| p.here && p.runs) {
                let s = p.session.sim();
                let hash = s.hash();
                same += (*at.entry(s.tick).or_insert(hash) == hash) as u32;
                assert_eq!(at[&s.tick], hash, "phones differ at tick {}", s.tick);
            }
        }
        assert!(same > 100);
        let here: Vec<&Phone> = self.phones.iter().filter(|p| p.here && p.runs).collect();
        assert_eq!(here.iter().filter(|p| p.session.is_leader()).count(), 1, "leaders: {:?}", here.iter().map(|p| (p.session.me, p.session.is_leader(), p.session.waiting(), p.session.lost(), p.session.sim().tick)).collect::<Vec<_>>());
        assert!(here.iter().all(|p| !p.session.lost() && !p.session.waiting() && p.session.desyncs == 0));
        for (p, from) in self.phones.iter().zip(from).filter(|(p, _)| p.here && p.runs) {
            assert!(p.session.sim().over() || p.session.sim().tick > from + 20, "stands still");
        }
    }

    fn tick(&self, i: usize) -> u32 {
        self.phones[i].session.sim().tick
    }
}

#[test]
fn phones_agree() {
    for (seed, count, delay) in [(1, 2, 20), (2, 3, 60), (3, 3, 250)] {
        let mut n = Net::new(seed, count, delay);
        n.run(20_000);
        n.agree();
        assert!(n.tick(0) > 500);
    }
}

#[test]
fn a_phone_hides_and_comes_back() {
    for who in 0..3 {
        for away in [1_000, 12_000] {
            let mut n = Net::new(10 + who as u64, 3, 40);
            n.run(8_000);
            n.hide(who);
            n.run(away);
            let before = n.tick((who + 1) % 3);
            assert!(before > 150 + away as u32 / 80, "the others play on: {before}");
            n.agree();
            n.show(who);
            n.agree();
            assert!((0..3).all(|i| n.phones[who].session.is_person(i)), "everyone plays their own hero again");
        }
    }
}

#[test]
fn the_leader_vanishes() {
    for noticed in [true, false] {
        let mut n = Net::new(20, 3, 50);
        n.run(8_000);
        n.close(0, noticed);
        n.agree();
        // The next one too.
        n.close(1, noticed);
        n.agree();
        // And back, by loading the page again.
        n.reload(0);
        n.agree();
        n.reload(1);
        n.agree();
        assert!(n.tick(1) > 600);
    }
}

#[test]
fn two_phones_leave_at_once() {
    for (a, b) in [(0, 1), (1, 2), (0, 2)] {
        let mut n = Net::new(30, 3, 30);
        n.run(6_000);
        n.close(a, false);
        n.close(b, false);
        n.agree();
        n.reload(b);
        n.agree();
    }
}

#[test]
fn everybody_hides_and_comes_back() {
    let mut n = Net::new(40, 3, 40);
    n.run(10_000);
    n.hide(0);
    n.run(3_000);
    n.hide(2);
    n.hide(1);
    n.run(20_000);
    for i in 0..3 {
        n.show(i);
        n.run(300);
    }
    n.agree();
    assert!(n.tick(0) > 250, "the run isn't lost: {}", n.tick(0));
}

#[test]
fn chaos() {
    for seed in 0..60 {
        let mut n = Net::new(100 + seed, 2 + seed as usize % 2, 20 + 20 * (seed % 12));
        let mut rng = Rng::new(seed);
        for _ in 0..8 {
            let time = rng.range(200, 5_000) as u64;
            n.run(time);
            let i = rng.below(n.phones.len() as u32) as usize;
            let others = n.phones.iter().enumerate().any(|(j, p)| j != i && p.runs);
            match (n.phones[i].here, n.phones[i].runs) {
                (false, _) => n.reload(i),
                (_, false) => n.show(i),
                _ if !others => {}
                _ if rng.below(2) == 0 => n.hide(i),
                _ => n.close(i, rng.below(2) == 0),
            }
        }
        for i in 0..n.phones.len() {
            if !n.phones[i].here {
                n.reload(i);
            } else if !n.phones[i].runs {
                n.show(i);
            }
            n.run(500);
        }
        n.agree();
    }
}

#[test]
fn a_long_run_is_saved_small_and_loaded_in_parts() {
    // One hero can't last that long with a thumb like this, so bots play the other two and the hero is helped up.
    let mut best: Option<(Vec<Frame>, u64)> = None;
    for seed in 0..12 {
        let setup = Setup { picks: setup(seed, 3).picks.map(|p| p.map(|p| Pick { skill: 2, talents: [5; TALENTS], ..p })), ..setup(seed, 3) };
        let mut s = Sim::new(setup);
        let (mut frames, mut rng, mut mv) = (vec![], Rng::new(seed), (0i8, 0i8));
        while !s.over() && s.tick < 40_000 {
            let mut f = Frame { bots: 6, ..Default::default() };
            // The thumb hardly ever rests.
            if rng.below(3) != 0 {
                mv = ((mv.0 as i32 + rng.range(-9, 9)).clamp(-14, 14) as i8, (mv.1 as i32 + rng.range(-9, 9)).clamp(-4, 4) as i8);
            }
            f.inputs[0] = Input { mv, act: if rng.below(30) == 0 { Input::AUTO | Input::ULT } else { 0 }, aim: (0, 0), pick: (rng.below(20) == 0) as u8, offer: 0 };
            s.step(&f);
            frames.push(f);
        }
        if best.as_ref().is_none_or(|b| b.0.len() < frames.len()) {
            best = Some((frames, seed));
        }
    }
    let (frames, _) = best.unwrap();
    assert!(frames.len() > 12_000, "only {}", frames.len());
    let bytes = pack(&frames);
    let small = bytes.len() * 25_000 / frames.len();
    println!("{} frames, {} bytes", frames.len(), bytes.len());
    assert!(small < 200_000, "{small} bytes for 25,000 frames");
    assert_eq!(unpack(&bytes), frames);
}

#[test]
fn alone_a_run_can_be_paused_saved_and_loaded() {
    let mut n = Net::new(50, 1, 0);
    n.run(30_000);
    let s = &mut n.phones[0].session;
    s.paused = true;
    let tick = s.sim().tick;
    n.run(5_000);
    assert_eq!(n.tick(0), tick);
    let s = &mut n.phones[0].session;
    let (hash, save) = (s.sim().hash(), s.save());
    assert!(Session::load(&save[..3], 0, 0).is_none() && Session::load(&save, 1, 0).is_none());
    let mut back = Session::load(&save, 0, n.now).unwrap();
    back.paused = true;
    assert_eq!(back.behind(), tick as usize);
    let mut updates = 0;
    while back.sim().tick < tick {
        let before = back.sim().tick;
        n.now += STEP;
        back.update(n.now);
        assert!(back.sim().tick - before <= 250, "too much at once");
        updates += 1;
        if back.behind() <= 20 {
            back.paused = false;
        }
        assert!(updates < 200);
    }
    // The last frames are played at the usual pace, and none is added before them.
    assert_eq!(back.sim().tick, tick);
    assert_eq!(back.sim().hash(), hash);
    // Another phone may join a run that was loaded.
    let mut n = Net::new(51, 2, 30);
    n.run(20_000);
    let save = n.phones[0].session.save();
    n.close(1, true);
    n.phones[0].session = Session::load(&save, 0, n.now).unwrap();
    n.reload(1);
    n.agree();
    assert!(n.tick(1) > 500);
}

#[test]
fn frames_survive_packing() {
    let mut rng = Rng::new(3);
    let mut frames = vec![];
    let mut f = Frame::default();
    for _ in 0..5_000 {
        match rng.below(6) {
            0 => f.bots = rng.below(8) as u8,
            1 => f.inputs[rng.below(3) as usize].mv = (rng.range(-128, 127) as i8, rng.range(-128, 127) as i8),
            2 => f.inputs[rng.below(3) as usize] = Input { act: rng.below(8) as u8, aim: (1, -1), pick: rng.below(16) as u8, offer: rng.below(700) as u16, mv: (0, 0) },
            _ => {}
        }
        frames.extend(std::iter::repeat_n(f, if rng.below(50) == 0 { 300 } else { 1 }));
    }
    let bytes = pack(&frames);
    assert_eq!(unpack(&bytes), frames);
    assert!(unpack(&pack(&[])).is_empty());
    // Broken messages neither panic nor fill the memory.
    for n in 0..2_000 {
        let junk: Vec<u8> = (0..rng.below(60)).map(|_| rng.roll() as u8).collect();
        assert!(unpack(&junk).len() <= 432_000, "{n}");
        let mut s = Session::new(setup(1, 2), 0, [true, true, false], 0, 0);
        s.receive(1, &junk, 10);
        s.update(100);
    }
}

#[test]
fn whoever_played_on_keeps_the_run() {
    // One phone sleeps for a minute, the link breaks, and it wakes with a match of its own.
    for sleeper in 0..2 {
        for early in [true, false] {
            let mut n = Net::new(60 + sleeper as u64, 2, 40);
            n.run(8_000);
            n.phones[sleeper].runs = false;
            n.run(20_000);
            n.link(0, 1, false);
            n.run(40_000);
            n.phones[sleeper].runs = true;
            if early {
                // It notices the broken link and plays alone for a while.
                n.phones[sleeper].session.peer_left(1 - sleeper as u8, n.now);
                n.run(4_000);
            }
            let had = n.tick(1 - sleeper);
            assert!(had > 900, "the other one played on: {had}");
            n.link(0, 1, true);
            n.agree();
            assert!(n.tick(sleeper) > had && n.tick(1 - sleeper) > had, "{had} became {}", n.tick(1 - sleeper));
        }
    }
}

#[test]
fn a_reload_never_restarts_the_run() {
    // Both reload at once, each with what it saved.
    let mut n = Net::new(70, 2, 40);
    n.run(30_000);
    let saved: Vec<Vec<u8>> = (0..2).map(|i| n.phones[i].session.save()).collect();
    let had = n.tick(0);
    n.close(0, true);
    n.close(1, true);
    n.reload_with(0, &saved[0]);
    n.reload_with(1, &saved[1]);
    n.agree();
    assert!(n.tick(0) >= had && n.tick(1) >= had, "{had} became {}", n.tick(0));
    // One reloads with nothing while the other is asleep.
    for i in 0..2 {
        let mut n = Net::new(71 + i as u64, 2, 40);
        n.run(30_000);
        let had = n.tick(1 - i);
        n.phones[1 - i].runs = false;
        n.close(i, false);
        n.reload(i);
        n.run(9_000);
        n.phones[1 - i].runs = true;
        n.agree();
        assert!(n.tick(0) >= had && n.tick(1) >= had, "{had} became {}", n.tick(i));
    }
    // An old save doesn't win over what the others have.
    let mut n = Net::new(75, 3, 40);
    n.run(6_000);
    let old = n.phones[0].session.save();
    n.run(30_000);
    let had = n.tick(1);
    n.close(0, true);
    n.run(2_000);
    n.reload_with(0, &old);
    n.agree();
    assert!((0..3).all(|i| n.tick(i) >= had));
}
