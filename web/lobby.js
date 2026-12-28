// Finds the other phones and keeps a table of who plays which hero.
//
// Public Nostr relays introduce the phones to each other. After that they talk directly over WebRTC.
// The phone that opened the room decides the table; if it leaves, the next one in the table does.

import { MOST_DEPTH, VERSION } from "./keep.js";
import { botPick, newSeed } from "./menu.js";
import { hero } from "./text.js";

const ROOM_LETTERS = "ABCDEFGHJKMNPQRSTUVWXYZ";
export const newCode = () =>
  Array.from(crypto.getRandomValues(new Uint8Array(5)), (n) => ROOM_LETTERS[n % ROOM_LETTERS.length]).join("");
export const cleanCode = (s) => s.toUpperCase().replace(/[^A-Z]/g, "").slice(0, 5);

/** The same person after reloading the page, but not in a second tab. */
function token() {
  let t = sessionStorage.getItem("heart-of-the-titan/me");
  if (!t) sessionStorage.setItem("heart-of-the-titan/me", (t = crypto.randomUUID()));
  return t;
}

/** For tests: tabs of one browser, without the internet. */
function localRoom(code) {
  const me = crypto.randomUUID();
  const channel = new BroadcastChannel("heart-of-the-titan/" + code);
  const known = new Set();
  let onJoin, onLeave;
  const handlers = {};
  let open = true;
  const meet = (id) => {
    if (!open || known.has(id)) return;
    known.add(id);
    channel.postMessage({ from: me, to: id, hi: true });
    onJoin?.(id);
  };
  channel.onmessage = ({ data: m }) => {
    if (m.to && m.to !== me) return;
    if (m.hi) return meet(m.from);
    if (m.bye) return known.delete(m.from) && onLeave?.(m.from);
    handlers[m.name]?.(m.data, m.from);
  };
  setTimeout(() => open && channel.postMessage({ from: me, hi: true }));
  return {
    onJoin: (f) => (onJoin = f),
    onLeave: (f) => (onLeave = f),
    channel: (name, f) => {
      handlers[name] = f;
      return (data, to) => open && channel.postMessage({ from: me, to, name, data });
    },
    relays: () => 1,
    leave: () => open && ((open = false), channel.postMessage({ from: me, bye: true }), channel.close()),
  };
}

async function realRoom(code) {
  const { joinRoom, getRelaySockets } = await import("./vendor/net.js");
  const room = joinRoom(
    { appId: "heart-of-the-titan.henare.dev/1", password: "heart-of-the-titan-" + code, identity: "none", relayConfig: { redundancy: 7 } },
    code,
  );
  return {
    onJoin: (f) => room.onPeerJoin(({ peerId }) => f(peerId)),
    onLeave: (f) => room.onPeerLeave(({ peerId }) => f(peerId)),
    channel: (name, f) => {
      const action = room.makeAction(name);
      action.onMessage((data, { peerId }) => f(data, peerId));
      return (data, to) => action.send(data, to ? { target: to } : undefined).catch(() => {});
    },
    relays: () => Object.values(getRelaySockets()).filter((s) => s.readyState === 1).length,
    leave: () => room.leave(),
  };
}

export const SEATS = 3;

/** Whether something another phone sent is a hero that exists. */
const isWhole = (n, most) => Number.isInteger(n) && n >= 0 && n <= most;
const isPick = (p) =>
  !!hero(p?.kind) && isWhole(p.form, 2) && isWhole(p.skill ?? 0, 2) && isWhole(p.skin ?? 0, 2) &&
  Array.isArray(p.talents) && p.talents.length === 12 && p.talents.every((t) => isWhole(t, 9));
const three = (x, good) => Array.isArray(x) && x.length === SEATS && x.every(good);
const isPlan = (p) => !!p && isWhole(p.depth, MOST_DEPTH) && Array.isArray(p.bots) && p.bots.length <= SEATS && p.bots.every((b) => !!hero(b));
const isMatch = (m) =>
  isWhole(m.leader, SEATS - 1) && three(m.people, (x) => typeof x === "boolean") && !!m.setup && isWhole(m.setup.seed, Number.MAX_SAFE_INTEGER) &&
  isWhole(m.setup.depth, MOST_DEPTH) && typeof m.setup.song === "boolean" && !m.setup.omen &&
  three(m.setup.picks, (p) => p === null || isPick(p)) && !!m.setup.picks[m.leader];
