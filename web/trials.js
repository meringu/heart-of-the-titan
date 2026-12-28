// Prepared runs, from easy to hard. Each has its own hero, form, depth and omen, and its rooms are always the same.
// `id` is what progress is stored under. The texts of heroes, omens and depths come from the catalogue.

const t = (id, name, hero, form, depth, omen, seed, text) => ({ id, name, hero, form, depth, omen, seed, text });

export const TRIALS = [
  t("tinder", "Dry Tinder", "Ember", 0, 0, "ThinShells", 52018, "Shoot fire from a distance at creatures that don't last long."),
  t("garden", "Morning Garden", "Fern", 0, 0, "ThickShells", 52022, "A hero who heals. Fights take longer, but the creatures don't hit as hard."),
  t("bags", "Full Bags", "Cairn", 0, 0, "HeavyPockets", 52044, "The hero with the most health, and two relics to start with."),
  t("bells", "Bell Practice", "Knell", 0, 0, "LoudHearts", 52055, "You can ring the big bell twice as often, but it wakes the Titan every time."),
  t("errands", "Errands", "Gale", 0, 0, "ManyTasks", 52074, "A fast hero, and every fight has a goal."),
  t("waves", "Wave after Wave", "Rill", 0, 1, "IdleHands", 52087, "Your wave recharges faster, but your bubbles deal less damage."),
  t("stitch", "Needlework", "Thorn", 0, 1, "BareHands", 52080, "Your needles are stronger, but your skill takes a long time to recharge."),
  t("noon", "Moth at Noon", "Wisp", 0, 1, "QuickBlood", 52111, "You're faster, but so is everything chasing you."),
  t("fan", "Three Flames", "Ember", 1, 2, "Crowds", 52109, "Three flames at once, and plenty of creatures to hit."),
  t("anvil", "Hammer and Anvil", "Cairn", 1, 2, "Giants", 52132, "Slow, heavy punches against a few very big creatures."),
  t("paper", "Paper Bird", "Gale", 1, 2, "GlassBones", 52151, "You throw feathers from a distance. Don't get hit, you don't have much health."),
  t("tide", "Spring Tide", "Rill", 1, 3, "LoudHearts", 52163, "Your attacks push creatures around, and your whirlpool charges twice as fast."),
  t("silver", "Silver Ringing", "Knell", 1, 3, "ShallowSleep", 52163, "The Titan wakes up fast, but you get a relic at every stage."),
  t("hawk", "Hawk at Night", "Wisp", 1, 3, "ClosedDoors", 52172, "One powerful light, and no idea what's behind the next door."),
  t("burr", "Close Work", "Thorn", 1, 4, "PackedChests", 52186, "You have to get close, but relics come in pairs."),
  t("embers", "Slow Burn", "Ember", 2, 4, "NoRest", 52197, "Your fireballs explode after a second, and there's nowhere to rest until you beat a boss."),
  t("rampart", "The Rampart", "Cairn", 2, 5, "HalfAwake", 52204, "The Titan starts out half awake."),
  t("orchard", "Night Orchard", "Fern", 2, 5, "ClosedDoors", 52232, "Your seeds grow and shoot for you, but the doors don't say what's behind them."),
  t("cyclone", "Eye of the Storm", "Gale", 2, 6, "Crowds", 52220, "Every dash ends in a spin, and the rooms are packed."),
  t("banks", "Both Banks", "Rill", 2, 7, "UneasyGround", 52235, "Your waves go both ways, and the ground is dangerous everywhere."),
  t("briar", "Briar Patch", "Fern", 1, 2, "DryWounds", 52136, "You can't heal during fights, only between them."),
  t("iron", "Iron and Giants", "Knell", 2, 8, "Giants", 52264, "Your bell attracts big creatures and keeps on ringing."),
  t("deaths", "Death's-head", "Wisp", 2, 10, "GlassBones", 52253, "You explode wherever you land, so jump right into the middle of them."),
  t("needle", "The Last Needle", "Thorn", 2, 12, "ShallowSleep", 52270, "Not much health, twelve extra rules, and a Titan that wakes up fast."),
];

/** So many can be played before the ones ahead of them are finished. */
export const AHEAD = 3;
export const pays = (n) => 20 + 10 * Math.floor(n / 8);
export const trial = (id) => TRIALS.find((t) => t.id === id);
/** How many are open when this many are finished. */
export const openTrials = (finished) => Math.min(finished + AHEAD, TRIALS.length);
