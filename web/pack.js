// The pause sheet, which is also where a hero's gifts and relics are read.
import { $, ask, fill, h, open, plural } from "./util.js";
import { icon } from "./icons.js";
import { PLACES, art, RARITY, cat, family, gift, hero, omen, placeName, relic, rich, spirit, stageText, stop } from "./text.js";
import { app, order } from "./app.js";

/** Alone, the run stands still while this is open. */
const alone = (hud) => !hud.heroes.some((x, i) => i !== hud.me && x.person);

function giftLine(g) {
  const x = gift(g.id);
  return h("details", { "--tint": spirit(x.spirit).color },
    h("summary", null, icon(x.spirit), h("b", null, x.name), h("span.soft", null, placeName(x.place)), icon("down", "way")),
    h("p", null, rich(x.text, g.value), "."),
    h("p.soft", null, [family(x), ["Bond", "Legend"].includes(x.place) ? "" : RARITY[g.rarity].toLowerCase(), g.level ? `improved ${plural(g.level, "time")}` : ""].filter(Boolean).join(", ")),
  );
}

export function openPack(hud, paused) {
  const me = hud.heroes[hud.me];
  const k = hero(me.kind);
  const sorted = PLACES.flatMap(([id]) => hud.gifts.filter((g) => gift(g.id).place === id));
  const names = hud.phase === "won" || hud.phase === "lost" ? [] : cat.stages;
  $("pack-title").textContent = paused ? (alone(hud) ? "Paused" : "The run goes on") : "Your gifts";
  fill(
    $("pack-body"),
    [
      h("p.soft", null, `${k.name}, ${k.forms[me.form].name}. ${cat.worlds[hud.world]}, ${hud.step >= cat.rooms ? "the boss" : `room ${hud.step + 1} of ${cat.rooms}`}${hud.depth ? `. Depth ${hud.depth}` : ""}`),
      hud.omen ? h("div.item.omen", null, icon("omen"), h("div", null, h("b", null, `Omen: ${omen(hud.omen).name}`), h("p", null, stop(omen(hud.omen).text)))) : null,
      h("h3", null, "Gifts"),
      sorted.length ? h("div.list", null, sorted.map(giftLine)) : h("p.soft", null, "None yet. Spirits give them after fights."),
      hud.arts?.length ? h("h3", null, "Arts") : null,
      hud.arts?.length ? h("div.list", null, hud.arts.map((a) => h("div.item", { "--tint": k.color }, icon("art"), h("div", null, h("b", null, art(a).name), h("p", null, rich(art(a).text, art(a).value), "."))))) : null,
      h("h3", null, "Relics"),
      hud.relics.length
        ? h("div.list", null, hud.relics.map((r) => h("div.item", null, icon("relic"), h("div", null, h("b", null, relic(r).name), h("p", null, stop(relic(r).text))))))
        : h("p.soft", null, "None yet. Elites, bosses and the merchant have them."),
      h("h3", null, "How awake the Titan is"),
      h("ol.stages", null, names.map((s, i) => h(i === hud.stage ? "li.here" : i < hud.stage ? "li.past" : "li", i === hud.stage ? { "aria-current": "true" } : null, h("b", null, s), " ", stop(stageText(i))))),
      h("p.soft", null, "Each stage keeps what the ones before it do."),
      hud.depth ? h("h3", null, `Rules of depth ${hud.depth}`) : null,
      hud.depth ? h("ul.rules", null, cat.depths.slice(0, hud.depth).map((d) => h("li", null, d))) : null,
    ],
  );
  $("pack-dialog").classList.toggle("paused", paused);
  $("give-up").hidden = !paused;
  order({ t: "pause", on: true });
  open("pack-dialog");
}

export function setupPack() {
  $("pack-dialog").addEventListener("close", () => {
    if (app.view === "hud") order({ t: "pause", on: false });
    document.activeElement?.blur();
  });
  $("give-up").addEventListener("click", async () => {
    const hud = window.titan;
    const echoes = plural(hud.tally.echoes, "echo", "echoes");
    const text = alone(hud) ? `The run ends here and pays ${echoes}.` : `The run ends for you and pays ${echoes}. A bot plays on with your hero.`;
    if (!(await ask("Give up?", text, "Give up", "Keep going"))) return;
    $("pack-dialog").close();
    if (app.view === "hud") app.finish(true);
  });
}
