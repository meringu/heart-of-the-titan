// What the page does when it is used.
const { assert, catalog, server, b, page, tab, progress, PHONE, PLAYED, NEW, FIGHT, CLEAR, PAST, RUN, SAVE } = require("./page-kit.cjs");
const fs = require("fs"), path = require("path");

const spiritOffer = () => mock.set({ phase: "clear", offer: { ...structuredClone(mock.first), kind: "spirit", spirit: "Cinder", leave: true } });
const picks = (p) => p.evaluate(() => mock.orders.filter((o) => o.t === "input" && o.pick).map((o) => o.pick));

/** No card is taken by a thumb that was already there, or right after the fight. */
async function thumbs() {
  const p = await page(PHONE, { progress: PLAYED }, false);
  await p.tap("#play");
  await p.waitForTimeout(900);
  await p.locator("#offer .card").first().tap();
  assert.deepEqual(await picks(p), [1], "a tap takes the first card");
  const cdp = await p.context().newCDPSession(p);
  const touch = (type, x, y) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
  await touch("touchStart", 195, 720);
  await touch("touchMove", 195, 690);
  await p.evaluate(spiritOffer);
  await p.waitForTimeout(1000);
  await touch("touchMove", 195, 700);
  await touch("touchEnd");
  await p.waitForTimeout(100);
  assert.deepEqual(await picks(p), [1], "a thumb that was already down takes nothing");
  await p.evaluate(() => (mock.hud.offer = null));
  await p.waitForTimeout(100);
  await p.evaluate(spiritOffer);
  await p.waitForTimeout(80);
  const at = await p.locator("#offer .card").nth(1).evaluate((e) => ((r) => [r.x + 60, r.y + 30])(e.getBoundingClientRect()));
  await p.touchscreen.tap(...at);
  await p.waitForTimeout(100);
  assert.deepEqual(await picks(p), [1], "a tap right after the fight takes nothing");
  await p.waitForTimeout(800);
  await p.touchscreen.tap(...at);
  await p.waitForTimeout(100);
  assert.deepEqual(await picks(p), [1, 2], "a tap a moment later does");
  assert.equal(await p.locator(".toast").count(), 0, "what the player chose is no news");
  await p.evaluate(spiritOffer);
  await p.waitForTimeout(900);
  await p.click("#offer footer button");
  assert.deepEqual(await picks(p), [1, 2, 14]);
  // A place in the room leaves space for walking away.
  await p.evaluate(() => mock.set({ offer: { kind: "rest", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [mock.card({ t: "heal", amount: 45 })] } }));
  await p.waitForTimeout(100);
  await touch("touchStart", 195, 300);
  await touch("touchMove", 195, 270);
  await p.waitForTimeout(120);
  await touch("touchMove", 195, 250);
  await p.waitForTimeout(50);
  assert(await p.evaluate(() => mock.last("input").my > 0.5), "walking works while a place is open");
  await touch("touchEnd");
  await p.context().close();
  console.log("cards are only taken on purpose");
}

async function keys() {
  const p = await page([1280, 800], { progress: PLAYED }, false);
  await p.click("#play");
  await p.keyboard.press("2");
  assert.deepEqual(await picks(p), [], "not at once");
  await p.waitForTimeout(800);
  await p.keyboard.press("2");
  assert.deepEqual(await picks(p), [2]);
  await p.keyboard.down("KeyW");
  assert(await p.evaluate(() => mock.last("input").my === 1));
  await p.keyboard.up("KeyW");
  await p.keyboard.press("Space");
  assert.equal(await p.evaluate(() => mock.last("input").act), 2);
  await p.keyboard.press("KeyP");
  assert(await p.evaluate(() => mock.hud.paused && document.getElementById("pack-dialog").open), "P pauses");
  await p.keyboard.press("Escape");
  await p.waitForTimeout(100);
  assert(await p.evaluate(() => !mock.hud.paused && !document.querySelector("dialog[open]")), "Escape goes on");
  await p.context().close();
  console.log("the keyboard works");
}

/** Echoes, feats and memories are paid once, whatever happens to the page. */
async function paying() {
  const start = { ...PLAYED, echoes: 100 };
  const p = await page(PHONE, { progress: start }, false);
  await p.tap("#play");
  await p.evaluate((o) => mock.set({ ...o, tally: { ...o.tally, memories: 1, feats: [0, 10, 13] } }), CLEAR);
  await p.waitForTimeout(200);
  let k = await progress(p);
  assert.equal(k.memories, 10, "a memory counts at once");
  assert(k.feats.includes(catalog.feats[13].name), "so does a feat");
  const pay = catalog.feats[13].pays;
  assert.equal(k.echoes, 100 + pay, "and its pay");
  await p.waitForTimeout(300);
  await p.reload();
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  assert(await p.isVisible("#resume"), "the run can go on after a reload");
  assert.match(await p.textContent("#resume"), /Ember, The Lungs, room 3 of 5/);
  await p.tap("#resume");
  await p.waitForTimeout(200);
  assert(await p.evaluate(() => mock.loaded));
  k = await progress(p);
  assert.deepEqual([k.memories, k.echoes], [10, 100 + pay], "nothing is paid again");
  await p.evaluate(() => mock.set({ tally: { memories: 2, echoes: 48 } }));
  await p.waitForTimeout(100);
  assert.equal((await progress(p)).memories, 11, "a second memory counts");
  await p.evaluate(() => mock.set({ phase: "lost", tally: { echoes: 48 } }));
  await p.waitForTimeout(100);
  assert.equal((await progress(p)).echoes, 148 + pay, "the run is paid when it ends");
  await p.reload();
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  k = await progress(p);
  assert.deepEqual([k.echoes, k.run], [148 + pay, null], "and only once, also when the page closes before the end screen");
  assert(!(await p.isVisible("#resume")));
  assert.equal(k.records.Ember.runs, 15);

  await p.tap("#play");
  await p.evaluate((o) => mock.set({ ...o, tally: { echoes: 9 } }), FIGHT);
  await p.waitForTimeout(100);
  await p.tap("#pause");
  await p.tap("#give-up");
  await p.tap("#ask-yes");
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  assert.equal((await progress(p)).echoes, 157 + pay, "giving up pays too");
  await p.tap("#done");
  assert.equal((await progress(p)).echoes, 157 + pay);

  // A saved run from other rules can't go on, but it pays.
  await p.tap("#play");
  await p.evaluate((o) => mock.set({ ...o, tally: { echoes: 21 } }), CLEAR);
  await p.waitForTimeout(200);
  await p.evaluate(() => addEventListener("pagehide", () => {
    const s = JSON.parse(localStorage.getItem("heart-of-the-titan/run"));
    localStorage.setItem("heart-of-the-titan/run", JSON.stringify({ ...s, version: "other" }));
  }));
  await p.reload();
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  assert.equal((await progress(p)).echoes, 178 + pay);
  assert(!(await p.isVisible("#resume")));
  await p.context().close();

  // Winning opens the next depth.
  const w = await page(PHONE, { progress: { ...PLAYED, choice: { ...PLAYED.choice, depth: 6 } } }, false);
  await w.tap("#play");
  assert.equal(await w.evaluate(() => mock.setup.depth), 6);
  await w.evaluate((o) => mock.set({ ...o, phase: "won", tally: { ending: 1 } }), FIGHT);
  await w.waitForTimeout(100);
  assert.equal((await progress(w)).depth, 7);
  await w.context().close();
  console.log("runs pay once");
}

