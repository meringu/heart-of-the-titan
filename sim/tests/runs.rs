//! Bots play whole runs: they must end, stay the same everywhere, and be about as hard as intended.

use sim::{heroes::*, run::*, *};

fn pick(kind: Kind, skill: u8) -> Option<Pick> {
    Some(Pick { kind, form: 0, skin: 0, talents: [0; TALENTS], skill })
}

type Sources = std::collections::BTreeMap<String, i32>;

/// Also says what hurt the first hero, by world and kind of creature.
fn play(setup: Setup, limit: u32) -> (Sim, Sources) {
    let mut from = Sources::new();
    let mut s = Sim::new(setup);
    let frame = Frame { bots: 7, ..Default::default() };
    while !s.over() && s.tick < limit {
        let before = s.heroes[0].damage_taken;
        s.step(&frame);
        for e in &s.events {
            if let Event::Hit { amount, by: 0, how, .. } = e {
                *from.entry(format!("does {how:?}")).or_default() += amount / 10;
            }
        }
        let h = &s.heroes[0];
        if h.damage_taken > before {
            let what = h.hurt_by.map_or("the ground".to_string(), |f| format!("{f:?}"));
            *from.entry(format!("w{} {what}", s.run.world + 1)).or_default() += h.damage_taken - before;
        }
    }
    (s, from)
}

fn count(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|n| n.parse().ok()).unwrap_or(or)
}

/// The omen every run has, if `OMEN` names one.
fn omen_named() -> Option<omens::Omen> {
    let name = std::env::var("OMEN").ok()?;
    omens::OMENS.iter().copied().find(|o| format!("{o:?}") == name)
}

