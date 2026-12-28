// The end of a run: how far it went, what it paid and what is new.
import { $, clock, fill, h, number, plural } from "./util.js";
import { icon } from "./icons.js";
import { cat, foe, hero, omen, place, stop } from "./text.js";
import * as keep from "./keep.js";
import * as sound from "./sound.js";
import { canOpen, dailyShare } from "./menu.js";
import { trial } from "./trials.js";
import { leaveRoom } from "./room.js";
import { app } from "./app.js";

/** "A Mite", "An Angler", and "The Hermit" for bosses. */
const a = (f) => (f.boss ? f.name.replace(/^(The )?/, "The ") : `${/^[AEIOU]/.test(f.name) ? "An" : "A"} ${f.name}`);

const calm = matchMedia("(prefers-reduced-motion: reduce)");

/** `paid` is what endRun gave back, or null when this run was paid before. */
export function drawEnd(hud, paid, { gaveUp, practice }) {
  const won = hud.phase === "won";
  const t = hud.tally;
  const echoes = paid?.echoes ?? t.echoes;
  const count = h("b", null, "0");
  const feats = (paid?.feats ?? []).map((name) => cat.feats.find((f) => f.name === name)).filter(Boolean);
  const found = paid?.found ?? [];
  const heroes = hud.heroes.map((x, i) => [x, i]).filter(([x]) => !x.empty);
  const prepared = trial(paid?.trial);
  const today = paid?.scored ? keep.progress().daily[paid.day] : null;

  const opens = canOpen(hud.heroes[hud.me].kind);
  const skins = (paid?.skins ?? []).map((i) => cat.skins[i]);

  $("end").dataset.how = won ? (t.ending === 2 ? "sang" : "stopped") : "lost";
  fill(
    $("end-body"),
    [
      h("h2", { id: "end-title" }, won ? (t.ending === 2 ? "She sleeps" : "The heart has stopped") : gaveUp ? "You turned back" : "You didn't make it"),
      won
        ? h("p", null, `${hero(hud.heroes[hud.me].kind).name} ${t.ending === 2 ? "sang to the heart" : "stopped the heart"}${hud.depth ? ` at depth ${hud.depth}` : ""}. The Titan was ${cat.stages[hud.stage].toLowerCase()}.`)
        : h("p", null, `${hud.rooms ? place(hud.world, hud.step) : "The entrance"}. The Titan was ${cat.stages[hud.stage].toLowerCase()}.${!gaveUp && foe(t.felled) ? ` ${a(foe(t.felled))} got you.` : ""}`),
      h("div.earned", null, icon("echo"), h("p", { ariaLabel: plural(echoes, "echo", "echoes") }, count, " echoes")),
      opens ? h("div.item.new", null, icon("echo"), h("div", null, h("p", null, opens.text)), h("button", { onclick: () => (app.lobby && leaveRoom(), opens.go()) }, "Go there")) : null,
      h("dl.numbers", null,
        [["Rooms", hud.rooms], ["Time fighting", clock(t.fought)], ["Creatures", number.format(t.kills)], ["Elites", t.elites], ["No-hit rooms", t.flawless], ["Depth", hud.depth]]
          .map(([a, b]) => h("div", null, h("dt", null, a), h("dd", null, String(b))))),
      hud.omen ? h("div.item.omen", null, icon("omen"), h("div", null, h("b", null, `Omen: ${omen(hud.omen).name}`), h("p", null, stop(omen(hud.omen).text)))) : null,
      prepared ? h("div.result", null, h("p", null, `Trial “${prepared.name}”. Points: `, h("b", null, number.format(t.score)))) : null,
      paid?.finished
        ? h("div.item.new", null, icon("check"), h("div", null, h("b", null, "Trial finished"), h("p", null, paid.next ? `You've unlocked “${paid.next}”.` : `You've finished ${keep.trialsDone()} trials.`)), h("span.price", null, icon("echo"), `+${paid.finished}`))
        : null,
      ...skins.map((name) => h("div.item.new", null, icon("skin"), h("div", null, h("b", null, `New look: ${name}`), h("p", null, `For ${hero(paid.hero).name}. You can change it under Details in the menu.`)))),
      today || practice
        ? h("div.result", null,
            h("p", null, practice ? "Practice. Points: " : "Daily run. Points: ", h("b", null, number.format(t.score))),
            today ? h("button", { onclick: (e) => dailyShare(e.currentTarget, paid.day, today) }, icon("share"), h("span", null, "Share")) : null)
        : null,
      paid?.opened ? h("div.item.new", null, icon("down"), h("div", null, h("b", null, `Depth ${paid.opened} unlocked`), h("p", null, stop(cat.depths[paid.opened - 1])))) : null,
      ...feats.map((f) => h("div.item.new", null, icon("feat"), h("div", null, h("b", null, f.name), h("p", null, stop(f.text))), h("span.price", null, icon("echo"), `+${f.pays}`))),
      ...found.map((n) => h("div.item.memory", null, icon("memory"), h("div", null, h("b", null, cat.memories[n].name), h("p", null, cat.memories[n].text)))),
      found.length && keep.songKnown() ? h("p", null, "You know the whole song now! Next time you reach the heart, you can sing it.") : null,
      h("div.table", { tabIndex: 0, role: "region", ariaLabel: "Heroes" }, h("table", null,
        h("thead", null, h("tr", null, ["Hero", "Kills", "Damage", "Taken", "Healed", "Best hit", "Falls"].map((x) => h("th", { scope: "col" }, x)))),
        h("tbody", null, heroes.map(([x, i]) => h("tr", { "--hero": hero(x.kind).color },
          h("th", { scope: "row" }, hero(x.kind).name, i === hud.me && heroes.length > 1 ? h("small", null, " you") : null),
          [x.kills, x.damage, x.taken, x.healing, x.best_hit, x.falls].map((n) => h("td", null, number.format(n)))))))),
    ],
  );
  $("again").textContent = app.lobby ? "Back to the room" : practice || today ? "Practice" : "Again";
  $("end").querySelector(".panel").scrollTop = 0;

  const from = performance.now() + 350;
  const step = (now) => {
    const k = calm.matches ? 1 : Math.min(Math.max((now - from) / 1100, 0), 1);
    const n = Math.round(echoes * (1 - (1 - k) ** 3));
    if (count.textContent !== String(n)) {
      count.textContent = n;
      if (k < 1) sound.play("count", 0.35);
    }
    if (k < 1 && count.isConnected) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
}