async function buying() {
  const p = await page(PHONE, { progress: { ...PLAYED, echoes: catalog.heroes.find((k) => k.id === "Wisp").price + 10 } }, false);
  await p.locator("#heroes input[value=Wisp]").check({ force: true });
  assert.match(await p.textContent("#play"), /Unlock Wisp/);
  await p.tap("#play");
  let k = await progress(p);
  assert.deepEqual([k.echoes, k.heroes.includes("Wisp")], [10, true]);
  assert.match(await p.textContent("#play"), /Go in/);
  await p.locator("#forms input[value='1']").check({ force: true });
  assert(await p.isDisabled("#play"), "too few echoes for a form");
  assert.deepEqual(await p.evaluate(() => [mock.menu.hero, mock.menu.form]), ["Wisp", 1], "but it can be looked at");
  await p.context().close();

  const t = await page(PHONE, { progress: { ...PLAYED, talents: Array(12).fill(0), echoes: catalog.talents[0].prices[0] + 5 } }, false);
  await t.tap("#talents");
  await t.locator("#talent-list button").first().tap();
  k = await progress(t);
  assert.deepEqual([k.echoes, k.talents[0]], [5, 1]);
  await t.keyboard.press("Escape");
  await t.tap("#play");
  assert.equal(await t.evaluate(() => mock.setup.picks[0].talents[0]), 1);
  assert.equal(await t.evaluate(() => mock.setup.picks[1].kind), "Fern", "the bot comes along");
  await t.context().close();

  // Whatever is stored, the page starts.
  for (const progress of [[], { v: 9, echoes: "x", choice: { hero: "Nobody", depth: 99 }, seen: 3, daily: null }, { forms: { Ember: 4 }, talents: [1] }]) {
    const p = await page(PHONE, { progress });
    assert(await p.isEnabled("#play"));
    await p.context().close();
  }
  console.log("echoes buy heroes, forms and talents");
}

async function daily() {
  const p = await page(PHONE, { progress: PLAYED }, false);
  const go = async () => {
    await p.tap("#daily-body .big");
    await p.waitForTimeout(100);
  };
  await p.tap("#daily");
  await go();
  const asked = JSON.parse(await p.evaluate(() => window.wasmBindings.daily(Math.floor(Date.now() / 86_400_000))));
  asked.picks[0].skin = 0;
  assert.deepEqual(await p.evaluate(() => mock.setup), asked, "the setup is used as it is");
  await p.evaluate((o) => mock.set({ ...o, phase: "lost", tally: { score: 900 } }), FIGHT);
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  const day = Math.floor(Date.now() / 86_400_000);
  assert.equal((await progress(p)).daily[day].score, 900);
  assert.match(await p.textContent("#end-body"), /Daily run\. Points: 900/);
  await p.tap("#again");
  await go();
  await p.evaluate((o) => mock.set({ ...o, phase: "lost", tally: { score: 2000 } }), FIGHT);
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  assert.equal((await progress(p)).daily[day].score, 900, "only the first try counts");
  assert.match(await p.textContent("#end-body"), /Practice/);
  await p.context().close();
  console.log("the daily run is scored once");
}

