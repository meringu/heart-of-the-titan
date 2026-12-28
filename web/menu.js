// The menu: heroes with their forms and looks, how the run is set up, talents, the daily run and the trials.
import { $, ask, clock, fill, h, number, open, plural, share, tabs } from "./util.js";
import { icon } from "./icons.js";
import { artForms, artsOf, cat, hero, numbers, omen, place, rich, stop } from "./text.js";
import * as keep from "./keep.js";
import { TRIALS, openTrials, pays, trial } from "./trials.js";
import { opening } from "./tale.js";
import * as sound from "./sound.js";
import { app, order } from "./app.js";

const { progress, change } = keep;
export const newSeed = () => crypto.getRandomValues(new Uint32Array(1))[0];
const day = () => Math.floor(Date.now() / 86_400_000);

/** What was chosen last, as far as it is still possible. */
export function choice() {
  const c = progress().choice;
  const kind = hero(c.hero) ? c.hero : "Ember";
  const form = Math.min(Math.max(c.forms?.[kind] | 0, 0), 2);
  const bots = [0, 1].map((i) => (hero(c.bots?.[i]) && keep.heroOpen(c.bots[i]) ? c.bots[i] : null));
  return { kind, form, bots, skin: skinOf(kind), depth: Math.min(c.depth | 0, progress().depth) };
}
/** The look a hero was last given. */
function skinOf(kind) {
  const s = progress().choice.skins?.[kind];
  return [1, 2].includes(s) && keep.skinOpen(kind, s) ? s : 0;
}
/** Shows the chosen hero behind the menu. */
export const showHero = () => order({ t: "menu", hero: choice().kind, form: choice().form, skin: choice().skin });
const choose = (how) => change((p) => how(p.choice));

export const canPlay = () => keep.heroOpen(choice().kind) && keep.formOpen(choice().kind, choice().form);

export const myPick = () => ({ kind: choice().kind, form: choice().form, talents: progress().talents, skill: 2, skin: choice().skin });
export const botPick = (kind) => ({ kind, form: 0, talents: Array(12).fill(0), skill: 2 });

// ---- heroes and forms ----

function drawHeroes(boxId) {
  const { kind } = choice();
  const group = boxId + "-pick";
  $(boxId).replaceChildren(
    $(boxId).firstElementChild,
    ...cat.heroes.map((k) => {
      const shut = !keep.heroOpen(k.id);
      return h(
        "label",
        { className: shut ? "shut" : "", "--hero": k.color },
        h("input", { type: "radio", name: group, value: k.id, checked: k.id === kind, ariaLabel: k.name + (shut ? `, ${plural(k.price, "echo", "echoes")}` : "") }),
        icon(k.id),
        shut ? h("small", null, icon("echo"), String(k.price)) : h("small", null, k.name),
      );
    }),
  );
}

function drawForms(boxId) {
  const { kind, form } = choice();
  $(boxId).replaceChildren(
    $(boxId).firstElementChild,
    ...hero(kind).forms.map((f, i) => {
      const shut = !keep.formOpen(kind, i);
      return h(
        "label",
        { className: shut ? "shut" : "", "--hero": hero(kind).color },
        h("input", { type: "radio", name: boxId + "-pick", value: i, checked: i === form }),
        h("b", null, f.name),
        !shut && progress().records[kind]?.forms?.[i] !== undefined ? h("small", null, `Won at depth ${progress().records[kind].forms[i]}`) : null,
        shut ? h("small", null, icon("echo"), String(f.price)) : null,
      );
    }),
  );
}

function details(kind, form) {
  const k = hero(kind);
  const line = (sign, name, text) => h("div.line", null, icon(sign), h("div", null, h("b", null, name), h("p", null, stop(text))));
  return [
    h("p.form-text", null, h("b", null, k.forms[form].name + ":"), " ", stop(k.forms[form].text)),
    line("Attack", "Attack", k.attack),
    line("Skill", k.skill[0], k.skill[1]),
    line("Ultimate", k.ultimate[0], k.ultimate[1]),
    h("dl.numbers", null, numbers(kind, form).map(([a, b]) => h("div", null, h("dt", null, a), h("dd", null, b)))),
  ];
}

