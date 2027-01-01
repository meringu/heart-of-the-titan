// All sounds and the music are made here from tones and noise, so there are no sound files.
import { box } from "./util.js";

const KEEP = "heart-of-the-titan/settings";
const MOST_VOICES = 30;
let ctx, sounds, music, soft, noise;
let voices = 0;

/** Both from 0 to 10. */
export const volume = { sound: 7, music: 5 };
try {
  const kept = JSON.parse(box.get(KEEP)) ?? {};
  for (const k of ["sound", "music"]) if (kept[k] >= 0 && kept[k] <= 10) volume[k] = kept[k];
} catch {}

const loud = (n) => (n / 10) ** 1.6;
export function setVolume(which, n) {
  volume[which] = n;
  box.set(KEEP, JSON.stringify(volume));
  if (ctx) (which === "sound" ? sounds : music).gain.setTargetAtTime(loud(n) * (which === "sound" ? 1 : 0.5), ctx.currentTime, 0.05);
}

/** Browsers only allow sound after a tap, so call this from one. */
export function wake() {
  if (!ctx) {
    ctx = new AudioContext({ latencyHint: "interactive" });
    const squeeze = new DynamicsCompressorNode(ctx, { threshold: -16, ratio: 5, attack: 0.004, release: 0.2 });
    squeeze.connect(ctx.destination);
    sounds = new GainNode(ctx, { gain: loud(volume.sound) });
    sounds.connect(squeeze);
    noise = ctx.createBuffer(1, ctx.sampleRate, ctx.sampleRate);
    const d = noise.getChannelData(0);
    for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    music = new GainNode(ctx, { gain: loud(volume.music) * 0.5 });
    music.connect(squeeze);
    // The music is heard through flesh: no bright top, and an echo from far walls.
    soft = new BiquadFilterNode(ctx, { type: "lowpass", frequency: 1400, Q: 0.4 });
    const echo = new DelayNode(ctx, { delayTime: 0.43, maxDelayTime: 1 });
    const back = new GainNode(ctx, { gain: 0.36 });
    soft.connect(music);
    soft.connect(echo).connect(back).connect(echo);
    back.connect(music);
  }
  if (ctx.state !== "running" && !document.hidden) ctx.resume();
}
document.addEventListener("visibilitychange", () => {
  if (ctx) document.hidden ? ctx.suspend() : ctx.resume();
});

// ---- building blocks ----

function start(source, gain, t, length, bus) {
  voices++;
  source.onended = () => voices--;
  source.connect(gain).connect(bus);
  source.start(t, ...(source.buffer ? [Math.random()] : []));
  source.stop(t + length + 0.03);
}

/** A quick start and a fall to nothing. */
function shape(t, length, loudness, attack) {
  const g = new GainNode(ctx, { gain: 0 });
  g.gain.setValueAtTime(0, t);
  g.gain.linearRampToValueAtTime(loudness, t + Math.min(attack, length / 3));
  g.gain.exponentialRampToValueAtTime(0.0001, t + length);
  return g;
}

function tone(type, from, to, length, v, delay = 0, bus = sounds, attack = 0.008) {
  if (voices >= MOST_VOICES || v < 0.004) return;
  const t = ctx.currentTime + delay;
  const o = new OscillatorNode(ctx, { type, frequency: from });
  o.frequency.setValueAtTime(from, t);
  if (to !== from) o.frequency.exponentialRampToValueAtTime(Math.max(to, 1), t + length);
  start(o, shape(t, length, v, attack), t, length, bus);
}

function hiss(type, from, to, length, v, q = 1, delay = 0, bus = sounds) {
  if (voices >= MOST_VOICES || v < 0.004) return;
  const t = ctx.currentTime + delay;
  const s = new AudioBufferSourceNode(ctx, { buffer: noise, loop: true });
  const f = new BiquadFilterNode(ctx, { type, frequency: from, Q: q });
  f.frequency.setValueAtTime(from, t);
  f.frequency.exponentialRampToValueAtTime(to, t + length);
  const g = shape(t, length, v, 0.012);
  f.connect(g).connect(bus);
  voices++;
  s.onended = () => voices--;
  s.connect(f);
  s.start(t, Math.random());
  s.stop(t + length + 0.03);
}

