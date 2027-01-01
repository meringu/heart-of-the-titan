# Heart of the Titan

A dungeon run for phones, for one to three players, about 15 minutes. A Titan has fallen and isn't dead. Climb down through
its shell, its lungs and its gut, and stop the heart before it wakes. Play at https://heart-of-the-titan.henare.dev, alone,
with bots or with friends.

- **One thumb.** Drag to walk, let go to attack, flick or tap to use the skill, star button for the ultimate. On a
  computer: WASD, click or Space, E, and 1 to 8 for cards.
- **The Titan sleeps.** Fighting time and nerves wake it, and each of five stages makes the way down harder.
- **Runs differ.** 8 heroes with 3 forms and 6 arts each, 80 gifts from 8 spirits, 28 bonds between them, 60 relics,
  8 bosses, 32 events and 20 depths. An omen gives each run a rule of its own, some fights have a goal, and the ground of
  each world has a danger of its own.
- **More than one way to play.** The daily run has the same rooms for everyone, and 24 trials each set the hero, the depth
  and the omen.
- **No game server.** Public [Nostr](https://nostr.com) relays introduce the phones to each other, and after that they
  connect directly with WebRTC. Some mobile networks block direct connections; Wi-Fi nearly always works. Players in a
  room can see each other's IP address.

[docs/game-design.md](docs/game-design.md) describes the design.

## How it works

| Where | What |
| --- | --- |
| `sim/src/sim.rs`, `harm.rs`, `minds.rs`, `run.rs` | The rules: 20 ticks a second, whole numbers only, one seeded source of chance |
| `sim/src/heroes.rs`, `arts.rs`, `gifts.rs`, `foes.rs`, `omens.rs`, `goals.rs`, `hazards.rs`, `events.rs`, `feats.rs` | Everything there is, with its numbers and its texts |
| `sim/src/rooms.rs` | Rooms grown from circles, and the ways creatures walk in them |
| `sim/src/bot.rs` | Bots. They are part of the rules, so every phone works out the same moves |
| `sim/src/net.rs` | Keeps phones in step. One leads and numbers everyone's inputs; all play the same frames |
| `src/world.rs`, `creatures.rs`, `beasts.rs`, `props.rs`, `shapes.rs` | Every model, made in code from flat triangles. There are no art files |
| `src/story.rs` | The opening, which plays on the first visit, and the two endings. `story/memories.rs` has one scene for each memory |
| `src/moving.rs` | Writes everything that moves into buffers that stay, because phones stutter when buffers come and go |
| `src/look/` | Shaders: light for each world, veins that pulse with the heartbeat, warnings on the ground |
| `src/game.rs`, `sparks.rs` | Turns the state of a run into animation, particles and sounds |
| `src/hud.rs`, `catalog.rs` | What the page is told: the state of the run, and all texts |
| `web/` | The page: menus, captions, touch controls, cards, rooms, saving, and sound made from tones and noise |

When a phone leaves or locks, a bot plays its hero. When it comes back it gets the list of all inputs so far and plays
them at full speed until it has caught up. If the leader leaves, the next phone carries on from the longest list. A saved
run is the same list.

`sim` must stay deterministic: no floating-point numbers, no hash maps, no clock.

The page starts with the best picture and lowers it by itself when frames take too long: fewer dots first, then one quality lower. It remembers what the phone could do, and tries one better after two weeks. `?quality=0` to `3` sets it by hand.

## Development

Needs [Rust](https://rustup.rs) and [Trunk](https://trunkrs.dev).

```sh
trunk serve                          # play it at localhost:8080
cargo test --release -p sim          # rules, bots and lost connections
tests/balance.sh                     # bots play whole runs; prints how often each hero wins
node tests/page.cjs                  # the page alone, with a stand-in for the game; needs Playwright. 1/4 runs a quarter
trunk build && node tests/touch.cjs  # thumb controls
node tests/loading.cjs               # starts however slowly each file arrives; try it on a release build too
node tests/smooth.cjs                # nothing large is made anew while playing
node tests/session.cjs               # every hero can be seen after all scenes and looks
node tests/rooms.cjs local           # a run between two pages
node tests/rooms.cjs real            # the same through the public relays
```