/** What the dialog of a hero has beyond the menu: its arts and its looks. */
function more(kind) {
  if (!keep.played()) return [];
  const k = hero(kind);
  const now = choice().skin;
  const asks = ["", `Win with ${k.name}`, `Win with ${k.name} at depth ${keep.GILDED} or deeper`];
  return [
    h("h3", null, "Looks"),
    h("fieldset.forms.skins", { onchange: (e) => pickSkin(+e.target.value) },
      h("legend.off", null, "Look"),
      cat.skins.map((name, i) => {
        const open = keep.skinOpen(kind, i);
        return h("label", { className: open ? "" : "shut" },
          h("input", { type: "radio", name: "skin-pick", value: i, checked: i === now, disabled: !open, ariaLabel: open ? name : `${name}. ${asks[i]}` }),
          h("b", null, name), open ? null : h("small", null, asks[i]));
      })),
    h("h3", null, "Arts"),
    h("p.soft", null, `${k.name} can learn up to four of these in a run. Look for doors with an art on them.`),
    h("ul.list", null, artsOf(kind).map((a) =>
      h("li.item", { "--tint": k.color }, icon("art"), h("div", null, h("b", null, a.name), h("p", null, rich(a.text, a.value), "."), artForms(a) ? h("p.soft", null, artForms(a)) : null)))),
  ];
}
function pickSkin(skin) {
  const { kind } = choice();
  choose((c) => (c.skins = { ...c.skins, [kind]: skin }));
  sound.play("button");
  picked();
}

/** Draws everything that depends on the hero, in the menu and in a room. */
export function drawChoice() {
  const { kind, form, depth, bots } = choice();
  const k = hero(kind);
  const f = k.forms[form];
  document.documentElement.style.setProperty("--hero", k.color);
  for (const id of ["heroes", "room-heroes"]) {
    // Drawing a picker again would take the keyboard's focus from it.
    const inputs = [...$(id).querySelectorAll("input")];
    const shut = cat.heroes.map((x) => keep.heroOpen(x.id)).join();
    if ($(id).dataset.open !== shut) drawHeroes(id);
    else for (const i of inputs) i.checked = i.value === kind;
    $(id).dataset.open = shut;
  }
  for (const id of ["forms", "room-forms"]) {
    const key = kind + [0, 1, 2].map((n) => [keep.formOpen(kind, n), progress().records[kind]?.forms?.[n]]).join();
    if ($(id).dataset.key !== key) drawForms(id);
    $(id).dataset.key = key;
    for (const i of $(id).querySelectorAll("input")) i.checked = +i.value === form;
  }
  $("hero-name").textContent = k.name;
  $("hero-role").textContent = k.role;
  const best = progress().records[kind];
  $("hero-best").textContent = best?.wins ? `Deepest win: depth ${best.depth}` : "";
  $("hero-title").textContent = `${k.name}, ${f.name}`;
  $("inline-details").replaceChildren(...details(kind, form));
  $("hero-dialog").querySelector(".details").replaceChildren(...details(kind, form));
  // Drawing the looks again would take the keyboard's focus from them.
  const looks = [kind, keep.played(), progress().echoes, ...[1, 2].map((i) => keep.skinOpen(kind, i))].join();
  if ($("hero-more").dataset.key !== looks) fill($("hero-more"), more(kind));
  $("hero-more").dataset.key = looks;
  document.documentElement.classList.toggle("played", keep.played());
  $("daily").lastElementChild.textContent = keep.played() ? "Runs" : "Daily";
  for (const e of document.querySelectorAll(".echoes")) e.replaceChildren(icon("echo"), number.format(progress().echoes));

  const heroShut = !keep.heroOpen(kind);
  const formShut = !keep.formOpen(kind, form);
  const price = heroShut ? k.price : formShut ? f.price : 0;
  const [name, small] = $("play").children;
  const saved = keep.savedRun() && progress().run;
  $("resume").hidden = !saved;
  if (saved) $("resume").lastElementChild.textContent = `${hero(saved.hero).name}, ${place(saved.world, saved.step, saved.rooms)}`;
  $("play").classList.toggle("plain", !!saved);
  $("play").disabled = price > progress().echoes;
  if (price) {
    name.textContent = heroShut ? `Unlock ${k.name}` : `Unlock ${f.name}`;
    small.textContent = price > progress().echoes ? `${price} echoes, you have ${progress().echoes}` : `${price} echoes`;
  } else {
    name.textContent = saved ? "New run" : "Go in";
    small.textContent = "";
  }
  const along = bots.filter(Boolean).length;
  for (const id of ["setup", "room-setup"]) {
    fill(
      $(id),
      h("span", null, `Bots ${along}`),
      progress().depth ? h("span", null, `Depth ${depth}`) : null,
    );
    $(id).title = `Set up the run: ${plural(along, "bot")}${progress().depth ? `, depth ${depth}` : ""}`;
    $(id).ariaLabel = $(id).title;
  }
}

