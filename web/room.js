// A room for friends: who sits where, how to get in, and starting the run together.
import { $, h, open, plural, share } from "./util.js";
import { icon } from "./icons.js";
import { cat, hero } from "./text.js";
import { Lobby, cleanCode, newCode } from "./lobby.js";
import * as keep from "./keep.js";
import * as sound from "./sound.js";
import { choice, drawChoice, myPick, plan, showHero } from "./menu.js";
import { app, order, post } from "./app.js";

const wait = (ms) => new Promise((done) => setTimeout(done, ms));

/** Counts the rooms that were entered or left, so a room that opens too late can tell. */
let visit = 0;

export async function enter(code, hosting) {
  const now = ++visit;
  for (const id of ["friends-dialog"]) $(id).close();
  app.lobby?.leave();
  app.lobby = null;
  $("code").textContent = code;
  $("invite-title").textContent = `Room ${code}`;
  app.show("room");
  showHero();
  history.replaceState(null, "", location.pathname + location.search + "#" + code);
  const link = location.href;
  drawRoom();
  say("Connecting");
  let mine;
  try {
    const pick = keep.heroOpen(choice().kind) && keep.formOpen(choice().kind, choice().form) ? myPick() : { ...myPick(), kind: "Ember", form: 0 };
    mine = await Lobby.open(code, hosting, pick, plan(), {
      table: drawRoom,
      start: (m) => {
        sound.play("enter", 0.6);
        app.begin({ ...m, id: `room-${m.setup.seed}`, mode: "friends", code });
      },
      bytes: (slot, data) => (app.game.receive(slot, data), post()),
      left: (slot) => app.view === "hud" && (order({ t: "left", slot }), post()),
      joined: (slot) => app.view === "hud" && (order({ t: "joined", slot }), post()),
    });
  } catch (e) {
    if (now !== visit) return;
    console.error(e);
    return say("Couldn't connect. Check your internet connection and open the link again.");
  }
  if (now !== visit) return mine.leave();
  app.lobby = mine;
  drawRoom();
  import("./vendor/net.js").then(({ qrcode }) => {
    const qr = qrcode(0, "M");
    qr.addData(link);
    qr.make();
    $("qr").innerHTML = qr.createSvgTag({ scalable: true, margin: 0 });
  });

  const since = Date.now();
  while (app.lobby === mine) {
    const others = mine.peers.size;
    const waited = Date.now() - since > 15_000;
    let text = others ? `${plural(others + 1, "phone")} connected` : hosting || mine.hosting ? "Waiting for friends to join" : "Looking for the room";
    if (!mine.room.relays()) text = waited ? "Still trying to connect. Check your internet connection." : "Connecting";
    else if (!others && !hosting && !mine.hosting && waited) text = "Nobody's here yet. Check the code, make sure your friend still has the page open, and try Wi-Fi if one of you is on mobile data.";
    if (mine.otherVersion) text = "You have different versions of the game. Everyone needs to reload the page.";
    say(text);
    await wait(500);
  }
}

function say(text) {
  if ($("net-status").textContent !== text) $("net-status").textContent = text;
}

export function drawRoom() {
  const lobby = app.lobby;
  const me = lobby?.slot() ?? -1;
  const crew = lobby?.crew() ?? [null, null, null];
  $("seats").replaceChildren(
    ...crew.map((c, i) => {
      const k = c && hero(c.pick.kind);
      return h(
        k ? "li" : "li.empty",
        k ? { "--hero": k.color } : null,
        k ? icon(k.id) : icon("friends"),
        h("b", null, k ? k.name : "Empty"),
        h("small", null, !c ? "Seat " + (i + 1) : i === me ? "You" : c.person ? k.forms[c.pick.form].name : "Bot"),
      );
    }),
  );
  const { depth = 0 } = lobby?.table.plan ?? {};
  const host = !!lobby?.hosting;
  const running = !!lobby?.table.match;
  $("start").disabled = !host || (running && app.view !== "room");
  $("start").replaceChildren(
    h("span", null, host ? "Go in" : running && me < 0 ? "A run is in progress" : me < 0 && lobby?.table.host ? "The room is full" : "Waiting for the host"),
    h("small", null, running && me < 0 ? "You can join the next one" : depth ? `Depth ${depth}: ${plural(depth, "added rule")}` : ""),
  );
  $("room-setup").hidden = !host;
  const saved = keep.savedRun() && keep.progress().run;
  $("alone").hidden = !(saved && saved.code === $("code").textContent && !lobby?.peers.size);
}

export function leaveRoom() {
  visit++;
  app.lobby?.leave();
  app.lobby = null;
  sessionStorage.removeItem("heart-of-the-titan/room");
  history.replaceState(null, "", location.pathname + location.search);
}

/** After a run: the same people again. */
export function backToRoom() {
  if (app.lobby.table.match) app.lobby.again();
  app.show("room");
  showHero();
  drawChoice();
  drawRoom();
}

export function setupRoom() {
  $("friends").addEventListener("click", () => open("friends-dialog"));
  $("host").addEventListener("click", () => enter(newCode(), true));
  $("join").addEventListener("submit", (e) => {
    e.preventDefault();
    enter(cleanCode($("join-code").value), false);
  });
  $("leave").addEventListener("click", () => (leaveRoom(), app.menu()));
  $("start").addEventListener("click", () => app.lobby?.start());
  $("share").addEventListener("click", (e) =>
    share(e.currentTarget, { title: "Heart of the Titan", text: `Room ${$("code").textContent}, up to three heroes`, url: location.href }));
  $("alone").addEventListener("click", () => (leaveRoom(), app.resume()));
}