/// `RUNS=200 SKILL=2 DEPTH=0 PARTY=1 cargo test --release -p sim --test runs balance -- --nocapture`
#[test]
fn balance() {
    let runs = count("RUNS", 3);
    let (skill, depth, party) = (count("SKILL", 2) as u8, count("DEPTH", 0) as u8, count("PARTY", 1) as usize);
    let (form, talents) = (count("FORM", 0) as u8, count("TALENTS", 0) as u8);
    let mut won_by: std::collections::BTreeMap<String, (u32, u32)> = Default::default();
    let mut hurt_by = Sources::new();
    let mut goals = [(0, 0); 5];
    println!("hero   won  room  min  min if won  wake  dps/world        lost to");
    // The machine may be shared, so how many threads play is up to the caller.
    let threads = count("THREADS", 4).max(1);
    let only = count("ONLY", 99) as usize;
    for kind in KINDS.into_iter().filter(|k| only == 99 || *k as usize == only) {
        let played: Vec<(Sim, Sources)> = std::thread::scope(|scope| {
            let threads: Vec<_> = (0..threads)
                .map(|n| {
                    scope.spawn(move || {
                        (0..runs).filter(|r| r % threads == n).map(|r| {
                            let mut picks = [None; SEATS];
                            for (j, p) in picks.iter_mut().enumerate().take(party) {
                                let k = KINDS[(kind as usize + j * 3) % 8];
                                *p = pick(k, skill).map(|p| Pick { form, talents: [talents; TALENTS], ..p });
                            }
                            play(Setup { seed: 1_000 + r, picks, depth, song: false, omen: omen_named(), first: false }, 60 * 60 * 20)
                        }).collect::<Vec<_>>()
                    })
                })
                .collect();
            threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        let mut done = vec![];
        for (s, from) in played {
            done.push(s);
            for (what, n) in from {
                let what = if what.starts_with("does") { format!("{kind:?} {what}") } else { what };
                *hurt_by.entry(what).or_insert(0) += n / runs as i32;
            }
        }
        let n = done.len() as u32;
        let won = done.iter().filter(|s| s.run.phase == Phase::Won).count() as u32;
        let rooms: u32 = done.iter().map(|s| s.run.rooms as u32).sum();
        let ticks: u32 = done.iter().map(|s| s.tick).sum();
        let long: u32 = done.iter().filter(|s| s.run.phase == Phase::Won).map(|s| s.tick).sum::<u32>() / won.max(1);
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
            let h = &s.heroes[0];
            for name in h.gifts.iter().map(|o| format!("{:?}", o.gift)).chain(h.relics.iter().map(|r| format!("relic {r:?}")))
                .chain(h.arts.iter().map(|a| format!("art {a:?}"))).chain([format!("omen {:?}", s.run.omen.unwrap())]) {
                let e = won_by.entry(name).or_default();
                e.0 += 1;
                e.1 += (s.run.phase == Phase::Won) as u32;
            }
        }
        for s in &done {
            for (sum, g) in goals.iter_mut().zip(s.run.goals) {
                *sum = (sum.0 + g[0], sum.1 + g[1]);
            }
        }
        println!("{:6} {:3}% {:5.1} {:4.1} {:4.1} {:4} {:?} {:?}", format!("{kind:?}"), won * 100 / n, rooms as f32 / n as f32,
            ticks as f32 / n as f32 / 1200.0, long as f32 / 1200.0, wake / n as i32, dps, deaths);
    }
    if std::env::var("HURT").is_ok() {
        println!("goals missed, reached: {:?}", goals::GOALS.iter().zip(goals).collect::<Vec<_>>());
        hurt_by.retain(|what, _| !what.contains("does") || std::env::var("HOW").is_ok());
        println!("{hurt_by:?}");
    }
    if std::env::var("GIFTS").is_ok() {
        let mut all: Vec<_> = won_by.into_iter().filter(|(_, (n, _))| *n > 3).collect();
        all.sort_by_key(|(_, (n, w))| w * 1000 / n);
        for (g, (n, w)) in all {
            println!("{:24} {:4} {:3}%", g, n, w * 100 / n);
        }
    }
}

#[test]
fn same_frames_same_run() {
    for seed in 0..3 {
        let picks = [pick(Kind::Thorn, 2), pick(Kind::Knell, 1), pick(Kind::Rill, 2)];
        let setup = Setup { seed, picks, depth: 0, song: false, omen: None, first: false };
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
    let talents = [count("TALENTS", 0) as u8; TALENTS];
    let hero = pick(kind, count("SKILL", 2) as u8).map(|p| Pick { form: count("FORM", 0) as u8, talents, ..p });
    let mut s = Sim::new(Setup { seed: count("SEED", 1), picks: [hero, None, None], depth: count("DEPTH", 0) as u8, song: false, omen: None, first: false });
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

/// Plays the prepared runs of `web/trials.js` in their order, `RUNS` times each with other chances in the fights.
/// `RUNS=24 cargo test --release -p sim --test runs trials -- --ignored --nocapture`
#[test]
#[ignore]
fn trials() {
    let list = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../web/trials.js")).unwrap();
    let all: Vec<Vec<String>> = list
        .lines()
        .filter_map(|l| l.trim().strip_prefix("t(\""))
        .map(|l| l.split(',').take(7).map(|w| w.trim().trim_matches('"').to_string()).collect())
        .collect();
    assert_eq!(all.len(), 24);
    let (runs, threads, skill) = (count("RUNS", 24), count("THREADS", 4).max(1), count("SKILL", 2) as u8);
    // `SEEDS=8` also tries the seeds after each trial's own, `ONLY=paper,fan:52100` plays two trials, one with another seed.
    let only = std::env::var("ONLY").unwrap_or_default();
    let mut plays = vec![];
    for t in &all {
        let own: u64 = t[6].parse().unwrap();
        for o in only.split(',') {
            let (id, seed) = o.split_once(':').map_or((o, own), |(id, s)| (id, s.parse().unwrap()));
            if only.is_empty() || id == t[0] {
                plays.extend((0..count("SEEDS", 1)).map(|k| (t, seed + k)));
            }
        }
    }
    for (t, seed) in plays {
        let kind = *KINDS.iter().find(|k| format!("{k:?}") == t[2]).unwrap();
        let omen = *omens::OMENS.iter().find(|o| format!("{o:?}") == t[5]).unwrap();
        let hero = Pick { kind, form: t[3].parse().unwrap(), skin: 0, talents: [0; TALENTS], skill };
        let setup = Setup { seed, picks: [Some(hero), None, None], depth: t[4].parse().unwrap(), song: false, omen: Some(omen), first: false };
        let done: Vec<Sim> = std::thread::scope(|scope| {
            let all: Vec<_> = (0..threads)
                .map(|n| {
                    scope.spawn(move || {
                        (0..runs).filter(|r| r % threads == n).map(|r| {
                            let mut s = Sim::new(setup);
                            s.rng = math::Rng::new(r + 1);
                            while !s.over() {
                                s.step(&Frame { bots: 7, ..Default::default() });
                            }
                            s
                        }).collect::<Vec<_>>()
                    })
                })
                .collect();
            all.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        let won = done.iter().filter(|s| s.run.phase == Phase::Won).count() as u64;
        let rooms = done.iter().map(|s| s.run.rooms as u64).sum::<u64>();
        println!("{:9} {seed} {:6} {} depth {:2} {:13} {:3}% won, {:4.1} rooms", t[0], t[2], t[3], t[4], t[5], won * 100 / runs, rooms as f32 / runs as f32);
    }
}
