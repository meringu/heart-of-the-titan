// Stands in for the game in page.cjs: window.wasmBindings with the same calls, and a run that goes where the test sends it.
const catalog = require("./catalog.cjs");

/** Runs in the browser, before the page's own scripts. */
function mock(catalog, still) {
  const say = (o) => JSON.stringify(o);
  const nobody = { kind: "Ember", form: 0, empty: true, person: false, hp: 0, max: 100, shield: 0, down: true, helped: 0, choosing: false, kills: 0, falls: 0, damage: 0, taken: 0, healing: 0, best_hit: 0 };
  const base = () => ({
    playing: false, replaying: 0, phase: "", room: "", rooms: 0, world: 0, step: 0, wake: 0, stage: 0, depth: 0, beat: 0, pulse: 60, waves: 0, me: 0, heroes: [],
    ult: 0, skill: 0, skill_seconds: 0, marrow: 0, rerolls: 0, gifts: [], relics: [], arts: [], omen: null, task: null, offer: null, boss: null, marks: [], leaving: 0,
    tally: { fought: 0, kills: 0, elites: 0, nerves: 0, flawless: 0, memories: 0, ending: 0, echoes: 0, score: 0, feats: [], met: [] },
    news: [], sounds: [], numbers: [], waiting: false, lost: false, paused: false, leader: true, desyncs: 0, tick: 0, at: [0, 0], ms: 16, quality: 2,
  });
  const card = (o) => ({ t: "gift", gift: null, rarity: 0, level: 0, value: 0, now: 0, replaces: null, relic: null, art: null, omen: null, amount: 0, choice: null, price: 0, can: true, ...o });
  const first = { kind: "first", spirit: null, event: null, station: false, leave: false, reroll: false, cards: [
    card({ gift: "CinderAttack", value: 20 }), card({ gift: "StormAttack", rarity: 1, value: 49 }), card({ gift: "RotSkill", rarity: 2, value: 14 })] };
  const m = (window.mock = {
    hud: base(), orders: [], received: [], card, first, frozen: still,
    arts: (kind) => catalog.arts.filter((a) => a.hero === kind).map((a) => a.id),
    last: (t) => m.orders.filter((o) => o.t === t).at(-1),
    set(o) {
      const { tally, ...rest } = o;
      Object.assign(m.hud, rest);
      Object.assign(m.hud.tally, tally);
    },
  });
  const omens = { kind: "omen", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [card({ t: "omen", omen: "GlassBones" }), card({ t: "omen", omen: "ManyTasks" })] };
  // A run begins in the entrance, which is room 0. The hero stands beside the stone, then beside the spirit.
  const play = (setup, me, people, leader) => {
    m.setup = setup;
    m.hud = { ...base(), playing: true, phase: "begin", room: "fight", entrance: true, rooms: 0, me, leader: leader === me, depth: setup.depth, skill: 1, omen: setup.omen ?? null, offer: m.omens && !setup.omen ? (leader === me ? omens : null) : { ...structuredClone(first), station: true }, marrow: setup.picks[me].talents[4] * 25 };
    // The very first run begins with nothing but a way on.
    if (setup.first) Object.assign(m.hud, { offer: null, marks: [{ t: "door", x: 0.5, y: 0.25, room: "fight", reward: null, spirit: null, foe: null, hero: null, goal: null, hidden: false, held: 0 }] });
    m.hud.heroes = setup.picks.map((p, i) => {
      if (!p) return { ...nobody };
      const max = catalog.heroes.find((k) => k.id === p.kind).forms[p.form].health;
      return { ...nobody, kind: p.kind, form: p.form, empty: false, down: false, person: people[i], hp: max, max };
    });
  };
  window.wasmBindings = {
    order(text) {
      const o = JSON.parse(text);
      m.orders.push(o);
      if (o.t === "menu") (m.menu = o), (m.hud = base());
      if (o.t === "tale") m.tale = [o.tale, o.shot];
      if (o.t === "play") play(o.setup, o.me, o.people, o.leader);
      if (o.t === "pause") m.hud.paused = o.on;
      if (o.t === "input" && o.pick && m.hud.offer) {
        const c = m.hud.offer.cards[o.pick - 1];
        if (c?.gift && o.pick < 9) m.hud.gifts.push({ id: c.gift, rarity: c.rarity, level: c.level, value: c.value });
        if (c?.relic) m.hud.relics.push(c.relic);
        if (c?.art) m.hud.arts.push(c.art);
        if (c?.omen) (m.hud.omen = c.omen), m.hud.news.push({ t: "omen", omen: c.omen });
        if (c?.gift || c?.relic) m.hud.news.push({ t: "took", hero: m.hud.me, gift: c.gift, relic: c.relic, improved: false });
        m.hud.offer = c?.omen ? { ...structuredClone(first), station: true } : null;
        if (!c?.omen && m.hud.phase === "begin") Object.assign(m.hud, { phase: "fight", entrance: false, rooms: 1 }), m.hud.news.push({ t: "world", world: 0 });
      }
      if (o.t === "input" && o.act & 3) (m.hud.skill = 0), (m.hud.skill_seconds = 4);
    },
    hud() {
      if (m.hud.playing && !m.frozen) m.hud.tick++;
      const out = say(m.hud);
      m.hud.news = [];
      m.hud.sounds = [];
      m.hud.numbers = [];
      return out;
    },
    catalog: () => say(catalog),
    daily: (day) => say({ seed: 724647995789647 + day, picks: [{ kind: "Gale", form: 1, talents: Array(12).fill(0), skill: 2 }, null, null], depth: 2, song: false, omen: "TwoVoices" }),
    save: () => (m.hud.playing && !["won", "lost"].includes(m.hud.phase) ? new TextEncoder().encode(say({ setup: m.setup, hud: m.hud })) : new Uint8Array()),
    load(bytes, me) {
      try {
        const s = JSON.parse(new TextDecoder().decode(bytes));
        m.setup = s.setup;
        m.hud = { ...s.hud, me, news: [], sounds: [], numbers: [] };
        m.loaded = true;
        return true;
      } catch {
        return false;
      }
    },
    remember: (bytes) => (m.remembered = bytes.length),
    receive: (from, bytes) => m.received.push([from, ...bytes]),
    outbox: () => (m.out ? m.out.splice(0) : []),
  };
  window.gameLoaded = true;

  // Something in place of the 3D picture, to judge the page's own colours against.
  addEventListener("DOMContentLoaded", () => {
    const c = document.getElementById("game");
    const draw = () => {
      const [w, h] = [(c.width = innerWidth), (c.height = innerHeight)];
      const p = c.getContext("2d");
      const wide = w > h;
      const at = m.hud.playing ? [w / 2, h * 0.52] : wide ? [w * 0.27, h * 0.62] : [w / 2, h * 0.33];
      const glow = p.createRadialGradient(...at, 10, ...at, Math.max(w, h) * 0.6);
      glow.addColorStop(0, "#a8634a");
      glow.addColorStop(0.3, "#6d3338");
      glow.addColorStop(1, "#26111c");
      p.fillStyle = glow;
      p.fillRect(0, 0, w, h);
      p.fillStyle = "#e0b48f";
      const r = m.hud.playing ? 15 : Math.min(w, h) * 0.13;
      for (const [dy, k] of [[0, 1], [-1.4, 0.75]]) p.beginPath(), p.arc(at[0], at[1] + dy * r, r * k, 0, 7), p.fill();
    };
    draw();
    addEventListener("resize", draw);
    setInterval(draw, 200);
  });
}

module.exports = { script: (still = false) => `(${mock})(${JSON.stringify(catalog)}, ${still});` };