/** Whether a table from another phone can be used. */
export const isTable = (t) =>
  !!t && typeof t.host === "string" && isPlan(t.plan) && three(t.seats, (s) => s === null || (typeof s?.token === "string" && isPick(s.pick))) &&
  (t.match === null || (typeof t.match === "object" && isMatch(t.match)));
/** Of two tables that don't agree, the one with a run counts, then the one whose host has the lower token. */
const beats = (a, b) => (!!a.match !== !!b.match ? !!a.match : a.host < b.host);

/**
 * `events` has `table()` when the table changed, `start(run)`, `bytes(slot, data)`, `left(slot)`, `joined(slot)` and
 * `closed(why)`.
 */
export class Lobby {
  /** `pick` is this player's hero, form and talents. `plan` is what the host decides: { depth, bots, song }. */
  static async open(code, hosting, pick, plan, events) {
    const local = new URLSearchParams(location.search).get("net") === "local";
    const lobby = new Lobby();
    lobby.code = code;
    lobby.events = events;
    lobby.token = token();
    lobby.hosting = hosting;
    lobby.me = { token: lobby.token, pick, version: VERSION };
    /** Peer id to token. */
    lobby.peers = new Map();
    lobby.plan = plan;
    lobby.table = { seats: Array(SEATS).fill(null), host: null, plan, match: null };
    if (hosting) {
      lobby.table.host = lobby.token;
      lobby.table.seats[0] = { token: lobby.token, pick };
    }
    lobby.room = local ? localRoom(code) : await realRoom(code);
    lobby.sendBytes = lobby.room.channel("bytes", (d, from) => {
      const slot = lobby.slotOf(from);
      if (slot >= 0) events.bytes(slot, d instanceof Uint8Array ? d : new Uint8Array(d));
    });
    lobby.sendTalk = lobby.room.channel("talk", (m, from) => lobby.hear(m, from));
    lobby.room.onJoin((id) => {
      lobby.sendTalk({ hello: lobby.me }, id);
      if (lobby.hosting) lobby.sendTalk({ table: lobby.table }, id);
    });
    lobby.room.onLeave((id) => lobby.gone(id));
    // Whoever opened the room and then reloaded the page finds nobody: open it again.
    if (!hosting && sessionStorage.getItem("heart-of-the-titan/room") === code) {
      setTimeout(() => {
        if (lobby.peers.size || lobby.table.host || lobby.closed) return;
        lobby.hosting = true;
        lobby.table.host = lobby.token;
        lobby.table.plan = lobby.plan;
        lobby.seat(lobby.me);
      }, 7000);
    }
    sessionStorage.setItem("heart-of-the-titan/room", code);
    return lobby;
  }

  slot() {
    return this.table.seats.findIndex((s) => s?.token === this.token);
  }
  slotOf(id) {
    const t = this.peers.get(id);
    return t ? this.table.seats.findIndex((s) => s?.token === t) : -1;
  }
  peerAt(slot) {
    const t = this.table.seats[slot]?.token;
    return t && [...this.peers].find(([, token]) => token === t)?.[0];
  }
  connected(slot) {
    return slot === this.slot() || !!this.peerAt(slot);
  }
  send(slot, bytes) {
    const id = this.peerAt(slot);
    if (id) this.sendBytes(bytes, id);
  }

  hear(m, from) {
    if (this.closed || !m || typeof m !== "object") return;
    if (m.hello && (typeof m.hello.token !== "string" || m.hello.token === this.token)) return;
    if (m.hello && m.hello.version !== VERSION) {
      this.otherVersion = true;
      return this.events.table();
    }
    if (m.hello) {
      const again = this.peers.get(from) === m.hello.token;
      // The same person on a new connection: the old one is dead, even if nobody has noticed yet.
      for (const [old, token] of [...this.peers]) if (token === m.hello.token && old !== from) this.gone(old);
      this.peers.set(from, m.hello.token);
      if (this.hosting) this.seat(m.hello);
      const slot = this.slotOf(from);
      if (this.table.match && slot >= 0 && !again) this.events.joined(slot);
    }
    // A table only counts from someone who has said hello.
    if (!this.peers.has(from)) return;
    if (m.table && isTable(m.table)) this.take(m.table, m.now === true);
    this.events.table();
  }