function pickHero(kind) {
  choose((c) => (c.hero = kind));
  sound.play("button");
  picked();
}
function pickForm(form) {
  const { kind } = choice();
  choose((c) => (c.forms = { ...c.forms, [kind]: form }));
  sound.play("button");
  picked();
}
function picked() {
  drawChoice();
  if (app.view === "menu" || app.view === "room") showHero();
  if (canPlay()) app.lobby?.choose(myPick());
}
export const refresh = picked;

/** Buys what is chosen but not open yet. */
export function buyChoice() {
  const { kind, form } = choice();
  const ok = !keep.heroOpen(kind) ? keep.buyHero(kind) : keep.buyForm(kind, form);
  if (ok) sound.play("buy");
  picked();
}

// ---- setting up a run ----

function drawSetup() {
  const { bots, depth } = choice();
  const most = progress().depth;
  $("bots-text").textContent = app.lobby
    ? "Bots fill any empty seats when the run starts."
    : "Bots fight next to you and help you up when you go down. Each one also brings more creatures.";
  [1, 2].forEach((n) => {
    const s = $("bot-" + n);
    s.replaceChildren(
      h("option", { value: "" }, "Empty"),
      ...cat.heroes.filter((k) => keep.heroOpen(k.id)).map((k) => h("option", { value: k.id }, k.name)),
    );
    s.value = bots[n - 1] ?? "";
  });
  const guest = app.lobby && !app.lobby.hosting;
  $("bots").hidden = !!guest;
  $("depth").hidden = !!guest || !most;
  $("depth-range").max = most;
  $("depth-range").value = depth;
  drawDepth(depth);
}
function drawDepth(depth) {
  $("depth-now").textContent = depth;
  $("depth-range").ariaValueText = `Depth ${depth}`;
  $("depth-range").style.setProperty("--at", depth / Math.max(progress().depth, 1));
  $("depth-text").textContent = depth
    ? `${depth === 1 ? "This rule is" : `These ${depth} rules are`} added. The run pays ${depth * 10}% more echoes.`
    : `No extra rules. You've unlocked depth ${progress().depth}.`;
  $("depth-rules").replaceChildren(...cat.depths.slice(0, depth).map((t) => h("li", null, t)).reverse());
}

// ---- talents ----

function drawTalents() {
  drawChoice();
  $("talent-list").replaceChildren(
    ...cat.talents.map((t, n) => {
      const rank = Math.min(progress().talents[n], t.ranks);
      const full = rank >= t.ranks;
      const price = t.prices[rank];
      return h(
        "li",
        null,
        h("div", null,
          h("b", null, t.name),
          h("span.pips", { role: "img", ariaLabel: `Rank ${rank} of ${t.ranks}` }, t.prices.map((_, i) => h(i < rank ? "i.on" : "i"))),
          h("p", null, full ? rich(t.text, t.each * rank) : rank ? rich(t.text, t.each * (rank + 1), t.each * rank) : rich(t.text, t.each)),
        ),
        full
          ? h("span.full", null, icon("check"), "Full")
          : h("button", { disabled: price > progress().echoes, ariaLabel: `${t.name}, ${price} echoes`, onclick: (e) => {
              if (!keep.buyTalent(n)) return;
              sound.play("buy");
              drawTalents();
              const again = $("talent-list").children[n].querySelector("button");
              (again && !again.disabled ? again : $("talents-dialog").querySelector("header button")).focus({ preventScroll: true });
              e.preventDefault();
            } }, icon("echo"), String(price)),
      );
    }),
  );
}

// ---- the daily run and the trials ----

const DATE = new Intl.DateTimeFormat("en-GB", { day: "numeric", month: "long", timeZone: "UTC" });
const dateOf = (d) => DATE.format(new Date(d * 86_400_000));
const howFar = (r) => (r.won ? "Won" : r.rooms === 0 ? "Entrance" : `Room ${r.rooms ?? 1}`);

export function dailyText(d, r) {
  return `Heart of the Titan, daily run of ${dateOf(d)}\n${hero(r.hero).name}, ${howFar(r).toLowerCase()}, ${number.format(r.score)} points`;
}
export const dailyShare = (button, d, r) => share(button, { text: dailyText(d, r), url: "https://heart-of-the-titan.henare.dev/" });

