// The book: everything met and found so far.
import { $, ask, clock, h, number, open, plural, tabs } from "./util.js";
import { app } from "./app.js";
import { icon } from "./icons.js";
import { HOW, PLACES, art, artForms, artsOf, cat, family, gift, hero, needs, omen, omenParts, place, placeName, plain, relic, rich, spirit, stop } from "./text.js";
import { trial } from "./trials.js";
import { watch } from "./tale.js";
import * as keep from "./keep.js";

const { progress } = keep;
const of = (n, all) => h("p.soft.count", null, `${n} of ${all}`);
const line = (sign, name, text, more, tint) =>
  h("li.item", tint ? { "--tint": tint } : null, icon(sign), h("div", null, h("b", null, name), h("p", null, text), more ? h("p.soft", null, more) : null));
/** What is still to be met or found. */
const unknown = (n) => (n ? h("li.item.unknown", null, icon("lock"), h("div", null, h("b", null, `${n} more`))) : null);

/** Pages for someone who has played a run. */
const LATER = ["Arts", "Omens", "Rooms"];

/** One of the last runs. A tap shows what the hero had. */
function pastRun(r) {
  const k = hero(r.hero);
  if (!k) return null;
  const won = r.how === "stopped" || r.how === "sang";
  const o = omen(r.omen);
  const name = trial(r.trial)?.name;
  const had = (sign, name, text, tint) => h("li.item", { "--tint": tint }, icon(sign), h("div", null, h("b", null, name), h("p", null, stop(text))));
  return h("details", { "--tint": k.color },
    h("summary", null, icon(k.id),
      h("div", null, h("b", null, k.name, k.forms[r.form] ? `, ${k.forms[r.form].name}` : ""),
        h("p", null, won ? HOW[r.how] : `${HOW[r.how] ?? HOW.left}: ${place(r.world ?? 0, r.step ?? 0, r.rooms)}`),
        h("p.soft", null, [r.mode === "daily" ? "Daily run" : name ? `Trial “${name}”` : "", r.depth ? `Depth ${r.depth}` : "", o?.name, `${clock(r.fought ?? 0)} of fighting`].filter(Boolean).join(". "))),
      icon("down", "way")),
    h("ul.list", null,
      (r.gifts ?? []).filter((g) => gift(g.id)).map((g) => had(gift(g.id).spirit, gift(g.id).name, plain(gift(g.id).text, g.value), spirit(gift(g.id).spirit).color)),
      (r.arts ?? []).filter(art).map((a) => had("art", art(a).name, plain(art(a).text, art(a).value), k.color)),
      (r.relics ?? []).filter(relic).map((x) => had("relic", relic(x).name, relic(x).text)),
      r.gifts?.length || r.relics?.length || r.arts?.length ? null : h("li.soft", null, "You didn't get any gifts in this run.")),
  );
}

