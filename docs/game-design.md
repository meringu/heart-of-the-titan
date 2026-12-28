# Heart of the Titan: design

A Titan has fallen across the land. It is not dead. One to three small heroes climb in through its cracked shell and go down
through its body to stop the heart before it wakes. A run takes about 13 to 19 minutes, on a phone, with one thumb.

## The loop

1. A room fills with creatures in waves. Drag to walk, let go to attack, flick or tap for the skill, gold button for the
   ultimate. Walking gives up an attack, so every moment is a choice between dodging and hitting.
2. When the room is clear, each hero chooses one of three things: usually a gift from a spirit. Whoever wants none of them
   turns them down for 15 marrow.
3. Two or three doors show what is behind them, and the goal of the fight if it has one. Whoever stands in one decides for
   everybody.
4. After five rooms a world ends with its boss. Four worlds: Shell, Lungs, Gut, Heart.

Everything dangerous is drawn on the ground before it lands. No damage comes without a warning.

A run begins in a small entrance at the foot of the rope, without creatures. The omens wait a few steps ahead: the leader
takes one of two for everyone. Then a spirit waits a few steps further with everyone's first gift, and then the door opens.
Nothing covers the screen before a hero has walked. When a person has waited 45 seconds for somebody else's choice, the first
card is taken for whoever is still choosing; the count begins again once the omen is known.

A player's very first run has no omen, and nothing to choose in the entrance. Its first room has two waves of a few slow
creatures that hit for half. The first gift comes after them, then that room's reward. The second room is a fight without a goal
or a hazard. From there on it is a run like any other.

## Omens

One rule for the whole run. Each gives something and takes something: Glass Bones is 30% more damage for 30% less health,
Closed Doors hides what is behind the doors and makes every gift one rarity better, Two Voices lets only two spirits in.
There are 20. The omen is on screen for the whole run, and its two halves are listed apart. `sim/src/omens.rs`.

## Goals

From the first door on, a third of the fights ask for something else than taking down every wave. The door shows which.

| Goal | What to do | What it pays |
| --- | --- | --- |
| Hold the circle | Stand in the circle for 24 seconds in all. It empties while nobody is in it | The creatures leave at once |
| Break the nests | Break three nests that hatch creatures | No more waves |
| Walk with the light | Keep creatures away from a climber who crosses the room | 20 marrow, or 60 if nothing hit the light |
| Catch it | Catch the creature that runs away within 35 seconds | 40 marrow and a better gift |
| Keep it quiet | Clear the room with few hits. Being hit counts as 5 | The Titan sleeps 13% deeper |

Missing a goal costs nothing but the prize. `sim/src/goals.rs`.

## Hazards

From the second room on, half the fights without a boss have ground that does something by itself. It hurts creatures as well,
so it is a weapon for whoever leads them there.

| World | Hazard |
| --- | --- |
| Shell | Loose plates crack underfoot, fall a second later and come back after 4 seconds |
| Lungs | Wind pushes everyone and every shot one way, then the other |
| Gut | Pools of acid grow and shrink. A line shows how far they come |
| Heart | A ring with two gaps runs out from the middle every 13 seconds |

`sim/src/hazards.rs`.

## Waking

The Titan's sleep is the clock, from 0 to 100%. Time and noise raise it. Every 20% it reaches a new stage, and stays there until
something calms it:

| Stage | What changes |
| --- | --- |
| Asleep | Nothing |
| Stirring | Creatures are 8% faster |
| Restless | One more creature in every wave; the ground shakes loose stones |
| Waking | Creatures hit 20% harder; elites come more often |
| Awake | Antibodies hunt the heroes in every fight: new ones keep coming, at most two more than there are heroes at a time |

Striking a nerve (a glowing knot in some rooms) pays each hero 45 marrow and wakes the Titan by 6%. Resting rooms offer to heal, to improve a gift or
to calm the Titan, one of the three.

After three minutes in one room creatures hit 2% harder every second, and after six minutes nobody can be
helped up, so no fight lasts for ever.

## Heroes

Eight heroes, three forms each. A form changes how the attack or the skill works. `sim/src/heroes.rs`.

## Arts

An art changes what a hero does, not how much: a fireball that throws sparks, a second dash, a bell that pulls creatures to
it. Each hero has six and holds at most four. Some work with certain forms only. Everyone learns the first in the third room,
and each later world has one door to another. A hero who can't learn more gets 60 marrow instead. `sim/src/arts.rs`.

## Creatures

Eight kinds in each world. The first three worlds have two bosses each, of which a run meets one; the last has the Warden
half way and the Heart at the end.
Each kind asks for something of its own: a Clam can only be hurt well while it is open, a Pilferer takes marrow and runs, a
Moulter leaves an egg, a Drummer makes the others attack together. `sim/src/foes.rs`.

## Gifts

Eight spirits live in the Titan, each with ten gifts: one for the attack, the skill, the ultimate and walking (a hero holds
one spirit's gift in each of these four places), five that are always on, and a legend that asks for four others of the same
spirit. Each pair of spirits has a bond, 28 in all, which asks for two gifts of both. `sim/src/gifts.rs`.

| Spirit | Does |
| --- | --- |
| Cinder | Burn: a pool of damage that comes out over time |
| Rime | Chill: slows, and freezes at 100 |
| Storm | Lightning that jumps between creatures |
| Rot | Venom: stacks that all tick together, and pass on at death |
| Bone | Shield |
| Blood | Raw damage, critical hits and drinking |
| Swarm | Grubs that fight for you |
| Hush | Echoes: hits that land again. Quiet |

## Relics, events, memories

60 relics with one effect each, from elites, bosses, events and the merchant. 32 events ask a question with
a price, and some come back later in the run to what was answered. There are 24 memories,
each a short scene of what happened to the Titan. The first relic of a run brings one, the bosses of the first three worlds
each leave one, and some events have one. Alone, the run waits while the scene plays. With friends it shows as a text. The
Book plays them again. All of them together open the second ending.

## Between runs

Echoes are earned by going deep. They buy heroes, forms and talents. A win opens the next depth, up to 20, each with one more
rule against you. Feats are single things to do once. The daily run gives everyone the same Titan, heroes, depth and omen.

## Words

Texts sound like a person explaining the game to a friend: short, with contractions, and with the words players know (deal
damage, kill, cooldown, upgrade, unlock). They say "you", and say exactly what happens. `tests/page.cjs` looks for stiff
wording.

## Rules for the rules

`sim` is the same on every phone: whole numbers, one seeded source of chance, no hash maps, no clock. All text about gifts,
relics, foes and events lives beside its numbers in `sim`, and the page asks for it, so the two can't disagree.
