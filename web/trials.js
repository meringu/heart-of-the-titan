// Prepared runs, from easy to hard. Each has its own hero, form, depth and omen, and its rooms are always the same.
// `id` is what progress is stored under. The texts of heroes, omens and depths come from the catalogue.

const t = (id, name, hero, form, depth, omen, seed, text) => ({ id, name, hero, form, depth, omen, seed, text });

export const TRIALS = [
  t("tinder", "Dry Tinder", "Ember", 0, 0, "ThinShells", 52018, "Fire from far away against creatures that break quickly."),
  t("garden", "Morning Garden", "Fern", 0, 0, "ThickShells", 52022, "A hero who heals, and long fights that hit softly."),
  t("bags", "Full Bags", "Cairn", 0, 0, "HeavyPockets", 52044, "The hero with the most health, and two relics from the start."),
  t("bells", "Bell Practice", "Knell", 0, 0, "LoudHearts", 52055, "The big bell comes twice as often, and each time the Titan hears it."),
  t("errands", "Errands", "Gale", 0, 0, "ManyTasks", 52074, "A fast hero, and a goal in every fight."),
  t("waves", "Wave after Wave", "Rill", 0, 1, "IdleHands", 52087, "The wave is ready sooner, and the bubbles do less."),
  t("stitch", "Needlework", "Thorn", 0, 1, "BareHands", 52080, "One strong stream of needles. The skill is for emergencies."),
  t("noon", "Moth at Noon", "Wisp", 0, 1, "QuickBlood", 52111, "Everything is faster: the moth, and what hunts it."),
  t("fan", "Three Flames", "Ember", 1, 2, "Crowds", 52109, "Flames in a fan, and rooms full enough for them."),
  t("anvil", "Hammer and Anvil", "Cairn", 1, 2, "Giants", 52132, "Slow, wide blows against few and large creatures."),
  t("paper", "Paper Bird", "Gale", 1, 2, "GlassBones", 52151, "Feathers from far away, thrown by a hero who falls quickly."),
  t("tide", "Spring Tide", "Rill", 1, 3, "LoudHearts", 52163, "Attacks that push creatures together, and a whirlpool twice as often."),
  t("silver", "Silver Ringing", "Knell", 1, 3, "ShallowSleep", 52163, "The Titan wakes early, and every stage pays a relic."),
  t("hawk", "Hawk at Night", "Wisp", 1, 3, "ClosedDoors", 52172, "One strong light, and doors you open to find out."),
  t("burr", "Close Work", "Thorn", 1, 4, "PackedChests", 52186, "Needles from close by, and relics in pairs."),
  t("embers", "Slow Burn", "Ember", 2, 4, "NoRest", 52197, "Fireballs that wait a second, and one long way from boss to boss."),
  t("rampart", "The Rampart", "Cairn", 2, 5, "HalfAwake", 52204, "The Titan is restless from the first room."),
  t("orchard", "Night Orchard", "Fern", 2, 5, "ClosedDoors", 52232, "Seeds that take root and shoot behind doors that keep still."),
  t("cyclone", "Eye of the Storm", "Gale", 2, 6, "Crowds", 52220, "A whirl for the fullest rooms there are."),
  t("banks", "Both Banks", "Rill", 2, 7, "UneasyGround", 52235, "Waves run both ways over ground that hurts creatures most."),
  t("briar", "Briar Patch", "Fern", 1, 2, "DryWounds", 52136, "Health comes back between fights only."),
  t("iron", "Iron and Giants", "Knell", 2, 8, "Giants", 52264, "The bell draws large creatures close and keeps ringing."),
  t("deaths", "Death's-head", "Wisp", 2, 10, "GlassBones", 52253, "Each blink bursts where you land, right among them."),
  t("needle", "The Last Needle", "Thorn", 2, 12, "ShallowSleep", 52270, "The hero with the least health, twelve rules, and a Titan that wakes fast."),
];

/** So many can be played before the ones ahead of them are finished. */
export const AHEAD = 3;
export const pays = (n) => 20 + 10 * Math.floor(n / 8);
export const trial = (id) => TRIALS.find((t) => t.id === id);
/** How many are open when this many are finished. */
export const openTrials = (finished) => Math.min(finished + AHEAD, TRIALS.length);
