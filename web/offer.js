// What the hero is offered: cards at the bottom of the screen for rewards, a sheet for places in the room.
import { $, fill, h, plural } from "./util.js";
import { icon } from "./icons.js";
import { RARITY, art, cat, family, gift, hero, omen, omenParts, placeName, relic, rich, spirit, stop, turnDown } from "./text.js";
import { app } from "./app.js";
import * as keep from "./keep.js";
import * as sound from "./sound.js";

export const LEAVE = 14, REROLL = 15;
/** Cards don't listen right after they come up, so a thumb that is still fighting can't choose. */
const GUARD = 650, GUARD_NEXT = 350;
const TITLES = {
  omen: ["Choose an omen", "One rule for this whole run. It gives something and takes something"],
  art: ["Learn an art", "It is yours until the run ends"],
  first: ["Choose your first gift", ""],
  relics: ["Choose a relic", "It stays until the run ends"],
  boss: ["Choose a relic", "The boss leaves one behind"],
  improve: ["Improve a gift", ""],
  rest: ["Fire", "Choose one"],
  shop: ["Merchant", "Buy what you like"],
  nerve: ["Nerve", ""],
  song: ["The heart lies open", "What do you do?"],
};

let shown = "";
let opened = 0;
let armed = null;
let sent = "";
let chosen = [];
/** This offer says what a gift is, because it is the first one. */
let teaches = false;
let push = () => {};
let now = null;
/** The cards in the order they are shown, by their place in the offer. */
let order = [];

export const offerOpen = () => !$("offer").hidden;
/** A place in the room is open, which on a wide screen stands beside the room. */
export const placeOpen = () => offerOpen() && !!now?.station;
export function forgetOffer() {
  shown = sent = "";
  teaches = false;
  now = armed = null;
  $("offer").hidden = true;
}

/** Whether a piece of news is about the card this player just took. */
export function wasMine(n) {
  const id = n.gift ?? n.relic ?? n.art ?? n.omen;
  const at = chosen.indexOf(id);
  if (at < 0) return false;
  chosen.splice(at, 1);
  return true;
}

const listens = () => performance.now() - opened > (shown.guard ?? 0);

function take(pick) {
  if (!now || sent === shown.key || !listens()) return;
  const card = now.cards[pick - 1];
  if (pick === LEAVE ? !now.leave : pick === REROLL ? !now.reroll : !card?.can) return;
  sent = shown.key;
  if (card) chosen = [...chosen, card.gift ?? card.relic ?? card.art ?? card.omen].filter(Boolean).slice(-3);
  // The number says which offer was on the screen, so a late tap never takes a card of the next one.
  push({ pick, offer: now.n ?? 0 });
  sound.play(pick === LEAVE ? "marrow" : "button");
  $("offer").classList.add("taken");
  // If the game didn't take it, the cards listen again.
  setTimeout(() => ((sent = ""), $("offer").classList.remove("taken")), 1500);
}

/** For the number keys, 0 and R. */
export function offerKey(code) {
  if (!now) return false;
  const n = /^(?:Digit|Numpad)([0-9])$/.exec(code)?.[1];
  if (n) take(n === "0" ? LEAVE : (order[n - 1] ?? -1) + 1);
  else if (code === "KeyR") take(REROLL);
  else return false;
  return true;
}

/** A button that only takes a touch that began on it, after the cards could be seen. */
function chooser(pick, className, label, ...kids) {
  return h("button." + className, {
    ariaLabel: label,
    onpointerdown: (e) => (armed = listens() ? { pick, x: e.clientX, y: e.clientY } : null),
    onclick: (e) => {
      const byKey = e.detail === 0;
      const ok = byKey || (armed?.pick === pick && Math.hypot(e.clientX - armed.x, e.clientY - armed.y) < 24);
      armed = null;
      if (ok) take(pick);
    },
  }, ...kids);
}

function describe(c, hud) {
  switch (c.t) {
    case "gift": {
      const g = gift(c.gift);
      const old = c.replaces && hud.gifts.find((x) => x.id === c.replaces);
      return {
        sign: g.spirit, tint: spirit(g.spirit).color, rarity: c.rarity, name: g.name, text: rich(g.text, c.value),
        tags: [family(g), placeName(g.place), c.level ? `improved ${plural(c.level, "time")}` : ""],
        note: c.replaces ? ["Instead of ", h("i", null, gift(c.replaces).name), old ? ": " : "", old ? rich(gift(c.replaces).text, old.value) : ""] : null,
      };
    }
    case "improve": {
      const g = gift(c.gift);
      return { sign: g.spirit, tint: spirit(g.spirit).color, rarity: c.rarity, name: g.name, text: rich(g.text, c.value, c.now), tags: ["Improve", family(g), placeName(g.place)] };
    }
    case "relic":
      return { sign: "relic", name: relic(c.relic).name, text: relic(c.relic).text, label: now.kind === "shop" ? "Relic" : "" };
    case "art":
      return { sign: "art", tint: hero(hud.heroes[hud.me].kind).color, name: art(c.art).name, text: rich(art(c.art).text, art(c.art).value), tags: ["Art", hero(hud.heroes[hud.me].kind).name] };
    case "omen":
      return { sign: "omen", tint: "#cdbcff", name: omen(c.omen).name, parts: omenParts(omen(c.omen)) };
    case "heal":
      return { sign: "heart", name: "Heal", text: rich("Heal {}% of your health", c.amount) };
    case "life":
      return { sign: "heart", name: "More health", text: rich("{} more health for this run", c.amount) };
    case "marrow":
      return { sign: "marrow", name: "Marrow", text: rich("{} marrow", c.amount) };
    case "calm":
      return { sign: "calm", name: "Calm the Titan", text: rich("Empties the Titan's heart by {}%", c.amount / 10) };
    case "nerve":
      return { sign: "nerve", name: "Strike it", text: rich(`{} marrow for every hero. Fills the Titan's heart by ${cat.nerve}%`, c.amount) };
    case "choice": {
      const x = cat.events[now.event].choices[c.choice];
      return { sign: "event", name: x.name, text: app.song ? x.known : x.text, plain: true };
    }
    case "stop":
      return { sign: "heart", name: "Stop the heart", text: "The village sent you to do this" };
    case "sing":
      return { sign: "Hush", tint: spirit("Hush").color, name: "Sing", text: "You know the whole song" };
  }
  return { sign: "event", name: "", text: "" };
}

