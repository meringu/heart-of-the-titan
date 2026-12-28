// Checks the page around the game with a stand-in for the game. Needs Playwright, and no build.
//   node tests/page.cjs                  everything, in four processes at once
//   node tests/page.cjs 2/4              one of these four parts
//   node tests/page.cjs - <name>         the checks of that name
//   node tests/page.cjs <folder> [name]  pictures of the screens of that name
const fs = require("fs");
const { spawn } = require("child_process");
const [first, name] = process.argv.slice(2);

const SMALL = [[360, 640], [390, 844]], WIDE = [[844, 390], [1280, 800]];
const PARTS = [
  (c, s) => s.screens(SMALL),
  (c, s) => s.screens(WIDE),
  async (c) => { for (const check of [c.thumbs, c.keys, c.paying, c.buying, c.daily, c.browser, c.tales]) await check(); },
  async (c) => { for (const check of [c.words, c.tables, c.friends, c.more, c.speed]) await check(); },
];

async function all() {
  const codes = await Promise.all(PARTS.map((_, i) => new Promise((done) => {
    spawn(process.execPath, [__filename, `${i + 1}/${PARTS.length}`], { stdio: "inherit" }).on("exit", (code) => done(code ?? 1));
  })));
  process.exit(codes.some(Boolean) ? 1 : 0);
}

async function some() {
  const kit = require("./page-kit.cjs"), checks = require("./page-checks.cjs"), screens = require("./page-screens.cjs");
  try {
    kit.b.at = await kit.chromium.launch();
    const part = /^([1-9])\/4$/.exec(first)?.[1];
    if (part) await PARTS[part - 1](checks, screens);
    else if (first === "-") for (const [n, check] of Object.entries(checks)) n.match(name ?? "") && (await check());
    else {
      fs.mkdirSync(first, { recursive: true });
      await screens.screens(kit.SIZES, name, first);
    }
    kit.assert.deepEqual([...new Set(kit.errors)], [], "errors in the page");
    process.exit(0);
  } catch (e) {
    console.error(e.message ?? e, [...new Set(kit.errors)]);
    process.exit(1);
  }
}

if (first) some();
else all();
