export const $ = (id) => document.getElementById(id);

/** Makes an element: h("button.big", { onclick }, "Go"). Strings become text, never markup. */
export function h(what, props, ...kids) {
  const [tag, ...classes] = what.split(".");
  const e = document.createElement(tag);
  if (tag === "button") e.type = "button";
  if (classes.length) e.className = classes.join(" ");
  for (const [k, v] of Object.entries(props ?? {})) {
    if (v === undefined || v === null || v === false) continue;
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (k.startsWith("--")) e.style.setProperty(k, v);
    else if (k in e && k !== "role") e[k] = v;
    else e.setAttribute(k, v === true ? "" : v);
  }
  e.append(...kids.flat(9).filter((x) => x !== undefined && x !== null && x !== false));
  return e;
}

/** Puts new contents into an element. Kids that are null or false are left out. */
export const fill = (e, ...kids) => e.replaceChildren(...kids.flat(9).filter((x) => x !== undefined && x !== null && x !== false));

/** Changes the page only where a value is new. */
export function changes() {
  let last = {};
  const put = (key, value, apply) => {
    if (last[key] !== value) apply((last[key] = value));
  };
  put.forget = () => (last = {});
  return put;
}

/** Tabs: a row of buttons, of which one shows what `draw(name)` puts into the page below. Returns how to turn to one. */
export function tabs(row, page, draw) {
  const turn = (name, focus) => {
    for (const t of row.children) {
      const on = t.textContent === name;
      t.ariaSelected = String(on);
      t.tabIndex = on ? 0 : -1;
      if (on) {
        t.scrollIntoView({ block: "nearest", inline: "center" });
        if (focus) t.focus();
      }
    }
    page.ariaLabel = name;
    fill(page, draw(name));
    page.scrollTop = 0;
  };
  row.addEventListener("keydown", (e) => {
    const all = [...row.children];
    const at = all.indexOf(document.activeElement);
    const to = { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: all.length - 1 }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    turn(all[(to + all.length) % all.length].textContent, true);
  });
  return (names, name = names[0]) => {
    row.hidden = names.length < 2;
    row.replaceChildren(...names.map((n) => h("button", { role: "tab", ariaSelected: "false", onclick: () => turn(n) }, n)));
    turn(name);
  };
}

/** Opens a dialog at its top. */
export function open(id) {
  const d = $(id);
  if (!d.open) d.showModal();
  d.scrollTop = 0;
  return d;
}

/** Asks before something that can't be undone. Resolves to whether the answer was yes. */
export function ask(title, text, yes, no = "Cancel") {
  const d = $("ask");
  $("ask-title").textContent = title;
  $("ask-text").textContent = text;
  $("ask-yes").textContent = yes;
  $("ask-no").textContent = no;
  d.returnValue = "";
  d.showModal();
  return new Promise((done) => d.addEventListener("close", () => done(d.returnValue === "yes"), { once: true }));
}

/** Shares a text or a link, or copies it where sharing isn't possible. */
export async function share(button, data) {
  if (navigator.share) return navigator.share(data).catch(() => {});
  const before = button.lastChild.textContent;
  const text = [data.text, data.url].filter(Boolean).join("\n");
  const ok = await navigator.clipboard.writeText(text).then(() => true, () => false);
  button.lastChild.textContent = ok ? "Copied" : "Could not copy";
  setTimeout(() => (button.lastChild.textContent = before), 2000);
}

/** Storage that also works where the browser keeps nothing: then it lasts until the page closes. */
const memory = new Map();
export const box = {
  get(key) {
    // What could not be written is newer than what is stored.
    if (memory.has(key)) return memory.get(key);
    try {
      return localStorage.getItem(key);
    } catch {
      return null;
    }
  },
  /** Returns whether it will still be there after the page closes. */
  set(key, value) {
    try {
      localStorage.setItem(key, value);
      memory.delete(key);
      return true;
    } catch {
      memory.set(key, value);
      return false;
    }
  },
  remove(key) {
    memory.delete(key);
    try {
      localStorage.removeItem(key);
    } catch {
      memory.set(key, null);
    }
  },
};

export const number = new Intl.NumberFormat("en");
export const clock = (s) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;
export const plural = (n, one, many = one + "s") => `${number.format(n)} ${n === 1 ? one : many}`;
