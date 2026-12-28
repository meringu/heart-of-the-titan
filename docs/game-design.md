# Heart of the Titan: design

A Titan has fallen across the land. It is not dead. One to three small heroes climb in through its cracked shell and go down
through its body to stop the heart before it wakes. A run takes about 15 to 20 minutes, on a phone, with one thumb.

## The loop

1. A room fills with creatures in waves. Drag to walk, let go to attack, flick or tap for the skill, gold button for the
   ultimate. Walking gives up an attack, so every moment is a choice between dodging and hitting.
2. When the room is clear, each hero chooses one of three things: usually a gift from a spirit.
3. Two or three doors show what is behind them. Whoever stands in one decides for everybody.
4. After five rooms a world ends with its boss. Four worlds: Shell, Lungs, Gut, Heart.

Everything dangerous is drawn on the ground before it lands. No damage comes without a warning.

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

Striking a nerve (a glowing knot in some rooms) pays marrow and raises it. Resting rooms offer to heal, to improve a gift or
to calm the Titan, one of the three.

After three minutes in one room creatures hit 2% harder every second, and after six minutes nobody can be
helped up, so no fight lasts for ever.

## Heroes

Eight heroes, three forms each. A form changes how the attack or the skill works. `sim/src/heroes.rs`.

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

40 relics with one effect each, from elites, bosses, events and the merchant. Events ask a question with a price. Memories are short
pieces of what happened to the Titan; all of them together open the second ending.

## Between runs

Echoes are earned by going deep. They buy heroes, forms and talents. A win opens the next depth, up to 20, each with one more
rule against you. Feats are single things to do once. The daily run gives everyone the same Titan, heroes and depth.

## Rules for the rules

`sim` is the same on every phone: whole numbers, one seeded source of chance, no hash maps, no clock. All text about gifts,
relics, foes and events lives beside its numbers in `sim`, and the page asks for it, so the two can't disagree.
