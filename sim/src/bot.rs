//! Bots are part of the rules: every phone works out the same moves for them, so nothing about them is sent.

use crate::{events::*, foes::*, gifts::*, goals::*, hazards::*, heroes::*, math::*, rooms::Disc, run::*, sim::*};

#[derive(Clone, Debug, Default, Hash)]
pub struct Memory {
    wait: u8,
    mv: (i8, i8),
    /// Which way it is circling.
    turn: i8,
    cast_wait: u8,
    think: u16,
    /// The door or station it goes to.
    goal: Option<V>,
    seen_room: u16,
}

/// The bot's input for hero `i` this tick. It looks again every few ticks and keeps moving in between.
pub fn think(sim: &mut Sim, i: usize) -> Input {
    let skill = sim.heroes[i].skill.min(2) as usize;
    let mut input = Input::default();
    let mut mem = std::mem::take(&mut sim.heroes[i].bot);
    // Cards.
    if sim.offer(i).is_some() {
        mem.think += 1;
        if mem.think > 24 {
            mem.think = 0;
            input.pick = pick(sim, i);
            input.offer = sim.offer(i).map_or(0, |o| o.n);
        }
    } else {
        mem.think = 0;
    }
    if !sim.heroes[i].alive() {
        sim.heroes[i].bot = mem;
        return input;
    }
    if mem.seen_room != sim.run.rooms {
        mem.seen_room = sim.run.rooms;
        mem.goal = None;
    }
    mem.cast_wait = mem.cast_wait.saturating_sub(1);
    if mem.wait > 0 {
        mem.wait -= 1;
    } else {
        mem.wait = [7, 5, 3][skill] + sim.rng.below(2) as u8;
        if mem.turn == 0 || sim.rng.below(12) == 0 {
            mem.turn = if sim.rng.below(2) == 0 { 1 } else { -1 };
        }
        let step = if sim.fighting() { fight(sim, i, &mem) } else { stroll(sim, i, &mut mem) };
        let step = step.with_len(100);
        mem.mv = (step.x as i8, step.y as i8);
        if sim.fighting() {
            act(sim, i, &mut mem, &mut input);
        }
    }
    input.mv = mem.mv;
    sim.heroes[i].bot = mem;
    input
}

/// How bad it is to stand at `p`. Shots further away count when choosing where to go than when deciding to go.
fn danger(sim: &Sim, i: usize, p: V, skill: usize, going: bool) -> i32 {
    let me = &sim.heroes[i];
    let mut bad = 0;
    for z in sim.zones.iter().filter(|z| z.by.is_none()) {
        // Beginners notice late.
        if z.delay > [9, 13, 16][skill] || (z.damage == 0 && z.kind != ZoneKind::Line) {
            continue;
        }
        let r = z.radius + 550;
        let inside = |away: i32, much: i32| if away >= r { 0 } else { much + (r - away) / 100 };
        bad += match z.kind {
            ZoneKind::Slam => inside(p.dist(z.pos), 100),
            ZoneKind::Line => inside(off_line(p, z.pos, z.to), 100),
            ZoneKind::Acid | ZoneKind::Flame => inside(p.dist(z.pos), 60),
            ZoneKind::Ring => {
                let away = p - z.pos;
                let gap = ring_at(z) - away.len();
                // Coming, and close: be in a gap.
                if gap < 700 && gap > -5_000 && !in_gap(away, z.to) {
                    let off = 1_000 - (away.with_len(1000).dot(z.to.with_len(1000)).abs() / 1_000) as i32;
                    35 + off / 20
                } else {
                    0
                }
            }
            _ => 0,
        };
    }
    if let Some(h) = &sim.hazard {
        for s in &h.spots {
            let d = p.dist(s.at) - s.radius;
            bad += match (h.kind, s.plate) {
                (HazardKind::Plates, Plate::Whole) => (d < 250) as i32 * 7,
                (HazardKind::Plates, Plate::Cracked(_)) => (d < 350) as i32 * 100,
                (HazardKind::Plates, Plate::Gone(_)) => (d < 100) as i32 * 20,
                // Where the acid will be in a moment.
                _ => (p.dist(s.at) < h.reach_at(s, h.clock + [4, 10, 18][skill]) + 450) as i32 * 60,
            };
        }
    }
    for s in sim.shots.iter().filter(|s| s.by.is_none()) {
        let to = s.vel * [3, if going { 7 } else { 5 }, if going { 8 } else { 5 }][skill];
        if s.pos.within(p, 4_000) && off_line(p, s.pos, s.pos + to) < 850 {
            bad += 40;
        }
    }
    for f in sim.foes.iter().filter(|f| f.here()) {
        let d = f.pos.dist(p) - f.radius();
        match &f.act {
            Act::Warn { aim, .. } if matches!(f.kind.info().mind, Mind::Charge) || f.kind.boss() => {
                bad += (off_line(p, f.pos, f.pos + aim.with_len(8_000)) < f.radius() + 700) as i32 * 90;
            }
            Act::Rush { dir, .. } => {
                bad += (off_line(p, f.pos, f.pos + dir.with_len(7_000)) < f.radius() + 700) as i32 * 90;
            }
            _ => {}
        }
        let melee = me.stats().range < 3_000;
        if !melee && d < 2_200 {
            bad += (2_200 - d) / 80;
        } else if melee && d < 400 {
            bad += 3;
        }
    }
    bad
}