/** The table of a room, with phones that vanish, come back and disagree. No connections are needed for this. */
async function tables() {
  const p = await page(PHONE, { progress: PLAYED });
  const wrong = await p.evaluate(async () => {
    const { Lobby, isTable } = await import("/web/lobby.js");
    const out = [];
    const check = (ok, what) => ok || out.push(what);
    const pick = (kind) => ({ kind, form: 0, talents: Array(12).fill(0), skill: 2, skin: 0 });
    const plan = { depth: 0, bots: [], song: false };
    const net = new Map();
    const queue = [];
    const run = () => {
      while (queue.length) {
        const [from, to, m] = queue.shift();
        if (net.get(to)?.known.has(from)) net.get(to).lobby.hear(structuredClone(m), from);
      }
    };
    const phone = (id, token, hosting) => {
      const l = new Lobby();
      Object.assign(l, { token, hosting, plan, me: { token, pick: pick("Gale"), version: "" }, peers: new Map(), began: [], calls: [] });
      l.table = { seats: [null, null, null], host: null, plan, match: null };
      if (hosting) (l.table.host = token), (l.table.seats[0] = { token, pick: pick("Ember") });
      l.events = { table() {}, start: (r) => l.began.push(r), left: (n) => l.calls.push("left " + n), joined: (n) => l.calls.push("joined " + n) };
      l.room = { leave() {} };
      l.sendTalk = (m, to) => [...net.get(id).known].filter((x) => !to || x === to).forEach((x) => queue.push([id, x, structuredClone(m)]));
      net.set(id, { lobby: l, known: new Set() });
      return l;
    };
    const meet = (a, b) => {
      for (const [x, y] of [[a, b], [b, a]]) {
        const { lobby, known } = net.get(x);
        known.add(y);
        lobby.sendTalk({ hello: lobby.me }, y);
        if (lobby.hosting) lobby.sendTalk({ table: lobby.table }, y);
      }
      run();
    };

    // The host's tab dies and is opened again before anyone notices.
    let a = phone("a1", "ta", true);
    const g = phone("b1", "tb", false);
    meet("a1", "b1");
    a.start();
    run();
    check(g.began.length === 1 && g.slot() === 1, "the guest is in the run");
    net.delete("a1");
    a = phone("a2", "ta", false);
    meet("a2", "b1");
    check(g.hosting && !a.hosting, "the guest decides now");
    check(a.began.length === 1 && a.began[0].back && a.slot() === 0, "the reopened host is back in its seat");
    check(g.calls.join() === "left 0,joined 0", "the guest's game hears of both: " + g.calls);
    check(g.peerAt(0) === "a2", "messages go to the new connection");

    // Someone waits at a full room, and gets the first seat that is free after the run.
    const c = phone("c1", "tc", false);
    const d = phone("d1", "td", false);
    for (const x of ["a2", "b1"]) meet(x, "c1"), meet(x, "d1");
    meet("c1", "d1");
    check(c.slot() < 0 && d.slot() < 0 && !c.began.length, "newcomers wait while a run is on");
    g.again();
    run();
    check([c, d].filter((x) => x.slot() === 2).length === 1, "one of them gets the third seat");
    const waits = c.slot() < 0 ? c : d;
    const gone = waits === c ? "d1" : "c1";
    net.delete(gone);
    for (const { lobby } of [...net.values()]) if (lobby.peers.has(gone)) lobby.gone(gone);
    run();
    check(waits.slot() === 2, "the other gets it when it is free again");

    // Everyone with a seat goes: whoever waited begins a new table, with a seat.
    net.clear();
    const h1 = phone("h1", "ha", true);
    const w = phone("w1", "wa", false);
    h1.table.seats = ["ha", "x", "y"].map((token) => ({ token, pick: pick("Ember") }));
    h1.table.match = { setup: { seed: 5, picks: [pick("Ember"), pick("Ember"), pick("Ember")], depth: 0, song: false }, people: [true, true, true], leader: 0 };
    meet("h1", "w1");
    check(w.slot() < 0 && w.table.host === "ha", "the room is full");
    w.gone("h1");
    check(w.hosting && w.slot() === 0 && !w.table.match, "a new table begins");
    w.start();
    check(w.began.length === 1, "and a run can start at it");
    w.table.seats = [null, null, null];
    w.start();
    check(w.began.length === 1, "without a seat nothing starts");

    // A slow reload makes a second table. The one with the run counts, whatever the tokens are.
    for (const [mine, theirs] of [["a", "z"], ["z", "a"]]) {
      net.clear();
      const host = phone("h", theirs, true);
      host.table.seats[1] = { token: mine, pick: pick("Gale") };
      host.connected = () => true;
      host.start();
      delete host.connected;
      const late = phone("l", mine, true);
      meet("h", "l");
      check(host.hosting && !late.hosting, "the run's host stays");
      check(late.began.length === 1 && late.began[0].back && late.slot() === 1, "the late phone goes back into the run");
      check(host.table.match && host.began.length === 1, "the run is still on");
    }

    // Tables that no phone would send.
    const good = { seats: [{ token: "a", pick: pick("Ember") }, null, null], host: "a", plan, match: { setup: { seed: 1, picks: [pick("Ember"), null, null], depth: 0, song: false }, people: [true, false, false], leader: 0 } };
    check(isTable(good) && isTable({ ...good, match: null }), "a good table is fine");
    const bad = [null, 3, {}, { ...good, seats: [null] }, { ...good, seats: [{ token: "a", pick: { kind: "X" } }, null, null] }, { ...good, plan: null }, { ...good, plan: { ...plan, bots: ["X"] } },
      ...[{ leader: 3 }, { leader: 1 }, { people: [true] }, { setup: null }, { setup: { ...good.match.setup, picks: [] } }, { setup: { ...good.match.setup, seed: -1 } }, { setup: { ...good.match.setup, depth: 99 } },
        { setup: { ...good.match.setup, picks: [{ ...pick("Ember"), talents: [1, 2] }, null, null] } }].map((x) => ({ ...good, match: { ...good.match, ...x } }))];
    bad.forEach((t, i) => check(!isTable(t), "a bad table counts: " + i));
    return out;
  });
  assert.deepEqual(wrong, []);
  await p.context().close();

  // The same through real pages: no goodbye from the host.
  const c = await b.at.newContext({ viewport: { width: 390, height: 844 } });
  const home = `http://localhost:${server.address().port}/?net=local`;
  const host = await tab(c, home);
  await host.click("#friends");
  await host.click("#host");
  await host.waitForFunction(() => document.querySelector("#seats li:not(.empty)"));
  // A link opened in a tab that shows the game already.
  const guest = await tab(c, home);
  await guest.evaluate((hash) => (location.hash = hash), new URL(host.url()).hash);
  await guest.waitForFunction(() => document.querySelector("#net-status").textContent.includes("2 phones"));
  await host.click("#start");
  await guest.waitForFunction(() => !document.getElementById("hud").hidden);
  await host.evaluate((o) => mock.set({ ...o, tick: 700 }), CLEAR);
  await host.waitForFunction(() => localStorage.getItem("heart-of-the-titan/run"));
  await host.evaluate(() => {
    const say = BroadcastChannel.prototype.postMessage;
    BroadcastChannel.prototype.postMessage = function (m) {
      if (!m.bye) say.call(this, m);
    };
  });
  await host.reload();
  await host.waitForFunction(() => window.mock.last("play")?.back === true);
  assert(await host.evaluate(() => mock.remembered > 0), "the game gets the saved run before it goes back");
  await guest.waitForFunction(() => mock.orders.some((o) => o.t === "left" && o.slot === 0) && mock.orders.some((o) => o.t === "joined" && o.slot === 0));

  // Leaving while the room is still opening.
  await guest.goto(home + "&again");
  await guest.waitForFunction(() => document.getElementById("loading").hidden);
  await guest.evaluate((code) => {
    document.getElementById("join-code").value = code;
    document.getElementById("join").requestSubmit();
    document.getElementById("leave").click();
  }, new URL(host.url()).hash.slice(1));
  await guest.waitForTimeout(600);
  assert(await guest.evaluate(() => !document.getElementById("menu").hidden && !mock.last("play")), "a room left early stays closed");
  await c.close();
  console.log("rooms survive lost connections");
}