function card(c, i, at, hud) {
  const d = describe(c, hud);
  const rare = d.rarity === undefined ? "" : `.rare${d.rarity}`;
  return h("li", null,
    Object.assign(chooser(i + 1, `card${rare}${d.plain ? ".plain" : ""}`, null,
      h("span.sign", null, icon(d.sign)),
      h("span.words", null,
        h("span.name", null, h("b", null, d.name),
          d.label ? h("span.rarity", null, d.label) : null,
          d.rarity === undefined ? null : h("span.rarity", null, h("span.gems", { ariaHidden: "true" }, [0, 1, 2].map((n) => h(n <= d.rarity ? "i.on" : "i"))), RARITY[d.rarity])),
        d.parts
          ? h("span.parts", null, d.parts.map(([sign, text]) => h(sign === "+" ? "span.gives" : "span.takes", null, icon(sign === "+" ? "gives" : "takes"), h("span.off", null, sign === "+" ? "Gives: " : "Takes: "), h("span", null, text))))
          : h("span.text", null, d.text),
        d.note ? h("span.note", null, d.note) : null,
        d.tags && now.kind !== "shop" ? h("span.tags", null, d.tags.filter(Boolean).join(" · ")) : null,
      ),
      c.price ? h("span.price", null, icon("marrow"), String(c.price)) : null,
      h("kbd", { ariaHidden: "true" }, String(at + 1)),
    ), { disabled: !c.can, style: d.tint ? `--tint: ${d.tint}` : "" }));
}

export function drawOffer(hud, thumb) {
  push = thumb.push;
  const o = hud.offer;
  // Whoever has chosen waits for the rest, and the game does so for 45 seconds. Bots don't count.
  const waits = !!o && hud.phase === "begin" && hud.heroes.some((x, i) => i !== hud.me && x.person && !x.empty && !x.choosing);
  const key = o ? JSON.stringify([o, waits]) : "";
  if (key === shown.key || (!key && !shown)) return;
  const box = $("offer");
  if (!o) {
    if (teaches) keep.learn("gift");
    teaches = false;
    now = null;
    shown = "";
    box.hidden = true;
    return;
  }
  const same = shown && shown.kind === o.kind && (o.station || shown.n === JSON.stringify(o));
  const first = !shown;
  now = o;
  // What helps in need comes first at the merchant.
  const need = (i) => (o.kind === "shop" && ["heal", "calm"].includes(o.cards[i].t) ? 0 : 1);
  order = o.cards.map((_, i) => i).sort((a, b) => need(a) - need(b));
  sent = "";
  armed = null;
  if (!same) opened = performance.now();
  shown = { key, n: JSON.stringify(o), kind: o.kind, guard: same ? shown.guard : o.station ? GUARD_NEXT : first ? GUARD : GUARD_NEXT };

  const event = o.kind === "event" ? cat.events[o.event] : null;
  const from = o.kind === "spirit" ? spirit(o.spirit) : null;
  const [title, small] = event ? [event.name, event.text] : from ? [`${from.name}'s gifts`, from.about] : TITLES[o.kind];
  teaches ||= !keep.knows("gift") && o.cards.some((c) => c.t === "gift") && o.kind !== "shop";
  const about = teaches ? "A gift changes how your hero fights. It is yours until the run ends" : o.kind === "first" ? "It is yours until the run ends" : small;
  const scroll = same ? box.querySelector("ul").scrollTop : 0;
  box.className = `${o.station ? "station" : "reward"} ${o.kind}${same ? " same" : ""} many${Math.min(o.cards.length, 6)}`;
  box.style.setProperty("--tint", from?.color ?? "");
  box.style.setProperty("--guard", `${shown.guard}ms`);
  fill(
    box,
    h("header", null,
      from || event ? icon(from ? from.id : "event") : null,
      h("div", null, h("h2", { id: "offer-title" }, title), about ? h("p", null, stop(about)) : null,
        waits ? h("p.waits", { role: "status" }, "Someone is waiting for you. After 45 seconds the first card is taken for you.") : null),
      h("span.purse", { ariaLabel: `${hud.marrow} marrow`, role: "img" }, icon("marrow"), String(hud.marrow))),
    h("ul", null, o.cards.length ? order.map((i, at) => card(o.cards[i], i, at, hud)) : h("li.soft", null, "Everything is sold.")),
    o.leave || o.reroll || o.station
      ? h("footer", null,
          o.leave ? chooser(LEAVE, "quiet", null, `Turn down, +${turnDown(hud.relics)}`, icon("marrow"), h("span.off", null, "marrow")) : null,
          o.reroll ? chooser(REROLL, "quiet", null, icon("other"), `Others (${hud.rerolls} left)`) : null,
          o.station ? h("p.soft", null, "Walk away to leave it") : null)
      : null,
  );
  box.hidden = false;
  box.querySelector("ul").scrollTop = scroll;
}
