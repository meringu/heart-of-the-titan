//! Any party, any depth, good and senseless input: a run never panics, never stands still, and nobody leaves the room.

use sim::{heroes::*, math::Rng, run::*, *};

fn setup(rng: &mut Rng, seed: u64) -> Setup {
    let party = 1 + rng.below(3) as usize;
    let mut picks = [None; SEATS];
    // Seats may be free in the middle.
    let shift = rng.below(3) as usize;
    for i in 0..party {
        let mut talents = [0; TALENTS];
        talents.iter_mut().for_each(|t| *t = rng.below(6) as u8);
        let kind = KINDS[rng.below(8) as usize];
        picks[(i + shift) % SEATS] = Some(Pick { kind, form: rng.below(4) as u8, skin: 0, talents, skill: rng.below(3) as u8 });
    }
    Setup { seed, picks, depth: rng.below(21) as u8, song: rng.below(2) == 0, omen: None, first: false }
}

fn check(s: &Sim, what: &str) {
    for h in s.heroes.iter().filter(|h| !h.empty) {
        assert!(s.room.inside(h.pos, 150), "{what}: a hero at {:?} is outside at tick {}", h.pos, s.tick);
        assert!(h.hp >= 0 && h.hp <= h.max_hp() && h.alive() == (h.hp > 0), "{what}: health {} of {}", h.hp, h.max_hp());
        assert!(h.marrow >= 0 && h.shield >= 0 && h.ult <= ULT_FULL, "{what}");
    }
    for f in &s.foes {
        assert!(s.room.inside(f.pos, 0) || matches!(f.act, Act::Jump { .. }), "{what}: {:?} at {:?} is outside at tick {}", f.kind, f.pos, s.tick);
        assert!(f.hp <= f.max, "{what}");
    }
    assert!((0..=WAKE_FULL).contains(&s.run.wake) && s.foes.len() < 60, "{what}: {} creatures", s.foes.len());
}

/// Plays runs on a few threads. `input` says what people do; no room may take longer than `longest` ticks.
fn play(runs: u64, longest: u32, input: fn(&mut Rng, &mut Frame, &Sim)) {
    std::thread::scope(|scope| {
        for n in 0..4 {
            scope.spawn(move || {
                for seed in (0..runs).filter(|r| r % 4 == n) {
                    let mut rng = Rng::new(seed * 31 + 7);
                    let setup = setup(&mut rng, seed);
                    let mut s = Sim::new(setup);
                    let mut frame = Frame { bots: 7, ..Default::default() };
                    let mut since = (0, 0);
                    while !s.over() {
                        input(&mut rng, &mut frame, &s);
                        s.step(&frame);
                        if s.run.rooms != since.0 {
                            since = (s.run.rooms, s.tick);
                        }
                        let what = format!("run {seed}");
                        assert!(s.tick - since.1 < longest, "{what}: stuck in room {} {:?} {:?} depth {}", s.run.rooms, s.run.kind, s.run.phase, setup.depth);
                        if s.tick.is_multiple_of(3) {
                            check(&s, &what);
                        }
                    }
                    assert!(s.run.phase == Phase::Lost || s.run.ending > 0);
                }
            });
        }
    });
}

#[test]
fn bots_always_finish() {
    play(160, 12_000, |_, _, _| {});
}

#[test]
fn senseless_input_is_harmless() {
    play(400, 40_000, |rng, frame, s| {
        if s.tick.is_multiple_of(200) {
            frame.bots = rng.below(8) as u8 & rng.below(8) as u8;
        }
        for i in &mut frame.inputs {
            *i = Input { mv: i.mv, ..Default::default() };
            match rng.below(16) {
                0 | 1 => i.mv = (rng.roll() as i8, rng.roll() as i8),
                2 => i.act = rng.roll() as u8,
                3 => (i.act, i.aim) = (Input::CAST, (rng.roll() as i8, rng.roll() as i8)),
                4 => i.pick = rng.below(17) as u8,
                5 => i.mv = (0, 100),
                _ => {}
            }
        }
    });
}

/// People who only watch lose, however strong they are.
#[test]
fn doing_nothing_ends() {
    play(24, 60_000, |_, frame, s| {
        // Somebody has to choose gifts and go through the doors.
        frame.bots = if s.fighting() { 0 } else { 7 };
    });
}