const chord = (notes, v, step = 0.07, length = 0.5, type = "triangle") => notes.forEach((n, i) => tone(type, n, n, length, v, i * step));
/** Metal: tones that don't fit together. */
const bell = (n, v, length = 1.4) => [1, 2.4, 3.9, 5.3].forEach((k, i) => tone("sine", n * k, n * k * 0.998, length / (1 + i * 0.6), v / (1 + i * 1.3)));
const thud = (n, length, v, delay = 0) => tone("sine", n, n * 0.4, length, v, delay);

// ---- the game's sounds ----

const SOUNDS = {
  swing: (v) => hiss("bandpass", 800, 2400, 0.13, v * 0.45, 1.2),
  "shoot-ember": (v) => (hiss("bandpass", 1400, 500, 0.16, v * 0.4), tone("sine", 520, 240, 0.12, v * 0.28)),
  "shoot-cairn": (v) => (thud(150, 0.12, v * 0.5), hiss("lowpass", 700, 200, 0.1, v * 0.4)),
  "shoot-fern": (v) => tone("sine", 700, 1250, 0.09, v * 0.35),
  "shoot-gale": (v) => hiss("bandpass", 2200, 3800, 0.08, v * 0.45, 3),
  "shoot-rill": (v) => (tone("sine", 380, 900, 0.11, v * 0.35), tone("sine", 620, 1300, 0.07, v * 0.15, 0.04)),
  "shoot-knell": (v) => bell(330, v * 0.28, 0.7),
  "shoot-wisp": (v) => tone("sine", 1250, 1650, 0.1, v * 0.2),
  "shoot-thorn": (v) => (hiss("highpass", 3200, 5200, 0.05, v * 0.28), tone("triangle", 900, 500, 0.05, v * 0.18)),
  "cast-ember": (v) => (hiss("bandpass", 500, 2200, 0.35, v * 0.65), tone("sawtooth", 140, 320, 0.25, v * 0.13)),
  "cast-cairn": (v) => (hiss("lowpass", 300, 900, 0.45, v * 0.75), tone("sine", 70, 120, 0.4, v * 0.7)),
  "cast-fern": (v) => chord([587, 740, 880], v * 0.26, 0.035, 0.3),
  "cast-gale": (v) => hiss("bandpass", 700, 4200, 0.28, v * 0.75, 2),
  "cast-rill": (v) => (hiss("lowpass", 400, 1800, 0.6, v * 0.7), tone("sine", 220, 420, 0.4, v * 0.25)),
  "cast-knell": (v) => bell(220, v * 0.45, 1.6),
  "cast-wisp": (v) => (tone("sine", 1800, 500, 0.2, v * 0.28), chord([988, 1319], v * 0.14, 0.05, 0.4, "sine")),
  "cast-thorn": (v) => (hiss("bandpass", 1500, 900, 0.3, v * 0.45, 4), [0.2, 0.24, 0.28].forEach((d) => hiss("highpass", 3400, 5200, 0.05, v * 0.3, 1, d))),
  "ult-ember": (v) => (hiss("bandpass", 3000, 300, 1.0, v * 0.6), tone("sawtooth", 500, 90, 0.95, v * 0.14)),
  "ult-cairn": (v) => (tone("sine", 60, 30, 0.9, v), hiss("lowpass", 900, 90, 0.8, v)),
  "ult-fern": (v) => chord([392, 494, 587, 784, 988], v * 0.3, 0.06, 0.9),
  "ult-gale": (v) => [0, 0.2, 0.4, 0.6].forEach((d) => hiss("bandpass", 600, 3200, 0.3, v * 0.55, 2.5, d)),
  "ult-rill": (v) => (hiss("bandpass", 1600, 240, 1.3, v * 0.7, 1.5), tone("sine", 330, 82, 1.2, v * 0.4)),
  "ult-knell": (v) => (bell(110, v * 0.7, 2.8), thud(82, 1.0, v * 0.6)),
  "ult-wisp": (v) => (chord([415, 622, 830, 1245], v * 0.2, 0.09, 1.4, "sine"), hiss("bandpass", 4000, 700, 0.9, v * 0.2, 3)),
  "ult-thorn": (v) => [0, 0.09, 0.18, 0.27, 0.36, 0.45].forEach((d) => hiss("highpass", 2600, 5600, 0.08, v * 0.4, 1, d)),
  hit: (v) => (hiss("lowpass", 2200, 300, 0.09, v * 0.5), tone("triangle", 200, 80, 0.1, v * 0.5)),
  crit: (v) => (hiss("lowpass", 3400, 300, 0.13, v * 0.6), tone("triangle", 320, 70, 0.16, v * 0.6), tone("square", 960, 640, 0.05, v * 0.1)),
  hurt: (v) => (thud(130, 0.22, v * 0.8), hiss("lowpass", 900, 160, 0.18, v * 0.6)),
  block: (v) => (tone("triangle", 720, 540, 0.09, v * 0.35), hiss("bandpass", 1900, 1300, 0.06, v * 0.3, 4)),
  dodge: (v) => hiss("bandpass", 1500, 3200, 0.14, v * 0.3, 2),
  heal: (v) => chord([659, 988], v * 0.25, 0.05, 0.35),
  shield: (v) => (tone("triangle", 330, 440, 0.2, v * 0.3), tone("sine", 880, 880, 0.25, v * 0.12, 0.04)),
  boom: (v) => (hiss("lowpass", 2000, 70, 0.8, v * 0.9), thud(110, 0.7, v)),
  pop: (v) => (hiss("lowpass", 2800, 180, 0.24, v * 0.6), thud(170, 0.2, v * 0.5)),
  zap: (v) => (hiss("highpass", 5200, 1800, 0.1, v * 0.4), tone("sawtooth", 1500, 180, 0.1, v * 0.14)),
  freeze: (v) => (chord([1568, 2093, 2637], v * 0.13, 0.03, 0.4, "sine"), hiss("highpass", 6000, 3000, 0.2, v * 0.2)),
  "foe-shot": (v) => tone("triangle", 330, 180, 0.12, v * 0.35),
  "foe-warn": (v) => tone("sine", 190, 270, 0.2, v * 0.35),
  "foe-down": (v) => (hiss("lowpass", 1500, 160, 0.2, v * 0.5), tone("triangle", 260, 60, 0.2, v * 0.4)),
  "elite-down": (v) => (SOUNDS.boom(v * 0.6), chord([330, 392, 523], v * 0.25, 0.08, 0.6)),
  "boss-down": (v) => (SOUNDS.boom(v), thud(55, 1.8, v * 0.9, 0.15), chord([262, 330, 392, 523, 659], v * 0.28, 0.16, 1.6)),
  appear: (v) => tone("sine", 90, 240, 0.28, v * 0.4),
  hatch: (v) => [0, 0.06].forEach((d) => tone("triangle", 480, 860, 0.07, v * 0.3, d)),
  bell: (v) => bell(294, v * 0.45, 1.5),
  ring: (v) => tone("sine", 140, 90, 0.7, v * 0.5),
  gust: (v) => hiss("bandpass", 260, 900, 0.9, v * 0.7, 0.8),
  down: (v) => (tone("triangle", 440, 60, 0.7, v * 0.55), hiss("lowpass", 1500, 110, 0.6, v * 0.5)),
  up: (v) => chord([330, 440, 659], v * 0.3, 0.08, 0.5),
  clear: (v) => chord([294, 440, 587], v * 0.32, 0.1, 1.1),
  enter: (v) => (hiss("lowpass", 200, 700, 0.6, v * 0.5), thud(80, 0.5, v * 0.5)),
  door: (v) => (hiss("lowpass", 500, 140, 0.5, v * 0.6), tone("sine", 98, 65, 0.5, v * 0.5)),
  take: (v) => chord([440, 659, 880], v * 0.28, 0.05, 0.7),
  marrow: (v) => [0, 0.05].forEach((d, i) => tone("triangle", 1180 + i * 390, 1180 + i * 390, 0.09, v * 0.18, d)),
  stage: (v) => (tone("sawtooth", 58, 44, 1.6, v * 0.3), hiss("lowpass", 260, 80, 1.6, v * 0.8), tone("sine", 87, 58, 1.8, v * 0.6)),
  calm: (v) => chord([523, 440, 349], v * 0.22, 0.18, 1.3, "sine"),
  memory: (v) => chord([392, 587, 494, 784], v * 0.2, 0.22, 1.8, "sine"),
  win: (v) => chord([196, 294, 392, 494, 587, 784], v * 0.3, 0.17, 2.2),
  lose: (v) => (chord([294, 262, 233, 196], v * 0.28, 0.3, 1.5), thud(65, 1.6, v * 0.7, 0.9)),
  boss: (v) => (tone("sawtooth", 65, 49, 1.8, v * 0.3), thud(98, 1.4, v * 0.8), tone("sine", 131, 123, 1.8, v * 0.3, 0.1)),
  phase: (v) => (hiss("lowpass", 1200, 120, 0.8, v * 0.7), tone("sawtooth", 110, 55, 0.9, v * 0.25)),
  // The Titan's heart: the valves close one after the other, the second one shorter and higher.
  beat: (v) => {
    thud(68, 0.3, v * 0.95);
    hiss("lowpass", 170, 60, 0.2, v * 0.6);
    thud(84, 0.2, v * 0.6, 0.21);
    hiss("lowpass", 220, 80, 0.12, v * 0.35, 1, 0.21);
  },
  // Ground and goals.
  crack: (v) => [0, 0.07, 0.11].forEach((d, i) => (hiss("bandpass", 2600 - i * 500, 900, 0.05, v * 0.5, 2, d), tone("triangle", 240 - i * 40, 120, 0.06, v * 0.3, d))),
  fall: (v) => (hiss("lowpass", 900, 90, 0.7, v * 0.7), thud(95, 0.6, v * 0.7, 0.05)),
  wind: (v) => (hiss("bandpass", 320, 1100, 1.5, v * 0.55, 0.9), hiss("bandpass", 900, 400, 1.6, v * 0.25, 2, 0.4)),
  tide: (v) => (hiss("lowpass", 240, 620, 1.1, v * 0.45), [0.1, 0.35, 0.6].forEach((d, i) => tone("sine", 210 + i * 60, 420 + i * 60, 0.09, v * 0.2, d))),
  drum: (v) => (thud(92, 0.45, v), hiss("lowpass", 420, 90, 0.16, v * 0.6), thud(62, 0.5, v * 0.5, 0.06)),
  goal: (v) => chord([392, 494, 587, 784], v * 0.28, 0.09, 1),
  missed: (v) => chord([330, 294, 220], v * 0.26, 0.16, 0.7),
  stolen: (v) => (tone("triangle", 1500, 700, 0.12, v * 0.25), tone("triangle", 1180, 520, 0.14, v * 0.22, 0.09)),
  web: (v) => (hiss("bandpass", 3600, 1100, 0.16, v * 0.35, 3), tone("sine", 620, 240, 0.14, v * 0.18)),
  splash: (v) => (hiss("lowpass", 2600, 380, 0.3, v * 0.5), tone("sine", 300, 640, 0.1, v * 0.22, 0.04)),
  stone: (v) => (tone("triangle", 260, 130, 0.09, v * 0.5), hiss("bandpass", 1200, 500, 0.07, v * 0.4, 2)),
  blast: (v) => (hiss("lowpass", 3000, 110, 0.5, v * 0.8), thud(140, 0.4, v * 0.8), tone("sawtooth", 180, 50, 0.2, v * 0.14)),
  veil: (v) => hiss("bandpass", 1400, 3000, 0.35, v * 0.3, 1.5),
  // The page's own.
  button: (v) => tone("sine", 480, 640, 0.06, v * 0.18),
  buy: (v) => chord([392, 523, 784], v * 0.28, 0.06, 0.6),
  ready: (v) => chord([523, 784], v * 0.26, 0.06, 0.5),
  count: (v) => tone("triangle", 1180, 1180, 0.04, v * 0.2),
};