/// The direction to walk in, or zero to stand and attack.
fn fight(sim: &Sim, i: usize, mem: &Memory) -> V {
    let me = &sim.heroes[i];
    let skill = me.skill.min(2) as usize;
    let pos = me.pos;
    let here = danger(sim, i, pos, skill, false);
    if let Some(dir) = across(sim, i, mem) {
        return dir;
    }
    // Help a friend up when it is safe enough.
    let friend = (0..SEATS).find(|j| *j != i && !sim.heroes[*j].empty && sim.heroes[*j].down);
    if let Some(j) = friend
        && here < 30
        && me.hp * 3 > me.max_hp()
        && sim.run.age < NO_HELP
    {
        let to = sim.heroes[j].pos;
        return if to.within(pos, 1_100) { V::ZERO } else { way(sim, i, to) };
    }
    // Where the room wants someone to be, and how far from it they may go.
    let post = if sim.task(Goal::Hold) {
        Some((sim.run.task.at, sim.run.task.radius - 600))
    } else if sim.task(Goal::Light) && sim.foes.iter().any(|f| f.kind.info().speed > 0) {
        Some((sim.run.task.at, 4_500))
    } else {
        None
    };
    let boss = sim.foes.iter().find(|f| f.kind.boss() && f.here());
    // Nests and whoever runs away come first, unless something else is close.
    let first = sim.foes.iter().filter(|f| f.here() && (f.kind == Foe::Nest || sim.task(Goal::Hunt) && sim.run.task.foe == Some(f.id)));
    let first = first.min_by_key(|f| f.pos.dist(pos)).filter(|_| skill > 0 && sim.nearest_foe(pos, 1_800).is_none());
    let target = boss.or(first).or_else(|| sim.nearest_foe(pos, 40_000).and_then(|t| sim.foe(t)));
    let stats = me.stats();
    let step = me.speed() * 7;
    // Look around in twelve directions and pick the best place to be.
    if here >= 30 || (here > 8 && me.attack_cd > 5) {
        // Rather on along the way to the fight than back, and rather on than turning round.
        let post_away = post.filter(|(at, reach)| !pos.within(*at, *reach)).map(|p| p.0);
        let out = target.filter(|f| f.pos.dist(pos) - f.radius() > stats.range || !sim.room.sees(pos, f.pos)).map(|f| f.pos);
        let on = post_away.or(out).map_or(V::ZERO, |to| way(sim, i, to).with_len(1000));
        let last = v(mem.mv.0 as i32, mem.mv.1 as i32).with_len(1000);
        // Where it is equally bad all around, someone who has somewhere to go doesn't stand and wait.
        let mut best = (here * if on == V::ZERO { 10 } else { 14 } + 40, V::ZERO);
        for n in 0..12 {
            let dir = turned(v(0, 1000), n * 30);
            let near = pos + dir.with_len(step / 2);
            let p = pos + dir.with_len(step);
            if !sim.room.inside(near, HERO_RADIUS) {
                continue;
            }
            let p = if sim.room.inside(p, HERO_RADIUS) { p } else { near };
            let mut bad = danger(sim, i, p, skill, true) * 10 + danger(sim, i, near, skill, true) * 4;
            if let Some(f) = target {
                // Not too far from the fight, and not into a corner.
                bad += (f.pos.dist(p) - f.radius() - stats.range).max(0) / 200;
            }
            bad += p.len() / 700;
            bad -= (dir.dot(on) / 25_000 + dir.dot(last) / 50_000) as i32;
            if let Some((at, reach)) = post {
                bad += (p.dist(at) - reach).max(0) / 50;
            }
            if bad < best.0 {
                best = (bad, dir);
            }
        }
        return best.1;
    }
    if let Some((at, reach)) = post
        && !pos.within(at, reach)
    {
        return way(sim, i, at);
    }
    let Some(f) = target else {
        // Between waves: back to the middle.
        return if pos.len() > 5_000 { way(sim, i, sim.room.open_near(V::ZERO)) } else { V::ZERO };
    };
    let away = f.pos - pos;
    let d = away.len() - f.radius();
    if d > stats.range - 200 || !sim.room.sees(pos, f.pos) {
        // Creatures come to whoever stands in the circle.
        if let Some((at, reach)) = post
            && f.pos.dist(at) - f.radius() - stats.range > reach
        {
            return if pos.within(at, reach / 2) { V::ZERO } else { way(sim, i, at) };
        }
        return way(sim, i, f.pos);
    }
    // Keep moving while the next attack isn't ready.
    if (me.attack_cd > 4 || me.nimble > 0) && skill > 0 && stats.range > 3_000 {
        let out = if d < stats.range * 6 / 10 { -away } else { V::ZERO };
        return away.left().with_len(1000) * mem.turn as i32 + out.with_len(900);
    }
    V::ZERO
}

