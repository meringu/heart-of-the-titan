// What all parts of the page share: the game, which screen shows, and how to get from one to the other.
export const app = {
  /** window.wasmBindings, once the game has started. */
  game: null,
  /** loading, menu, room, hud, tale or end. */
  view: "loading",
  lobby: null,
  /** Filled in by main.js. */
  show: (_view) => {},
  begin: (_run) => {},
  menu: () => {},
  recall: (_from, _count) => {},
  /** Filled in by book.js. */
  book: (_page) => {},
};

export function order(o) {
  const wrong = app.game.order(JSON.stringify(o));
  if (wrong) console.error(wrong, o);
}

/** Whether nobody else plays in this run. Bots don't count. */
export const alone = (hud) => !hud.heroes.some((x, i) => i !== hud.me && x.person);

/** Hands the game's messages to the other phones. */
export function post() {
  for (const m of app.game.outbox()) app.lobby?.send(m[0], m.slice(1));
}
