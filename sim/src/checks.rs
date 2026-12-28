//! Checks that everything does what its text says: gifts, relics, heroes, creatures, bosses, elites and events.

use crate::{arts::*, events::*, feats::*, foes::*, gifts::*, goals::*, hazards::*, heroes::*, math::*, omens::*, run::*, sim::*};
use std::collections::{BTreeMap, BTreeSet};

fn sim(kind: Kind, form: u8, seed: u64, depth: u8) -> Sim {
    let hero = Pick { kind, form, skin: 0, talents: [0; TALENTS], skill: 2 };
    let mut s = Sim::new(Setup { seed, picks: [Some(hero), None, None], depth, song: false, omen: None, first: false });
    s.enter_room();
    s.run.waves.clear();
    s
}

fn own(gift: Gift) -> Owned {
    Owned { gift, rarity: 1, level: 0 }
}

/// Puts a creature `x`, `y` away from the first hero, ready to be hit.
fn foe(s: &mut Sim, kind: Foe, x: i32, y: i32, elite: Option<Trait>) -> u16 {
    let at = s.heroes[0].pos + v(x, y);
    let id = s.appear(kind, at, elite, 1);
    let f = s.foes.last_mut().unwrap();
    f.act = Act::Walk;
    f.pos = at;
    id
}

/// What could be seen in a trial, added up.
#[derive(Default, Debug)]
struct Seen {
    damage: i64,
    how: [i64; 8],
    hits: [i64; 8],
    critical: i64,
    critical_damage: i64,
    burn: i64,
    chill: i64,
    venom: i64,
    frozen: i64,
    stunned: i64,
    slowed: i64,
    shield: i64,
    healed: i64,
    taken: i64,
    hurt: i64,
    dodged: i64,
    ult: i64,
    casts: i64,
    attacks: i64,
    grubs: i64,
    wake: i64,
    walked: i64,
    kills: i64,
    /// The size of the bursts heroes make.
    wide: i64,
    /// Distance of the nearest creature.
    near: i64,
}

#[derive(Clone, Default)]
struct Own {
    gifts: Vec<Gift>,
    relics: Vec<Relic>,
}

/// A bot fights without end against ever new creatures, at a bit more than a third of its health.
fn trial(own_: &Own) -> Seen {
    let mut seen = Seen::default();
    for seed in 0..12u64 {
        let kind = if seed % 2 == 0 { Kind::Ember } else { Kind::Cairn };
        let mut s = sim(kind, 0, seed, 0);
        s.heroes[0].gifts = own_.gifts.iter().map(|g| own(*g)).collect();
        s.heroes[0].relics = own_.relics.clone();
        let kinds = [Foe::Mite, Foe::Spitter, Foe::Digger, Foe::Leech, Foe::Mite, Foe::Tusker, Foe::Slinger];
        let mut n = 0;
        for tick in 0..900 {
            while s.foes.len() < 9 {
                let at = s.room.anywhere(&mut s.rng.clone(), &[s.heroes[0].pos], 3_000);
                let elite = (n % 12 == 11).then_some(Trait::Swift);
                s.rng.roll();
                s.appear(kinds[n % kinds.len()], at, elite, 8);
                n += 1;
            }
            let most = s.heroes[0].max_hp();
            s.heroes[0].hp = most * 36 / 100;
            if tick % 180 == 40 {
                s.heroes[0].ult = ULT_FULL;
            }
            let ult = s.heroes[0].ult;
            s.step(&Frame { bots: 1, ..Default::default() });
            let h = &s.heroes[0];
            seen.ult += (h.ult - ult).max(0) as i64;
            seen.shield += h.shield as i64;
            for e in &s.events {
                match *e {
                    Event::Hit { amount, how, critical, .. } => {
                        seen.damage += amount as i64;
                        seen.how[how as usize] += amount as i64;
                        seen.hits[how as usize] += 1;
                        seen.critical += critical as i64;
                        seen.critical_damage += if critical { amount as i64 } else { 0 };
                    }
                    Event::Heal { amount, .. } => seen.healed += amount as i64,
                    Event::Hurt { amount, .. } => {
                        seen.taken += amount as i64;
                        seen.hurt += 1;
                    }
                    Event::Dodge { .. } => seen.dodged += 1,
                    Event::Cast { .. } => seen.casts += 1,
                    Event::Swing { .. } => seen.attacks += 1,
                    Event::Boom { by: Some(_), radius, .. } => seen.wide = seen.wide.max(radius as i64),
                    _ => {}
                }
            }
            for f in &s.foes {
                seen.burn += f.burn as i64;
                seen.chill += f.chill as i64;
                seen.venom += f.venom as i64;
                seen.frozen += (f.frozen > 0) as i64;
                seen.stunned += (f.stun > 0) as i64;
                seen.slowed += (f.slow > 0) as i64;
            }
            seen.near += s.foes.iter().map(|f| f.pos.dist(s.heroes[0].pos)).min().unwrap_or(0) as i64;
            seen.grubs += s.grubs(0) as i64;
        }
        seen.wake += s.run.wake as i64;
        seen.walked += s.heroes[0].steps as i64;
        seen.kills += s.run.kills as i64;
    }
    seen
}

/// Damage for each hit.
fn each(s: &Seen, how: How) -> i64 {
    s.how[how as usize] * 100 / s.hits[how as usize].max(1)
}

type Claim = fn(&Seen, &Seen) -> bool;

/// What a gift needs beside it to show, and what must be different with it.
fn claim(g: Gift) -> (Vec<Gift>, Claim) {
    use Gift::*;
    let c: Claim = match g {
        CinderAttack | CinderSkill | CinderUltimate | Fever | Fireflies | Afterglow | ForkedFire | Slag => |a, b| a.burn > b.burn * 11 / 10 + 100,
        CinderWalk | Flashpoint | Shatter | Splinters | LastBite | Firedamp => |a, b| a.how[How::Gift as usize] > b.how[How::Gift as usize] * 11 / 10 + 500,
        Tinder | Pyre => |a, b| a.how[How::Slow as usize] > b.how[How::Slow as usize] * 21 / 20,
        Hearth | Thirst | RedFeast | Bloodsuckers | BadBlood => |a, b| a.healed > b.healed + 100,
        Kiln | Quickening | Frenzied => |a, b| a.attacks > b.attacks * 21 / 20,
        RimeAttack | RimeSkill | RimeWalk | Frostbolt | Permafrost | FrostMites | AbsoluteZero | IcePlate => {
            |a, b| a.chill + a.frozen * 100 > (b.chill + b.frozen * 100) * 21 / 20 + 100
        }
        RimeUltimate | StillAir => |a, b| a.frozen > b.frozen * 11 / 10 + 50,
        Numb | Dense | Escort => |a, b| a.taken * 100 / a.hurt.max(1) < b.taken * 97 / b.hurt.max(1),
        ColdBlood | Focus => |a, b| a.casts > b.casts * 21 / 20,
        Glaze | MarrowAttack | MarrowSkill | MarrowUltimate | MarrowWalk | FungalPlate | Exoskeleton | HollowBone => {
            |a, b| a.shield > b.shield * 11 / 10
        }
        StormAttack | StormSkill | StormUltimate | StormWalk | Thunderhead | LightningRod | NerveShock | Glowworms | Thunderclap => {
            |a, b| a.hits[3] > b.hits[3] * 11 / 10 + 20
        }
        Conductor => |a, b| each(a, How::Lightning) > each(b, How::Lightning) && a.hits[3] > b.hits[3] * 5 / 4,
        Paralysis => |a, b| a.stunned > b.stunned + 100,
        Overload | Keen | ColdCut => |a, b| a.critical > b.critical + 20,
        Grounding | Compost => |a, b| a.ult > b.ult * 21 / 20,
        RotAttack | RotSkill | RotUltimate | RotWalk | Contagion | SporeStorm | Carriers | SlowDeath => {
            |a, b| a.venom > b.venom * 21 / 20 + 100
        }
        Bitter => |a, b| each(a, How::Slow) > each(b, How::Slow) * 11 / 10,
        BloodAttack | BloodWalk | BoneEdge => |a, b| each(a, How::Attack) > each(b, How::Attack) * 26 / 25,
        BloodSkill => |a, b| each(a, How::Skill) > each(b, How::Skill) * 5 / 4,
        BloodUltimate => |a, b| each(a, How::Ultimate) > each(b, How::Ultimate) * 5 / 4 && a.healed > b.healed,
        Cruel => |a, b| a.critical_damage * 100 / a.critical > b.critical_damage * 110 / b.critical,
        FirstBlood => |a, b| a.critical > b.critical + 50 && a.critical_damage > b.critical_damage,
        SwarmAttack | SwarmSkill | SwarmUltimate | SwarmWalk | LongLife | Queen => |a, b| a.grubs > b.grubs * 11 / 10 + 200,
        Brood => |a, b| each(a, How::Grub) > each(b, How::Grub) * 5 / 4,
        HushAttack | HushSkill | Silence => |a, b| a.how[5] > b.how[5] * 11 / 10 + 500,
        HushUltimate => |a, b| a.how[How::Gift as usize] > b.how[How::Gift as usize] && a.hurt < b.hurt,
        HushWalk => |a, b| a.dodged > b.dodged + 5,
        SoftSteps | QuietBrood => |a, b| a.wake < b.wake,
        // Have checks of their own below.
        Bellows | Weakness | Growth | Mending | Trophy | Lullaby | Ossify | Steam | ThickSap | Brittle | Blight | Bulwark | Frenzy | Stillness | Ambush => |_, _| true,
    };
    // Some need more than the first gifts of their two spirits.
    let with: Vec<Gift> = match g {
        Bellows | Tinder | Flashpoint | Hearth | Kiln | Pyre => vec![CinderAttack],
        // Creatures that stay frozen don't hit at all.
        Numb => vec![RimeAttack],
        Shatter | ColdBlood | Glaze | AbsoluteZero => vec![RimeAttack, RimeSkill, RimeUltimate],
        Conductor | Paralysis | Overload | Grounding => vec![StormAttack, StormSkill],
        Contagion | Bitter | Compost => vec![RotAttack, RotSkill],
        Cruel => vec![Keen],
        Brood | LongLife | Escort | LastBite | Frenzied => vec![SwarmSkill, SwarmAttack],
        ForkedFire | Frostbolt | SporeStorm => vec![StormAttack],
        Firedamp => vec![CinderAttack, CinderSkill, RotAttack, RotSkill],
        Slag | IcePlate | LightningRod | BoneEdge => vec![MarrowSkill],
        Fever | NerveShock | RedFeast => vec![Keen],
        Fireflies | FrostMites | Glowworms | Carriers | Exoskeleton | Bloodsuckers | QuietBrood => vec![SwarmSkill, SwarmAttack],
        Afterglow | Thunderclap | SlowDeath => vec![HushAttack],
        Permafrost | FungalPlate | BadBlood => vec![RotAttack, RotSkill],
        ColdCut | StillAir => vec![RimeAttack, RimeSkill, RimeUltimate],
        _ => vec![],
    };
    (with, c)
}

/// Runs all of them side by side on a few threads and gives the names of those that fail.
fn failing<T: Copy + Sync + std::fmt::Debug>(all: &[T], check: impl Fn(T) -> Option<String> + Sync) -> Vec<String> {
    std::thread::scope(|scope| {
        let check = &check;
        let threads: Vec<_> = (0..4)
            .map(|n| scope.spawn(move || all.iter().skip(n).step_by(4).filter_map(|g| check(*g)).collect::<Vec<_>>()))
            .collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    })
}

