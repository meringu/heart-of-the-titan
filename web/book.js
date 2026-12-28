// The book: everything met and found so far.
import { $, ask, clock, h, number, open, plural } from "./util.js";
import { icon } from "./icons.js";
import { PLACES, cat, family, hero, needs, placeName, rich, spirit, stop } from "./text.js";
import * as keep from "./keep.js";

const { progress } = keep;
const of = (n, all) => h("p.soft.count", null, `${n} of ${all}`);
const line = (sign, name, text, more, tint) =>
  h("li.item", tint ? { "--tint": tint } : null, icon(sign), h("div", null, h("b", null, name), h("p", null, text), more ? h("p.soft", null, more) : null));
const unknown = (text) => h("li.item.unknown", null, icon("lock"), h("div", null, h("b", null, "Unknown"), h("p", null, text)));

const PAGES = {
  Creatures() {
    const met = progress().seen.foes;
    const part = (title, foes) => [
      h("h3", null, title),
      h("ul.list", null, foes.map((f) => (met.includes(f.id) ? line(f.boss ? "boss" : "elite", f.name, stop(f.text)) : unknown(f.boss ? "A boss" : "A creature")))),
    ];
    const world = (w) => cat.foes.filter((f) => f.world === w).sort((a, b) => a.boss - b.boss);
    return [
      of(met.length, cat.foes.length),
      ...cat.worlds.flatMap((name, w) => part(name, world(w))),
      ...part("Everywhere", world(9)),
      h("h3", null, "What makes an elite different"),
      h("ul.list", null, cat.traits.map((t) => line("elite", t.name, stop(t.text)))),
    ];
  },
  Gifts() {
    const seen = progress().seen.gifts;
    const row = (g) => line(g.place === "Always" ? g.spirit : g.place, g.name, [rich(g.text, g.base), "."],
      [g.place === "Bond" ? "" : placeName(g.place), needs(g), seen.includes(g.id) ? "you have had it" : ""].filter(Boolean).join(", "), spirit(g.spirit).color);
    return [
      of(seen.length, cat.gifts.length),
      h("p.soft", null, "The numbers are those of a common gift. Rare and epic gifts have higher ones."),
      ...cat.spirits.map((s) => h("details", { "--tint": s.color },
        h("summary", null, icon(s.id), h("div", null, h("b", null, s.name), h("p.soft", null, stop(s.about))), icon("down", "way")),
        h("ul.list", null, PLACES.slice(0, 6).flatMap(([p]) => cat.gifts.filter((g) => g.spirit === s.id && g.place === p)).map(row)),
        h("h4", null, "Bonds"),
        h("ul.list", null, cat.gifts.filter((g) => g.place === "Bond" && (g.spirit === s.id || g.other === s.id)).map((g) =>
          line("Bond", `${g.name} (${family(g)})`, [rich(g.text, g.base), "."], [needs(g), seen.includes(g.id) ? "you have had it" : ""].filter(Boolean).join(", "), spirit(g.spirit === s.id ? g.other : g.spirit).color))),
      )),
    ];
  },
  Relics() {
    const seen = progress().seen.relics;
    return [of(seen.length, cat.relics.length), h("ul.list", null, cat.relics.map((r) => (seen.includes(r.id) ? line("relic", r.name, stop(r.text)) : unknown("A relic"))))];
  },
  Memories() {
    const n = progress().memories;
    return [
      of(n, cat.memories.length),
      n < cat.memories.length ? h("p.soft", null, "Some events in quiet rooms hold a memory. They come in order.") : null,
      h("ol.memories", null, cat.memories.slice(0, n).map((m) => h("li", null, h("b", null, m.name), h("p", null, m.text)))),
    ].filter(Boolean);
  },
  Feats() {
    const done = progress().feats;
    return [
      of(cat.feats.filter((f) => done.includes(f.name)).length, cat.feats.length),
      h("ul.list", null, cat.feats.map((f) => {
        const ok = done.includes(f.name);
        return h(ok ? "li.item.did" : "li.item", null, icon(ok ? "check" : "feat"), h("div", null, h("b", null, f.name), h("p", null, stop(f.text))),
          h("span.price", null, icon("echo"), String(f.pays), h("span.off", null, ok ? " echoes, done" : " echoes")));
      })),
    ];
  },
  Records() {
    const p = progress();
    const rows = cat.heroes.map((k) => [k, p.records[k.id]]).filter(([, r]) => r);
    return [
      h("p", null, p.depth ? `Deepest depth open: ${p.depth}.` : "Stop the heart once to open depth 1."),
      rows.length
        ? h("ul.list", null, rows.map(([k, r]) => h("li.item", { "--tint": k.color }, icon(k.id), h("div", null,
            h("b", null, k.name),
            h("p", null, `${plural(r.runs, "run")}, ${plural(r.wins, "win")}. Furthest room: ${r.rooms}. Most creatures in a run: ${number.format(r.kills)}. Hardest hit: ${number.format(r.hit)}.`),
            r.wins ? h("p.soft", null, `Deepest win: depth ${r.depth}. Shortest win: ${clock(r.fastest)} of fighting.`) : null))))
        : h("p.soft", null, "Your runs are listed here after the first one ends."),
      h("h3", null, "Start over"),
      h("p.soft", null, "Everything here is kept in this browser only."),
      h("button.danger", { onclick: async () => {
        const text = "Echoes, heroes, forms, talents, feats, memories, records and the saved run are deleted for good.";
        if (!(await ask("Delete everything?", text, "Delete everything", "Keep it"))) return;
        keep.forgetEverything();
        location.reload();
      } }, "Delete everything"),
    ];
  },
};

function turn(name, focus) {
  for (const t of $("tabs").children) {
    const on = t.textContent === name;
    t.ariaSelected = String(on);
    t.tabIndex = on ? 0 : -1;
    if (on) {
      t.scrollIntoView({ block: "nearest", inline: "center" });
      if (focus) t.focus();
    }
  }
  $("page").ariaLabel = name;
  $("page").replaceChildren(...PAGES[name]());
  $("page").scrollTop = 0;
}

export function setupBook() {
  const names = Object.keys(PAGES);
  $("tabs").replaceChildren(...names.map((name) => h("button", { role: "tab", ariaSelected: "false", onclick: () => turn(name) }, name)));
  $("tabs").addEventListener("keydown", (e) => {
    const at = [...$("tabs").children].indexOf(document.activeElement);
    const to = { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: names.length - 1 }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    turn(names[(to + names.length) % names.length], true);
  });
  $("book").addEventListener("click", () => {
    open("book-dialog");
    turn(names[0]);
  });
}