/** What the browser does to a page, and two tabs with one storage. */
async function browser() {
  const c = await b.at.newContext({ viewport: { width: 1280, height: 800 } });
  const home = `http://localhost:${server.address().port}/?net=local`;
  const p = await tab(c, home);
  await p.click("#play");
  await p.evaluate((o) => mock.set({ ...o, tick: 900, tally: { echoes: 30, feats: [] } }), CLEAR);
  await p.waitForTimeout(200);
  await p.keyboard.down("KeyW");
  assert.equal(await p.evaluate(() => mock.last("input").my), 1);
  await p.evaluate(() => dispatchEvent(new Event("blur")));
  assert.equal(await p.evaluate(() => mock.last("input").my), 0, "a key that is held when the window loses the focus lets go");
  await p.keyboard.up("KeyW");

  await p.waitForFunction(() => localStorage.getItem("heart-of-the-titan/run"));

  // Two tabs with a run each.
  const q = await tab(c, home);
  assert(await q.isVisible("#resume"));
  await q.click("#play");
  await q.click("#ask-yes");
  await q.waitForFunction(() => !document.getElementById("hud").hidden);
  assert.equal((await progress(q)).echoes, 30, "the other tab's run is paid when a new one begins");
  await q.evaluate((o) => mock.set({ ...o, tick: 500, tally: { echoes: 7, feats: [] } }), CLEAR);
  await p.evaluate(() => mock.set({ tick: 5000, rooms: 12, tally: { echoes: 99 } }));
  await q.waitForTimeout(150);
  const other = (await progress(q)).run.id;
  await p.evaluate(() => mock.set({ phase: "lost" }));
  await p.waitForTimeout(150);
  let k = await progress(q);
  assert.deepEqual([k.echoes, k.run.id, k.run.echoes], [30, other, 7], "a run is only paid as itself");
  assert.equal(await q.evaluate(() => JSON.parse(localStorage.getItem("heart-of-the-titan/run")).id), other, "and only saved as itself");
  await p.close();

  // Going back to an earlier point of the run takes nothing away.
  await q.evaluate(() => mock.set({ tick: 200, rooms: 3, tally: { echoes: 2 } }));
  await q.waitForTimeout(150);
  await q.evaluate(() => dispatchEvent(new Event("pagehide")));
  k = await progress(q);
  assert.deepEqual([k.run.echoes, k.run.rooms], [7, 9]);
  assert((await q.evaluate(() => JSON.parse(localStorage.getItem("heart-of-the-titan/run")).tick)) >= 500, "the longer save stays");

  // The picture is lost.
  await q.evaluate(() => document.getElementById("game").dispatchEvent(new Event("webglcontextlost")));
  assert(await q.isVisible("#reload"));
  assert(await q.evaluate(() => mock.hud.paused));
  await q.close();

  // Storage that can be read but takes nothing new.
  await c.addInitScript(() => (Storage.prototype.setItem = () => { throw new Error("full"); }));
  const full = await tab(c, home);
  const has = +(await full.textContent("#menu .echoes")).trim();
  await full.click("#talents");
  await full.locator("#talent-list button:enabled").first().click();
  assert(+(await full.textContent("#menu .echoes")).trim() < has, "echoes are spent");
  await full.keyboard.press("Escape");
  await full.click("#talents");
  assert.equal(await full.evaluate(() => document.querySelectorAll("#talent-list .pips .on").length), 1, "and what they bought stays while the page is open");
  await c.close();
  console.log("the page copes with the browser");
}

async function friends() {
  const c = await b.at.newContext({ viewport: { width: 390, height: 844 } });
  const host = await tab(c, `http://localhost:${server.address().port}/?net=local`);
  await host.click("#friends");
  await host.click("#host");
  await host.waitForFunction(() => document.querySelector("#seats li:not(.empty)"));
  const guest = await tab(c, host.url());
  await guest.waitForFunction(() => document.querySelector("#net-status").textContent.includes("2 phones"));
  await guest.locator("#room-heroes input[value=Gale]").check({ force: true });
  await host.waitForFunction(() => document.getElementById("seats").textContent.includes("Gale"));
  assert(await guest.isDisabled("#start"));
  await host.click("#room-setup");
  await host.selectOption("#bot-1", "Fern");
  await host.click("#setup-dialog .big");
  await guest.waitForFunction(() => document.getElementById("seats").textContent.includes("Fern"));
  await host.click("#start");
  for (const p of [host, guest]) await p.waitForFunction(() => !document.getElementById("hud").hidden);
  const [x, y] = [await host.evaluate(() => mock.last("play")), await guest.evaluate(() => mock.last("play"))];
  assert.deepEqual(x.setup, y.setup, "both start from the same setup");
  assert.deepEqual(x.setup.picks.map((q) => q.kind), ["Ember", "Gale", "Fern"]);
  assert.deepEqual([x.me, y.me, x.leader, y.leader, x.people], [0, 1, 0, 0, [true, true, false]]);

  await host.evaluate(() => (mock.out = [new Uint8Array([1, 7, 8, 9])]));
  await guest.waitForFunction(() => mock.received.length);
  assert.deepEqual(await guest.evaluate(() => mock.received[0]), [0, 7, 8, 9], "messages arrive with the seat of who sent them");

  await guest.reload();
  await guest.waitForFunction(() => window.mock.last("play")?.back === true);
  assert.equal(await guest.evaluate(() => mock.last("play").me), 1, "a reload goes back to the same seat");
  await host.waitForFunction(() => mock.orders.some((o) => o.t === "left") && mock.orders.at(-1) && mock.orders.some((o) => o.t === "joined"));

  for (const p of [host, guest]) await p.evaluate((o) => mock.set({ ...o, phase: "lost", tally: { ...o.tally, feats: [], echoes: 30 } }), FIGHT);
  for (const p of [host, guest]) await p.waitForFunction(() => !document.getElementById("end").hidden);
  await host.click("#again");
  await guest.click("#again");
  await host.waitForFunction(() => !document.getElementById("start").disabled);
  await host.click("#start");
  await guest.waitForFunction(() => !document.getElementById("hud").hidden);
  const again = await guest.evaluate(() => mock.last("play"));
  assert(!again.back && again.setup.seed !== x.setup.seed, "a second run starts");

  // The host leaves for good: the guest plays on, and can go on alone after a reload.
  await guest.evaluate((o) => mock.set({ ...o, tick: 500 }), CLEAR);
  await host.close({ runBeforeUnload: false });
  await guest.waitForFunction(() => mock.orders.some((o) => o.t === "left" && o.slot === 0));
  await guest.waitForTimeout(100);
  await guest.reload();
  await guest.waitForSelector("#alone:not([hidden])");
  await guest.click("#alone");
  await guest.waitForFunction(() => mock.loaded && !document.getElementById("hud").hidden);
  await c.close();
  console.log("friends play together");
}