const PAGES = {
  Creatures() {
    const met = progress().seen.foes;
    const part = (title, foes) => [
      h("h3", null, title),
      h("ul.list", null, foes.filter((f) => met.includes(f.id)).map((f) => line(f.boss ? "boss" : "elite", f.name, stop(f.text))), unknown(foes.filter((f) => !met.includes(f.id)).length)),
    ];
    const world = (w) => cat.foes.filter((f) => f.world === w).sort((a, b) => a.boss - b.boss);
    return [
      of(met.length, cat.foes.length),
      ...cat.worlds.flatMap((name, w) => part(name, world(w))),
      ...part("Everywhere", world(9)),
      h("h3", null, "What makes elites special"),
      h("ul.list", null, cat.traits.map((t) => line("elite", t.name, stop(t.text)))),
    ];
  },
  Gifts() {
    const seen = progress().seen.gifts;
    const row = (g) => line(g.place === "Always" ? g.spirit : g.place, g.name, [rich(g.text, g.base), "."],
      [g.place === "Bond" ? "" : placeName(g.place), needs(g), seen.includes(g.id) ? "you have had it" : ""].filter(Boolean).join(", "), spirit(g.spirit).color);
    return [
      of(seen.length, cat.gifts.length),
      h("p.soft", null, "These numbers are for common gifts. Rare and epic ones are stronger."),
      ...cat.spirits.map((s) => h("details", { "--tint": s.color },
        h("summary", null, icon(s.id), h("div", null, h("b", null, s.name), h("p.soft", null, stop(s.about))), icon("down", "way")),
        h("ul.list", null, PLACES.slice(0, 6).flatMap(([p]) => cat.gifts.filter((g) => g.spirit === s.id && g.place === p)).map(row)),
        h("h4", null, "Bonds"),
        h("ul.list", null, cat.gifts.filter((g) => g.place === "Bond" && (g.spirit === s.id || g.other === s.id)).map((g) =>
          line("Bond", `${g.name} (${family(g)})`, [rich(g.text, g.base), "."], [needs(g), seen.includes(g.id) ? "you have had it" : ""].filter(Boolean).join(", "), spirit(g.spirit === s.id ? g.other : g.spirit).color))),
      )),
    ];
  },
  Arts() {
    return [
      h("p.soft", null, "Arts change how your hero fights for the rest of the run. You can have up to four."),
      ...cat.heroes.map((k) => h("details", { "--tint": k.color },
        h("summary", null, icon(k.id), h("b", null, k.name), icon("down", "way")),
        h("ul.list", null, artsOf(k.id).map((a) => line("art", a.name, [rich(a.text, a.value), "."], artForms(a), k.color))))),
    ];
  },
  Omens() {
    return [
      h("p.soft", null, "You pick one of two omens at the start of a run. It changes the rules for that whole run."),
      h("ul.list", null, cat.omens.map((o) => h("li.item", { "--tint": "#cdbcff" }, icon("omen"), h("div", null, h("b", null, o.name),
        omenParts(o).map(([sign, text]) => h(sign === "+" ? "p.gives" : "p.takes", null, icon(sign === "+" ? "gives" : "takes"), h("span.off", null, sign === "+" ? "Gives: " : "Takes: "), h("span", null, text))))))),
    ];
  },
  Rooms() {
    return [
      h("h3", null, "Goals"),
      h("p.soft", null, "Some fights have a goal. The sign on the door tells you which one."),
      h("ul.list", null, cat.goals.map((g) => line(g.id, g.name, stop(g.text), null, "var(--amber)"))),
      h("h3", null, "Hazards"),
      h("p.soft", null, "Some rooms have dangerous ground. It hurts you and the creatures."),
      h("ul.list", null, cat.hazards.map((x, i) => line("hazard", x.name, stop(x.text), cat.worlds[i], "var(--lit)"))),
    ];
  },
  Relics() {
    const seen = progress().seen.relics;
    return [of(seen.length, cat.relics.length), h("ul.list", null, cat.relics.filter((r) => seen.includes(r.id)).map((r) => line("relic", r.name, stop(r.text))), unknown(cat.relics.filter((r) => !seen.includes(r.id)).length))];
  },
  Memories() {
    const n = progress().memories;
    return [
      of(n, cat.memories.length),
      n < cat.memories.length ? h("p.soft", null, "In every run you find a memory with your first relic, and one after each of the first three bosses. Some events have one too.") : null,
      h("div.watch", null,
        h("button", { onclick: () => watch("opening") }, "Watch the opening"),
        keep.reached("stopped") ? h("button", { onclick: () => watch("stopped") }, "Watch the ending where the heart stops") : null,
        keep.reached("sang") ? h("button", { onclick: () => watch("sang") }, "Watch the ending where she sleeps") : null),
      n > 1 ? h("button", { onclick: () => watch("memory", 0, n) }, "Watch all your memories") : null,
      h("ol.memories", null, cat.memories.slice(0, n).map((m, i) => h("li", null, h("b", null, m.name), h("p", null, m.text), h("button", { onclick: () => watch("memory", i, 1), ariaLabel: `Watch ${m.name}` }, "Watch")))),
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
      h("p", null, p.depth ? `You've unlocked depth ${p.depth}.` : "Win a run to unlock depth 1."),
      rows.length
        ? h("ul.list", null, rows.map(([k, r]) => h("li.item", { "--tint": k.color }, icon(k.id), h("div", null,
            h("b", null, k.name),
            h("p", null, `${plural(r.runs, "run")}, ${plural(r.wins, "win")}. Furthest room: ${r.rooms}. Most creatures in a run: ${number.format(r.kills)}. Hardest hit: ${number.format(r.hit)}.`),
            r.wins ? h("p.soft", null, `Deepest win: depth ${r.depth}. Shortest win: ${clock(r.fastest)} of fighting.`) : null))))
        : h("p.soft", null, "Finish a run to see your records here."),
      p.history.length ? h("h3", null, "Recent runs") : null,
      ...p.history.map(pastRun),
      h("h3", null, "Start over"),
      h("p.soft", null, "Your progress is only saved in this browser."),
      h("button.danger", { onclick: async () => {
        const text = "This deletes your echoes, heroes, forms, talents, feats, memories, trials, records and saved run. You can't undo it.";
        if (!(await ask("Delete everything?", text, "Delete everything", "Keep it"))) return;
        keep.forgetEverything();
        location.reload();
      } }, "Delete everything"),
    ];
  },
};

export function setupBook() {
  const show = tabs($("tabs"), $("page"), (name) => PAGES[name]());
  app.book = (name) => {
    open("book-dialog");
    show(Object.keys(PAGES).filter((name) => keep.played() || !LATER.includes(name)), name);
  };
  $("book").addEventListener("click", () => app.book());
}