#[test]
fn every_gift_does_what_it_says() {
    let wrong = failing(GIFTS, |g| {
        let (with, claim) = claim(g);
        let mut own = Own { gifts: with, ..Default::default() };
        let without = trial(&own);
        own.gifts.push(g);
        let with = trial(&own);
        (!claim(&with, &without)).then(|| format!("{g:?}\n with    {with:?}\n without {without:?}"))
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// How much a plain hit does, in percent of the same hit without `change`.
fn percent(change: impl Fn(&mut Sim, u16), distance: i32, prepare: impl Fn(&mut Sim, u16)) -> i32 {
    let hit = |changed: bool| {
        let mut s = sim(Kind::Ember, 0, 3, 0);
        s.room = crate::rooms::hall(&[]);
        s.heroes[0].pos = v(0, -5_000);
        s.heroes[0].since_walk = 100;
        let t = foe(&mut s, Foe::Barnacle, 0, distance, None);
        (s.foe_mut(t).unwrap().hp, s.foe_mut(t).unwrap().fresh) = (100_000, false);
        prepare(&mut s, t);
        if changed {
            change(&mut s, t);
        }
        // The first hit that isn't critical.
        for _ in 0..50 {
            let fresh = s.foe(t).unwrap().fresh;
            s.events.clear();
            s.hit(0, t, 1_000, How::Skill);
            if let Some(Event::Hit { amount, critical: false, .. }) = s.events.first() {
                return *amount;
            }
            s.foe_mut(t).unwrap().fresh = fresh;
        }
        unreachable!()
    };
    hit(true) * 100 / hit(false)
}

#[test]
fn damage_grows_as_much_as_it_says() {
    let gift = |g: Gift, prepare: fn(&mut Sim, u16)| {
        assert_eq!(percent(|s, _| s.heroes[0].gifts.push(own(g)), 3_000, prepare), 100 + own(g).value(), "{g:?}");
    };
    gift(Gift::Brittle, |s, t| s.foe_mut(t).unwrap().chill = 10);
    gift(Gift::Brittle, |s, t| s.foe_mut(t).unwrap().frozen = 10);
    gift(Gift::Blight, |s, t| s.foe_mut(t).unwrap().venom = 15);
    gift(Gift::Bellows, |s, t| s.foe_mut(t).unwrap().burn = 15);
    gift(Gift::Bulwark, |s, _| s.heroes[0].shield = 10);
    gift(Gift::Frenzy, |s, _| s.heroes[0].hp = 100);
    gift(Gift::Stillness, |s, _| s.heroes[0].since_walk = 20);
    gift(Gift::Ambush, |s, t| s.foe_mut(t).unwrap().fresh = true);
    gift(Gift::BloodSkill, |_, _| {});
    let relic = |r: Relic, distance: i32, more: i32, prepare: fn(&mut Sim, u16)| {
        assert_eq!(percent(|s, _| s.heroes[0].relics.push(r), distance, prepare), 100 + more, "{r:?} at {distance}");
    };
    relic(Relic::CrackedLantern, 5_000, 20, |_, _| {});
    relic(Relic::CrackedLantern, 3_000, 0, |_, _| {});
    relic(Relic::IronTooth, 2_000, 20, |_, _| {});
    relic(Relic::IronTooth, 3_000, 0, |_, _| {});
    relic(Relic::HunterKnot, 3_000, 25, |s, t| s.foe_mut(t).unwrap().elite = Some(Trait::Swift));
    relic(Relic::HunterKnot, 3_000, 0, |_, _| {});
    relic(Relic::RunnersBell, 3_000, 20, |s, _| s.heroes[0].since_walk = 10);
    relic(Relic::RunnersBell, 3_000, 0, |_, _| {});
    relic(Relic::Quill, 3_000, 25, |_, _| {});
}

#[test]
fn gifts_between_fights() {
    // Steam: freezing a creature with 100 burn.
    let mut s = sim(Kind::Ember, 0, 3, 0);
    s.heroes[0].gifts = vec![own(Gift::Steam)];
    let t = foe(&mut s, Foe::Tusker, 0, 3_000, None);
    (s.foe_mut(t).unwrap().burn, s.foe_mut(t).unwrap().hp) = (100, 5_000);
    s.freeze(0, t);
    assert_eq!(s.foe(t).unwrap().hp, 5_000 - 100 - own(Gift::Steam).value());
    assert_eq!(s.foe(t).unwrap().burn, 0);
    // Ossify: a shield that stays, and hurts everyone near when it breaks.
    for gifts in [vec![], vec![own(Gift::Ossify)]] {
        let ossify = !gifts.is_empty();
        let mut s = sim(Kind::Ember, 0, 3, 0);
        s.heroes[0].gifts = gifts;
        s.heroes[0].give_shield(100);
        let t = foe(&mut s, Foe::Tusker, 0, 9_000, None);
        for _ in 0..300 {
            s.constant_gifts(0);
            s.step_hero(0, Input::default());
        }
        assert_eq!(s.heroes[0].shield, if ossify { 100 } else { 0 });
        s.heroes[0].shield = 100;
        let (at, hp) = (s.heroes[0].pos, s.foe(t).unwrap().hp);
        s.foe_mut(t).unwrap().pos = at + v(0, 2_000);
        s.hurt(0, 150, None);
        assert_eq!(s.foe(t).unwrap().hp < hp, ossify);
    }
    // Thick Sap: venom stays 60% longer.
    let lasts = |g: &[Gift]| {
        let mut s = sim(Kind::Ember, 0, 3, 0);
        s.heroes[0].gifts = g.iter().map(|g| own(*g)).collect();
        let t = foe(&mut s, Foe::Tusker, 0, 3_000, None);
        s.give_venom(0, t, 1);
        s.foe(t).unwrap().venom_ticks as i32
    };
    assert_eq!(lasts(&[Gift::ThickSap]), lasts(&[]) * (100 + own(Gift::ThickSap).value()) / 100);

    // Weakness slows whoever has venom.
    let far = |gifts: &[Gift]| {
        let mut s = sim(Kind::Ember, 0, 3, 0);
        s.room = crate::rooms::hall(&[]);
        s.heroes[0].pos = v(0, -5_000);
        s.heroes[0].gifts = gifts.iter().map(|g| own(*g)).collect();
        let t = foe(&mut s, Foe::Mite, 0, 6_000, None);
        s.give_venom(0, t, 5);
        let from = s.foe(t).unwrap().pos;
        for _ in 0..10 {
            s.step_foes();
        }
        s.foe(t).unwrap().pos.dist(from)
    };
    assert!(far(&[Gift::Weakness]) < far(&[]) * 4 / 5);

    let mut s = sim(Kind::Ember, 0, 3, 0);
    let before = s.heroes[0].max_hp();
    s.heroes[0].gifts = vec![own(Gift::Growth), own(Gift::Mending), own(Gift::Trophy), own(Gift::Lullaby)];
    assert_eq!(s.heroes[0].max_hp(), before + own(Gift::Growth).value());
    let t = foe(&mut s, Foe::Mite, 0, 3_000, Some(Trait::Swift));
    s.hit(0, t, 100_000, How::Attack);
    assert_eq!(s.heroes[0].might, own(Gift::Trophy).value());
    s.heroes[0].hp = 100;
    s.run.wake = 500;
    s.foes.clear();
    s.run.age = 100;
    s.step_run();
    assert_eq!(s.run.phase, Phase::Clear);
    assert_eq!(s.heroes[0].hp, 100 + own(Gift::Mending).value());
    assert_eq!(s.run.wake, 500 - 10 * own(Gift::Lullaby).value());
}

#[test]
fn every_relic_does_what_it_says() {
    use Relic::*;
    let claim = |r: Relic| -> (Vec<Gift>, Claim) {
        let c: Claim = match r {
            OldBoot => |a, b| a.walked > b.walked,
            Hourglass | TwinBell => |a, b| a.casts > b.casts * 21 / 20,
            TuningFork => |a, b| a.hits[0] * 100 / a.attacks > b.hits[0] * 103 / b.attacks,
            Cork | StoppedWatch => |a, b| a.wake < b.wake,
            SharpShell => |a, b| a.critical > b.critical + 20,
            LeadWeight => |a, b| a.critical_damage * 100 / a.critical > b.critical_damage * 108 / b.critical,
            WarmScarf => |a, b| a.healed > b.healed * 11 / 10,
            FishHook => |a, b| a.slowed > b.slowed + 200,
            Lens => |a, b| a.wide == b.wide * 5 / 4,
            Whetstone => |a, b| each(a, How::Attack) > each(b, How::Attack) * 108 / 100,
            Quill => |a, b| each(a, How::Skill) > each(b, How::Skill) * 115 / 100,
            Drumstick => |a, b| each(a, How::Ultimate) > each(b, How::Ultimate) * 115 / 100,
            MothDust => |a, b| a.dodged > b.dodged + 5,
            WaspNest => |a, b| a.grubs > b.grubs,
            BottledStorm => |a, b| a.hits[3] > b.hits[3] + 20,
            FrozenTear => |a, b| a.frozen > b.frozen,
            PowderHorn => |a, b| a.how[How::Gift as usize] > b.how[How::Gift as usize] + 500,
            PatientStone => |a, b| a.attacks > b.attacks,
            HeavySoles => |a, b| a.taken * 100 / a.hurt < b.taken * 98 / b.hurt,
            // Have checks of their own below.
            EmberJar | BeetleWing | RiverStone | Honeycomb | HeavyPurse | SpareHeart | CandleStub | Thimble | Seedling | BrassScale
            | LoadedDie | PaperBoat | MirrorShard | SnailShell | TwoHeadedCoin | OldKey | RedThread | Metronome | Nightcap | Umbrella
            | StrawDoll | Anchor | SaltBag | TallyStick | WindingKey | MatchBox | FeatherCape | GlassEye | ButterJar | TinCup
            | MapScrap | FourthLeaf | GoldThread | BrokenCrown | OiledCloak | CrackedLantern | IronTooth | HunterKnot | RunnersBell => |_, _| true,
        };
        let with = match r {
            WarmScarf => vec![Gift::Thirst],
            _ => vec![],
        };
        (with, c)
    };
    let wrong = failing(RELICS, |r| {
        let (with, claim) = claim(r);
        let mut own = Own { gifts: with, ..Default::default() };
        let without = trial(&own);
        own.relics.push(r);
        let with = trial(&own);
        (!claim(&with, &without)).then(|| format!("{r:?}\n with    {with:?}\n without {without:?}"))
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Ends the fight and goes through a door into a room of this kind.
fn next_room(s: &mut Sim, kind: RoomKind) {
    s.run.kind = kind;
    s.run.phase = Phase::Travel(1);
    s.step_run();
}

#[test]
fn relics_between_fights() {
    let new = |r: Option<Relic>| {
        let mut s = sim(Kind::Ember, 0, 5, 0);
        if let Some(r) = r {
            s.take(0, Card::Relic(r));
        }
        s
    };
    let clear = |s: &mut Sim| {
        s.foes.clear();
        s.run.age = 100;
        s.step_run();
        assert_eq!(s.run.phase, Phase::Clear);
    };
    // Beetle Wing: one hit in each room.
    let mut s = new(Some(Relic::BeetleWing));
    for _ in 0..2 {
        let hp = s.heroes[0].hp;
        s.hurt(0, 20, None);
        assert_eq!(s.heroes[0].hp, hp);
        s.hurt(0, 20, None);
        assert_eq!(s.heroes[0].hp, hp - 20);
        next_room(&mut s, RoomKind::Fight);
    }
    assert_eq!(new(Some(Relic::RiverStone)).heroes[0].max_hp(), new(None).heroes[0].max_hp() + 150);
    // Honeycomb and Seedling at the end of a room.
    let mut s = new(Some(Relic::Honeycomb));
    s.take(0, Card::Relic(Relic::Seedling));
    s.heroes[0].hp = 100;
    clear(&mut s);
    assert_eq!((s.heroes[0].hp, s.heroes[0].might), (130, 1));
    // Heavy Purse.
    let mut s = new(Some(Relic::HeavyPurse));
    assert_eq!(s.heroes[0].marrow, 75);
    s.earn(0, 40);
    assert_eq!(s.heroes[0].marrow, 125);
    // Spare Heart, once.
    let mut s = new(Some(Relic::SpareHeart));
    s.hurt(0, 100_000, None);
    assert!(s.heroes[0].alive() && s.heroes[0].hp == s.heroes[0].max_hp() / 2);
    s.heroes[0].safe = 0;
    s.hurt(0, 100_000, None);
    assert!(s.heroes[0].down);
    // Thimble and Candle Stub at the start of a room.
    let mut s = new(Some(Relic::Thimble));
    s.take(0, Card::Relic(Relic::CandleStub));
    next_room(&mut s, RoomKind::Fight);
    assert_eq!((s.heroes[0].shield, s.heroes[0].ult), (70, ULT_FULL / 4));
    // Brass Scale: the same merchant asks less.
    let prices = |r| {
        let mut s = new(r);
        s.rng = Rng::new(9);
        next_room(&mut s, RoomKind::Shop);
        s.run.stations[0].offers[0].as_ref().unwrap().cards.iter().map(|c| c.1).sum::<i32>()
    };
    let (less, full) = (prices(Some(Relic::BrassScale)), prices(None));
    assert!(less < full * 73 / 100 && less > full * 60 / 100, "{less} {full}");
    // Map Scrap, Fourth Leaf and Gold Thread, over many rooms.
    let count = |r: Option<Relic>| {
        let (mut doors, mut cards, mut rare) = (0, 0, 0);
        for seed in 0..80 {
            let mut s = new(r);
            s.setup.seed = seed;
            s.run.reward = Reward::Gift(Spirit::Rot);
            clear(&mut s);
            doors += s.run.doors.len();
            cards += s.heroes[0].offers[0].cards.len();
            rare += s.heroes[0].offers[0].cards.iter().filter(|c| matches!(c.0, Card::Gift(o, _) if o.rarity > 0)).count();
        }
        (doors, cards, rare)
    };
    let plain = count(None);
    assert_eq!(count(Some(Relic::MapScrap)).0, plain.0 + 80);
    assert_eq!((plain.1, count(Some(Relic::FourthLeaf)).1), (240, 320));
    assert!(count(Some(Relic::GoldThread)).2 > plain.2 * 3 / 2);
    // Broken Crown.
    let mut s = new(Some(Relic::BrokenCrown));
    s.heroes[0].hp = 100;
    let t = foe(&mut s, Foe::Mite, 0, 2_000, Some(Trait::Swift));
    s.hit(0, t, 100_000, How::Attack);
    assert_eq!((s.heroes[0].hp, s.heroes[0].marrow), (160, 25));
    // Ember Jar: a quarter more of each.
    let mut s = new(Some(Relic::EmberJar));
    let t = foe(&mut s, Foe::Tusker, 0, 3_000, None);
    s.give_burn(0, t, 100);
    s.give_chill(0, t, 40);
    s.give_venom(0, t, 8);
    let f = s.foe(t).unwrap();
    assert_eq!((f.burn, f.chill, f.venom), (125, 50, 10));
    // Oiled Cloak: neither hurt nor slowed.
    for (r, safe) in [(None, false), (Some(Relic::OiledCloak), true)] {
        let mut s = new(r);
        let (at, hp) = (s.heroes[0].pos, s.heroes[0].hp);
        foe(&mut s, Foe::Puffcap, 0, 9_000, None);
        s.zone(ZoneKind::Acid, None, at, 2_000, 0, 30, 10);
        for _ in 0..20 {
            s.step(&Frame::default());
        }
        assert_eq!((s.heroes[0].hp == hp, s.heroes[0].slow == 0), (safe, safe));
    }
}

/// Lets a hero stand and act for a while next to creatures that don't fight back.
fn act(kind: Kind, form: u8, act: u8, ticks: u32) -> (Sim, Vec<Event>) {
    let mut s = sim(kind, form, 7, 0);
    s.room = crate::rooms::hall(&[]);
    s.heroes[0].pos = V::ZERO;
    s.heroes[0].ult = ULT_FULL;
    s.heroes[0].hp = 200;
    for (x, y) in [(0, 1_700), (900, 2_200), (-900, 2_200), (0, 3_600)] {
        let t = foe(&mut s, Foe::Barnacle, x, y, None);
        let f = s.foe_mut(t).unwrap();
        (f.hp, f.max, f.cd) = (50_000, 50_000, 10_000);
    }
    let mut all = vec![];
    for n in 0..ticks {
        let mut frame = Frame::default();
        if n == 0 {
            frame.inputs[0].act = act;
        }
        if act != 0 {
            s.heroes[0].attack_cd = 100;
        }
        s.step(&frame);
        all.extend_from_slice(&s.events);
    }
    (s, all)
}

fn done(events: &[Event], want: How) -> (usize, i32) {
    let amounts: Vec<i32> =
        events.iter().filter_map(|e| if let Event::Hit { amount, how, .. } = e { (*how == want).then_some(*amount) } else { None }).collect();
    (amounts.len(), amounts.iter().sum())
}

#[test]
fn every_form_attacks_and_casts() {
    for kind in KINDS {
        for form in 0..3 {
            let what = format!("{kind:?} {form}");
            let (_, e) = act(kind, form, 0, 120);
            assert!(done(&e, How::Attack).1 > 150, "{what} attack {:?}", done(&e, How::Attack));
            let (s, e) = act(kind, form, Input::AUTO, 160);
            assert!(done(&e, How::Skill).1 > 60, "{what} skill {:?}", done(&e, How::Skill));
            assert!(e.iter().any(|e| matches!(e, Event::Cast { .. })) && s.heroes[0].skill_cd < s.heroes[0].skill_every());
            let (_, e) = act(kind, form, Input::ULT, 140);
            assert!(e.iter().any(|e| matches!(e, Event::Ult { .. })), "{what}");
            assert!(kind == Kind::Wisp || done(&e, How::Ultimate).1 > 150, "{what} ultimate {:?}", done(&e, How::Ultimate));
        }
    }
}

#[test]
fn forms_match_their_texts() {
    let skill = |k, f| act(k, f, Input::AUTO, 160);
    let ultimate = |k, f, ticks| act(k, f, Input::ULT, ticks);
    // Knell: three rings and six.
    let rings = |f| skill(Kind::Knell, f).1.iter().filter(|e| matches!(e, Event::Bell { .. })).count();
    assert_eq!([rings(0), rings(1), rings(2)], [3, 3, 6]);
    // Coal: twice the damage in a wider burst.
    let burst = |f| skill(Kind::Ember, f).1.iter().find_map(|e| if let Event::Boom { radius, .. } = e { Some(*radius) } else { None });
    assert!(burst(2) > burst(0));
    // Fern: 80% more, and no healing.
    let (sower, briar) = (skill(Kind::Fern, 0), skill(Kind::Fern, 1));
    let most = |e: &[Event]| e.iter().filter_map(|e| if let Event::Hit { amount, critical: false, .. } = e { Some(*amount) } else { None }).max().unwrap();
    assert!((175..=185).contains(&(most(&briar.1) * 100 / most(&sower.1))));
    let heals = |e: &[Event]| e.iter().any(|e| matches!(e, Event::Heal { .. }));
    assert!(heals(&sower.1) && !heals(&briar.1));
    assert!(Kind::Fern.stats(1).skill_every < Kind::Fern.stats(0).skill_every);
    // Shields: Rampart 60, Urchin 60, Quake.
    let shield = |k, f, act_: u8| act(k, f, act_, 2).0.heroes[0].shield;
    assert_eq!((shield(Kind::Cairn, 0, Input::AUTO), shield(Kind::Cairn, 2, Input::AUTO), shield(Kind::Thorn, 2, Input::AUTO)), (0, 60, 60));
    assert!(shield(Kind::Cairn, 0, Input::ULT) > 200);
    // Stream bounces, Tide pushes instead, Spring heals.
    let attack = |k, f| act(k, f, 0, 25).1;
    assert!(done(&attack(Kind::Rill, 0), How::Attack).0 > done(&attack(Kind::Rill, 1), How::Attack).0);
    assert!(Kind::Rill.stats(1).damage > Kind::Rill.stats(0).damage);
    assert!(heals(&skill(Kind::Rill, 2).1) && !heals(&skill(Kind::Rill, 0).1));
    // Hawk Moth goes through creatures. Anvil hits several.
    assert!(done(&act(Kind::Wisp, 1, 0, 24).1, How::Attack).0 >= 2);
    assert!(done(&act(Kind::Cairn, 1, 0, 12).1, How::Attack).0 >= 2);
    // Dirge: 40% more damage for five seconds.
    let s = ultimate(Kind::Knell, 0, 1).0;
    assert!(s.foes.iter().all(|f| f.cursed >= 99 && f.stun > 0));
    // Eclipse: five seconds, all hits critical, nobody seen.
    let s = ultimate(Kind::Wisp, 0, 1).0;
    assert!(s.heroes[0].eclipse == 100 && !s.seen(0));
    // Bloom heals for five seconds, Storm spins for four.
    assert!(heals(&ultimate(Kind::Fern, 0, 100).1));
    assert!(ultimate(Kind::Gale, 0, 79).0.heroes[0].storm > 0 && ultimate(Kind::Gale, 0, 82).0.heroes[0].storm == 0);
    // Nothing hurts Gale and Thorn during a dash.
    for kind in [Kind::Gale, Kind::Thorn] {
        let mut s = act(kind, 0, Input::AUTO, 2).0;
        assert!(s.heroes[0].dash.is_some());
        let hp = s.heroes[0].hp;
        s.hurt(0, 50, None);
        assert_eq!(s.heroes[0].hp, hp);
    }
    // A creature Gale's dash takes down makes it ready again.
    let mut s = sim(Kind::Gale, 0, 7, 0);
    foe(&mut s, Foe::Gnat, 0, 1_500, None);
    foe(&mut s, Foe::Barnacle, 0, 9_000, None);
    let mut frame = Frame::default();
    frame.inputs[0].act = Input::AUTO;
    s.step(&frame);
    for _ in 0..8 {
        s.step(&Frame::default());
    }
    assert_eq!(s.heroes[0].skill_cd, 0);
    // The lantern draws creatures.
    let s = act(Kind::Wisp, 0, Input::AUTO, 2).0;
    assert!(s.helpers.iter().any(|h| h.kind == HelperKind::Lantern));
}

#[test]
fn every_boss_makes_every_move() {
    for (n, kind) in FOES.iter().copied().filter(|f| f.boss()).enumerate() {
        for phase in 0..3 {
            let mut s = sim(Kind::Cairn, 0, n as u64, 0);
            s.room = crate::rooms::hall(&[]);
            s.foes.clear();
            s.run.kind = RoomKind::Boss;
            s.heroes[0].pos = v(0, -6_000);
            s.appear(kind, v(0, 3_000), None, 1);
            let t = s.foes[0].id;
            let mut made = BTreeSet::new();
            let mut seen: Vec<Event> = vec![];
            for _ in 0..2_400 {
                let f = s.foe_mut(t).unwrap();
                f.hp = f.max * [90, 50, 20][phase] / 100;
                if f.boss.left > 0 {
                    made.insert(f.boss.index as usize % moves(kind, phase).len());
                }
                s.run.age = 100;
                s.heroes[0].hp = 800;
                s.foes.retain(|f| f.kind.boss());
                s.step(&Frame::default());
                seen.extend_from_slice(&s.events);
                assert!(s.foes.iter().all(|f| s.room.inside(f.pos, 0)), "{kind:?} left the room");
            }
            assert_eq!(made.len(), moves(kind, phase).len(), "{kind:?} {phase}");
            assert!(seen.iter().any(|e| matches!(e, Event::Hurt { .. })), "{kind:?} {phase} never hurts someone who stands still");
        }
    }
}

/// No heavy hit comes without time to walk out of it.
#[test]
fn heavy_hits_give_time() {
    let speed = KINDS.iter().map(|k| k.stats(0).speed).min().unwrap();
    for kind in FOES.iter().copied() {
        let mut s = sim(Kind::Cairn, 0, 3, 0);
        s.room = crate::rooms::hall(&[]);
        s.heroes[0].pos = v(0, -3_000);
        let boss = kind.boss();
        // As strong as where it lives.
        s.run.world = match kind {
            Foe::Maggot | Foe::Egg => 2,
            _ => kind.info().world.min(3),
        };
        let t = foe(&mut s, kind, 0, if boss { 6_000 } else { 1_600 }, None);
        let mut old = BTreeSet::new();
        let world = s.run.world;
        for n in 0..3_000 {
            s.run.world = world;
            if let Some(f) = s.foe_mut(t) {
                f.hp = f.max * (100 - 33 * (n / 1_000)) / 100;
            }
            s.heroes[0].hp = 800;
            s.heroes[0].safe = 9;
            s.run.age = 100;
            s.foes.retain(|f| f.id == t);
            s.step(&Frame::default());
            for z in s.zones.iter().filter(|z| z.by.is_none() && z.kind == ZoneKind::Slam && old.insert(z.id)) {
                let out = (z.radius + HERO_RADIUS / 2 - s.heroes[0].pos.dist(z.pos)).max(0) / speed;
                assert!(z.delay as i32 > out, "{kind:?}: {} ticks to walk {out}", z.delay);
                assert!(z.damage < 25 || z.delay as i32 >= out + 5, "{kind:?}: {} ticks to notice and walk {out}", z.delay);
                assert!(z.damage < 25 || z.delay >= 15, "{kind:?}: {} damage after {} ticks", z.damage, z.delay);
            }
        }
    }
}

#[test]
fn every_elite_is_different() {
    let world = |way: Option<Trait>| {
        let mut s = sim(Kind::Cairn, 0, 11, 0);
        s.room = crate::rooms::hall(&[]);
        s.heroes[0].pos = V::ZERO;
        let t = foe(&mut s, Foe::Mite, 0, 4_000, way);
        (s, t)
    };
    let run = |s: &mut Sim, ticks: u32| {
        for _ in 0..ticks {
            s.heroes[0].attack_cd = 9;
            s.heroes[0].hp = 700;
            s.step(&Frame::default());
        }
    };
    for (way, name, _) in TRAITS {
        let (mut s, t) = world(Some(way));
        let ok = match way {
            Trait::Swift => {
                let (mut o, u) = world(Some(Trait::Volatile));
                run(&mut s, 8);
                run(&mut o, 8);
                s.foe(t).unwrap().pos.y < o.foe(u).unwrap().pos.y - 200
            }
            Trait::Armoured => {
                let first = std::mem::take(&mut s.foe_mut(t).unwrap().shield);
                run(&mut s, 245);
                first > 0 && s.foe(t).unwrap().shield > 0
            }
            Trait::Burning => {
                run(&mut s, 20);
                s.zones.iter().any(|z| z.kind == ZoneKind::Flame)
            }
            Trait::Splitting => {
                s.hit(0, t, 100_000, How::Attack);
                s.foes.iter().filter(|f| f.hp > 0).count() == 4
            }
            Trait::Volatile => {
                s.hit(0, t, 100_000, How::Attack);
                s.zones.iter().any(|z| z.kind == ZoneKind::Slam)
            }
            Trait::Thirsty => {
                s.foe_mut(t).unwrap().hp = 50;
                run(&mut s, 120);
                s.foe(t).unwrap().hp > 50
            }
            Trait::Mending => {
                s.foe_mut(t).unwrap().hp = 50;
                run(&mut s, 45);
                s.foe(t).unwrap().hp > 50
            }
            Trait::Thorny => {
                s.hit(0, t, 1, How::Attack);
                s.shots.len() == 8
            }
            Trait::Leading => {
                let hp = s.heroes[0].hp;
                s.hurt(0, 20, Some((t, Foe::Mite)));
                hp - s.heroes[0].hp == 25
            }
            Trait::Stormy => {
                s.foe_mut(t).unwrap().pos = v(0, 9_000);
                run(&mut s, 122);
                s.zones.iter().any(|z| z.radius == 1_500) || s.heroes[0].damage_taken > 0
            }
        };
        assert!(ok, "{name}");
    }
}

#[test]
fn every_event_outcome_applies() {
    for (e, info) in EVENTS.iter().enumerate() {
        for (n, choice) in info.choices.iter().enumerate() {
            let mut s = sim(Kind::Cairn, 0, 13, 0);
            next_room(&mut s, RoomKind::Event);
            s.heroes[0].gifts = vec![own(Gift::RimeAttack), own(Gift::Keen)];
            s.heroes[0].hp = 400;
            s.heroes[0].marrow = 100;
            s.run.wake = 500;
            s.run.stage = 2;
            let old = s.clone();
            s.heroes[0].pos = s.run.stations[0].at;
            let cards = info.choices.iter().enumerate().map(|(n, c)| (Card::Event(e as u8, n as u8), c.price)).collect();
            s.run.stations[0].offers[0] = Some(Offer { n: 9, kind: OfferKind::Event(e as u8), cards });
            s.choose(0, n as u8 + 1, 0);
            let (h, o) = (&s.heroes[0].clone(), &old.heroes[0]);
            let what = format!("{} / {}", info.name, choice.name);
            let sum = |f: fn(&Outcome) -> i32| choice.does.iter().map(f).sum::<i32>();
            let wake = sum(|o| if let Outcome::Wake(n) = o { *n } else { 0 });
            assert_eq!(s.run.wake, old.run.wake + wake, "{what}");
            let marrow = sum(|o| if let Outcome::Marrow(n) = o { *n } else { 0 });
            assert_eq!(h.marrow, o.marrow + marrow - choice.price, "{what}");
            let life = sum(|o| if let Outcome::Life(n) = o { *n } else { 0 });
            assert_eq!(h.max_hp(), o.max_hp() + life, "{what}");
            assert_eq!(h.might, sum(|o| if let Outcome::Might(n) = o { *n } else { 0 }), "{what}");
            for d in choice.does {
                let levels = |h: &Hero| h.gifts.iter().map(|g| g.level as i32).sum::<i32>();
                let ok = match *d {
                    Outcome::Heal(_) => h.hp > o.hp,
                    Outcome::Hurt(_) => h.hp < o.hp + life.max(0),
                    Outcome::Relic => h.relics.len() as i32 == sum(|o| (*o == Outcome::Relic) as i32),
                    Outcome::Gifts => h.offers.len() as i32 == sum(|o| (*o == Outcome::Gifts) as i32),
                    Outcome::Art => h.offers[0].kind == OfferKind::Art,
                    // The event that remembers it comes next, and not without it.
                    Outcome::Mark(m) => {
                        let of = |marks: &[u8]| events_for(0, marks, &[]).iter().filter(|e| EVENTS[**e as usize].after == m).count();
                        next_room(&mut s, RoomKind::Event);
                        let crate::run::Place::Shrine(now) = s.run.stations[0].place else { panic!() };
                        of(&[]) == 0 && of(&[m]) == 1 && EVENTS[now as usize].after == m
                    }
                    Outcome::RareGifts => h.offers[0].cards.iter().all(|c| matches!(c.0, Card::Gift(o, _) if o.rarity > 0)),
                    Outcome::Improve => levels(h) == sum(|o| (*o == Outcome::Improve) as i32),
                    Outcome::LoseGift => h.gifts.len() == 1,
                    Outcome::Memory => s.run.memories as usize == choice.does.iter().filter(|o| matches!(o, Outcome::Memory | Outcome::Relic)).count(),
                    Outcome::Ambush => s.run.phase == Phase::Fight && !s.run.waves.is_empty(),
                    _ => true,
                };
                assert!(ok, "{what}: {d:?}");
            }
            // Numbers in the text are the numbers used, and none is left out.
            let used: BTreeSet<i32> = choice
                .does
                .iter()
                .filter_map(|o| match *o {
                    Outcome::Heal(100) => None,
                    Outcome::Heal(n) | Outcome::Hurt(n) | Outcome::Life(n) | Outcome::Marrow(n) | Outcome::Might(n) => Some(n.abs()),
                    Outcome::Wake(n) => Some(n.abs() / 10),
                    _ => None,
                })
                .chain((choice.price > 0).then_some(choice.price))
                .collect();
            assert_eq!(numbers(choice.text), used, "{what}");
        }
    }
}

/// They have to fit under their pictures on a small phone.
#[test]
fn memories_are_short() {
    let long: Vec<_> = MEMORIES.iter().filter(|m| m.1.len() > 130).collect();
    assert!(long.is_empty(), "{long:?}");
}

/// The first relic on the way down brings a memory, the ones after it and those from the start don't.
#[test]
fn the_first_relic_brings_a_memory() {
    let mut s = sim(Kind::Cairn, 0, 13, 0);
    s.run.rooms = 0;
    s.relic_by_chance(0);
    assert_eq!(s.run.memories, 0);
    next_room(&mut s, RoomKind::Event);
    s.run.rooms = 1;
    for _ in 0..3 {
        s.relic_by_chance(0);
        assert_eq!(s.run.memories, 1);
    }
    let mut s = sim(Kind::Cairn, 0, 13, 0);
    s.setup.song = true;
    s.run.rooms = 1;
    s.relic_by_chance(0);
    assert_eq!(s.run.memories, 0, "whoever knows the song has them all");
}

fn numbers(text: &str) -> BTreeSet<i32> {
    text.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse().ok()).collect()
}

/// Every depth changes something, and its number is the one in its text.
#[test]
fn depths_do_what_they_say() {
    let made = |depth: u8, kind: Foe, elite: Option<Trait>| {
        let mut s = sim(Kind::Cairn, 0, 5, depth);
        let t = foe(&mut s, kind, 0, 3_000, elite);
        let f = s.foe(t).unwrap();
        (f.max, f.damage)
    };
    let more = |a: i32, b: i32| ((a as f64 / b as f64 - 1.0) * 100.0).round() as i32;
    let says = |depth: usize| *numbers(DEPTHS[depth - 1]).iter().next().unwrap();
    assert!((more(made(1, Foe::Tusker, None).0, made(0, Foe::Tusker, None).0) - says(1)).abs() <= 1);
    assert!((more(made(2, Foe::Tusker, None).1, made(1, Foe::Tusker, None).1) - says(2)).abs() <= 3);
    let boss = made(5, Foe::TheHeart, None).0 - made(4, Foe::TheHeart, None).0;
    assert!((more(boss + made(0, Foe::TheHeart, None).0, made(0, Foe::TheHeart, None).0) - says(5)).abs() <= 1);
    assert!((more(made(10, Foe::Tusker, Some(Trait::Swift)).0, made(9, Foe::Tusker, Some(Trait::Swift)).0) - says(10)).abs() <= 1);
    let hit = made(15, Foe::TheHeart, None).1 - made(14, Foe::TheHeart, None).1;
    assert!((more(hit + made(0, Foe::TheHeart, None).1, made(0, Foe::TheHeart, None).1) - says(15)).abs() <= 3);
    let last = made(18, Foe::Tusker, None).0 - made(17, Foe::Tusker, None).0;
    assert!((more(last + made(0, Foe::Tusker, None).0, made(0, Foe::Tusker, None).0) - says(18)).abs() <= 1);
    assert_eq!(sim(Kind::Cairn, 0, 5, 11).run.wake, 10 * says(11));
    let (weak, full) = (sim(Kind::Cairn, 0, 5, 20).heroes[0].max_hp(), sim(Kind::Cairn, 0, 5, 19).heroes[0].max_hp());
    assert_eq!(weak, full - full / 5);
    // Healing, resting.
    let healed = |depth| {
        let mut s = sim(Kind::Cairn, 0, 5, depth);
        s.heroes[0].hp = 100;
        s.heal(None, 0, 100);
        s.heroes[0].hp - 100
    };
    assert_eq!((healed(5), healed(6)), (100, 75));
}

#[test]
fn texts_are_whole() {
    let mut names = BTreeSet::new();
    let mut new = |n: &'static str| assert!(names.insert(n), "two things are called {n}");
    for g in GIFTS {
        let i = g.info();
        assert_eq!(i.text.matches("{}").count(), 1, "{}", i.name);
        assert_eq!(i.text.matches(['{', '}']).count(), 2, "{}", i.name);
        new(i.name);
    }
    RELICS.iter().for_each(|r| new(r.info().name));
    TALENT_INFO.iter().for_each(|t| {
        assert_eq!(t.text.contains("{}"), t.ranks > 1, "{}", t.name);
        new(t.name)
    });
    FOES.iter().for_each(|f| new(f.info().name));
    TRAITS.iter().for_each(|t| new(t.1));
    EVENTS.iter().for_each(|e| new(e.name));
    OMENS.iter().for_each(|o| new(o.info().name));
    ARTS.iter().for_each(|a| new(a.info().name));
    GOALS.iter().for_each(|g| new(g.info().0));
    HAZARDS.iter().for_each(|h| new(h.info().0));
    SPIRITS.iter().for_each(|s| new(s.name()));
    for k in KINDS {
        new(k.info().name);
        new(k.info().skill[0]);
        new(k.info().ultimate[0]);
        k.info().forms.iter().for_each(|f| new(f[0]));
    }
    let mut feats = BTreeSet::new();
    assert!(FEATS.iter().all(|f| feats.insert(f.name)));
    for a in ARTS {
        assert!(a.info().text.matches("{}").count() <= 1 && a.info().text.matches(['{', '}']).count() <= 2, "{}", a.info().name);
    }
    let plain = RELICS.iter().map(|r| r.info().text).chain(OMENS.iter().map(|o| o.info().text)).chain(GOALS.iter().map(|g| g.info().1)).chain(HAZARDS.iter().map(|h| h.info().1)).chain(FEATS.iter().map(|f| f.text)).chain(FOES.iter().map(|f| f.info().text)).chain(TRAITS.iter().map(|t| t.2)).chain(DEPTHS);
    let rest = EVENTS.iter().flat_map(|e| e.choices.iter().map(|c| c.text).chain([e.text])).chain(MEMORIES.iter().map(|m| m.1));
    for text in plain.chain(rest) {
        assert!(!text.is_empty() && !text.contains(['{', '}']), "{text}");
    }
}

/// A gift is offered only to those who can use it, and at most one is held for each of the four places.
#[test]
fn bots_only_hold_what_fits() {
    for seed in 0..6 {
        let mut s = sim(KINDS[seed as usize], 0, seed, 0);
        s = Sim::new(s.setup);
        while !s.over() && s.tick < 20_000 {
            s.step(&Frame { bots: 7, ..Default::default() });
        }
        for p in [crate::gifts::Place::Attack, crate::gifts::Place::Skill, crate::gifts::Place::Ultimate, crate::gifts::Place::Walk] {
            assert!(s.heroes[0].gifts.iter().filter(|o| o.gift.info().place == p).count() <= 1);
        }
    }
}

/// Two quick taps take one card, not one of each of two offers.
#[test]
fn a_late_tap_takes_nothing() {
    let mut s = sim(Kind::Ember, 0, 4, 0);
    s.run.phase = Phase::Clear;
    s.give(0, OfferKind::Relics, vec![(Card::Marrow(10), 0)]);
    s.give(0, OfferKind::Relics, vec![(Card::Marrow(100), 0)]);
    let n = s.offer(0).unwrap().n;
    s.choose(0, 1, n);
    s.choose(0, 1, n);
    assert_eq!((s.heroes[0].marrow, s.heroes[0].offers.len()), (10, 1));
    let m = s.offer(0).unwrap().n;
    assert_ne!(n, m);
    s.choose(0, 1, m);
    assert_eq!(s.heroes[0].marrow, 110);
    // The merchant's cards move up after each one that is bought.
    next_room(&mut s, RoomKind::Shop);
    s.heroes[0].marrow = 1_000;
    s.heroes[0].pos = s.run.stations[0].at;
    let shop = s.offer(0).unwrap().clone();
    s.choose(0, 1, shop.n);
    s.choose(0, 1, shop.n);
    assert_eq!(s.offer(0).unwrap().cards.len(), shop.cards.len() - 1);
    assert_ne!(s.offer(0).unwrap().n, shop.n);
}

/// The end is offered to those who were down too, so somebody can always choose it.
#[test]
fn the_song_waits_for_nobody_who_is_down() {
    let hero = |kind| Some(Pick { kind, form: 0, skin: 0, talents: [0; TALENTS], skill: 2 });
    let mut s = Sim::new(Setup { seed: 1, picks: [hero(Kind::Ember), hero(Kind::Cairn), None], depth: 0, song: true, omen: None, first: false });
    s.heroes.iter_mut().for_each(|h| h.offers.clear());
    (s.run.world, s.run.step) = (3, ROOMS);
    next_room(&mut s, RoomKind::Boss);
    s.hurt(0, 100_000, None);
    assert!(s.heroes[0].down);
    s.foes.clear();
    let bots = 0b110;
    s.step(&Frame { bots, ..Default::default() });
    assert_eq!(s.run.phase, Phase::Song);
    let mut frame = Frame { bots, ..Default::default() };
    frame.inputs[0].pick = 2;
    for _ in 0..5 {
        s.step(&frame);
    }
    assert_eq!((s.run.phase, s.run.ending), (Phase::Won, 2));
}

/// With a friend who waits, the first cards are taken for whoever doesn't choose. Alone there is no hurry.
#[test]
fn nobody_waits_for_ever() {
    let hero = |kind| Some(Pick { kind, form: 0, skin: 0, talents: [0; TALENTS], skill: 2 });
    // Alone, with a bot, and with another person.
    for (friend, bots) in [(None, 0), (hero(Kind::Cairn), 0b10), (hero(Kind::Cairn), 0)] {
        let mut s = Sim::new(Setup { seed: 1, picks: [hero(Kind::Ember), friend, None], depth: 0, song: false, omen: None, first: false });
        for _ in 0..WAIT_MOST * 2 + 100 {
            s.step(&Frame { bots, ..Default::default() });
        }
        // Two people who both still choose keep nobody waiting, once there is an omen.
        assert!(s.run.phase == Phase::Begin && s.heroes[0].gifts.is_empty() && s.run.doors.is_empty());
        assert_eq!(s.run.omen.is_some(), friend.is_some() && bots == 0);
        if s.run.omen.is_some() {
            let mut f = Frame::default();
            f.inputs[1].pick = 1;
            s.heroes[1].pos = s.run.stations[1].at;
            s.step(&f);
            assert!(!s.heroes[1].gifts.is_empty());
            for n in 0..WAIT_MOST + 5 {
                assert!(n >= WAIT_MOST - 5 || s.heroes[0].gifts.is_empty());
                s.step(&Frame::default());
            }
            assert!(!s.heroes[0].gifts.is_empty() && s.run.doors.len() == 1);
        }
    }
}

/// Skills and ultimates heal, shield and hatch only during a fight.
#[test]
fn nothing_to_gain_in_a_clear_room() {
    for kind in KINDS {
        for form in 0..3 {
            let mut s = sim(kind, form, 5, 0);
            s.heroes[0].gifts = vec![own(Gift::MarrowSkill), own(Gift::SwarmSkill)];
            next_room(&mut s, RoomKind::Rest);
            s.run.doors.clear();
            s.heroes[0].hp = 100;
            for _ in 0..600 {
                s.heroes[0].ult = ULT_FULL;
                let mut f = Frame::default();
                f.inputs[0].act = Input::AUTO | Input::ULT;
                s.step(&f);
            }
            let h = &s.heroes[0];
            assert_eq!((h.hp, h.shield, s.grubs(0)), (100, 0, 0), "{kind:?} {form}");
        }
    }
}

/// Bots play runs, and no gift they are offered would do nothing.
#[test]
fn no_offered_gift_is_dead() {
    let mut seen = 0;
    for seed in 0..24u64 {
        let hero = Pick { kind: KINDS[seed as usize % 8], form: (seed % 3) as u8, skin: 0, talents: [2; TALENTS], skill: 2 };
        let mut s = Sim::new(Setup { seed, picks: [Some(hero), None, None], depth: 0, song: false, omen: None, first: false });
        let mut n = 0;
        while !s.over() && s.tick < 30_000 {
            s.step(&Frame { bots: 1, ..Default::default() });
            let Some(o) = s.offer(0).filter(|o| o.n != n) else { continue };
            n = o.n;
            for (card, _) in &o.cards {
                if let Card::Gift(o, _) = card {
                    seen += 1;
                    assert!(o.gift.needs().iter().all(|n| s.heroes[0].sources(*n)), "{:?} for {:?}", o.gift, s.heroes[0].gifts);
                }
            }
        }
    }
    assert!(seen > 300);
}

/// What the way down holds, room by room, for someone who takes the first door each time.
fn the_way(setup: Setup, other: bool) -> Vec<String> {
    let mut s = Sim::new(setup);
    let mut out = vec![];
    // Another way to fight: other chances, other times, other gifts.
    if other {
        s.rng = Rng::new(4_321);
    }
    while !s.over() && out.len() < 60 {
        s.heroes[0].hp = s.heroes[0].max_hp();
        if s.fighting() {
            if s.run.age == 1 {
                let kinds: Vec<Foe> = s.run.waves.iter().flatten().map(|w| w.0).collect();
                out.push(format!("{:?} {kinds:?} {:?}", s.room.chambers, s.hazard.as_ref().map(|h| &h.spots)));
            }
            if s.run.age > if other { 90 } else { 30 } {
                s.run.waves.clear();
                s.foes.clear();
                s.run.task = Default::default();
            }
        }
        let mut f = Frame::default();
        // Omens and first gifts wait in the entrance.
        let station = s.run.stations.iter().find(|t| s.run.entrance && t.offers[0].is_some()).map(|t| t.at);
        if let Some(at) = station {
            s.heroes[0].pos = at;
        }
        if !s.heroes[0].offers.is_empty() || station.is_some() {
            f.inputs[0].pick = if other { 2 } else { 1 };
            if other && s.tick.is_multiple_of(2) {
                f.inputs[0].pick = 1;
            }
        } else if matches!(s.run.phase, Phase::Begin | Phase::Clear) && s.run.leaving.1 == 0 && !s.run.doors.is_empty() {
            // Nerves and merchants are passed by.
            let d = s.run.doors[0].at;
            out.push(s.run.doors.iter().map(|d| format!("{:?} {:?} {:?}", d.kind, d.reward, d.goal)).collect::<Vec<_>>().join(", "));
            s.heroes[0].pos = d;
        }
        s.run.wake = 0;
        s.step(&f);
    }
    out
}

/// The daily run and the trials are the same for everyone, however they play.
#[test]
fn a_fixed_run_is_the_same_for_all() {
    for seed in 0..8 {
        let setup = Setup { omen: Some(crate::omens::Omen::ThickShells), seed, ..daily(seed as u32) };
        let (a, b) = (the_way(setup, false), the_way(setup, true));
        assert!(a.len() > 30, "{}", a.len());
        for (n, (a, b)) in a.iter().zip(&b).enumerate() {
            // Map Scrap adds a door to those that are there.
            assert!(a.starts_with(b.as_str()) || b.starts_with(a.as_str()), "seed {seed}, {n}:\n{a}\n{b}");
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Thing {
    Gift(Gift),
    Relic(Relic),
    Art(crate::arts::Art),
}

/// The most hits in one tick after a single attack with these, and how many hits in the last second of eight weren't
/// made by something that goes on by itself.
fn one_attack(things: &[Thing]) -> (usize, usize) {
    let kind = things.iter().find_map(|t| if let Thing::Art(a) = t { Some(a.info().hero) } else { None });
    let mut s = sim(kind.unwrap_or(Kind::Ember), 0, 3, 0);
    s.room = crate::rooms::hall(&[]);
    s.heroes[0].pos = V::ZERO;
    for t in things {
        match *t {
            Thing::Gift(g) => s.heroes[0].gifts.push(own(g)),
            Thing::Relic(r) => s.heroes[0].relics.push(r),
            Thing::Art(a) => s.heroes[0].arts.push(a),
        }
    }
    for (x, y) in [(0, 1_600), (900, 2_100), (-900, 2_100), (0, 3_000)] {
        let t = foe(&mut s, Foe::Barnacle, x, y, None);
        let f = s.foe_mut(t).unwrap();
        (f.hp, f.max, f.cd) = (1_000_000, 1_000_000, 100_000);
    }
    let (mut most, mut late) = (0, 0);
    for n in 0..160 {
        if s.heroes[0].attacks > 0 {
            s.heroes[0].attack_cd = 100;
        }
        s.step(&Frame::default());
        let itself = !s.helpers.is_empty() || s.heroes[0].gift(Gift::Thunderhead) + s.heroes[0].art(crate::arts::Art::Halo) > 0;
        let hits = s.events.iter().filter(|e| matches!(e, Event::Hit { how, .. } if *how != How::Slow)).count();
        most = most.max(hits);
        late += if n >= 140 && !itself { hits } else { 0 };
    }
    (most, late)
}

/// Nothing feeds itself: not two or three things together that each cause the other.
#[test]
fn one_attack_dies_down() {
    let mut all: Vec<Thing> = GIFTS.iter().map(|g| Thing::Gift(*g)).collect();
    all.extend(RELICS.iter().map(|r| Thing::Relic(*r)));
    all.extend(crate::arts::ARTS.iter().map(|a| Thing::Art(*a)));
    let mut sets: Vec<Vec<Thing>> = vec![];
    for (n, a) in all.iter().enumerate() {
        sets.extend(all[..n].iter().map(|b| vec![*a, *b]));
    }
    sets.push([Gift::Silence, Gift::Thunderclap, Gift::Conductor].map(Thing::Gift).to_vec());
    let mut rng = Rng::new(5);
    for _ in 0..600 {
        sets.push((0..3 + rng.below(3)).map(|_| all[rng.below(all.len() as u32) as usize]).collect());
    }
    let hero = |t: &Thing| if let Thing::Art(a) = t { Some(a.info().hero) } else { None };
    sets.retain(|s| {
        let heroes: Vec<Kind> = s.iter().filter_map(hero).collect();
        heroes.iter().all(|h| *h == heroes[0])
    });
    let numbers: Vec<usize> = (0..sets.len()).collect();
    let wrong = failing(&numbers, |n| {
        let (most, late) = one_attack(&sets[n]);
        (most > 40 || late > 0).then(|| format!("{:?}: {most} hits in a tick, {late} in the last second", sets[n]))
    });
    assert!(wrong.is_empty(), "{} of {}: {}", wrong.len(), sets.len(), wrong[..wrong.len().min(8)].join("\n"));
}

/// What one hero with these arts does in some seconds among creatures that stay where they are put.
struct Scene {
    s: Sim,
    events: Vec<Event>,
    /// Zones and shots that were there at some time, by their number.
    zones: std::collections::BTreeMap<u32, crate::sim::Zone>,
}

struct Plan {
    arts: Vec<crate::arts::Art>,
    form: u8,
    act: u8,
    walk: bool,
    ticks: u32,
    /// Where creatures stand.
    at: Vec<(i32, i32)>,
    prepare: fn(&mut Sim),
    /// Called before each tick.
    each: fn(&mut Sim),
    attacks: bool,
}

impl Default for Plan {
    fn default() -> Self {
        let at = vec![(0, 1_700), (900, 2_200), (-900, 2_200), (0, 3_600)];
        Plan { arts: vec![], form: 0, act: 0, walk: false, ticks: 100, at, prepare: |_| {}, each: |_| {}, attacks: false }
    }
}

fn scene(kind: Kind, p: Plan) -> Scene {
    let mut s = sim(kind, p.form, 7, 0);
    s.room = crate::rooms::hall(&[]);
    let h = &mut s.heroes[0];
    (h.pos, h.ult, h.hp, h.arts) = (V::ZERO, ULT_FULL, 300, p.arts);
    for (x, y) in p.at {
        let t = foe(&mut s, Foe::Tusker, x, y, None);
        let f = s.foe_mut(t).unwrap();
        (f.hp, f.max, f.cd) = (50_000, 50_000, 100_000);
        // Its hard front looks away.
        f.face = v(0, 1000);
    }
    (p.prepare)(&mut s);
    let (mut events, mut zones) = (vec![], std::collections::BTreeMap::new());
    for n in 0..p.ticks {
        let mut frame = Frame::default();
        if n == 0 {
            frame.inputs[0].act = p.act;
        }
        if p.walk {
            frame.inputs[0].mv = (0, if n % 40 < 20 { 100 } else { -100 });
        }
        if !p.attacks {
            s.heroes[0].attack_cd = 100;
        }
        for f in &mut s.foes {
            // They stay, unless something moves them.
            (f.stun, f.cd) = (f.stun.max(2), 100_000);
        }
        s.events.clear();
        (p.each)(&mut s);
        events.extend_from_slice(&s.events);
        s.step(&frame);
        events.extend_from_slice(&s.events);
        for z in &s.zones {
            zones.entry(z.id).or_insert_with(|| z.clone());
        }
    }
    Scene { s, events, zones }
}

impl Scene {
    fn hits(&self, how: How) -> (usize, i32) {
        done(&self.events, how)
    }
    fn amounts(&self, how: How) -> Vec<i32> {
        self.events.iter().filter_map(|e| if let Event::Hit { amount, how: h, critical: false, .. } = e { (*h == how).then_some(*amount) } else { None }).collect()
    }
    fn zones(&self, kind: ZoneKind) -> usize {
        self.zones.values().filter(|z| z.kind == kind).count()
    }
}

#[test]
fn every_art_does_what_it_says() {
    use Art::*;
    let mut wrong = vec![];
    for art in ARTS.iter().copied() {
        let (kind, n) = (art.info().hero, art.info().value);
        for form in (0..3).filter(|f| art.fits(kind, *f)) {
            // The same scene without and with the art.
            let both = |make: &dyn Fn() -> Plan| {
                [false, true].map(|with| scene(kind, Plan { arts: if with { vec![art] } else { vec![] }, form, ..make() }))
            };
            let skill = || Plan { act: Input::AUTO, ..Default::default() };
            let ult = || Plan { act: Input::ULT, ticks: 180, ..Default::default() };
            let attack = || Plan { attacks: true, ticks: 240, ..Default::default() };
            let has = |s: &Scene, how: How, amount: i32, least: usize| s.amounts(how).iter().filter(|a| **a == amount).count() >= least;
            let ok = match art {
                FlyingSparks | LightTrail => {
                    let [a, b] = both(&|| Plan { at: vec![(0, 1_500), (700, 2_000), (0, -1_500), (0, -3_000)], ..skill() });
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 2)
                }
                ScorchedGround | NeedleCarpet => {
                    let [a, b] = both(&skill);
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 8)
                }
                LongFlame => {
                    let [a, b] = both(&attack);
                    let each = kind.stats(form).damage * if form == 1 { 3 } else { 1 } * n / 100;
                    !has(&a, How::Attack, each, 1) && has(&b, How::Attack, each, 6)
                }
                FallingStars => {
                    let [a, b] = both(&ult);
                    a.zones(ZoneKind::Meteor) == 1 && b.zones(ZoneKind::Meteor) == 3 && has(&b, How::Ultimate, n, 2) && b.zones(ZoneKind::Burn) == 1
                }
                Recoil => {
                    let [a, b] = both(&|| Plan { ticks: 6, each: |s| s.hurt(0, 5, None), ..skill() });
                    let back = b.s.heroes[0].pos;
                    a.s.heroes[0].pos == V::ZERO && (back.y + n * 1_000).abs() < 100 && b.s.heroes[0].damage_taken < a.s.heroes[0].damage_taken
                }
                FireDance | NightFlight => {
                    let act = if art == FireDance { Input::AUTO } else { Input::ULT };
                    let [a, b] = both(&|| Plan { act, walk: true, attacks: true, ticks: 60, ..Default::default() });
                    a.hits(How::Attack).0 == 0 && b.hits(How::Attack).0 >= 2
                }
                StandingStones => {
                    let [a, b] = both(&|| Plan { ticks: 14, ..skill() });
                    let stops = |s: &Scene| s.s.shot_stopped(v(0, 1_000));
                    !stops(&a) && stops(&b) && b.s.zones.iter().any(|z| z.kind == ZoneKind::Wall && z.ticks > 100 && z.ticks <= 20 * n as u16)
                }
                Landslide => {
                    let [a, b] = both(&|| Plan { at: vec![(0, 5_500), (1_500, 5_500)], ..skill() });
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 2)
                }
                HardPush => {
                    let [a, b] = both(&attack);
                    // Pushed, or something was in the way.
                    let far = |s: &Scene| s.s.foes[0].pos.len();
                    far(&b) > far(&a) + 1_000 || has(&b, How::Gift, n, 1)
                }
                Aftershock => {
                    let [a, b] = both(&ult);
                    !has(&a, How::Ultimate, n, 1) && has(&b, How::Ultimate, n, 6)
                }
                SetInStone => {
                    let [a, b] = both(&|| Plan { ticks: 130, each: |s| if s.tick % 30 == 25 { s.hurt(0, 5, None) }, ..Default::default() });
                    // Hits after 25, 55, 85 and 115 ticks: the first is kept off, and one after five seconds.
                    a.s.heroes[0].damage_taken - b.s.heroes[0].damage_taken >= 5
                }
                ThrownStones => {
                    let [a, b] = both(&attack);
                    let each = kind.stats(form).damage * n / 100;
                    !has(&a, How::Gift, each, 1) && has(&b, How::Gift, each, 3)
                }
                Snare | PinnedDown => {
                    let act = if art == Snare { Input::AUTO } else { Input::ULT };
                    let [a, b] = both(&|| Plan { act, ticks: 12, ..Default::default() });
                    let held = |s: &Scene| s.s.foes.iter().map(|f| f.held).max().unwrap() as i32;
                    held(&a) == 0 && held(&b) > 8 && held(&b) <= 20 * n
                }
                ReturningSeed | Undertow => {
                    let [a, b] = both(&skill);
                    b.hits(How::Skill).0 > a.hits(How::Skill).0
                }
                WildFlowers => {
                    let [a, b] = both(&attack);
                    a.zones(ZoneKind::Sprout) == 0 && b.zones(ZoneKind::Sprout) as u32 == b.s.heroes[0].attacks / n as u32
                }
                WalkingGarden => {
                    let [a, b] = both(&|| Plan { walk: true, ticks: 110, ..ult() });
                    let last = b.s.zones.iter().find(|z| z.kind == ZoneKind::Bloom);
                    !a.s.zones.iter().any(|z| z.kind == ZoneKind::Bloom) && last.is_some_and(|z| z.pos.within(b.s.heroes[0].pos, 300))
                }
                Overgrowth => {
                    let [a, b] = both(&|| Plan { each: |s| s.heroes[0].hp = s.heroes[0].max_hp(), ..ult() });
                    a.s.heroes[0].shield == 0 && b.s.heroes[0].shield <= n && b.events.iter().all(|e| !matches!(e, Event::Heal { .. })) && {
                        let mut s = b.s.clone();
                        s.heroes[0].shield = 0;
                        s.heal(None, 0, 500);
                        s.heroes[0].shield == n
                    }
                }
                ThornPath => {
                    let [a, b] = both(&|| Plan { walk: true, at: vec![(0, 1_000), (0, 3_000), (0, 5_000)], ..attack() });
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 1) && b.zones(ZoneKind::Bush) >= 3
                }
                TwoWings => {
                    // Two taps, one after the other.
                    let twice = |arts: Vec<Art>| {
                        let mut s = sim(kind, form, 7, 0);
                        s.heroes[0].arts = arts;
                        foe(&mut s, Foe::Barnacle, 0, 9_000, None);
                        let mut casts = 0;
                        for n in 0..40 {
                            let mut f = Frame::default();
                            f.inputs[0].act = if n % 12 == 0 { Input::AUTO } else { 0 };
                            s.step(&f);
                            casts += s.events.iter().filter(|e| matches!(e, Event::Cast { .. })).count();
                        }
                        casts
                    };
                    (twice(vec![]), twice(vec![art])) == (1, 2)
                }
                Updraft => {
                    let [a, b] = both(&|| Plan { ticks: 9, at: vec![(0, 1_700)], ..skill() });
                    let away = |s: &Scene| s.s.foes[0].pos.dist(s.s.heroes[0].pos);
                    away(&b) < 1_000 && away(&a) > 2_000
                }
                WindShear => {
                    let [a, b] = both(&|| Plan { at: vec![(0, 1_000), (900, -900), (-900, -900)], ..skill() });
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 2)
                }
                FeatherStorm => {
                    let [a, b] = both(&|| Plan { at: vec![(0, 4_500), (4_500, 0), (-4_500, 0), (0, -4_500)], ..ult() });
                    !has(&a, How::Ultimate, n, 1) && has(&b, How::Ultimate, n, 6)
                }
                FullTurn => {
                    let [a, b] = both(&attack);
                    let each = kind.stats(form).damage * n / 100;
                    !has(&a, How::Attack, each, 1) && has(&b, How::Attack, each, 9)
                }
                Slipstream => {
                    let shots: fn(&mut Sim) = |s| {
                        if s.tick < 4 {
                            s.spit(None, v(900, 2_000), v(0, -1000), 50, 20, Shot::Spit);
                        }
                    };
                    let [a, b] = both(&|| Plan { each: shots, at: vec![(900, 4_500), (0, 5_000)], ..skill() });
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 1)
                }
                WashAway => {
                    let shots: fn(&mut Sim) = |s| {
                        if s.tick == 2 {
                            s.spit(None, v(900, 3_000), v(0, 1000), 10, 20, Shot::Spit);
                            s.foes.iter_mut().for_each(|f| f.stun = 0);
                        }
                    };
                    let [a, b] = both(&|| Plan { each: shots, ticks: 14, ..skill() });
                    let stun = |s: &Scene| s.s.foes.iter().map(|f| f.stun).max().unwrap();
                    a.s.shots.iter().any(|s| s.by.is_none()) && b.s.shots.iter().all(|s| s.by.is_some()) && stun(&a) < 3 && stun(&b) > 5
                }
                BubbleTrap => {
                    let [a, b] = both(&|| Plan { ticks: 85, ..attack() });
                    let stun = |s: &Scene| s.s.foes.iter().map(|f| f.stun).max().unwrap();
                    b.s.heroes[0].attacks as i32 >= n && stun(&a) < 3 && stun(&b) > 3
                }
                Geyser => {
                    let [a, b] = both(&ult);
                    !has(&a, How::Ultimate, n, 1) && has(&b, How::Ultimate, n, 3)
                }
                WetGround => {
                    let [a, b] = both(&|| Plan { ticks: 24, walk: true, ..skill() });
                    let (slow, quick) = (|s: &Scene| s.s.foes.iter().any(|f| f.slow > 0), |s: &Scene| s.s.heroes[0].steps);
                    !slow(&a) && slow(&b) && quick(&b) > quick(&a) * 11 / 10
                }
                Skipping => {
                    let [a, b] = both(&|| Plan { ticks: 40, ..attack() });
                    b.hits(How::Attack).0 > a.hits(How::Attack).0
                }
                CallingBell => {
                    let [a, b] = both(&skill);
                    let spread = |s: &Scene| s.s.foes.iter().map(|f| f.pos.dist(v(0, 1_800))).sum::<i32>();
                    spread(&b) < spread(&a) - 500
                }
                CarriedBell => {
                    let [a, b] = both(&|| Plan { ticks: 160, walk: true, ..skill() });
                    let rings = |s: &Scene| s.events.iter().filter_map(|e| if let Event::Bell { at, .. } = e { Some(*at) } else { None }).collect::<Vec<_>>();
                    rings(&b).len() as i32 == rings(&a).len() as i32 + n && rings(&a).windows(2).all(|w| w[0] == w[1]) && rings(&b)[0] != rings(&b)[1]
                }
                Overtone => {
                    let each = kind.stats(form).damage * n / 100;
                    let few = both(&|| Plan { at: vec![(0, 1_700), (900, 2_000)], ..attack() });
                    let [a, b] = both(&attack);
                    !has(&a, How::Gift, each, 1) && has(&b, How::Gift, each, 3) && !has(&few[1], How::Gift, each, 1)
                }
                BronzeWall => {
                    let [a, b] = both(&|| Plan { ticks: 3, ..skill() });
                    let at = v(0, 1_800 + n * 1_000 - 100);
                    !a.s.shot_stopped(at) && b.s.shot_stopped(at) && !b.s.shot_stopped(at + v(0, 200))
                }
                LastToll => {
                    let [a, b] = both(&|| Plan { each: |s| if s.tick == 40 { s.foes[0].hp = 0; s.foes[0].hp = 1; s.hit(0, s.foes[0].id, 9, How::Skill) }, ticks: 60, ..ult() });
                    let most = |s: &Scene| s.amounts(How::Gift).into_iter().max().unwrap_or(0);
                    // The Titan's knell still adds 40%.
                    most(&a) == 0 && most(&b) == n * 140 / 100
                }
                Footbell => {
                    let [a, b] = both(&|| Plan { walk: true, ticks: 80, at: vec![(2_200, 1_000), (-2_200, 1_000)], ..Default::default() });
                    let each = kind.stats(form).damage * n / 100;
                    !has(&a, How::Gift, each, 1) && has(&b, How::Gift, each, 1)
                }
                LitLantern => {
                    let [a, b] = both(&skill);
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 5)
                }
                ManyLights => {
                    let [a, b] = both(&attack);
                    b.hits(How::Attack).0 >= a.hits(How::Attack).0 + 5
                }
                Flinch => {
                    let [a, b] = both(&|| Plan { ticks: 30, each: |s| if s.tick == 10 { s.hurt(0, 50, None) }, ..Default::default() });
                    let far = b.s.heroes[0].pos.len();
                    a.s.heroes[0].damage_taken == 50 && b.s.heroes[0].damage_taken == 0 && (far - 3_000).abs() < 100
                }
                Halo => {
                    let [a, b] = both(&|| Plan { ticks: 101, ..Default::default() });
                    !has(&a, How::Gift, n, 1) && has(&b, How::Gift, n, 9)
                }
                Ricochet => {
                    // A needle at a wall comes back.
                    let mut s = sim(kind, form, 7, 0);
                    s.room = crate::rooms::hall(&[]);
                    s.heroes[0].arts = vec![art];
                    s.heroes[0].pos = v(9_000, 0);
                    s.shoot(Shot::Dart, 0, v(640, 0), 17, How::Skill, 9);
                    let mut went = vec![];
                    for _ in 0..12 {
                        s.step(&Frame::default());
                        went.extend(s.shots.iter().map(|s| s.vel.x.signum()));
                    }
                    went.contains(&1) && went.contains(&-1)
                }
                Burst => {
                    let [a, b] = both(&attack);
                    !has(&a, How::Gift, 17, 1) && has(&b, How::Gift, 17, 2)
                }
                Prickle => {
                    let [a, b] = both(&|| Plan { ticks: 30, each: |s| if s.tick == 10 || s.tick == 12 { s.hurt(0, 5, None) }, ..Default::default() });
                    let mut s = b.s.clone();
                    s.shots.clear();
                    s.hurt(0, 5, None);
                    s.hurt(0, 5, None);
                    s.shots.len() as i32 == n && has(&b, How::Gift, 17, 1) && !has(&a, How::Gift, 17, 1)
                }
                RollBack => {
                    let [a, b] = both(&|| Plan { ticks: 30, ..skill() });
                    a.s.heroes[0].pos.len() > 3_000 && b.s.heroes[0].pos.len() < 700 && b.hits(How::Skill).1 > a.hits(How::Skill).1
                }
            };
            if !ok {
                wrong.push(format!("{art:?} {form}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Three rooms in, everyone chooses an art that fits, and nobody holds more than four.
#[test]
fn arts_are_offered() {
    let mut held = [0; 5];
    for seed in 0..16u64 {
        let hero = |n: u64| Some(Pick { kind: KINDS[n as usize % 8], form: (n % 3) as u8, skin: 0, talents: [3; TALENTS], skill: 2 });
        let mut s = Sim::new(Setup { seed, picks: [hero(seed), hero(seed + 3), None], depth: 0, song: false, omen: None, first: false });
        let mut offered = 0;
        while !s.over() && s.tick < 40_000 {
            s.step(&Frame { bots: 7, ..Default::default() });
            if let Some(o) = s.offer(0).filter(|o| o.kind == OfferKind::Art) {
                offered += 1;
                let h = &s.heroes[0];
                assert!(o.cards.len() >= 2 && o.cards.iter().all(|c| matches!(c.0, Card::Art(a) if a.fits(h.kind, h.form) && !h.arts.contains(&a))));
            }
        }
        assert!(offered > 0 || s.run.world == 0 && s.run.step < 3);
        assert!(s.heroes.iter().all(|h| h.arts.len() <= crate::arts::ARTS_MOST));
        held[s.heroes[0].arts.len()] += 1;
    }
    assert!(held[4] > 0 && held[1..].iter().sum::<i32>() > 10, "{held:?}");
}

/// The hero stands still among creatures of one kind for a while; returns what happened.
fn meet(kind: Foe, ticks: u32, distance: i32, each: impl Fn(&mut Sim, u16)) -> (Sim, Vec<Event>, u16) {
    let mut s = sim(Kind::Cairn, 0, 9, 0);
    s.room = crate::rooms::hall(&[]);
    s.heroes[0].pos = v(0, -3_000);
    s.heroes[0].marrow = 30;
    let t = foe(&mut s, kind, 0, distance, None);
    let mut all = vec![];
    for _ in 0..ticks {
        s.heroes[0].hp = 800;
        s.heroes[0].attack_cd = 9;
        s.events.clear();
        each(&mut s, t);
        all.extend_from_slice(&s.events);
        s.step(&Frame::default());
        all.extend_from_slice(&s.events);
    }
    (s, all, t)
}

#[test]
fn new_creatures_do_what_they_say() {
    // Webs slow.
    let slowed = std::cell::Cell::new(0);
    meet(Foe::Webber, 200, 5_000, |s, _| slowed.set(slowed.get() + (s.heroes[0].slow > 0) as i32));
    assert!(slowed.get() > 40);
    // A clam is hard until it opens, for two seconds each time.
    let open = std::cell::Cell::new(0);
    let (mut s, _, t) = meet(Foe::Clam, 100, 5_000, |s, t| open.set(open.get() + s.foe(t).unwrap().open() as i32));
    assert!((38..=41).contains(&open.get()), "{}", open.get());
    let mut hit = |lid: u8| {
        s.foe_mut(t).unwrap().boss.left = lid;
        (s.foe_mut(t).unwrap().act, s.foe_mut(t).unwrap().fresh) = (Act::Walk, false);
        let hp = s.foe(t).unwrap().hp;
        s.hit(0, t, 50, How::Skill);
        hp - s.foe(t).unwrap().hp
    };
    assert_eq!((hit(0), hit(5)), (10, 50));
    // An angler pulls you to it.
    let (s, _, t) = meet(Foe::Angler, 90, 6_000, |_, _| {});
    assert!(s.heroes[0].pos.y > -2_000 && s.heroes[0].damage_taken > 0 && s.foe(t).is_some());
    // A kite never stands still.
    let last = std::cell::Cell::new(V::ZERO);
    let (_, e, _) = meet(Foe::Kite, 200, 5_000, |s, t| {
        let at = s.foe(t).unwrap().pos;
        assert!(at != last.replace(at));
    });
    assert!(e.iter().any(|e| matches!(e, Event::Hurt { .. })));
    // A pilferer takes 12 marrow, is gone after nine seconds, or gives it back.
    let (s, e, t) = meet(Foe::Pilferer, 300, 1_500, |_, _| {});
    assert!(e.contains(&Event::Stolen { hero: 0, amount: 12 }) && !e.contains(&Event::Marrow { hero: 0, amount: 12 }) && s.foe(t).is_none());
    assert!(e.iter().any(|e| matches!(e, Event::FoeGone { kind: Foe::Pilferer, .. })));
    let (_, e, _) = meet(Foe::Pilferer, 120, 1_500, |s, t| if s.foe(t).is_some_and(|f| f.pouch() == 12) { s.hit(0, t, 100_000, How::Skill) });
    assert!(e.contains(&Event::Marrow { hero: 0, amount: 12 }));
    // A moulter leaves an egg, and comes out of it once.
    let (mut s, _, t) = meet(Foe::Moulter, 3, 8_000, |_, _| {});
    s.hit(0, t, 100_000, How::Skill);
    let wait = |s: &mut Sim, ticks| for _ in 0..ticks {
        s.heroes[0].hp = 800;
        s.step(&Frame::default());
    };
    wait(&mut s, 90);
    assert!(s.foes.len() == 1 && s.foes[0].kind == Foe::Egg);
    wait(&mut s, 25);
    assert!(s.foes.len() == 1 && s.foes[0].kind == Foe::Moulter);
    let t = s.foes[0].id;
    s.hit(0, t, 100_000, How::Skill);
    wait(&mut s, 5);
    assert!(s.foes.iter().all(|f| f.kind != Foe::Egg));
    // A drummer sets the others off.
    let mut s = sim(Kind::Cairn, 0, 9, 0);
    s.room = crate::rooms::hall(&[]);
    let (d, m) = (foe(&mut s, Foe::Drummer, 0, 6_000, None), foe(&mut s, Foe::Mite, 1_000, 7_000, None));
    s.foe_mut(d).unwrap().cd = 0;
    s.foe_mut(m).unwrap().cd = 500;
    wait(&mut s, 30);
    assert!(s.foe(m).unwrap().hurried > 0 && s.foe(m).unwrap().cd < 100);
    // A sweeper strikes along three lines, one after the other.
    let lines = std::cell::RefCell::new(BTreeSet::new());
    meet(Foe::Sweeper, 100, 6_000, |s, _| lines.borrow_mut().extend(s.zones.iter().filter(|z| z.kind == ZoneKind::Line).map(|z| (z.total, z.id))));
    let lines: Vec<u16> = lines.borrow().iter().map(|l| l.0).collect();
    assert_eq!(lines, [22, 32, 42]);
    // A nest hatches creatures.
    let (s, _, _) = meet(Foe::Nest, 200, 9_000, |_, _| {});
    assert!(s.foes.len() >= 3);
}

/// A hall with one hazard and one hero, who can't die.
fn on_ground(kind: HazardKind, at: V, ticks: u32, foes: &[(Foe, V)], each: impl Fn(&mut Sim)) -> (Sim, Vec<Event>) {
    let mut s = sim(Kind::Cairn, 0, 9, 0);
    s.room = crate::rooms::hall(&[]);
    s.heroes[0].pos = at;
    let spot = |at| Spot { at, radius: 2_000, plate: Plate::Whole, ahead: 0 };
    let spots = if matches!(kind, HazardKind::Plates | HazardKind::Tides) { vec![spot(v(0, 0))] } else { vec![] };
    s.hazard = Some(Hazard { kind, spots, dir: v(1000, 0), clock: 0 });
    for (kind, p) in foes {
        let t = foe(&mut s, *kind, p.x - at.x, p.y - at.y, None);
        s.foe_mut(t).unwrap().stun = 5_000;
    }
    let mut all = vec![];
    for _ in 0..ticks {
        s.heroes[0].hp = 800;
        s.heroes[0].attack_cd = 9;
        s.run.age = 20;
        each(&mut s);
        s.step(&Frame::default());
        all.extend_from_slice(&s.events);
    }
    (s, all)
}

#[test]
fn hazards_do_what_they_say() {
    let far = v(0, 9_000);
    // A plate cracks, falls after a second with whoever is on it, and is back after four.
    let (s, e) = on_ground(HazardKind::Plates, v(300, 0), 19, &[(Foe::Mite, v(-500, 0))], |_| {});
    assert!(e.iter().any(|e| matches!(e, Event::Crack { .. })) && s.heroes[0].damage_taken == 0 && s.heroes[0].pos.len() < 1_000);
    let (s, e) = on_ground(HazardKind::Plates, v(300, 0), 24, &[(Foe::Mite, v(-500, 0))], |_| {});
    assert!(e.iter().any(|e| matches!(e, Event::PlateFalls { .. })) && s.heroes[0].damage_taken == 30);
    assert!(s.heroes[0].pos.len() >= 1_990 && s.foes[0].pos.len() >= 1_990 && s.foes[0].hp < s.foes[0].max);
    let (s, _) = on_ground(HazardKind::Plates, v(300, 0), 105, &[(Foe::Mite, far)], |_| {});
    assert_eq!(s.hazard.unwrap().spots[0].plate, Plate::Whole);
    // Creatures alone don't crack them.
    let (_, e) = on_ground(HazardKind::Plates, far, 60, &[(Foe::Mite, v(0, 0))], |_| {});
    assert!(!e.iter().any(|e| matches!(e, Event::Crack { .. })));
    // Wind blows one way, then the other, and carries shots along.
    let round = WIND.iter().sum::<u32>();
    let (s, _) = on_ground(HazardKind::Wind, V::ZERO, WIND[0] + WIND[1] - 1, &[(Foe::Mite, v(0, 3_000))], |_| {});
    assert!(s.heroes[0].pos.x == 0 && matches!(s.hazard.as_ref().unwrap().wind(), Wind::Soon(..)));
    let (s, _) = on_ground(HazardKind::Wind, V::ZERO, round, &[(Foe::Mite, v(0, 3_000))], |_| {});
    assert!(s.heroes[0].pos.x > 4_000 && s.foes[0].pos.x > 4_000 && s.heroes[0].damage_taken == 0);
    let (s, _) = on_ground(HazardKind::Wind, V::ZERO, 2 * round, &[(Foe::Mite, v(0, 3_000))], |_| {});
    assert!(s.heroes[0].pos.x.abs() < 1_000);
    let drift = |ground: bool| {
        let mut s = sim(Kind::Cairn, 0, 9, 0);
        s.room = crate::rooms::hall(&[]);
        foe(&mut s, Foe::Mite, 0, 9_000, None);
        s.hazard = ground.then(|| Hazard { kind: HazardKind::Wind, spots: vec![], dir: v(1000, 0), clock: WIND[0] + WIND[1] });
        s.spit(None, v(0, 2_000), v(0, 1), 100, 1, Shot::Spit);
        s.step(&Frame::default());
        s.shots[0].pos.x
    };
    assert_eq!((drift(false), drift(true)), (0, WIND_PUSH));
    // Tides hurt whoever is inside the line, and nobody outside.
    let (s, _) = on_ground(HazardKind::Tides, v(1_700, 0), 60, &[(Foe::Mite, v(-300, 0))], |_| {});
    assert!(s.heroes[0].damage_taken == 0 && s.foes[0].hp < s.foes[0].max);
    let (s, _) = on_ground(HazardKind::Tides, v(1_700, 0), 140, &[(Foe::Mite, far)], |_| {});
    assert!(s.heroes[0].damage_taken >= 26);
    let (s, _) = on_ground(HazardKind::Tides, v(2_300, 0), 240, &[(Foe::Mite, far)], |_| {});
    assert_eq!(s.heroes[0].damage_taken, 0);
    // The ring hits once, but not in a gap.
    let gap = |s: &Sim| s.hazard.as_ref().unwrap().gap(0);
    for in_it in [false, true] {
        let (s, e) = on_ground(HazardKind::Beat, v(5_000, 0), 200, &[(Foe::Mite, v(0, 5_000)), (Foe::Mite, v(5_000, 0))], |s| {
            let g = gap(s).with_len(5_000);
            s.heroes[0].pos = if in_it { g } else { g.left() };
            s.foes[0].pos = g.left();
            s.foes[1].pos = -g;
        });
        assert_eq!(s.heroes[0].damage_taken, if in_it { 0 } else { 34 });
        assert!(e.iter().any(|e| matches!(e, Event::Beat { .. })) && s.foes[0].hp < s.foes[0].max && s.foes[1].hp == s.foes[1].max);
    }
}

#[test]
fn hazards_leave_doors_and_the_start_alone() {
    let mut with = 0;
    let mut all = 0;
    for seed in 0..150 {
        for world in 0..4 {
            let mut s = sim(Kind::Cairn, 0, seed, 0);
            (s.run.world, s.run.step, s.run.kind) = (world, 1, RoomKind::Fight);
            s.enter_room();
            all += 1;
            let Some(h) = &s.hazard else { continue };
            with += 1;
            assert_eq!(h.kind, HAZARDS[world as usize]);
            for spot in h.spots.iter().filter(|_| h.spots.len() > 1) {
                for p in s.room.doors.iter().chain(&s.room.spots).chain([&s.room.start]) {
                    assert!(!p.within(spot.at, spot.radius + 1_000));
                }
            }
        }
    }
    assert!((all * 4 / 10..all * 6 / 10).contains(&with), "{with} of {all}");
}

/// A fight room of a world with a goal, just entered.
fn with_goal(goal: Goal, seed: u64, world: u8) -> Sim {
    let mut s = sim(Kind::Ember, 0, seed, 0);
    (s.run.world, s.run.step, s.run.kind) = (world, 1, RoomKind::Fight);
    s.run.reward = Reward::Gift(Spirit::Cinder);
    s.enter_room();
    s.set_goal(goal);
    s.hazard = None;
    s
}

fn go(s: &mut Sim, ticks: u32, mut each: impl FnMut(&mut Sim)) -> Vec<Event> {
    let mut all = vec![];
    for _ in 0..ticks {
        if s.run.phase != Phase::Fight {
            break;
        }
        s.heroes[0].hp = 600;
        s.heroes[0].attack_cd = 9;
        s.heroes[0].windup = 0;
        each(s);
        s.step(&Frame::default());
        all.extend_from_slice(&s.events);
    }
    all
}

#[test]
fn goals_do_what_they_say() {
    let ended = |e: &[Event], goal, reached| e.contains(&Event::Goal { goal, reached });
    for seed in 0..6 {
        let world = seed as u8 % 4;
        // Hold: full after 24 seconds inside; it empties while nobody is there, and creatures keep coming.
        let mut s = with_goal(Goal::Hold, seed, world);
        let at = s.run.task.at;
        go(&mut s, 200, |s| s.heroes[0].pos = at);
        // An angler may pull someone out for a moment.
        let first = s.run.task.progress;
        assert!((190..=200).contains(&first));
        go(&mut s, 100, |s| s.heroes[0].pos = s.room.start);
        assert_eq!(s.run.task.progress, first - 50);
        let e = go(&mut s, 400, |s| {
            s.heroes[0].pos = at;
            for f in &mut s.foes {
                f.hp = f.hp.min(1);
            }
        });
        assert!(ended(&e, Goal::Hold, true) && e.contains(&Event::RoomClear) && e.iter().any(|e| matches!(e, Event::FoeGone { .. })));
        // Nests hatch until all three are broken.
        let mut s = with_goal(Goal::Nests, seed, world);
        assert_eq!(s.foes.iter().filter(|f| f.kind == Foe::Nest).count(), 3);
        let e = go(&mut s, 500, |_| {});
        assert!(e.iter().filter(|e| matches!(e, Event::FoeAppear { .. })).count() > 8 && !ended(&e, Goal::Nests, true));
        let all: Vec<u16> = s.foes.iter().filter(|f| f.kind == Foe::Nest).map(|f| f.id).collect();
        for t in all {
            s.hit(0, t, 100_000, How::Skill);
        }
        let e = go(&mut s, 300, |s| s.foes.iter_mut().for_each(|f| f.burn = 100_000));
        assert!(ended(&e, Goal::Nests, true) && e.contains(&Event::RoomClear));
        // Light gets across and pays 60, or 20 after a hit, and nothing once it is out.
        for hit in [0, 1, 100_000] {
            let mut s = with_goal(Goal::Light, seed, world);
            let before = s.heroes[0].marrow;
            let mut done = false;
            let e = go(&mut s, 2_000, |s| {
                s.foes.clear();
                if !done && hit > 0 {
                    done = true;
                    assert!(s.light_hurt(hit, |_| true));
                }
            });
            assert!((s.run.task.fate == Fate::Reached) == (hit < 2) && e.contains(&Event::RoomClear), "{seed} {hit}");
            let pay: i32 = e.iter().map(|e| if let Event::Marrow { amount, .. } = e { *amount } else { 0 }).sum();
            assert!(pay == s.heroes[0].marrow - before && (pay - [60, 20, 0][hit.min(2) as usize] - 8 - 2 * world as i32) < 6, "{pay}");
            assert_eq!(hit == 1, s.run.task.hp == s.run.task.max - 1);
        }
        // The marked one runs. Caught, it pays 40 and a better gift; after 35 seconds it is gone.
        for caught in [false, true] {
            let mut s = with_goal(Goal::Hunt, seed, world);
            s.run.waves.clear();
            let t = s.run.task.foe.unwrap();
            let mut near = i32::MAX;
            let e = go(&mut s, 750, |s| {
                near = near.min(s.foe(t).map_or(i32::MAX, |f| f.pos.dist(s.heroes[0].pos)));
                if caught && s.run.age == 300 {
                    s.hit(0, t, 100_000, How::Skill);
                }
                if s.run.age > 350 {
                    // Some kinds leave smaller ones.
                    s.foes.retain(|f| f.id == t);
                }
            });
            assert!(ended(&e, Goal::Hunt, caught) && e.contains(&Event::RoomClear));
            assert_eq!(e.contains(&Event::Marrow { hero: 0, amount: HUNT_MARROW }), caught);
            assert!(near > 2_500, "{near}");
            let cards = &s.heroes[0].offers[0].cards;
            assert!(!caught || cards.iter().all(|c| matches!(c.0, Card::Gift(o, _) if o.rarity > 0)));
        }
        // Few hits calm the Titan, and too many don't.
        for loud in [false, true] {
            let mut s = with_goal(Goal::Quiet, seed, world);
            s.run.wake = 500;
            s.run.waves.clear();
            foe(&mut s, Foe::Mite, 0, 6_000, None);
            s.foes[0].hp = 100_000;
            let t = s.foes[0].id;
            let most = s.run.task.full;
            for _ in 0..most + loud as i32 {
                s.hit(0, t, 1, How::Skill);
            }
            assert_eq!(s.run.task.fate, if loud { Fate::Missed } else { Fate::Open });
            s.foes[0].hp = 0;
            go(&mut s, 30, |_| {});
            assert!((s.run.task.fate == Fate::Missed) == loud && s.run.wake == if loud { 500 } else { 370 }, "{}", s.run.wake);
        }
        let mut s = with_goal(Goal::Quiet, seed, world);
        s.hurt(0, 10, None);
        assert_eq!(s.run.task.progress, QUIET_HURT);
    }
}

#[test]
fn a_third_of_the_fights_have_a_goal() {
    let mut count = [0; 6];
    for seed in 0..200 {
        let mut s = sim(Kind::Ember, 0, seed, 0);
        (s.run.world, s.run.step, s.run.kind) = (seed as u8 % 4, 1, RoomKind::Fight);
        s.enter_room();
        assert_eq!(s.run.task.goal, Goal::None);
        s.run.waves.clear();
        go(&mut s, 60, |s| s.foes.clear());
        for d in &s.run.doors {
            assert!(d.goal == Goal::None || d.kind == RoomKind::Fight);
            assert!(d.goal != Goal::Hunt || matches!(d.reward, Reward::Gift(_)));
            count[if d.kind == RoomKind::Fight { d.goal as usize } else { continue }] += 1;
        }
    }
    let with: i32 = count[1..].iter().sum();
    assert!(count.iter().all(|c| *c > 5) && (25..42).contains(&(100 * with / (with + count[0]))), "{count:?}");
}

#[test]
fn a_light_draws_creatures_and_is_hurt_by_them() {
    let mut s = with_goal(Goal::Light, 3, 0);
    s.room = crate::rooms::hall(&[]);
    s.run.task.at = v(0, 0);
    s.run.task.route = vec![v(0, 9_000)];
    s.run.waves.clear();
    s.heroes[0].pos = v(0, -9_500);
    let t = s.appear(Foe::Mite, v(2_500, 1_500), None, 1);
    let e = go(&mut s, 120, |_| {});
    assert!(e.iter().any(|e| matches!(e, Event::LightHurt { .. })) && s.foe(t).is_some());
    let hp = s.run.task.hp;
    s.spit(None, s.run.task.at + v(0, 900), v(0, -1), 200, 5, Shot::Spit);
    go(&mut s, 3, |_| {});
    assert!(s.run.task.hp < hp && s.run.task.max > hp);
}

/// A run in its first room, with one omen or none, for a party of `party`.
fn under(omen: Option<Omen>, seed: u64, party: usize) -> Sim {
    let mut picks = [None; SEATS];
    for (p, kind) in picks.iter_mut().zip([Kind::Ember, Kind::Cairn, Kind::Gale]).take(party) {
        *p = Some(Pick { kind, form: 0, skin: 0, talents: [0; TALENTS], skill: 2 });
    }
    let mut s = Sim::new(Setup { seed, picks, depth: 0, song: false, omen, first: false });
    if omen.is_none() {
        // As if one were taken that changes nothing here.
        for h in &mut s.heroes {
            h.draws = 0;
        }
        s.run.stations.clear();
        s.first_offers();
    }
    // What the entrance offers, still to be chosen in the first room.
    let gifts = s.run.stations.pop().unwrap().offers;
    s.enter_room();
    for (h, o) in s.heroes.iter_mut().zip(gifts) {
        h.offers.extend(o);
    }
    s
}

/// Lets the party walk through the doors of a run without fighting, and gathers every door and room.
fn stroll(omen: Omen, seed: u64) -> (Vec<Door>, Vec<(RoomKind, Goal, bool)>, Sim) {
    let (mut doors, mut rooms) = (vec![], vec![]);
    let mut s = under(Some(omen), seed, 1);
    let mut seen = 0;
    while !s.over() && s.run.world < 3 && s.tick < 30_000 {
        let h = &mut s.heroes[0];
        h.hp = h.max_hp();
        let mut f = Frame::default();
        if !h.offers.is_empty() {
            f.inputs[0].pick = 1;
        } else if s.run.phase == Phase::Clear && s.run.leaving.1 == 0 {
            doors.extend_from_slice(&s.run.doors);
            let n = s.rng.below(s.run.doors.len() as u32) as usize;
            s.heroes[0].pos = s.run.doors[n].at;
        } else if s.fighting() {
            if seen != s.run.rooms {
                seen = s.run.rooms;
                rooms.push((s.run.kind, s.run.task.goal, s.hazard.is_some()));
            }
            if s.run.age > 2 {
                s.run.waves.clear();
                s.foes.clear();
                s.run.task.fate = Fate::Missed;
            }
        }
        s.run.wake = 0;
        s.step(&f);
    }
    (doors, rooms, s)
}

#[test]
fn every_omen_does_what_it_says() {
    let none = || under(None, 5, 1);
    // What a skill, an attack and a creature are like under an omen.
    let foe_like = |s: &mut Sim, kind| {
        let t = s.appear(kind, V::ZERO, None, 1);
        let f = s.foes.iter().find(|f| f.id == t).unwrap();
        (f.max, f.damage)
    };
    let near = |a: i32, b: i32, percent: i32| assert!((a * 100 - b * percent).abs() <= 2 * b.max(100), "{a} is not {percent}% of {b}");
    let blow = |s: &mut Sim, how| {
        s.run.phase = Phase::Fight;
        s.foes.clear();
        let t = foe(s, Foe::Mite, 1_000, 0, None);
        s.foe_mut(t).unwrap().hp = 1_000_000;
        let before = s.heroes[0].damage_done;
        for _ in 0..200 {
            s.foe_mut(t).unwrap().fresh = false;
            s.hit(0, t, 100, how);
        }
        (s.heroes[0].damage_done - before) / 200
    };
    for &o in OMENS {
        let mut s = under(Some(o), 5, 1);
        let mut n = none();
        assert_eq!((s.run.omen, s.heroes[0].omen), (Some(o), Some(o)));
        let gifts = |s: &Sim| -> Vec<Owned> {
            let cards = s.heroes[0].offers.iter().flat_map(|o| &o.cards);
            cards.filter_map(|c| if let Card::Gift(o, _) = c.0 { Some(o) } else { None }).collect()
        };
        match o {
            Omen::ClosedDoors => {
                let (doors, _, _) = stroll(o, 1);
                assert!(doors.len() > 20 && doors.iter().all(|d| d.hidden));
                for (a, b) in gifts(&s).iter().zip(gifts(&n)) {
                    assert_eq!((a.gift, a.rarity), (b.gift, 2.min(b.rarity + 1)));
                }
            }
            Omen::PackedChests => {
                for seed in 0..6 {
                    let (doors, _, _) = stroll(o, seed);
                    assert!(doors.iter().all(|d| d.kind != RoomKind::Shop));
                }
                s.take(0, Card::Relic(Relic::OldBoot));
                n.take(0, Card::Relic(Relic::OldBoot));
                assert_eq!((s.heroes[0].relics.len(), n.heroes[0].relics.len()), (2, 1));
            }
            Omen::HalfAwake => {
                assert_eq!((s.run.wake, n.run.wake), (350, 0));
                s.rouse(900);
                s.noise(500);
                assert_eq!(s.run.wake, 599);
            }
            Omen::TwoVoices => {
                let two = s.run.voices.unwrap();
                assert!(two[0] != two[1] && gifts(&s).iter().all(|g| two.contains(&g.gift.info().spirit)));
                let (doors, _, s) = stroll(o, 2);
                let two = s.run.voices.unwrap();
                assert!(doors.iter().all(|d| if let Reward::Gift(s) = d.reward { two.contains(&s) } else { true }));
                // Three plain gifts of a spirit are enough for its legend, and one of each for a bond.
                let own_of = |s: &mut Sim, spirit: Spirit, count: usize| {
                    let plain = |g: &&Gift| g.info().spirit == spirit && g.info().other.is_none() && g.info().place != crate::gifts::Place::Legend;
                    let all: Vec<Owned> = GIFTS.iter().filter(plain).take(count).map(|g| own(*g)).collect();
                    s.heroes[0].gifts.extend(all);
                };
                let offered = |s: &mut Sim, spirit, place| {
                    (0..60).any(|_| {
                        s.gift_cards(0, spirit, 0).iter().any(|c| matches!(c.0, Card::Gift(o, _) if o.gift.info().place == place))
                    })
                };
                for (omen, will) in [(Some(o), true), (None, false)] {
                    let mut s = under(omen, 5, 1);
                    own_of(&mut s, Spirit::Cinder, 3);
                    assert_eq!(offered(&mut s, Spirit::Cinder, crate::gifts::Place::Legend), will);
                    let mut s = under(omen, 5, 1);
                    own_of(&mut s, Spirit::Cinder, 1);
                    own_of(&mut s, Spirit::Rime, 1);
                    assert_eq!(offered(&mut s, Spirit::Cinder, crate::gifts::Place::Bond), will);
                }
            }
            Omen::GlassBones => {
                near(s.heroes[0].hp, n.heroes[0].hp, 70);
                near(blow(&mut s, How::Skill), blow(&mut n, How::Skill), 130);
            }
            Omen::ShallowSleep => {
                s.noise(100);
                n.noise(100);
                near(s.run.wake, n.run.wake, 145);
                s.run.phase = Phase::Fight;
                for wake in [390, 0, 390, 610] {
                    s.run.wake = wake;
                    s.step(&Frame::default());
                }
                // Stages 1, 2 and 3 are new once each.
                assert_eq!(s.heroes[0].relics.len(), 3);
            }
            Omen::Crowds => {
                let size = |s: &Sim| s.run.waves.iter().map(|w| w.len()).sum::<usize>() as i32;
                let sum = |o| (0..40).map(|seed| size(&under(o, seed, 1))).sum::<i32>();
                let (a, b) = (sum(Some(o)), sum(None));
                assert!(a * 100 / b > 112 && a * 100 / b < 128, "{a} {b}");
                let t = foe(&mut s, Foe::Mite, 1_000, 0, None);
                s.hit(0, t, 10_000, How::Skill);
                assert_eq!(s.heroes[0].marrow, 3);
            }
            Omen::Giants => {
                let size = |s: &Sim| s.run.waves.iter().map(|w| w.len()).sum::<usize>() as i32;
                let sum = |o| (0..40).map(|seed| size(&under(o, seed, 1))).sum::<i32>();
                let (a, b) = (sum(Some(o)), sum(None));
                assert!(a * 100 / b > 44 && a * 100 / b < 60, "{a} {b}");
                let (a, b) = (foe_like(&mut s, Foe::Tusker), foe_like(&mut n, Foe::Tusker));
                near(a.0, b.0, 170);
                near(a.1, b.1, 130);
                assert_eq!(foe_like(&mut s, Foe::Hermit), foe_like(&mut n, Foe::Hermit));
            }
            Omen::DryWounds => {
                for s in [&mut s, &mut n] {
                    s.run.phase = Phase::Fight;
                    s.heroes[0].offers.clear();
                    s.heroes[0].hp = 100;
                    s.heal(None, 0, 50);
                    s.heal(Some(0), 0, 50);
                }
                assert_eq!((s.heroes[0].hp, n.heroes[0].hp), (100, 200));
                s.run.waves.clear();
                s.foes.clear();
                go_on(&mut s, 30);
                assert_eq!(s.heroes[0].hp, 100 + s.heroes[0].max_hp() * 15 / 100);
            }
            Omen::QuickBlood => {
                near(s.heroes[0].speed(), n.heroes[0].speed(), 115);
                let walks = |s: &mut Sim| {
                    s.room = crate::rooms::hall(&[]);
                    s.heroes[0].offers.clear();
                    (s.run.phase, s.heroes[0].pos) = (Phase::Fight, v(0, -9_000));
                    s.run.waves.clear();
                    let t = foe(s, Foe::Mite, 0, 17_000, None);
                    let from = s.foe(t).unwrap().pos;
                    go_on(s, 20);
                    s.foe(t).unwrap().pos.dist(from)
                };
                near(walks(&mut s), walks(&mut n), 135);
            }
            Omen::IdleHands | Omen::BareHands => {
                let (attack, skill) = if o == Omen::IdleHands { (75, 60) } else { (150, 140) };
                near(s.heroes[0].skill_every(), n.heroes[0].skill_every(), skill);
                near(blow(&mut s, How::Attack), blow(&mut n, How::Attack), attack);
                near(blow(&mut s, How::Skill), blow(&mut n, How::Skill), 100);
            }
            Omen::LoudHearts => {
                s.heroes[0].fill(100);
                n.heroes[0].fill(100);
                assert_eq!((s.heroes[0].ult, n.heroes[0].ult), (200, 100));
                for (s, wake) in [(&mut s, 120), (&mut n, 100)] {
                    s.heroes[0].offers.clear();
                    s.heroes[0].ult = ULT_FULL;
                    (s.run.phase, s.run.wake) = (Phase::Fight, 100);
                    foe(s, Foe::Mite, 2_000, 0, None);
                    let mut f = Frame::default();
                    f.inputs[0].act = Input::ULT;
                    s.step(&f);
                    assert!(s.heroes[0].ult < 200 && s.run.wake == wake);
                }
            }
            Omen::NoRest => {
                let (doors, _, _) = stroll(o, 3);
                assert!(doors.iter().all(|d| d.kind != RoomKind::Rest));
                for (s, will) in [(&mut s, 2), (&mut n, 0)] {
                    s.heroes[0].offers.clear();
                    s.heroes[0].gifts = vec![own(Gift::Keen)];
                    s.heroes[0].hp = 10;
                    (s.run.kind, s.run.step) = (RoomKind::Boss, ROOMS);
                    s.enter_room();
                    s.foes.clear();
                    go_on(s, 2);
                    let improve = s.heroes[0].offers.iter().filter(|o| o.kind == OfferKind::Improve).count();
                    assert!(improve == will && (s.heroes[0].hp == s.heroes[0].max_hp()) == (will > 0));
                }
            }
            Omen::HeavyPockets => {
                assert_eq!((s.heroes[0].relics.len(), n.heroes[0].relics.len()), (2, 0));
                let mut elites = 0;
                for seed in 0..6 {
                    for d in stroll(o, seed).0.iter().filter(|d| d.kind == RoomKind::Elite) {
                        assert_eq!(d.reward, Reward::Marrow);
                        elites += 1;
                    }
                }
                assert!(elites > 3);
            }
            Omen::ThinShells | Omen::ThickShells => {
                let (hp, damage) = if o == Omen::ThinShells { (70, 130) } else { (135, 70) };
                for kind in [Foe::Mite, Foe::Tusker, Foe::Hermit] {
                    let (a, b) = (foe_like(&mut s, kind), foe_like(&mut n, kind));
                    near(a.0, b.0, hp);
                    near(a.1, b.1, damage);
                }
            }
            Omen::ManyTasks => {
                let (doors, rooms, _) = stroll(o, 4);
                assert!(doors.iter().all(|d| d.kind != RoomKind::Elite));
                assert!(rooms.iter().all(|r| (r.0 == RoomKind::Fight) == (r.1 != Goal::None)) && rooms.len() > 8, "{rooms:?}");
                (s.run.world, s.run.step) = (0, 1);
                s.heroes[0].offers.clear();
                s.run.phase = Phase::Fight;
                s.set_goal(Goal::Hunt);
                let t = s.run.task.foe.unwrap();
                s.foe_mut(t).unwrap().hp = 0;
                s.step(&Frame::default());
                assert_eq!(s.heroes[0].marrow, HUNT_MARROW + TASK_MARROW);
            }
            Omen::UneasyGround => {
                let (_, rooms, _) = stroll(o, 4);
                assert!(rooms.iter().all(|r| (r.0 != RoomKind::Boss) == r.2), "{rooms:?}");
                for (s, hero, share) in [(&mut s, 50, 30), (&mut n, 40, 10)] {
                    s.run.phase = Phase::Fight;
                    s.hazard_hurts(0, 40);
                    let t = foe(s, Foe::Tusker, 1_000, 0, None);
                    s.scald(t, 10);
                    let f = s.foe(t).unwrap();
                    assert!(s.heroes[0].damage_taken == hero && ((f.max - f.hp) * 100 - f.max * share).abs() < 400);
                }
            }
            Omen::OwnWay => {
                assert_eq!((gifts(&s).len(), gifts(&n).len()), (2, 3));
                assert_eq!((s.gift_cards(0, Spirit::Rot, 0).len(), n.gift_cards(0, Spirit::Rot, 0).len()), (2, 3));
                // The art comes after the first gift.
                s.choose(0, 1, 0);
                n.choose(0, 1, 0);
                assert!(s.heroes[0].offers.iter().any(|o| o.kind == OfferKind::Art));
                assert!(!n.heroes[0].offers.iter().any(|o| o.kind == OfferKind::Art));
            }
        }
    }
}

fn go_on(s: &mut Sim, ticks: u32) {
    for _ in 0..ticks {
        s.step(&Frame::default());
    }
}

/// A player's first run: walk, fight a little, then the first gift.
#[test]
fn the_first_run_begins_gently() {
    for seed in 0..60 {
        let party = 1 + seed as usize % 3;
        let mut s = Sim::new(Setup { first: true, omen: None, ..under(None, seed, party).setup });
        assert!(s.run.entrance && s.run.stations.is_empty());
        let frame = Frame { bots: 7, ..Default::default() };
        let until = |s: &mut Sim, what: &dyn Fn(&Sim) -> bool| {
            while !what(s) && !s.over() {
                s.step(&frame);
            }
        };
        until(&mut s, &|s| s.run.rooms == 1);
        // Even bots, who don't hurry, are through in a few seconds.
        assert!(s.tick < 120 && s.run.omen.is_none() && s.fighting(), "{}", s.tick);
        let waves = &s.run.waves;
        assert!(waves.len() == 2 && waves.iter().flatten().all(|w| w.0.info().world == 0 && w.0.info().speed <= 110 && w.1.is_none()));
        assert!(waves.iter().all(|w| w.len() <= 1 + party) && s.hazard.is_none() && s.run.stations.is_empty() && s.run.task.goal == Goal::None);
        let plain = under(None, seed, party).appear(Foe::Tusker, V::ZERO, None, 1);
        let t = s.appear(Foe::Tusker, V::ZERO, None, 1);
        let mut other = under(None, seed, party);
        assert_eq!(plain, other.appear(Foe::Tusker, V::ZERO, None, 1));
        assert_eq!(s.foe(t).unwrap().damage, other.foe(plain).unwrap().damage / 2);
        until(&mut s, &|s| s.run.phase == Phase::Clear);
        assert!(!s.over() && s.heroes[0].gifts.is_empty());
        assert!(s.heroes.iter().filter(|h| !h.empty).all(|h| h.offers.len() == 1 && h.offers[0].kind == OfferKind::First));
        assert!(s.run.doors.iter().all(|d| d.kind == RoomKind::Fight && d.goal == Goal::None));
        // Then what the room pays.
        let reward = s.run.reward;
        s.choose(0, 1, 0);
        let Reward::Gift(spirit) = reward else { panic!() };
        assert!(s.heroes[0].gifts.len() == 1 && s.heroes[0].offers[0].kind == OfferKind::Spirit(spirit));
        until(&mut s, &|s| s.run.rooms == 2);
        assert!(s.over() || s.hazard.is_none() && s.run.task.goal == Goal::None && s.run.waves.iter().flatten().count() > 4);
    }
}

#[test]
fn the_leader_takes_one_of_two_omens() {
    let mut seen = BTreeSet::new();
    for seed in 0..120 {
        let mut picks = [None; SEATS];
        for p in picks.iter_mut().skip(seed as usize % 2) {
            *p = Some(Pick { kind: Kind::Rill, form: 0, skin: 0, talents: [0; TALENTS], skill: 2 });
        }
        let leader = seed as usize % 2;
        let mut s = Sim::new(Setup { seed, picks, depth: 0, song: false, omen: None, first: false });
        // It waits a few steps ahead, and nothing covers the screen before.
        let at = &s.run.stations[0];
        assert!(s.run.entrance && s.run.rooms == 0 && at.place == crate::run::Place::Omen && s.offer(leader).is_none());
        let offer = at.offers[leader].clone().unwrap();
        assert!(offer.kind == OfferKind::Omen && offer.cards.len() == 2 && offer.cards[0] != offer.cards[1]);
        assert!((0..SEATS).all(|i| i == leader || at.offers[i].is_none()));
        s.heroes[leader].pos = at.at;
        // It can't be turned down.
        let mut f = Frame::default();
        f.inputs[leader].pick = Input::LEAVE;
        s.step(&f);
        assert!(s.run.omen.is_none() && s.run.phase == Phase::Begin);
        let n = seed as usize / 2 % 2;
        f.inputs[leader].pick = n as u8 + 1;
        s.step(&f);
        let Card::Omen(o) = offer.cards[n].0 else { panic!() };
        assert!(s.run.omen == Some(o) && s.events.contains(&Event::Omen { omen: o }));
        for (h, gift) in s.heroes.iter().zip(&s.run.stations[1].offers).filter(|(h, _)| !h.empty) {
            assert!(gift.as_ref().unwrap().kind == OfferKind::First && h.omen == Some(o));
        }
        assert!(s.run.rooms == 0 && s.run.phase == Phase::Begin && s.run.doors.is_empty());
        seen.extend(offer.cards.iter().map(|c| format!("{:?}", c.0)));
    }
    assert_eq!(seen.len(), OMENS.len());
    // The two halves of an omen say the same as the whole.
    for o in OMENS {
        let i = o.info();
        assert!(!i.gives.is_empty() && !i.takes.is_empty());
        assert_eq!(numbers(i.text), &numbers(i.gives) | &numbers(i.takes), "{}", i.name);
    }
    // Whoever keeps the others waiting gets the first one.
    let mut s = under(None, 1, 3);
    s = Sim::new(Setup { omen: None, ..s.setup });
    let Card::Omen(first) = s.run.stations[0].offers[0].as_ref().unwrap().cards[0].0 else { panic!() };
    go_on(&mut s, WAIT_MOST + 1);
    assert_eq!(s.run.omen, Some(first));
}

#[test]
fn relics_that_change_a_rule() {
    use Relic::*;
    // A fight with and without the relic, against a creature that can't be beaten and doesn't move.
    let new = |r: Option<Relic>, kind: Kind| {
        let mut s = sim(kind, 0, 5, 0);
        s.room = crate::rooms::hall(&[]);
        s.heroes[0].pos = V::ZERO;
        if let Some(r) = r {
            s.take(0, Card::Relic(r));
        }
        s
    };
    let dummy = |s: &mut Sim, x: i32, y: i32| {
        let t = foe(s, Foe::Mite, x, y, None);
        let f = s.foe_mut(t).unwrap();
        (f.hp, f.max, f.held, f.cd) = (1_000_000, 1_000_000, 50_000, 50_000);
        t
    };
    let walk = Frame { inputs: [Input { mv: (0, 100), ..Default::default() }, Input::default(), Input::default()], bots: 0 };
    let cast = Frame { inputs: [Input { act: Input::CAST, aim: (0, 100), ..Default::default() }, Input::default(), Input::default()], bots: 0 };

    for (r, has) in [(true, 1), (false, 0)] {
        // Loaded Die.
        let mut s = new(r.then_some(LoadedDie), Kind::Ember);
        next_room(&mut s, RoomKind::Fight);
        assert_eq!(s.heroes[0].rerolls, has);
        // Paper Boat.
        let mut s = new(r.then_some(PaperBoat), Kind::Ember);
        dummy(&mut s, 0, 4_000);
        go_on(&mut s, 2);
        assert!(s.heroes[0].windup > 0);
        let from = s.heroes[0].pos;
        for _ in 0..6 {
            s.step(&walk);
        }
        assert!(s.heroes[0].attacks == has as u32 && s.heroes[0].pos.dist(from) > 1_000);
        // Mirror Shard: one shot comes back, the next one hits.
        let mut s = new(r.then_some(MirrorShard), Kind::Ember);
        dummy(&mut s, 0, 3_000);
        s.heroes[0].attack_cd = 500;
        for _ in 0..2 {
            s.spit(None, v(0, 1_200), v(0, -1), 300, 10, Shot::Spit);
            go_on(&mut s, 12);
        }
        assert_eq!((s.heroes[0].damage_taken, s.heroes[0].damage_done), if r { (10, 60) } else { (20, 0) });
        // Snail Shell.
        let mut s = new(r.then_some(SnailShell), Kind::Cairn);
        s.heroes[0].give_shield(100);
        s.run.phase = Phase::Clear;
        go_on(&mut s, 300);
        next_room(&mut s, RoomKind::Fight);
        assert_eq!(s.heroes[0].shield, 100 * has as i32);
        // Two-Headed Coin.
        let mut s = new(r.then_some(TwoHeadedCoin), Kind::Ember);
        s.give(0, OfferKind::Relics, vec![(Card::Marrow(1), 0)]);
        s.choose(0, Input::LEAVE, 0);
        assert_eq!(s.heroes[0].marrow, if r { 60 } else { 15 });
        // Old Key.
        let mut s = new(r.then_some(OldKey), Kind::Ember);
        next_room(&mut s, RoomKind::Shop);
        let cards = &s.run.stations[0].offers[0].as_ref().unwrap().cards;
        assert_eq!(cards.iter().filter(|c| matches!(c.0, Card::Relic(_))).count(), 2 + 2 * has as usize);
        // Red Thread: what is left over goes on, and on.
        let mut s = new(r.then_some(RedThread), Kind::Ember);
        let all: Vec<u16> = (0..3).map(|n| dummy(&mut s, 0, 3_000 + 1_500 * n)).collect();
        let far = dummy(&mut s, 0, -9_000);
        s.foes[0].hp = 10;
        s.foes[1].hp = 20;
        s.hit(0, all[0], 100_000, How::Skill);
        let left = |s: &Sim, t| s.foes.iter().find(|f| f.id == t).map_or(0, |f| f.hp);
        let lost = 1_000_000 - left(&s, all[2]);
        assert!((left(&s, all[1]) <= 0) == r && (lost > 90_000) == r && left(&s, far) == 1_000_000);
        // Metronome: three casts make four fireballs.
        let mut s = new(r.then_some(Metronome), Kind::Ember);
        dummy(&mut s, 0, 7_500);
        let mut balls = 0;
        for _ in 0..3 {
            s.heroes[0].skill_cd = 0;
            s.step(&cast);
            for n in 0..30 {
                balls += (n == 0 && s.shots.iter().any(|p| p.shot == Shot::Fireball)) as u32;
                let before = s.shots.iter().filter(|p| p.shot == Shot::Fireball).map(|p| p.id).max();
                s.step(&Frame::default());
                balls += (s.shots.iter().filter(|p| p.shot == Shot::Fireball).map(|p| p.id).max() > before) as u32;
            }
        }
        assert_eq!((balls, s.heroes[0].casts), (3 + has as u32, 3));
        // Nightcap.
        let mut s = new(r.then_some(Nightcap), Kind::Ember);
        dummy(&mut s, 0, 9_000);
        s.run.wake = 450;
        go_on(&mut s, 5);
        assert_eq!(s.run.stage, if r { 0 } else { 2 });
        s.run.phase = Phase::Clear;
        go_on(&mut s, 2);
        assert_eq!(s.run.stage, 2);
        // Umbrella.
        let mut s = new(r.then_some(Umbrella), Kind::Ember);
        s.zone(ZoneKind::Slam, None, V::ZERO, 1_000, 1, 1, 20);
        dummy(&mut s, 0, 9_000);
        go_on(&mut s, 2);
        s.hazard_hurts(0, 30);
        assert_eq!(s.heroes[0].damage_taken, if r { 0 } else { 50 });
        s.hurt(0, 10, None);
        assert!(s.heroes[0].damage_taken > 0);
        // Straw Doll.
        let mut s = new(r.then_some(StrawDoll), Kind::Ember);
        dummy(&mut s, 0, 9_000);
        s.hurt(0, 10, None);
        s.heroes[0].pos = v(0, -6_000);
        s.hurt(0, 10, None);
        assert_eq!(s.helpers.len(), has as usize);
        let t = foe(&mut s, Foe::Mite, -5_000, 6_000, None);
        let from = s.foe(t).unwrap().pos;
        go_on(&mut s, 15);
        // Towards the doll in the middle, not to the hero.
        assert_eq!(s.foe(t).unwrap().pos.y > -400, r, "{from:?} {:?}", s.foe(t).unwrap().pos);
        go_on(&mut s, 80);
        assert!(s.helpers.is_empty());
        // Anchor.
        let mut s = new(r.then_some(Anchor), Kind::Ember);
        let (near, far) = (dummy(&mut s, 0, 4_500), dummy(&mut s, 0, 7_000));
        go_on(&mut s, 60);
        assert!((s.foe(near).unwrap().pos.y < 3_000) == r && s.foe(far).unwrap().pos.y == 7_000);
        // Salt Bag.
        let mut s = new(r.then_some(SaltBag), Kind::Ember);
        s.heroes[0].pos = v(0, -9_000);
        let hurt = dummy(&mut s, 0, 9_000);
        s.foe_mut(hurt).unwrap().hp = 1_000;
        for kind in [Foe::Puffcap, Foe::Veil] {
            let t = foe(&mut s, kind, 1_000, 8_500, None);
            s.foe_mut(t).unwrap().cd = 0;
        }
        let t = foe(&mut s, Foe::Tusker, 9_000, 9_000, Some(Trait::Armoured));
        assert_eq!(s.foe(t).unwrap().shield == 0, r);
        for _ in 0..140 {
            s.heroes[0].hp = 600;
            s.step(&Frame::default());
        }
        let f = s.foe(hurt).unwrap();
        assert_eq!((f.hp <= 1_000, f.shield == 0), (r, r));
        // Tally Stick.
        let mut s = new(r.then_some(TallyStick), Kind::Ember);
        s.set_goal(Goal::Hold);
        s.run.task.progress = HOLD_TICKS;
        s.heroes[0].pos = s.run.task.at;
        s.step_task();
        assert_eq!(s.heroes[0].marrow, 30 * has as i32);
        // Winding Key.
        let mut s = new(r.then_some(WindingKey), Kind::Ember);
        dummy(&mut s, 0, 3_000);
        s.heroes[0].ult = ULT_FULL;
        s.step(&Frame { inputs: [Input { act: Input::ULT, ..Default::default() }, Input::default(), Input::default()], bots: 0 });
        assert_eq!(s.heroes[0].ult / 100, 2 * has as i32);
        // Match Box: one attack in four.
        let mut s = new(r.then_some(MatchBox), Kind::Ember);
        let t = dummy(&mut s, 0, 3_000);
        let mut burn = 0;
        for n in 1..=8 {
            s.heroes[0].attacks = n;
            s.hit(0, t, 10, How::Attack);
            burn += (s.foe(t).unwrap().burn == 50) as u8;
            s.foe_mut(t).unwrap().burn = 0;
        }
        assert_eq!(burn, 2 * has);
        // Feather Cape.
        let mut s = new(r.then_some(FeatherCape), Kind::Ember);
        dummy(&mut s, 0, 7_500);
        s.step(&cast);
        s.hurt(0, 10, None);
        assert_eq!(s.heroes[0].damage_taken == 0, r);
        go_on(&mut s, 11);
        s.hurt(0, 10, None);
        assert!(s.heroes[0].damage_taken > 0);
        // Glass Eye.
        let mut s = new(r.then_some(GlassEye), Kind::Ember);
        let t = dummy(&mut s, 0, 3_000);
        s.foe_mut(t).unwrap().fresh = false;
        s.hurt(0, 100, None);
        s.hit(0, t, 100, How::Gift);
        assert_eq!((s.heroes[0].damage_taken, s.heroes[0].damage_done), if r { (120, 135) } else { (100, 100) });
        // Butter Jar.
        let mut s = new(r.then_some(ButterJar), Kind::Ember);
        next_room(&mut s, RoomKind::Rest);
        s.heroes[0].pos = s.run.stations[0].at;
        for _ in 0..3 {
            s.choose(0, 1, 0);
        }
        assert!(s.run.stations[0].offers[0].is_none());
        s.heroes[0].hp = 100;
        next_room(&mut s, RoomKind::Rest);
        s.heroes[0].pos = s.run.stations[0].at;
        s.choose(0, 1, 0);
        assert!(s.heroes[0].hp > 100 && s.run.stations[0].offers[0].is_some() == r);
        // Tin Cup.
        let pay = |r: Option<Relic>| {
            let mut s = new(r, Kind::Ember);
            s.run.reward = Reward::None;
            s.foes.clear();
            s.run.age = 100;
            s.step_run();
            s.heroes[0].marrow
        };
        assert_eq!(pay(r.then_some(TinCup)) - pay(None), 8 * has as i32);
    }
}

#[test]
fn relics_offered_are_of_use() {
    let mut s = under(Some(Omen::PackedChests), 1, 1);
    let all: BTreeSet<Relic> = (0..2_000).map(|_| s.random_relic(0, &[])).collect();
    assert!(all.len() == RELICS.len() - 3 && ![Relic::BrassScale, Relic::OldKey, Relic::SnailShell].iter().any(|r| all.contains(r)));
    let mut s = under(Some(Omen::NoRest), 1, 2);
    let all: BTreeSet<Relic> = (0..2_000).map(|_| s.random_relic(1, &[])).collect();
    assert!(all.len() == RELICS.len() - 1 && !all.contains(&Relic::ButterJar));
}

#[test]
fn feats_of_the_new_things() {
    let has = |s: &Sim, name: &str| feats(s, 0).iter().any(|n| FEATS[*n as usize].name == name);
    let mut s = under(Some(Omen::GlassBones), 1, 1);
    let new = ["A new move", "Four new moves", "Good at it", "Lamplighter", "Hunter", "Not heard", "Nest breaker", "Mind the ground", "Give it back", "Seen before", "Glass climber", "Light sleeper"];
    assert!(new.iter().all(|n| !has(&s, n)));
    s.heroes[0].arts = ARTS[..1].to_vec();
    assert!(has(&s, "A new move") && !has(&s, "Four new moves"));
    s.heroes[0].arts = ARTS[..4].to_vec();
    assert!(has(&s, "Four new moves"));
    s.run.phase = Phase::Fight;
    for (goal, name) in [(Goal::Hunt, "Hunter"), (Goal::Quiet, "Not heard"), (Goal::Nests, "Nest breaker")] {
        for n in 0..3 {
            assert!(!has(&s, name) && has(&s, "Good at it") == (s.run.goals.iter().map(|g| g[1]).sum::<u16>() >= 6), "{name} {n}");
            s.set_goal(goal);
            s.foes.clear();
            if goal == Goal::Quiet { s.end_task() } else { s.step_task() }
        }
        assert!(has(&s, name), "{name}");
    }
    assert!(has(&s, "Good at it"));
    s.set_goal(Goal::Light);
    s.run.task.route.clear();
    s.run.age = 60;
    s.step_task();
    assert!(has(&s, "Lamplighter"));
    for n in 0..10 {
        assert!(!has(&s, "Mind the ground"), "{n}");
        let t = foe(&mut s, Foe::Mite, 1_000, 0, None);
        s.scald(t, 100);
    }
    assert!(has(&s, "Mind the ground"));
    let t = foe(&mut s, Foe::Pilferer, 1_000, 0, None);
    s.heroes[0].marrow = 50;
    s.steal(t, 0);
    assert!(!has(&s, "Give it back") && s.heroes[0].marrow == 38);
    s.hit(0, t, 100_000, How::Skill);
    assert!(has(&s, "Give it back") && s.heroes[0].marrow == 50);
    let e = EVENTS.iter().position(|e| e.after > 0).unwrap() as u8;
    s.run.seen_events.push(e);
    assert!(has(&s, "Seen before"));
    s.run.phase = Phase::Won;
    assert!(has(&s, "Glass climber") && !has(&s, "Light sleeper"));
    s.run.omen = Some(Omen::ShallowSleep);
    assert!(!has(&s, "Glass climber") && has(&s, "Light sleeper"));
}

#[test]
fn there_is_as_much_as_there_should_be() {
    assert_eq!((RELICS.len(), EVENTS.len(), OMENS.len(), GOALS.len(), HAZARDS.len()), (60, 32, 20, 5, 4));
    let of = |w| EVENTS.iter().filter(|e| e.world == w).count();
    assert!((0..4).all(|w| of(w) >= 4) && EVENTS.iter().filter(|e| e.after > 0).count() == 6);
}

/// Where hero `i`, a bot, has reason to walk right now. Whoever is close enough, dodges or holds a post has none.
fn errand(s: &Sim, i: usize) -> Option<V> {
    let h = &s.heroes[i];
    if h.empty || !h.alive() || h.stun > 0 || h.dash.is_some() || h.storm > 0 || !h.offers.is_empty() {
        return None;
    }
    if !s.fighting() {
        if s.offer(i).is_some() {
            return None;
        }
        let station = s.run.stations.iter().filter(|t| !matches!(t.place, crate::run::Place::Nerve | crate::run::Place::Merchant));
        let to = station.filter(|t| t.offers[i].is_some()).map(|t| t.at).next();
        let door = s.run.doors.iter().min_by_key(|d| d.at.dist(h.pos)).map(|d| d.at);
        let near = |p: &V| !p.within(h.pos, 2_100);
        return match s.run.phase {
            Phase::Begin | Phase::Clear if s.run.people == 0 => to.or(door).filter(near),
            _ => None,
        };
    }
    if s.task(Goal::Hold) || s.task(Goal::Light) {
        let far = if s.task(Goal::Hold) { s.run.task.radius } else { 5_200 };
        let walkers = s.foes.iter().any(|f| f.kind.info().speed > 0);
        return (walkers && !s.run.task.at.within(h.pos, far)).then_some(s.run.task.at);
    }
    let t = s.nearest_foe(h.pos, 40_000).and_then(|t| s.foe(t))?;
    let away = t.pos.dist(h.pos) - t.radius();
    (away > h.stats().range + 300 || !s.room.sees(h.pos, t.pos)).then_some(t.pos)
}

/// The same for a creature.
fn hunts(s: &Sim, f: &Creature) -> bool {
    let info = f.kind.info();
    let free = f.here() && matches!(f.act, Act::Walk) && f.stun == 0 && f.frozen == 0 && f.held == 0 && s.hush == 0;
    let own = f.kind.boss() || info.speed == 0 || matches!(info.mind, Mind::Bomb | Mind::Steal) || s.run.task.foe == Some(f.id);
    let goes = s.prey(f.pos).map(|(_, p)| (p.dist(f.pos), s.room.sees(f.pos, p)));
    s.fighting() && free && !own && goes.is_some_and(|(d, sees)| d > info.reach + 900 || !sees && d > 2_500)
}

#[derive(Default)]
struct Stuck {
    /// What was seen, with the run and the tick.
    seen: Vec<String>,
    rooms: u32,
}

/// Bots play a run; `still` is whether a person sits in the first seat and does nothing in fights. Whoever has somewhere
/// to go for 3 seconds and stays within a step, or for 12 seconds and stays within 3, is stuck.
fn watch_for_stuck(seed: u64, still: bool) -> Stuck {
    let party = 1 + seed as usize % 3;
    let mut picks = [None; SEATS];
    for (n, p) in picks.iter_mut().enumerate().take(party) {
        let k = seed as usize / 3 + n * 3;
        *p = Some(Pick { kind: KINDS[k % 8], form: (k / 8 % 3) as u8, skin: 0, talents: [3; TALENTS], skill: 2 });
    }
    let mut s = Sim::new(Setup { seed, picks, depth: (seed % 4) as u8 * 3, song: false, omen: None, first: false });
    let mut out = Stuck::default();
    // For heroes and creatures by number: since when they want to go, and from where, for each of two spans.
    let mut since: BTreeMap<u32, (i32, [(u32, V); 2])> = BTreeMap::new();
    let (mut room, mut began, mut told) = (0, 0, BTreeSet::new());
    let mut last = (0, 0, 0);
    while !s.over() && s.tick < 60_000 {
        let bots = if still && s.fighting() { 6 } else { 7 };
        s.step(&Frame { bots, ..Default::default() });
        // Most runs go on to the end, some as they come.
        if seed % 5 > 0 {
            for h in s.heroes.iter_mut().filter(|h| h.alive()) {
                h.hp = h.hp.max(h.max_hp() / 2);
            }
        }
        if room != s.run.rooms {
            (room, began) = (s.run.rooms, s.tick);
            out.rooms += 1;
            since.clear();
            told.clear();
        }
        let mut now: Vec<(u32, V, i32, String)> = vec![];
        for i in (0..SEATS).filter(|i| bots & (1 << i) != 0) {
            if let Some(to) = errand(&s, i) {
                let h = &s.heroes[i];
                now.push((i as u32, h.pos, 0, format!("{:?} at {:?} to {to:?}", h.kind, h.pos)));
            }
        }
        for f in s.foes.iter().filter(|f| hunts(&s, f)) {
            let near: Vec<_> = s.heroes.iter().filter(|h| !h.empty && h.alive()).map(|h| (h.pos, h.pos.dist(f.pos), s.room.sees(h.pos, f.pos))).collect();
            let helpers: Vec<_> = s.helpers.iter().map(|h| (h.kind, h.pos.dist(f.pos))).collect();
            now.push((100 + f.id as u32, f.pos, f.hp, format!("{:?} at {:?} elite {:?} slow {} chill {} heroes {near:?} {helpers:?}", f.kind, f.pos, f.elite, f.slow, f.chill)));
        }
        // Blows throw creatures back: whoever is hit starts again.
        since.retain(|k, (hp, _)| now.iter().any(|n| n.0 == *k && n.2 == *hp));
        for (k, at, hp, what) in now {
            let (_, spans) = since.entry(k).or_insert((hp, [(s.tick, at); 2]));
            for (span, (ticks, way)) in spans.iter_mut().zip([(60, 1_000), (240, 3_000)]) {
                if !at.within(span.1, way) {
                    *span = (s.tick, at);
                } else if s.tick - span.0 >= ticks && told.insert(k) {
                    let hazard = s.hazard.as_ref().map(|h| h.kind);
                    out.seen.push(format!("run {seed} tick {} room {room} world {} {:?} {:?} {hazard:?}: {ticks} {what}", s.tick, s.run.world, s.run.phase, s.run.task.goal));
                }
            }
        }
        // Each fight goes on, if there is still a bot in it: someone is hit, or something new comes.
        let bot = (0..SEATS).any(|i| bots & (1 << i) != 0 && !s.heroes[i].empty && s.heroes[i].alive());
        let state = (s.foes.iter().map(|f| f.hp as i64).sum::<i64>(), s.foes.len(), s.heroes.iter().map(|h| h.hp as i64).sum::<i64>());
        if state != last || !s.fighting() || !bot {
            (last, began) = (state, s.tick);
        }
        if s.tick - began > 600 && told.insert(u32::MAX) {
            let left: Vec<_> = s.foes.iter().map(|f| (f.kind, f.pos)).collect();
            out.seen.push(format!("run {seed} tick {} room {room} world {} {:?}: IDLE {left:?}", s.tick, s.run.world, s.run.phase));
        }
    }
    out
}

/// Watches many runs side by side, some with a person who stands still in every fight. Returns the number of rooms and
/// everyone who got stuck.
fn watch_many(runs: u64, threads: u64) -> (usize, Vec<String>) {
    let watch = |n: u64| (0..runs).filter(|r| r % threads == n).map(|seed| watch_for_stuck(seed, seed / 3 % 3 == 2 && seed % 3 > 0)).collect::<Vec<_>>();
    let all: Vec<Stuck> = std::thread::scope(|scope| {
        let watch = &watch;
        let work: Vec<_> = (0..threads).map(|n| scope.spawn(move || watch(n))).collect();
        work.into_iter().flat_map(|w| w.join().unwrap()).collect()
    });
    (all.iter().map(|s| s.rooms as usize).sum(), all.into_iter().flat_map(|s| s.seen).collect())
}

/// Someone may wait three seconds for acid to go back, but hardly ever, and every fight goes on.
#[test]
fn nobody_gets_stuck() {
    let (rooms, seen) = watch_many(30, 4);
    assert!(rooms > 500);
    assert!(seen.len() * 100 < rooms && !seen.iter().any(|s| s.contains("IDLE")), "{rooms} rooms: {seen:#?}");
}

/// `RUNS=600 cargo test --release -p sim --lib who_gets_stuck -- --ignored --nocapture` prints everyone.
#[test]
#[ignore]
fn who_gets_stuck() {
    let count = |name: &str, or: u64| std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (rooms, seen) = watch_many(count("RUNS", 240), count("THREADS", 8));
    for l in seen {
        println!("STUCK {l}");
    }
    println!("ROOMS {rooms}");
}