/// On a cracked plate: straight on, if the other side is close enough to get there before it falls.
fn across(sim: &Sim, i: usize, mem: &Memory) -> Option<V> {
    let me = &sim.heroes[i];
    let dir = v(mem.mv.0 as i32, mem.mv.1 as i32);
    let spots = sim.hazard.as_ref().filter(|h| h.kind == HazardKind::Plates).map(|h| &h.spots)?;
    let (s, left) = spots.iter().find_map(|s| match s.plate {
        Plate::Cracked(left) if me.pos.within(s.at, s.radius + 350) => Some((s, left as i32)),
        _ => None,
    })?;
    let there = |n: i32| me.pos + dir.with_len(me.speed() * n);
    let off = (1..left - 1).find(|n| !there(*n).within(s.at, s.radius + 350)).map(there)?;
    (dir != V::ZERO && sim.room.passes(me.pos, off, HERO_RADIUS) && sim.room.inside(off, HERO_RADIUS)).then_some(dir)
}

/// In a room without creatures: stations first, then a door.
fn stroll(sim: &mut Sim, i: usize, mem: &mut Memory) -> V {
    let pos = sim.heroes[i].pos;
    if !matches!(sim.run.phase, Phase::Begin | Phase::Clear) || !sim.heroes[i].offers.is_empty() || sim.offer(i).is_some_and(|o| wants(sim, i, o)) {
        return V::ZERO;
    }
    let station = sim.run.stations.iter().find(|s| s.offers[i].as_ref().is_some_and(|o| wants(sim, i, o))).map(|s| s.at);
    if let Some(at) = station {
        mem.goal = None;
        return way(sim, i, at);
    }
    // People decide where to go; a bot only when it is alone with bots.
    let person = (0..SEATS).find(|j| !sim.heroes[*j].empty && sim.run.people & (1 << j) != 0);
    if let Some(j) = person {
        let to = sim.heroes[j].pos - pos;
        return if to.len() < 2_200 { V::ZERO } else { way(sim, i, sim.heroes[j].pos) };
    }
    if mem.goal.is_none() && !sim.run.doors.is_empty() {
        let hurt = sim.heroes[i].hp * 100 / sim.heroes[i].max_hp();
        let doors = sim.run.doors.clone();
        let mut best = (i32::MIN, V::ZERO);
        for d in doors {
            let mut like = match (d.kind, d.reward) {
                _ if d.hidden => 50,
                (RoomKind::Rest, _) => if hurt < 60 || sim.run.wake > 600 { 90 } else { 45 },
                (RoomKind::Shop, _) => if sim.heroes[i].marrow > 110 { 70 } else { 15 },
                (RoomKind::Event, _) => 45,
                (RoomKind::Elite, _) => if hurt > 65 { 62 } else { 10 },
                (_, Reward::Gift(_)) => 60,
                (_, Reward::Art) => 75,
                (_, Reward::Life) => 50,
                (_, Reward::Improve) => 48,
                _ => 40,
            };
            like += sim.rng.below(25) as i32;
            if like > best.0 {
                best = (like, d.at);
            }
        }
        mem.goal = Some(best.1);
    }
    mem.goal.map_or(V::ZERO, |g| if g.within(pos, 500) { V::ZERO } else { way(sim, i, g) })
}