let turnRuns;
const RUNS = { Daily: dailyPage, Trials: trialsPage };
function drawRuns(name = "Daily") {
  $("daily-title").textContent = keep.played() ? "Runs" : "Daily run";
  turnRuns(keep.played() ? ["Daily", "Trials"] : ["Daily"], name);
}

function dailyPage() {
  const today = day();
  const setup = JSON.parse(app.game.daily(today));
  const pick = setup.picks[0];
  const k = hero(pick.kind);
  const mine = progress().daily[today];
  const running = mine && mine.score === undefined;
  const left = Math.ceil(((today + 1) * 86_400_000 - Date.now()) / 60_000);
  const last = Array.from({ length: 7 }, (_, i) => today - i).map((d) => [d, progress().daily[d]]);
  return [
    h("p", null, "Everyone plays the same run with the same hero today, without talents. Only your first try counts. After that you can practise as much as you like."),
    h("div.today", { "--hero": k.color },
      icon(k.id),
      h("div", null,
        h("b", null, `${k.name}, ${k.forms[pick.form].name}`),
        h("p.soft", null, setup.depth ? `Depth ${setup.depth}: ${cat.depths.slice(0, setup.depth).join(". ")}.` : "Depth 0: no extra rules."),
        setup.omen ? h("p.soft", null, `${omen(setup.omen).name}: ${stop(omen(setup.omen).text)}`) : null,
      ),
    ),
    mine && !running
      ? h("div.result", null, h("p", null, "Your score today: ", h("b", null, number.format(mine.score))),
          h("button", { onclick: (e) => dailyShare(e.currentTarget, today, mine) }, icon("share"), h("span", null, "Share")))
      : null,
    h("button.big", { onclick: () => startDaily(today, setup) }, mine ? "Practise" : "Go in"),
    running ? h("p.soft", null, "You've already started today's run. You can continue it from the menu.") : null,
    h("p.soft", null, `The next one starts in ${left >= 60 ? `${Math.floor(left / 60)} h ` : ""}${left % 60} min.`),
    h("p.soft", null, "You get 100 points per room, 300 per world, 40 per elite, 2 per creature, and 50 for each room where nobody gets hit. A win adds 2,000, plus a bonus if you're quick or the Titan is calm."),
    h("h3", null, "The last seven days"),
    h("table", null, h("tbody", null, last.map(([d, r]) =>
      h("tr", null, h("th", { scope: "row" }, dateOf(d)), h("td", null, r ? hero(r.hero)?.name ?? "" : ""), h("td", null, r?.score !== undefined ? howFar(r) : r ? "Begun" : ""),
        h("td", null, r?.score !== undefined ? number.format(r.score) : r ? "" : "Not played"))))),
  ];
}

function trialsPage() {
  const all = progress().trials;
  const done = keep.trialsDone();
  const open = openTrials(done);
  return [
    h("p.soft.count", null, `${done} of ${TRIALS.length} finished`),
    h("p", null, "Each trial is a set run: the hero, form, depth, omen and rooms are always the same, and talents are off. Win it to finish the trial."),
    h("ol.trials", null, TRIALS.slice(0, open).map((t, n) => {
      const k = hero(t.hero);
      const r = all[t.id];
      return h("li.today", { "--hero": k.color },
        icon(k.id),
        h("div", null,
          h("b", null, `${n + 1}. ${t.name}`),
          h("p", null, t.text),
          h("p.soft", null, `${k.name}, ${k.forms[t.form].name}. Depth ${t.depth}. ${omen(t.omen).name}: ${stop(omen(t.omen).text)}`),
          r ? h(r.won ? "p.best.did" : "p.best", null, r.won ? icon("check") : null,
            `${r.won ? `Finished. Shortest win: ${clock(r.fastest)} of fighting` : `Furthest room: ${r.rooms}`}. Best: ${plural(r.score, "point")}`) : null,
        ),
        h("button", { onclick: () => startTrial(t.id), ariaLabel: `Go in: ${t.name}` }, h("span", null, "Go in"),
          r?.won ? null : h("small", null, icon("echo"), String(pays(n)))));
    })),
    open < TRIALS.length ? h("p.soft", null, `${plural(TRIALS.length - open, "more trial")}. Finish a trial to unlock the next one.`) : null,
  ];
}

export async function startTrial(id) {
  if (!(await mayStart())) return;
  $("daily-dialog").close();
  const t = trial(id);
  const pick = { kind: t.hero, form: t.form, talents: Array(12).fill(0), skill: 2, skin: skinOf(t.hero) };
  const setup = { seed: t.seed, picks: [pick, null, null], depth: t.depth, song: keep.songKnown(), omen: t.omen };
  sound.play("button");
  if (!(await opening())) return;
  app.begin({ id: `trial-${id}-${newSeed()}`, mode: "trial", trial: id, setup, me: 0, leader: 0, people: [true, false, false] });
}