/** The picture gets simpler when frames take long, in small steps, and not when that is no help. */
async function speed() {
  const p = await page(PHONE, { progress: PLAYED }, false);
  const looks = () => p.evaluate(() => mock.orders.filter((o) => o.t === "look").map((o) => [o.quality, +o.ratio.toFixed(2)]));
  const ms = (n) => p.evaluate((n) => (mock.hud.ms = n), n);
  const until = (n) => p.waitForFunction((n) => mock.orders.filter((o) => o.t === "look").length >= n, n, { timeout: 15_000 });
  assert.deepEqual(await looks(), [[3, 1]], "a new phone tries the best");
  await ms(24), await until(2);
  assert.deepEqual((await looks())[1], [3, 0.8], "fewer dots first");
  await ms(20), await until(3);
  assert.deepEqual((await looks())[2], [2, 1], "then one lower");
  assert.match(await p.evaluate(() => document.getElementById("picture").options[0].text), /now high/, "the settings say so");
  await until(4), await until(5);
  assert.deepEqual((await looks()).slice(3), [[2, 0.8], [2, 1]], "fewer dots were no help");
  await p.waitForTimeout(5000);
  assert.equal((await looks()).length, 5, "and it stays like that");
  const again = async (days) => {
    await p.evaluate((d) => (localStorage["heart-of-the-titan/quality-found"] = `1 ${Math.floor(Date.now() / 864e5) - d}`), days);
    await p.reload();
    await until(1);
    return (await looks())[0][0];
  };
  assert.equal(await again(3), 1, "the next visit begins with what worked");
  assert.equal(await again(20), 2, "and weeks later tries one better");
  await p.context().close();
  console.log("the picture follows the speed");
}