/// The way to a place: around walls and pillars, and around holes and acid if there is another way.
fn way(sim: &Sim, i: usize, to: V) -> V {
    let pos = sim.heroes[i].pos;
    let holes: Vec<Disc> = sim.hazard.iter().flat_map(|h| h.spots.iter().map(move |s| (h, s))).filter_map(|(h, s)| match (h.kind, s.plate) {
        (HazardKind::Plates, Plate::Whole) => None,
        // One can walk along the very edge of a hole.
        (HazardKind::Plates, _) => Some(Disc { at: s.at, r: s.radius - 300 }),
        _ => Some(Disc { at: s.at, r: h.reach(s) }),
    }).filter(|d| !pos.within(d.at, d.r + HERO_RADIUS)).collect();
    if !holes.is_empty() {
        let mut room = sim.room.with(holes.into_iter());
        room.find_paths(i, to);
        if room.leads(i, pos) {
            return room.way(i, pos, to, HERO_RADIUS);
        }
    }
    if sim.room.passes(pos, to, HERO_RADIUS) {
        return to - pos;
    }
    let mut room = sim.room.clone();
    room.find_paths(i, to);
    room.way(i, pos, to, HERO_RADIUS)
}

fn act(sim: &mut Sim, i: usize, mem: &mut Memory, input: &mut Input) {
    let me = &sim.heroes[i];
    let (pos, stats, skill) = (me.pos, me.stats(), me.skill.min(2) as usize);
    if me.stun > 0 || me.dash.is_some() {
        return;
    }
    let near = |r: i32| sim.foes.iter().filter(|f| f.here() && f.pos.within(pos, r + f.radius())).count();
    let boss = sim.foes.iter().any(|f| f.big() && f.here() && f.pos.within(pos, 8_000));
    if me.ult >= ULT_FULL {
        let reach = match me.kind {
            Kind::Cairn => 3_800,
            Kind::Gale => 2_600,
            Kind::Fern => 3_600,
            _ => 8_000,
        };
        let wanted = if boss { near(reach) >= 1 } else { near(reach) >= [2, 3, 3][skill] };
        if wanted && sim.rng.below([6, 3, 1][skill]) == 0 {
            input.act |= Input::ULT;
        }
    }
    let me = &sim.heroes[i];
    if !me.skill_ready() || mem.cast_wait > 0 {
        return;
    }
    let Some(f) = sim.nearest_foe(pos, stats.skill_range).and_then(|t| sim.foe(t)) else { return };
    let miss = [1_600, 700, 200][skill];
    let at = f.pos;
    let mut dir = at - pos;
    if me.kind == Kind::Wisp {
        // Away from them.
        dir = -dir;
    }
    let dir = dir + v(sim.rng.range(-miss, miss), sim.rng.range(-miss, miss));
    let dir = dir.with_len(100);
    input.aim = (dir.x as i8, dir.y as i8);
    input.act |= Input::CAST;
    mem.cast_wait = [40, 12, 0][skill];
}