const last = {};
export function play(name, v = 1) {
  if (!ctx || !volume.sound || ctx.state !== "running") return;
  // The same sound many times at once is only louder.
  if (ctx.currentTime - (last[name] ?? -1) < 0.045) return;
  last[name] = ctx.currentTime;
  SOUNDS[name]?.(v);
}

// ---- music ----

/** For each world: the lowest note, its scale in half tones, chords as steps of the scale, and how it moves. */
const MOODS = [
  // The Shell: wood and moss, almost friendly.
  { root: 98, scale: [0, 2, 3, 5, 7, 9, 10], chords: [0, 3, 4, 2], pace: 66, voice: "triangle", busy: 0.42, dark: 1500 },
  // The Lungs: wide, slow, high above a held breath.
  { root: 110, scale: [0, 2, 4, 6, 7, 9, 11], chords: [0, 1, 4, 1], pace: 54, voice: "sine", busy: 0.3, dark: 2000 },
  // The Gut: low, crooked, close.
  { root: 73.4, scale: [0, 1, 3, 5, 6, 8, 10], chords: [0, 1, 0, 4], pace: 60, voice: "sawtooth", busy: 0.34, dark: 800 },
  // The Heart: heavy and wide awake.
  { root: 82.4, scale: [0, 2, 3, 5, 7, 8, 11], chords: [0, 5, 3, 4], pace: 72, voice: "sawtooth", busy: 0.46, dark: 1150 },
];