/** Omens, arts, looks, trials and the history, and that a new player sees none of them in the menu. */
async function more() {
  const calm = await page(PHONE, { progress: NEW }, false);
  assert.equal((await calm.textContent("#daily")).trim(), "Daily");
  await calm.tap("#about");
  assert.equal((await calm.textContent("#hero-more")).trim(), "", "a first-time player sees no looks and arts");
  await calm.keyboard.press("Escape");
  await calm.tap("#daily");
  assert.equal(await calm.locator("#runs-tabs button:visible").count() > 1, false, "and no trials");
  await calm.keyboard.press("Escape");
  await calm.tap("#book");
  assert.doesNotMatch(await calm.textContent("#tabs"), /Arts|Omens|Rooms/);
  await calm.keyboard.press("Escape");
  await calm.tap("#play");
  await calm.waitForFunction(() => mock.setup);
  assert.equal(await calm.evaluate(() => mock.setup.first), true, "the first run has no omen");
  await calm.context().close();

  // The rules count to 1000, the page in percent.
  const p = await page(PHONE, { progress: PLAYED }, false);
  assert.doesNotMatch(JSON.stringify(catalog), /of 1000/, "parts of 1000 are for the rules, not for people");
  assert(catalog.omens.every((o) => o.gives && o.takes));
  await p.evaluate(() => (mock.omens = true));
  await p.tap("#play");
  await p.evaluate(() => (mock.hud.offer.n = 7));
  await p.waitForTimeout(900);
  await p.locator("#offer .card").nth(1).tap();
  await p.waitForTimeout(100);
  assert.deepEqual(await p.evaluate(() => mock.orders.filter((o) => o.pick).map((o) => [o.pick, o.offer])), [[2, 7]], "a pick names its offer");
  assert.equal(await p.evaluate(() => mock.hud.omen), "ManyTasks");
  assert.equal((await p.textContent("#offer h2")).trim(), "Choose your first gift");
  assert.equal(await p.evaluate(() => mock.setup.first), false, "only the first run of all goes without an omen");
  // Each world is named when its first room begins.
  await p.evaluate(() => mock.set({ news: [{ t: "world", world: 0 }] }));
  await p.waitForTimeout(60);
  assert.equal(await p.isVisible("#card"), true);
  await p.waitForFunction(() => document.getElementById("card").hidden, null, { timeout: 9000 });
  await p.evaluate(() => mock.set({ news: [{ t: "world", world: 1 }] }));
  await p.waitForTimeout(60);
  assert.equal(await p.isVisible("#card"), true);
  // Bots wait for nobody.
  assert.equal(await p.locator("#offer .waits").count(), 0);
  await p.evaluate(() => (mock.hud.heroes[1].person = true));
  await p.waitForTimeout(60);
  assert.equal(await p.locator("#offer .waits").count(), 1, "someone who waits is announced");
  await p.evaluate(() => (mock.hud.heroes[1].choosing = true));
  await p.waitForTimeout(60);
  assert.equal(await p.locator("#offer .waits").count(), 0);

  // The merchant shows help first. A number key takes what stands at that place.
  const shop = (n) => mock.set({ phase: "clear", rerolls: 1, offer: { n, kind: "shop", spirit: null, event: null, station: true, leave: false, reroll: false, cards: [mock.card({ t: "relic", relic: "Cork", price: 9 }), mock.card({ t: "relic", relic: "Lens", price: 9 }), mock.card({ t: "calm", amount: 110, price: 9 })] } });
  await p.evaluate(shop, 8);
  await p.waitForTimeout(500);
  assert.match(await p.locator("#offer .card").first().textContent(), /Calm the Titan.*11%/);
  await p.keyboard.press("1");
  await p.waitForTimeout(60);
  assert.deepEqual(await p.evaluate(() => ((o) => [o.pick, o.offer])(mock.orders.filter((o) => o.pick).at(-1))), [3, 8]);
  for (const [button, pick] of [[0, 14], [1, 15]]) {
    await p.evaluate(() => (mock.hud.offer = null));
    await p.waitForTimeout(60);
    await p.evaluate((n) => mock.set({ phase: "clear", rerolls: 1, offer: { ...structuredClone(mock.first), n, kind: "spirit", spirit: "Cinder", leave: true, reroll: true } }), 20 + pick);
    await p.waitForTimeout(800);
    assert((await p.textContent("#offer footer button")).includes("+" + catalog.turn_down), "what turning down pays");
    await p.locator("#offer footer button").nth(button).tap();
    await p.waitForTimeout(60);
    assert.deepEqual(await p.evaluate(() => ((o) => [o.pick, o.offer])(mock.orders.filter((o) => o.pick).at(-1))), [pick, 20 + pick]);
  }
  const coin = /\d+/.exec(catalog.relics.find((x) => x.id === "TwoHeadedCoin").text)[0];
  await p.evaluate(() => mock.set({ relics: ["TwoHeadedCoin"], offer: { ...structuredClone(mock.first), n: 50, kind: "spirit", spirit: "Cinder", leave: true } }));
  await p.waitForTimeout(100);
  assert((await p.textContent("#offer footer button")).includes("+" + coin), "a relic changes it");
  await p.context().close();

  // On a wide screen the game leaves room for the sheet of a place.
  const w = await page([844, 390], { progress: PLAYED }, false);
  await w.tap("#play");
  await w.evaluate(shop, 3);
  await w.waitForFunction(() => mock.last("look").side === true);
  await w.evaluate(() => (mock.hud.offer = null));
  await w.waitForFunction(() => mock.last("look").side === false);
  assert.equal(await w.evaluate(() => mock.last("look").calm), false);
  await w.emulateMedia({ reducedMotion: "reduce" });
  await w.waitForFunction(() => mock.last("look").calm === true);
  await w.context().close();

  // Looks: won by winning, kept by hero, and sent with the pick.
  const l = await page(PHONE, { progress: { ...PLAYED, records: { ...PLAYED.records, Ember: { ...PLAYED.records.Ember, wins: 0, depth: 0 } } } }, false);
  const win = async (o) => {
    await l.evaluate((o) => mock.set({ ...o, phase: "won", tally: { ...o.tally, ending: 1, feats: [] } }), { ...FIGHT, tick: 900, ...o });
    await l.tap("#tale-skip");
    await l.waitForFunction(() => !document.getElementById("end").hidden);
  };
  await l.tap("#about");
  assert.equal(await l.locator("#hero-more input:enabled").count(), 1);
  await l.keyboard.press("Escape");
  await l.tap("#play");
  await win({ depth: 5, omen: "Giants", arts: ["FlyingSparks"] });
  assert.match(await l.textContent("#end-body"), /New look: Moss.*New look: Gilded/);
  await l.tap("#done");
  await l.tap("#about");
  await l.locator("#hero-more input[value='2']").check({ force: true });
  assert.equal(await l.evaluate(() => mock.menu.skin), 2);
  await l.keyboard.press("Escape");
  await l.locator("#heroes input[value=Gale]").check({ force: true });
  assert.equal(await l.evaluate(() => mock.menu.skin), 0, "looks are per hero");
  await l.locator("#heroes input[value=Ember]").check({ force: true });
  await l.tap("#play");
  assert.equal(await l.evaluate(() => mock.setup.picks[0].skin), 2);
  let k = await progress(l);
  assert.equal(k.history.length, 1);
  assert.deepEqual([k.history[0].how, k.history[0].omen, k.history[0].arts, k.history[0].gifts.length, k.history[0].rooms], ["stopped", "Giants", ["FlyingSparks"], 7, 9]);
  assert.equal(k.records.Ember.forms[1], 5, "the deepest win is kept by form");
  await l.context().close();

  // Ranks that talents don't have any more are paid back, once.
  const OLD = [5, 5, 3, 1, 4, 4, 4, 4, 4, 4, 4, 1], FIRST = [20, 25, 30, 150, 15, 30, 30, 35, 25, 30, 25, 150];
  const kept = OLD.map((n, i) => Math.min(n, catalog.talents[i].ranks));
  const old = await page(PHONE, { progress: { ...PLAYED, v: 1, echoes: 10, talents: OLD } });
  let back = 0;
  OLD.forEach((n, i) => { for (; n > kept[i]; n--) back += n * FIRST[i]; });
  for (let i = 0; i < 2; i++) {
    const k = await progress(old);
    assert.deepEqual([k.v, k.echoes, k.talents], [2, 10 + back, kept]);
    await old.reload();
    await old.waitForFunction(() => document.getElementById("loading").hidden);
  }
  await old.context().close();

  // Whoever knows every memory reads what an event gives them instead of one.
  const look = catalog.events[3].choices[0];
  assert.notEqual(look.text, look.known);
  for (const [memories, text] of [[9, look.text], [catalog.memories.length, look.known]]) {
    const e = await page(PHONE, { progress: { ...PLAYED, memories } }, false);
    await e.tap("#play");
    await e.evaluate(() => mock.set({ phase: "clear", offer: { n: 4, kind: "event", spirit: null, event: 3, station: true, leave: false, reroll: false, cards: [0, 1].map((choice) => mock.card({ t: "choice", choice })) } }));
    await e.waitForTimeout(100);
    assert((await e.textContent("#offer ul")).includes(look.name + text));
    await e.evaluate((o) => mock.set({ ...o, tick: 900 }), CLEAR);
    await e.waitForTimeout(500);
    await e.reload();
    await e.waitForFunction(() => document.getElementById("loading").hidden);
    await e.tap("#resume");
    await e.waitForTimeout(100);
    await e.evaluate(() => mock.set({ phase: "clear", offer: { n: 4, kind: "event", spirit: null, event: 3, station: true, leave: false, reroll: false, cards: [0, 1].map((choice) => mock.card({ t: "choice", choice })) } }));
    await e.waitForTimeout(100);
    assert((await e.textContent("#offer ul")).includes(look.name + text), "also after a reload");
    await e.context().close();
  }

  // The history holds twenty runs.
  const y = await page(PHONE, { progress: { ...PLAYED, history: Array(20).fill(PAST[1]) } }, false);
  await y.tap("#play");
  await y.evaluate((o) => mock.set({ ...o, phase: "lost" }), FIGHT);
  await y.waitForFunction(() => !document.getElementById("end").hidden);
  k = await progress(y);
  assert.deepEqual([k.history.length, k.history[0].how], [20, "fell"]);
  await y.context().close();

  // Trials.
  const r = await page(PHONE, { progress: { ...PLAYED, echoes: 0, depth: 0 } }, false);
  const trials = async () => (await r.tap("#daily"), await r.tap('#runs-tabs button:text-is("Trials")'));
  const go = async (n) => (await r.tap(`.trials li:nth-child(${n}) button`), await r.waitForFunction(() => !document.getElementById("hud").hidden));
  await trials();
  assert.equal(await r.locator(".trials li").count(), 3);
  await go(1);
  const setup = await r.evaluate(() => mock.setup);
  const seed = Number(/t\("tinder",.*?, (\d{5}), /.exec(fs.readFileSync(path.join(__dirname, "../web/trials.js"), "utf8"))[1]);
  assert.deepEqual([setup.seed, setup.omen, setup.depth, setup.picks[0].kind, setup.picks[0].talents.some(Boolean), setup.picks[1]], [seed, "ThinShells", 0, "Ember", false, null]);
  // 50 echoes for each run, and 20 for the first time it is won.
  for (const echoes of [70, 120]) {
    await r.evaluate((o) => mock.set({ ...o, phase: "won", tally: { ...o.tally, ending: 1, echoes: 50, feats: [] } }), FIGHT);
    await r.tap("#tale-skip");
    await r.waitForFunction(() => !document.getElementById("end").hidden);
    k = await progress(r);
    assert.equal(k.trials.tinder.won, true);
    assert.equal(k.depth, 0, "trials open no depth");
    await r.tap("#done");
    await trials();
    assert.equal(await r.locator(".trials li").count(), 4, "finishing one opens the next, once");
    assert.equal(k.echoes, echoes, "a trial pays for finishing it once");
    if (echoes === 70) await go(1);
  }
  await r.context().close();
  console.log("omens, arts, looks, trials and the history work");
}

/** The story: the opening once when the game is first opened, the endings after a win, and all of them from the book. */
async function tales() {
  const at = (p, tale, shot) => p.waitForFunction(([tale, shot]) => mock.tale?.join() === `${tale},${shot}` && !document.getElementById("tale").classList.contains("turning"), [tale, shot]);
  const inRun = (p) => p.waitForFunction(() => !document.getElementById("hud").hidden && mock.last("play"));

  // Skip works at every picture, and what follows is the run.
  for (let shot = 0; shot < 6; shot++) {
    const p = await page(PHONE, null, false);
    assert(await p.isVisible("#tale-skip"), "Skip is there from the first moment");
    for (let n = 0; n <= shot; n++) {
      await at(p, "opening", n);
      await p.waitForTimeout(400);
      if (n < shot) await p.touchscreen.tap(195, 300);
    }
    assert.equal(await p.textContent("#tale-next"), shot === 5 ? "Climb down" : "Next");
    if (shot % 2) await p.keyboard.press("Escape");
    else await p.tap("#tale-skip");
    await inRun(p);
    assert.equal(await p.evaluate(() => mock.orders.filter((o) => o.t === "play").length), 1);
    await p.context().close();
  }

  // A reload in the middle begins again. Seen to its end, the opening never comes back.
  const p = await page(PHONE, null, false);
  await at(p, "opening", 0);
  await p.waitForTimeout(400);
  await p.keyboard.press("Enter");
  await at(p, "opening", 1);
  await p.reload();
  await p.waitForFunction(() => document.getElementById("loading").hidden);
  for (let n = 0; n < 6; n++) {
    await at(p, "opening", n);
    if (n === 4) assert.match(await p.textContent("#tale-text"), /Ember said yes/, "the caption names who is in the picture");
    await p.waitForTimeout(400);
    await p.tap("#tale-next");
  }
  await inRun(p);

  // The first run: nothing to choose and no title before the hero has moved.
  await p.waitForTimeout(300);
  assert.equal(await p.evaluate(() => mock.setup.first), true);
  for (const id of ["offer", "card", "task", "notice", "build"]) assert(!(await p.isVisible("#" + id)), id + " is out of the way");
  assert.equal(await p.textContent("#hint"), "Drag anywhere to walk");
  const cdp = await p.context().newCDPSession(p);
  const touch = (type, x, y) => cdp.send("Input.dispatchTouchEvent", { type, touchPoints: type === "touchEnd" ? [] : [{ x, y }] });
  const hint = (text) => p.waitForFunction((text) => document.getElementById("hint").textContent.startsWith(text), text, { timeout: 9000 });
  await p.waitForTimeout(1500);
  assert.equal(await p.textContent("#hint"), "Drag anywhere to walk", "a hint waits until it is followed");
  await touch("touchStart", 195, 600);
  for (const y of [580, 560, 540]) await p.waitForTimeout(60), await touch("touchMove", 195, y);
  await hint("Walk into a door");
  await touch("touchEnd");
  // Through the door: the world has its name now, and creatures come.
  await p.evaluate(() => mock.set({ entrance: false, phase: "fight", marks: [], waves: 1, rooms: 1, news: [{ t: "world", world: 0 }] }));
  await p.waitForFunction(() => !document.getElementById("card").hidden);
  await hint("Let go to attack");
  await p.evaluate(() => (mock.hud.heroes[0].damage = 300));
  await p.waitForFunction(() => !document.getElementById("hint").textContent);
  await p.evaluate(() => mock.set({ sounds: [["foe-warn", 1]] }));
  await hint("Shapes on the ground");
  await p.evaluate(() => mock.set({ waves: 0 }));
  await hint("Flick in a direction");
  // Cards come up, and the hint makes room for them. The first gift says what a gift is.
  await p.evaluate(() => mock.set({ phase: "clear", offer: structuredClone(mock.first) }));
  await p.waitForFunction(() => !document.getElementById("offer").hidden && !document.getElementById("hint").textContent);
  assert.match(await p.textContent("#offer header"), /A gift changes how your hero fights/);
  await p.waitForTimeout(900);
  assert.equal(await p.textContent("#hint"), "", "no hint while choosing");
  await p.locator("#offer .card").first().tap();
  await p.waitForFunction(() => document.getElementById("offer").hidden);
  await p.evaluate(() => mock.set({ phase: "fight", skill: 1, skill_seconds: 0 }));
  await hint("Flick in a direction");
  const known = (await progress(p)).hints;
  assert(["opening", "walk", "attack", "ground", "gift"].every((x) => known.includes(x)) && !known.includes("skill"), known.join());

  // Later runs begin without the opening, and it can be seen again from Help.
  await p.evaluate(() => mock.set({ phase: "lost", offer: null }));
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  await p.tap("#done");
  await p.tap("#play");
  await inRun(p);
  assert.equal(await p.evaluate(() => mock.setup.first), false);
  assert(!(await p.isVisible("#tale")));
  await p.tap("#pause");
  await p.tap("#give-up");
  await p.tap("#ask-yes");
  await p.tap("#done");
  await p.tap("nav [data-open=how]");
  await p.tap("#watch-opening");
  await at(p, "opening", 0);
  await p.tap("#tale-skip");
  await p.waitForFunction(() => !document.getElementById("menu").hidden && mock.orders.at(-1).t === "menu");
  await p.context().close();

  // Pictures go on by themselves, but the last one waits.
  const w = await page(PHONE, { progress: PLAYED }, false);
  await w.clock.install();
  await w.tap("nav [data-open=how]");
  await w.tap("#watch-opening");
  const turned = [];
  for (let s = 0; s < 80; s += 0.5) {
    await w.clock.runFor(500);
    const shot = await w.evaluate(() => mock.tale[1]);
    turned[shot] ??= s;
  }
  assert.equal(turned.length, 6);
  for (let n = 1; n < 6; n++) assert(turned[n] - turned[n - 1] > 4 && turned[n] - turned[n - 1] < 12, `time to read: ${turned}`);
  assert(await w.isVisible("#tale"));
  await w.context().close();

  // Who has played before the opening was there sees it once and comes to the menu. A saved run or a link to a room goes first.
  const o = await page(PHONE, { progress: { ...PLAYED, hints: [] } }, false);
  await at(o, "opening", 0);
  await o.tap("#tale-skip");
  await o.waitForFunction(() => !document.getElementById("menu").hidden);
  assert(!(await o.evaluate(() => mock.last("play"))) && (await progress(o)).hints.includes("opening"));
  await o.context().close();
  const saved = await page(PHONE, { progress: { ...PLAYED, hints: [], run: RUN }, run: SAVE() }, false);
  await saved.waitForTimeout(400);
  assert(!(await saved.isVisible("#tale")) && (await saved.isVisible("#resume")));
  await saved.context().close();

  // An ending comes before the end screen, and the book keeps it.
  const e = await page(PHONE, { progress: { ...PLAYED, feats: [], endings: [] } }, false);
  const memories = async () => (await e.tap("#book"), await e.tap('#tabs button:text-is("Memories")'));
  await memories();
  assert.equal(await e.locator(".watch button").count(), 1, "endings are a surprise");
  await e.keyboard.press("Escape");
  await e.tap("#play");
  await e.evaluate((o) => mock.set({ ...o, phase: "won", tally: { ending: 2, echoes: 5, feats: [] } }), FIGHT);
  await at(e, "sang", 0);
  assert.equal((await progress(e)).echoes, PLAYED.echoes + 5, "the run is paid before the story");
  await e.tap("#tale-skip");
  await e.waitForFunction(() => !document.getElementById("end").hidden);
  assert.match(await e.textContent("#end-title"), /She sleeps/);
  await e.tap("#done");
  await memories();
  assert.equal(await e.locator(".watch button").count(), 2);
  await e.context().close();
  await recalls(at);
  console.log("the story is told once, and only to those who want it");
}

/** Texts sound like someone talking: no "it is" where everyone says "it's", and no stiff phrases. */
async function words() {
  const stiff = /\b(is not|are not|was not|do not|does not|did not|cannot|can not|will not|has not|have not|it is(?!\.)|you are|you have (?:won|lost|found)|she is|what is|there is|that is)\b|less deeply|sleeps deeper|taken? down|improves?d? an? /i;
  const found = [];
  const look = (where, text) => stiff.test(text) && found.push(`${where}: ${text}`);
  (function walk(x, at) {
    if (typeof x === "string") look(at, x);
    else if (x && typeof x === "object") for (const [k, v] of Object.entries(x)) walk(v, `${at}.${k}`);
  })(catalog, "catalog");
  const fs = require("fs"), path = require("path"), root = path.join(__dirname, "..");
  for (const f of fs.readdirSync(path.join(root, "web")).filter((f) => f.endsWith(".js"))) {
    for (const l of fs.readFileSync(path.join(root, "web", f), "utf8").split("\n")) for (const m of l.replace(/(^|\s)\/[/*].*/, "").matchAll(/"[^"]*"|`[^`]*`/g)) look(f, m[0]);
  }
  for (const m of fs.readFileSync(path.join(root, "index.html"), "utf8").matchAll(/>([^<]+)</g)) look("index.html", m[1].replace(/\s+/g, " "));
  assert.deepEqual(found, []);
  console.log("texts sound like someone talking");
}

/** A memory stops a run for its scene when someone plays alone. With friends it is a text. The book has them all. */
async function recalls(at) {
  const { memories } = PLAYED;
  const p = await page(PHONE, { progress: PLAYED }, false);
  await p.tap("#play");
  await p.evaluate((o) => mock.set({ ...o, tally: { ...o.tally, memories: 2 } }), FIGHT);
  await p.waitForTimeout(1900);
  assert(!(await p.isVisible("#tale")), "not during a fight");
  await p.evaluate((o) => mock.set({ ...o, tally: { ...o.tally, memories: 2 } }), CLEAR);
  for (const n of [memories, memories + 1]) {
    await at(p, "memory", n);
    assert.equal(await p.textContent("#tale-text"), catalog.memories[n].text);
    assert((await p.textContent("#tale-name")).endsWith(catalog.memories[n].name));
    assert.equal(await p.evaluate(() => mock.last("pause").on), true, "the run waits");
    await p.waitForTimeout(400);
    await p.tap("#tale-next");
  }
  await p.waitForFunction(() => !document.getElementById("hud").hidden && mock.last("pause").on === false);
  assert(await p.evaluate(() => mock.orders.some((o) => o.t === "told") && mock.orders.filter((o) => o.t === "play").length === 1), "the same run goes on");
  await p.waitForTimeout(1900);
  assert(!(await p.isVisible("#tale")), "once is enough");
  assert.equal((await progress(p)).memories, memories + 2);
  await p.evaluate(() => mock.set({ phase: "lost", offer: null }));
  await p.waitForFunction(() => !document.getElementById("end").hidden);
  await p.tap("#done");
  await p.tap("#book");
  await p.tap('#tabs button:text-is("Memories")');
  assert.equal(await p.locator(".memories button").count(), memories + 2);
  await p.locator(".memories button").nth(3).tap();
  await at(p, "memory", 3);
  assert(!(await p.isVisible("#tale-skip")), "one picture needs no Skip");
  await p.waitForTimeout(400);
  await p.tap("#tale-next");
  await p.waitForFunction(() => document.getElementById("book-dialog").open && document.querySelector(".memories"));
  await p.context().close();

  const f = await page(PHONE, { progress: PLAYED }, false);
  await f.tap("#play");
  await f.evaluate((o) => mock.set({ ...o, tally: { ...o.tally, memories: 1 }, heroes: [mock.hud.heroes[0], { ...mock.hud.heroes[0], person: true }] }), CLEAR);
  await f.waitForFunction(() => !document.getElementById("memory").hidden);
  await f.waitForTimeout(1900);
  assert(!(await f.isVisible("#tale")), "friends don't wait");
  await f.context().close();
}

module.exports = { words, speed, tales, thumbs, keys, paying, buying, daily, tables, browser, friends, more };
