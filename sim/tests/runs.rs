//! Bots play whole runs: they must end, stay the same everywhere, and be about as hard as intended.

use sim::{heroes::*, run::*, *};

fn pick(kind: Kind, skill: u8) -> Option<Pick> {
    Some(Pick { kind, form: 0, talents: [0; TALENTS], skill })
}

fn play(setup: Setup, limit: u32) -> Sim {
    let mut s = Sim::new(setup);
    let frame = Frame { bots: 7, ..Default::default() };
    while !s.over() && s.tick < limit {
        s.step(&frame);
    }
    s
}

fn count(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(or)
}

/// `RUNS=200 SKILL=2 DEPTH=0 PARTY=1 cargo test --release -p sim --test runs balance -- --nocapture`
#[test]
fn balance() {
    let runs = count("RUNS", 3);
    let (skill, depth, party) = (count("SKILL", 2) as u8, count("DEPTH", 0) as u8, count("PARTY", 1) as usize);
    let (form, talents) = (count("FORM", 0) as u8, count("TALENTS", 0) as u8);
    let mut won_by: std::collections::BTreeMap<gifts::Gift, (u32, u32)> = Default::default();
    println!("hero   won  room  min  wake  dps/world        lost to");
    let only = count("ONLY", 99) as usize;
    for kind in KINDS.into_iter().filter(|k| only == 99 || *k as usize == only) {
        let done: Vec<Sim> = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..8u64)
                .map(|n| {
                    scope.spawn(move || {
                        (0..runs).filter(|r| r % 8 == n).map(|r| {
                            let mut picks = [None; SEATS];
                            for (j, p) in picks.iter_mut().enumerate().take(party) {
                                let k = KINDS[(kind as usize + j * 3) % 8];
                                *p = pick(k, skill).map(|p| Pick { form, talents: [talents; TALENTS], ..p });
                            }
                            play(Setup { seed: 1_000 + r, picks, depth, song: false }, 60 * 60 * 20)
                        }).collect::<Vec<_>>()
                    })
                })
                .collect();
            threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        let n = done.len() as u32;
        let won = done.iter().filter(|s| s.run.phase == Phase::Won).count() as u32;
        let rooms: u32 = done.iter().map(|s| s.run.rooms as u32).sum();
        let ticks: u32 = done.iter().map(|s| s.tick).sum();
        let wake: i32 = done.iter().map(|s| s.run.wake).sum();
        let mut deaths = std::collections::BTreeMap::new();
        for s in done.iter().filter(|s| s.run.phase != Phase::Won) {
            let what = if s.run.kind == RoomKind::Boss { s.boss_kind().info().name } else { ["w1", "w2", "w3", "w4"][s.run.world as usize] };
            *deaths.entry(what).or_insert(0) += 1;
            assert!(s.run.phase == Phase::Lost, "a run never ended: seed {} {kind:?} room {} {:?}", s.setup.seed, s.run.rooms, s.run.phase);
        }
        let mut dps = [0i64; 4];
        for (w, d) in dps.iter_mut().enumerate() {
            let of: Vec<&Sim> = done.iter().filter(|s| s.run.world as usize == w).collect();
            *d = of.iter().map(|s| s.heroes[0].damage_done as i64 * 20 / s.run.fought.max(1) as i64).sum::<i64>() / of.len().max(1) as i64;
        }
        for s in &done {
            for o in &s.heroes[0].gifts {
                let e = won_by.entry(o.gift).or_default();
                e.0 += 1;
                e.1 += (s.run.phase == Phase::Won) as u32;
            }
        }
        println!("{:6} {:3}% {:5.1} {:4.1} {:4} {:?} {:?}", format!("{kind:?}"), won * 100 / n, rooms as f32 / n as f32,
            ticks as f32 / n as f32 / 1200.0, wake / n as i32, dps, deaths);
    }
    if std::env::var("GIFTS").is_ok() {
        let mut all: Vec<_> = won_by.into_iter().filter(|(_, (n, _))| *n > 3).collect();
        all.sort_by_key(|(_, (n, w))| w * 1000 / n);
        for (g, (n, w)) in all {
            println!("{:20} {:4} {:3}%", format!("{g:?}"), n, w * 100 / n);
        }
    }
}

#[test]
fn same_frames_same_run() {
    for seed in 0..3 {
        let picks = [pick(Kind::Thorn, 2), pick(Kind::Knell, 1), pick(Kind::Rill, 2)];
        let setup = Setup { seed, picks, depth: 0, song: false };
        let (mut a, mut b) = (Sim::new(setup), Sim::new(setup));
        let frame = Frame { bots: 7, ..Default::default() };
        for _ in 0..4_000 {
            a.step(&frame);
            b.step(&frame);
        }
        assert_eq!(a.hash(), b.hash());
    }
}

/// `SEED=1008 HERO=0 cargo test --release -p sim --test runs watch -- --ignored --nocapture`
#[test]
#[ignore]
fn watch() {
    let kind = KINDS[count("HERO", 0) as usize];
    let picks = [pick(kind, count("SKILL", 2) as u8), None, None];
    let mut s = Sim::new(Setup { seed: count("SEED", 1), picks, depth: 0, song: false });
    let frame = Frame { bots: 7, ..Default::default() };
    let mut last = (0, Phase::Begin);
    while !s.over() && s.tick < 60_000 {
        s.step(&frame);
        if (s.run.rooms, s.run.phase) != last && !matches!(s.run.phase, Phase::Travel(_)) || s.tick % 2_400 == 0 {
            last = (s.run.rooms, s.run.phase);
            let h = &s.heroes[0];
            println!("{:6} w{} r{} {:?} {:?} {:?} hp {}/{} at {:?} foes {} wake {} marrow {} offers {:?}", s.tick, s.run.world, s.run.step,
                s.run.kind, s.run.phase, s.run.reward, h.hp, h.max_hp(), h.pos, s.foes.len(), s.run.wake, h.marrow, h.offers);
        }
    }
    let h = &s.heroes[0];
    println!("foes {:?}", s.foes);
    println!("{:?} {:?} room {:?} {:?} mv {:?} stations {:?} doors {:?} leaving {:?}", s.run.phase, h.gifts, s.room.chambers, s.room.pillars, h.bot, s.run.stations, s.run.doors, s.run.leaving);
}