let step = 0;
let next = 0;
let tension = 0;

const note = (m, degree, octave) => {
  const n = m.scale.length;
  return m.root * 2 ** (octave + Math.floor(degree / n) + m.scale[((degree % n) + n) % n] / 12);
};

/**
 * Call it with every frame: it writes down the notes of the next moment.
 * `mood` is menu, tale, peace, fight or boss, `stage` how awake the Titan is, from 0 to 4.
 */
export function playMusic(world, mood, stage) {
  if (!ctx || ctx.state !== "running" || !volume.music) return;
  const now = ctx.currentTime;
  if (next < now) next = now + 0.05;
  if (next > now + 0.25) return;
  const m = MOODS[world] ?? MOODS[0];
  const want = mood === "boss" ? 1 : mood === "fight" ? 0.6 : 0;
  tension += (want - tension) * 0.12;
  const pace = m.pace * (1 + tension * 0.42) * (1 + stage * 0.035);
  const length = 30 / pace;
  const delay = next - now;
  const at = step % 32;
  const chordRoot = m.chords[Math.floor(step / 16) % m.chords.length];
  if (step % 16 === 0) {
    soft.frequency.setTargetAtTime(m.dark * (1 + tension * 0.9 + stage * 0.12), now, 1.5);
    // Two notes that swell and go, the third one a little out of tune when the Titan is restless.
    for (const [i, d] of [0, 2, 4].entries()) {
      const n = note(m, chordRoot + d, 1) * (i === 2 ? 1 + stage * 0.0025 : 1);
      tone(m.voice, n, n, length * 17, m.voice === "sawtooth" ? 0.045 : 0.1, delay, soft, length * 5);
    }
    tone("sine", note(m, chordRoot, 0), note(m, chordRoot, 0), length * 15, 0.2, delay, soft, length * 2);
  }
  // Single notes, by chance, more of them in peace.
  if (at % 2 === 0 && Math.random() < m.busy * (mood === "tale" ? 0.45 : 1) * (1 - tension * 0.55)) {
    const d = chordRoot + [0, 2, 4, 6, 7, 9][Math.floor(Math.random() * 6)];
    tone("sine", note(m, d, 2), note(m, d, 2), 1.6, 0.07 + Math.random() * 0.05, delay, soft);
  }
  // A bass line and drums of skin, once there is a fight.
  if (tension > 0.25) {
    const line = [1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 0, 1, 1, 0];
    if (line[at % 16]) tone("triangle", note(m, chordRoot + (at % 16 === 14 ? 4 : 0), 0), note(m, chordRoot, 0), length * 1.5, 0.24 * tension, delay, soft);
    if (at % 8 === 0) tone("sine", 105, 46, 0.24, 0.42 * tension, delay, music);
    if (at % 8 === 4 || (mood === "boss" && at % 8 === 6)) hiss("lowpass", 900, 260, 0.13, 0.2 * tension, 1, delay, music);
    if (stage >= 3 && at % 2 === 1) hiss("highpass", 5000, 7000, 0.03, 0.05, 1, delay, music);
  }
  if (mood === "boss" && at % 16 === 8) tone("sawtooth", note(m, chordRoot, 0), note(m, chordRoot - 1, 0), length * 6, 0.07, delay, soft, length);
  step++;
  next += length;
}