/// Whether it would take anything of an offer in the room.
fn wants(sim: &Sim, i: usize, o: &Offer) -> bool {
    match o.kind {
        OfferKind::Nerve => sim.run.wake < 420,
        OfferKind::Shop => best(sim, i, o).is_some(),
        _ => true,
    }
}

/// How much it likes a card.
fn likes(sim: &Sim, i: usize, card: Card) -> i32 {
    let h = &sim.heroes[i];
    let health = h.hp * 100 / h.max_hp();
    let of = |s: Spirit| h.gifts.iter().filter(|o| o.gift.info().spirit == s).count() as i32;
    match card {
        Card::Gift(o, old) => {
            let mut n = 50 + 16 * o.rarity as i32 + 9 * of(o.gift.info().spirit).min(4);
            match o.gift.info().place {
                crate::gifts::Place::Legend => n += 60,
                crate::gifts::Place::Bond => n += 45,
                crate::gifts::Place::Attack => n += 22,
                crate::gifts::Place::Skill => n += 12,
                _ => {}
            }
            if old.is_some() { n - 42 } else { n }
        }
        Card::Improve(_) => 50,
        Card::Relic(_) => 80,
        Card::Art(_) => 80,
        Card::Omen(_) => 80,
        Card::Heal(_) => 110 - health,
        Card::Life(_) => 50,
        Card::Marrow(_) => 30,
        Card::Calm(_) => sim.run.wake / 9,
        Card::Nerve => 40,
        Card::Event(e, c) => EVENTS[e as usize].choices[c as usize]
            .does
            .iter()
            .map(|o| match *o {
                Outcome::Heal(k) => (100 - health).min(k),
                Outcome::Hurt(k) => if health > k + 35 { -k / 2 } else { -120 },
                Outcome::Life(n) => n / 2,
                Outcome::Marrow(n) => n / 2,
                Outcome::Wake(n) => -n / 5,
                Outcome::Relic => 55,
                Outcome::Gifts => 45,
                Outcome::RareGifts => 60,
                Outcome::Improve => 30,
                Outcome::LoseGift => -30,
                Outcome::Memory => 20,
                Outcome::Ambush => if health > 60 { 40 } else { -40 },
                Outcome::Might(n) => 6 * n,
                Outcome::Nothing => 1,
                Outcome::Art => 58,
                Outcome::Mark(_) => 12,
            })
            .sum(),
        Card::Stop => 1,
        Card::Sing => 2,
    }
}

fn best(sim: &Sim, i: usize, o: &Offer) -> Option<u8> {
    let shop = o.kind == OfferKind::Shop;
    o.cards
        .iter()
        .enumerate()
        .filter(|(_, (_, price))| *price <= sim.heroes[i].marrow)
        .map(|(n, (card, _))| (likes(sim, i, *card), n))
        .filter(|(like, _)| !shop || *like > 45)
        .max()
        .map(|(_, n)| n as u8 + 1)
}

fn pick(sim: &Sim, i: usize) -> u8 {
    let Some(o) = sim.offer(i) else { return 0 };
    if o.kind == OfferKind::Omen {
        return 1;
    }
    // The end is for people to decide, if there are any.
    if o.kind == OfferKind::Song && sim.run.people != 0 {
        return 0;
    }
    best(sim, i, o).unwrap_or(if o.kind == OfferKind::Shop || o.kind == OfferKind::Nerve { 0 } else { Input::LEAVE })
}
