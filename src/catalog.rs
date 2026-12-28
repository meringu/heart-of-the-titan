//! Every text and number the page shows about the rules, from the one place where they are written.

use serde_json::{Value, json};
use sim::{arts::*, events::*, goals::*, hazards::*, omens::*, feats::*, foes::*, gifts::*, heroes::*, run::*, *};

/// The colour of each spirit, for cards and light.
pub const SPIRIT_COLORS: [u32; 8] =
    [0xff8a3c, 0x8fdcff, 0xf4e04d, 0xa6d94a, 0xf0e6d2, 0xff4d5e, 0xe08ad8, 0x9d8cff];

pub fn all() -> Value {
    json!({
        "heroes": KINDS.map(|k| {
            let i = k.info();
            json!({
                "id": k, "name": i.name, "role": i.role, "attack": i.attack, "skill": i.skill, "ultimate": i.ultimate,
                "price": i.price, "color": hex(crate::game::kind_hex(k)),
                "forms": (0..3u8).map(|f| {
                    let s = k.stats(f);
                    json!({
                        "name": i.forms[f as usize][0], "text": i.forms[f as usize][1], "price": FORM_PRICE[f as usize],
                        "health": s.hp, "damage": s.damage, "reach": s.range as f32 / 1000.0,
                        "attacks": (TICKS_PER_SECOND as f32 / s.attack_every as f32 * 10.0).round() / 10.0,
                        "speed": (s.speed * TICKS_PER_SECOND as i32) as f32 / 1000.0,
                        "skill": s.skill_every as f32 / TICKS_PER_SECOND as f32,
                    })
                }).collect::<Vec<_>>(),
            })
        }),
        "talents": TALENT_INFO.iter().map(|t| json!({
            "name": t.name, "text": t.text, "each": t.each, "ranks": t.ranks, "prices": talent_prices(t),
        })).collect::<Vec<_>>(),
        "spirits": SPIRITS.map(|s| json!({
            "id": s, "name": s.name(), "about": s.about(), "color": hex(SPIRIT_COLORS[s as usize]),
        })),
        "gifts": GIFTS.iter().map(|g| {
            let i = g.info();
            json!({ "id": g, "spirit": i.spirit, "other": i.other, "place": i.place, "name": i.name, "text": i.text, "base": i.base })
        }).collect::<Vec<_>>(),
        "relics": RELICS.iter().map(|r| json!({ "id": r, "name": r.info().name, "text": r.info().text })).collect::<Vec<_>>(),
        "arts": ARTS.iter().map(|a| {
            let i = a.info();
            json!({ "id": a, "hero": i.hero, "forms": i.forms, "name": i.name, "text": i.text, "value": i.value })
        }).collect::<Vec<_>>(),
        "omens": OMENS.iter().map(|o| json!({ "id": o, "name": o.info().name, "text": o.info().text, "gives": o.info().gives, "takes": o.info().takes })).collect::<Vec<_>>(),
        "goals": GOALS.map(|g| json!({ "id": format!("{g:?}"), "name": g.info().0, "text": g.info().1 })),
        "hazards": HAZARDS.map(|h| json!({ "name": h.info().0, "text": h.info().1 })),
        // Percent a struck nerve wakes the Titan by, and what turning a reward down pays.
        "nerve": NERVE_WAKES / 10,
        "turn_down": TURN_DOWN,
        "skins": ["Climber", "Moss", "Gilded"],
        "foes": FOES.iter().map(|f| {
            let i = f.info();
            // Those that others call belong to the world of their callers.
            let world = match f {
                Foe::Maggot | Foe::Egg => 2,
                Foe::Half | Foe::Warden => 3,
                Foe::Antibody => 9,
                f if f.boss() => BOSSES.iter().position(|b| b.contains(f)).unwrap_or(9) as u8,
                _ => i.world,
            };
            json!({ "id": f, "name": i.name, "text": i.text, "world": world, "boss": f.boss() })
        }).collect::<Vec<_>>(),
        "traits": TRAITS.iter().map(|(t, name, text)| json!({ "id": t, "name": name, "text": text })).collect::<Vec<_>>(),
        "worlds": WORLDS,
        "rooms": ROOMS,
        "stages": STAGES,
        "stage_texts": STAGE_TEXTS,
        "depths": DEPTHS,
        "events": EVENTS.iter().enumerate().map(|(n, e)| json!({
            "name": e.name, "text": e.text,
            // `known` is the text for whoever has found every memory.
            "choices": e.choices.iter().enumerate().map(|(m, c)| json!({ "name": c.name, "text": c.text, "known": choice_text(n as u8, m as u8, true) })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "memories": MEMORIES.iter().map(|(name, text)| json!({ "name": name, "text": text })).collect::<Vec<_>>(),
        "feats": FEATS.iter().map(|f| json!({ "name": f.name, "text": f.text, "pays": f.pays })).collect::<Vec<_>>(),
    })
}

fn hex(c: u32) -> String {
    format!("#{c:06x}")
}