  /** Uses the table of another phone, unless this phone's own is the one that counts. */
  take(table, now) {
    const { host, match } = this.table;
    const rival = host && host !== table.host && (this.hosting || [...this.peers.values()].includes(host));
    if ((rival && !beats(table, this.table)) || table.host === this.token) return;
    const yields = this.hosting;
    this.hosting = false;
    this.table = table;
    const slot = this.slot();
    const waits = slot < 0 && !table.match && table.seats.includes(null);
    if (yields || waits) this.sendTalk({ hello: this.me });
    if (slot >= 0 && table.match?.setup.picks[slot] && table.match.setup.seed !== match?.setup.seed) this.begin(!now);
  }

  /** Finds a seat for someone new, or updates what they said about themselves. */
  seat(person) {
    if (!isPick(person.pick)) return;
    const { seats, match } = this.table;
    let n = seats.findIndex((s) => s?.token === person.token);
    if (n < 0 && !match) n = seats.findIndex((s) => !s);
    if (n >= 0) seats[n] = { token: person.token, pick: match ? seats[n].pick : person.pick };
    this.tell();
  }

  /** The host sets the depth, and which bots take empty seats. */
  arrange(plan) {
    this.plan = plan;
    if (!this.hosting) return;
    this.table.plan = plan;
    this.tell();
  }

  choose(pick) {
    this.me.pick = pick;
    if (this.hosting) this.seat(this.me);
    else this.sendTalk({ hello: this.me });
  }

  tell(now) {
    this.sendTalk({ table: this.table, now });
    this.events.table();
  }

  gone(id) {
    const slot = this.slotOf(id);
    const token = this.peers.get(id);
    this.peers.delete(id);
    if (!token || [...this.peers.values()].includes(token)) return;
    if (this.table.match) {
      if (slot >= 0) this.events.left(slot);
    } else if (slot >= 0 && this.hosting) {
      this.table.seats[slot] = null;
    }
    if (token === this.table.host) {
      this.table.host = null;
      const first = this.table.seats.findIndex((s, i) => s && s.token !== token && this.connected(i));
      if (first >= 0 && first === this.slot()) {
        this.hosting = true;
        this.table.host = this.token;
        if (!this.table.match && slot >= 0) this.table.seats[slot] = null;
      } else if (first < 0 && [...this.peers.values()].every((t) => t > this.token)) {
        // Everyone who had a seat is gone, so those who waited begin a new table.
        this.hosting = true;
        this.table = { seats: Array(SEATS).fill(null), host: this.token, plan: this.plan, match: null };
        this.seat(this.me);
      }
    }
    if (this.hosting) this.tell();
    this.events.table();
  }

  /** Who would play in each seat if the run started now: { pick, person }, or nobody. */
  crew() {
    const bots = [...(this.table.plan?.bots ?? [])];
    return this.table.seats.map((s, i) => {
      if (s && this.connected(i)) return { pick: s.pick, person: true };
      const kind = bots.shift();
      return kind ? { pick: botPick(kind), person: false } : null;
    });
  }

  /** The host starts the run for everyone. */
  start() {
    if (!this.hosting || this.slot() < 0) return;
    this.table.seats = this.table.seats.map((s, i) => (s && this.connected(i) ? s : null));
    const crew = this.crew();
    const { depth, song } = this.table.plan;
    this.table.match = {
      setup: { seed: newSeed(), picks: crew.map((c) => c?.pick ?? null), depth, song },
      people: crew.map((c) => !!c?.person),
      leader: this.slot(),
    };
    this.tell(true);
    this.begin(false);
  }

  begin(back) {
    const { setup, people, leader } = this.table.match;
    this.events.start({ setup, leader, me: this.slot(), back, people: back ? people.map((_, i) => this.connected(i)) : people });
  }

  /** After a run: back to the table, with everyone still here. */
  again() {
    if (!this.hosting) return;
    this.table.match = null;
    this.table.seats = this.table.seats.map((s, i) => (s && this.connected(i) ? s : null));
    this.tell();
  }

  leave() {
    this.closed = true;
    this.room.leave();
  }
}