async function startDaily(d, setup) {
  if (!(await mayStart())) return;
  $("daily-dialog").close();
  const practice = !!progress().daily[d];
  setup.picks[0].skin = skinOf(setup.picks[0].kind);
  sound.play("button");
  if (!(await opening())) return;
  app.begin({
    id: practice ? `daily-${d}-${newSeed()}` : `daily-${d}`,
    mode: "daily", practice, day: d, setup, me: 0, leader: 0, people: [true, false, false],
  });
}

// ---- starting ----

/** A new run ends the saved one, which pays what it earned. */
export async function mayStart() {
  const old = progress().run;
  if (!old || !keep.savedRun()) return true;
  const yes = await ask("End the saved run?", `${hero(old.hero).name} is in ${place(old.world, old.step, old.rooms)}. You'll get ${plural(old.echoes, "echo", "echoes")} for it.`, "End it");
  if (yes) keep.dropRun();
  return yes;
}

export async function play() {
  if (!canPlay()) return buyChoice();
  if (!(await mayStart())) return;
  const { bots, depth } = choice();
  const picks = [myPick(), ...bots.filter(Boolean).map(botPick), null, null].slice(0, 3);
  const setup = { seed: newSeed(), picks, depth, song: keep.songKnown(), first: !keep.played() };
  sound.play("button");
  if (!(await opening())) return;
  app.begin({ id: `solo-${setup.seed}`, mode: "solo", setup, me: 0, leader: 0, people: [true, false, false] });
}

export function setupMenu() {
  for (const id of ["heroes", "room-heroes"]) $(id).addEventListener("change", (e) => pickHero(e.target.value));
  for (const id of ["forms", "room-forms"]) $(id).addEventListener("change", (e) => pickForm(+e.target.value));
  $("about").addEventListener("click", () => open("hero-dialog"));
  $("play").addEventListener("click", play);
  $("resume").addEventListener("click", () => app.resume());
  for (const id of ["setup", "room-setup"]) $(id).addEventListener("click", () => (drawSetup(), open("setup-dialog")));
  $("setup-dialog").addEventListener("close", () => (drawChoice(), app.lobby?.arrange(plan())));
  $("depth-range").addEventListener("input", (e) => {
    choose((c) => (c.depth = +e.target.value));
    drawDepth(+e.target.value);
  });
  for (const n of [0, 1]) {
    $(`bot-${n + 1}`).addEventListener("change", (e) => choose((c) => (c.bots = [0, 1].map((i) => (i === n ? e.target.value || null : (c.bots?.[i] ?? null))))));
  }
  $("talents").addEventListener("click", () => (drawTalents(), open("talents-dialog")));
  $("talents-dialog").addEventListener("close", () => refresh());
  turnRuns = tabs($("runs-tabs"), $("daily-body"), (name) => RUNS[name]());
  $("daily").addEventListener("click", () => (open("daily-dialog"), drawRuns()));
}

/** What the echoes can open now: { text, go } or null. The hero that was just played comes first. */
export function canOpen(kind) {
  const have = progress().echoes;
  const look = (hero, form) => () => {
    choose((c) => ((c.hero = hero), (c.forms = { ...c.forms, [hero]: form })));
    app.menu();
    $("play").focus();
  };
  const k = hero(kind);
  const form = keep.heroOpen(kind) ? k.forms.findIndex((f, i) => !keep.formOpen(kind, i) && f.price <= have) : -1;
  if (form > 0) return { text: `You can now unlock ${k.forms[form].name} for ${k.name}.`, go: look(kind, form) };
  const next = cat.heroes.filter((x) => !keep.heroOpen(x.id) && x.price <= have).sort((a, b) => a.price - b.price)[0];
  if (next) return { text: `You can now unlock ${next.name}.`, go: look(next.id, 0) };
  const t = cat.talents.find((t, i) => progress().talents[i] < t.ranks && t.prices[progress().talents[i]] <= have);
  return t ? { text: `You can now buy the talent ${t.name}.`, go: () => (app.menu(), $("talents").click()) } : null;
}

/** What the one who opened a room decides for everybody. */
export const plan = () => ({ depth: choice().depth, bots: choice().bots.filter(Boolean), song: keep.songKnown() });
