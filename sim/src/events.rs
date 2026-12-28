//! Things that happen in rooms without a fight, and the memories.

/// What a choice does. Amounts are in health percent, marrow, or thousandths of the way to waking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Outcome {
    Nothing,
    Heal(i32),
    Hurt(i32),
    /// More health for the rest of the run, in points. Can be below zero.
    Life(i32),
    Marrow(i32),
    Wake(i32),
    Relic,
    /// A choice of gifts from one spirit.
    Gifts,
    /// A choice of gifts that are at least rare.
    RareGifts,
    /// Improves a gift by chance.
    Improve,
    /// Loses a gift by chance.
    LoseGift,
    Memory,
    /// Creatures come, and a relic after them.
    Ambush,
    /// More damage for the rest of the run, in percent.
    Might(i32),
    /// A choice of arts.
    Art,
    /// Another event of this run remembers it.
    Mark(u8),
}

pub struct Choice {
    pub name: &'static str,
    pub text: &'static str,
    pub does: &'static [Outcome],
    /// Marrow it costs.
    pub price: i32,
}

pub struct EventInfo {
    pub name: &'static str,
    pub text: &'static str,
    /// The world it is in, or 9 for all.
    pub world: u8,
    /// Only after a choice in the same run that left this mark. 0 for all others.
    pub after: u8,
    pub choices: &'static [Choice],
}

const fn c(name: &'static str, text: &'static str, does: &'static [Outcome], price: i32) -> Choice {
    Choice { name, text, does, price }
}

use Outcome::*;

/// What later events remember.
const EGG: u8 = 1;
const ROPE: u8 = 2;
const KNOCK: u8 = 3;
const SPIRITS: u8 = 4;
const TOLL: u8 = 5;
const LAMP: u8 = 6;

const LEAVE: Choice = c("Walk on", "Nothing happens", &[Nothing], 0);

pub const EVENTS: &[EventInfo] = &[
    EventInfo {
        name: "A drip of gold",
        text: "Golden sap is dripping from a crack in the wall. It smells sweet.",
        world: 0,
        after: 0,
        choices: &[
            c("Drink", "Heal 40% of your health", &[Heal(40)], 0),
            c("Fill a bottle", "50 marrow", &[Marrow(50)], 0),
            c("Push your arm in", "Get a relic. Lose 25% of your health", &[Relic, Hurt(25)], 0),
        ],
    },
    EventInfo {
        name: "Bird's nest",
        text: "There's an old bird's nest in this crack. One egg is still in it, and it's warm.",
        world: 0,
        after: 0,
        choices: &[
            c("Keep it warm", "+60 health for this run", &[Life(60), Mark(EGG)], 0),
            c("Eat it", "Heal 60% of your health", &[Heal(60)], 0),
            LEAVE,
        ],
    },
    EventInfo {
        name: "Daylight",
        text: "You can see the sky through a hole in the shell. It's windy out there.",
        world: 0,
        after: 0,
        choices: &[
            c("Close the hole", "Calms the Titan by 12%", &[Wake(-120)], 0),
            c("Rest in the sun", "Heal 30% of your health and upgrade a random gift. Wakes the Titan by 4%", &[Heal(30), Improve, Wake(40)], 0),
        ],
    },
    EventInfo {
        name: "The first climbers",
        text: "Someone left two rucksacks and a rope here. They look like they've been here for years.",
        world: 0,
        after: 0,
        choices: &[
            c("Look through the bags", "A memory and 30 marrow", &[Memory, Marrow(30)], 0),
            c("Take the rope", "Get a relic. Wakes the Titan by 9%", &[Relic, Wake(90), Mark(ROPE)], 0),
        ],
    },
    EventInfo {
        name: "A held breath",
        text: "The wind has stopped. The Titan is holding its breath.",
        world: 1,
        after: 0,
        choices: &[
            c("Wait too", "Calms the Titan by 14%", &[Wake(-140)], 0),
            c("Shout", "Pick a gift, rare or better. Wakes the Titan by 10%", &[RareGifts, Wake(100)], 0),
        ],
    },
    EventInfo {
        name: "Hanging lights",
        text: "Hundreds of tiny lights hang from the ceiling on threads. They turn to look at you.",
        world: 1,
        after: 0,
        choices: &[
            c("Touch one", "Pick a gift from a spirit", &[Gifts], 0),
            c("Swallow one", "+8% damage for this run. You have 60 less health", &[Might(8), Life(-60)], 0),
            LEAVE,
        ],
    },
    EventInfo {
        name: "Someone breathing",
        text: "You can hear someone breathing behind the wall.",
        world: 1,
        after: 0,
        choices: &[
            c("Cut the wall open", "Fight for a relic", &[Ambush], 0),
            c("Knock", "A memory", &[Memory, Mark(KNOCK)], 0),
        ],
    },
    EventInfo {
        name: "A whale's rib",
        text: "A whale's rib lies across the room. It's as long as a ship, and someone has carved pictures into it.",
        world: 2,
        after: 0,
        choices: &[
            c("Break off a piece", "+100 health for this run. Lose 20% of your health", &[Life(100), Hurt(20)], 0),
            c("Read the carvings", "A memory", &[Memory], 0),
            c("Dig out the marrow", "70 marrow", &[Marrow(70)], 0),
        ],
    },
    EventInfo {
        name: "The swallowed house",
        text: "There's a whole house down here. The door is shut, and a lamp is on inside.",
        world: 2,
        after: 0,
        choices: &[
            c("Go in and sleep", "Heal to full. Wakes the Titan by 8%", &[Heal(100), Wake(80)], 0),
            c("Search it", "Get a relic. Wakes the Titan by 3%", &[Relic, Wake(30)], 0),
            c("Knock and wait", "A memory", &[Memory], 0),
        ],
    },
    EventInfo {
        name: "Acid bath",
        text: "You drop a pebble in the pool. It fizzes, and comes out shiny.",
        world: 2,
        after: 0,
        choices: &[
            c("Dip your weapon", "+10% damage for this run. Lose 30% of your health", &[Might(10), Hurt(30)], 0),
            c("Throw in a gift", "Lose a random gift, then pick a new one that's rare or better", &[LoseGift, RareGifts], 0),
            LEAVE,
        ],
    },
    EventInfo {
        name: "The small heart",
        text: "A second heart is beating next to a big vein. It's about the size of an apple.",
        world: 3,
        after: 0,
        choices: &[
            c("Hold it", "Calms the Titan by 16%", &[Wake(-160)], 0),
            c("Eat it", "+120 health and +8% damage for this run. Wakes the Titan by 15%", &[Life(120), Might(8), Wake(150)], 0),
            c("Listen", "A memory", &[Memory], 0),
        ],
    },
    EventInfo {
        name: "A guard asleep",
        text: "An Antibody has fallen asleep on guard duty.",
        world: 3,
        after: 0,
        choices: &[
            c("Take its shield", "Fight for a relic", &[Ambush], 0),
            c("Study its armour", "Upgrade a random gift", &[Improve], 0),
        ],
    },
    EventInfo {
        name: "Two spirits",
        text: "Two spirits are arguing about you. They go quiet when you walk in.",
        world: 9,
        after: 0,
        choices: &[
            c("Listen to the first one", "Pick a gift from a spirit", &[Gifts], 0),
            c("Listen to the second one", "Upgrade a random gift, twice", &[Improve, Improve], 0),
            c("Send them away", "Calms the Titan by 7%", &[Wake(-70), Mark(SPIRITS)], 0),
        ],
    },
    EventInfo {
        name: "The toll",
        text: "You come to a narrow bridge. A hand reaches up from below, palm open.",
        world: 9,
        after: 0,
        choices: &[
            c("Pay", "Buy a relic for 60 marrow", &[Relic], 60),
            c("Pay in blood", "Get a relic. Lose 35% of your health", &[Hurt(35), Relic], 0),
            c("Climb around", "Nothing happens", &[Mark(TOLL)], 0),
        ],
    },
    EventInfo {
        name: "A clean spring",
        text: "The water is so clear that you can see the bottom. Something is glinting down there.",
        world: 9,
        after: 0,
        choices: &[
            c("Drink", "Heal 50% of your health", &[Heal(50)], 0),
            c("Dive", "80 marrow. Lose 15% of your health", &[Marrow(80), Hurt(15)], 0),
        ],
    },
    EventInfo {
        name: "Marks on the wall",
        text: "Someone has been counting the days on this wall. The last mark is new.",
        world: 9,
        after: 0,
        choices: &[
            c("Read them", "A memory", &[Memory], 0),
            c("Add your own", "Pick a gift from a spirit. Lose 10% of your health", &[Gifts, Hurt(10)], 0),
        ],
    },
    EventInfo {
        name: "The egg hatches",
        text: "The egg in your pocket cracks open. A tiny bird looks up at you.",
        world: 9,
        after: EGG,
        choices: &[
            c("Take it with you", "+100 health for this run", &[Life(100)], 0),
            c("Show it the way out", "Calms the Titan by 12%", &[Wake(-120)], 0),
        ],
    },
    EventInfo {
        name: "The other end of the rope",
        text: "You find another rope just like the one you took. There's a bag tied to the end.",
        world: 9,
        after: ROPE,
        choices: &[
            c("Pull up the bag", "90 marrow", &[Marrow(90)], 0),
            c("Climb up", "Pick a gift from a spirit. Lose 10% of your health", &[Gifts, Hurt(10)], 0),
        ],
    },
    EventInfo {
        name: "Someone knocks back",
        text: "You hear three knocks from behind the wall. It's the same knock you used earlier.",
        world: 9,
        after: KNOCK,
        choices: &[
            c("Open the wall", "A climber steps out and teaches you her best move. Pick an art", &[Art], 0),
            c("Knock again", "A memory", &[Memory], 0),
        ],
    },
    EventInfo {
        name: "They are back",
        text: "The two spirits you sent away have caught up with you. They've stopped arguing.",
        world: 9,
        after: SPIRITS,
        choices: &[
            c("Listen to both", "Pick two gifts from the spirits", &[Gifts, Gifts], 0),
            c("Send them away again", "Calms the Titan by 10%", &[Wake(-100)], 0),
        ],
    },
    EventInfo {
        name: "The toll, again",
        text: "The hand from the bridge comes up through the floor. It knows you didn't pay.",
        world: 9,
        after: TOLL,
        choices: &[
            c("Pay for both crossings", "Buy two relics for 100 marrow", &[Relic, Relic], 100),
            c("Refuse", "Fight for a relic", &[Ambush], 0),
            c("Run", "Lose 15% of your health", &[Hurt(15)], 0),
        ],
    },
    EventInfo {
        name: "The climber with the lamp",
        text: "It's the climber you gave your lamp to. Her pack is full now.",
        world: 9,
        after: LAMP,
        choices: &[
            c("Take the pack", "Get a relic and 60 marrow", &[Relic, Marrow(60)], 0),
            c("Ask how she got here", "Pick an art", &[Art], 0),
        ],
    },
    EventInfo {
        name: "A climber in the dark",
        text: "A climber is sitting on a ledge in the dark. Her lamp is broken.",
        world: 0,
        after: 0,
        choices: &[
            c("Give her your spare lamp", "Costs 40 marrow. She promises to pay you back", &[Mark(LAMP)], 40),
            c("Ask what she saw", "Calms the Titan by 6%", &[Wake(-60)], 0),
        ],
    },
    EventInfo {
        name: "A loose scale",
        text: "A piece of shell the size of a door is hanging by one corner.",
        world: 0,
        after: 0,
        choices: &[
            c("Pull it off", "Get the relic stuck behind it. The crash wakes the Titan by 8%", &[Relic, Wake(80)], 0),
            c("Push it back", "Calms the Titan by 10%", &[Wake(-100)], 0),
        ],
    },
    EventInfo {
        name: "Rain through the roof",
        text: "Rain is dripping in and has left puddles all over the floor.",
        world: 0,
        after: 0,
        choices: &[
            c("Drink", "Heal 35% of your health", &[Heal(35)], 0),
            c("Look in the pools", "55 marrow", &[Marrow(55)], 0),
        ],
    },
    EventInfo {
        name: "The feather room",
        text: "The floor is knee-deep in feathers.",
        world: 1,
        after: 0,
        choices: &[
            c("Sleep in them", "Heal 60% of your health. Wakes the Titan by 5%", &[Heal(60), Wake(50)], 0),
            c("Dig through them", "70 marrow. Lose 10% of your health", &[Marrow(70), Hurt(10)], 0),
        ],
    },
    EventInfo {
        name: "A pipe out of tune",
        text: "A pipe in the wall whistles every time the Titan breathes. It's out of tune.",
        world: 1,
        after: 0,
        choices: &[
            c("Hold it shut", "Calms the Titan by 15%. Lose 15% of your health", &[Wake(-150), Hurt(15)], 0),
            c("Play on it", "Pick an art. Wakes the Titan by 8%", &[Art, Wake(80)], 0),
        ],
    },
    EventInfo {
        name: "The sunken boat",
        text: "A fishing boat has sunk in the pool. Its nets are still out.",
        world: 2,
        after: 0,
        choices: &[
            c("Pull in a net", "90 marrow. Lose 15% of your health", &[Marrow(90), Hurt(15)], 0),
            c("Read its name", "A memory", &[Memory], 0),
        ],
    },
    EventInfo {
        name: "A pot on the fire",
        text: "A pot of soup is cooking, but nobody's here.",
        world: 2,
        after: 0,
        choices: &[
            c("Eat a bowl", "Heal 70% of your health", &[Heal(70)], 0),
            c("Eat all of it", "+80 health for this run. You burp, which wakes the Titan by 5%", &[Life(80), Wake(50)], 0),
            c("Add marrow and stir", "Pay 45 marrow to upgrade a random gift, twice", &[Improve, Improve], 45),
        ],
    },
    EventInfo {
        name: "The beating wall",
        text: "The wall is beating. When you lean on it, your own heart slows down to match.",
        world: 3,
        after: 0,
        choices: &[
            c("Lean on it", "+8% damage for this run. Wakes the Titan by 6%", &[Might(8), Wake(60)], 0),
            c("Hold it still", "Calms the Titan by 18%. Lose 25% of your health", &[Wake(-180), Hurt(25)], 0),
        ],
    },
    EventInfo {
        name: "Eight masks",
        text: "Eight masks hang in a row, one for each spirit.",
        world: 3,
        after: 0,
        choices: &[
            c("Put one on", "Pick a gift, rare or better. Lose 15% of your health", &[RareGifts, Hurt(15)], 0),
            c("Take one down", "Get a relic. Wakes the Titan by 7%", &[Relic, Wake(70)], 0),
            c("Bow", "Upgrade a random gift", &[Improve], 0),
        ],
    },
    EventInfo {
        name: "Footprints",
        text: "Someone had a fight here. You can follow every step they took.",
        world: 9,
        after: 0,
        choices: &[
            c("Follow them", "Pick an art. Lose 10% of your health", &[Art, Hurt(10)], 0),
            c("Go your own way", "Upgrade a random gift", &[Improve], 0),
        ],
    },
];

/// What happened to the Titan, in order. Found one at a time.
pub const MEMORIES: [(&str, &str); 24] = [
    ("The first step", "Long before there were villages, there were Titans. They walked around the world in a long line, one behind the other."),
    ("The garden", "Every Titan had a garden growing on its back. Seeds fell off as it walked, and that's how the forests began."),
    ("The keepers", "People lived up there too. They called themselves the keepers. They looked after the garden and swept the shell."),
    ("The song", "Every evening the keepers sang. While a Titan could hear them, it walked in its sleep and never noticed what it stepped on."),
    ("Our Titan", "The Titan you're inside was the last one in the line. Her keepers called her Old Mother."),
    ("The long summer", "One year it didn't rain at all. The other Titans hurried on to find water, and Old Mother couldn't keep up."),
    ("The sea", "She came to a sea and drank it dry. She swallowed the ships and the houses on the shore too. She was asleep, so she never knew."),
    ("The people below", "The people who lived by that sea had lost everything. They climbed up to the garden, and they brought axes."),
    ("The axes", "The keepers had never had to fight anyone. Many of them died, and the song stopped halfway through."),
    ("Awake", "With no song, Old Mother woke up for the first time in ten thousand years. She looked back and saw what she had stepped on."),
    ("The turn", "So she turned around. No Titan had ever done that. The others walked on without her."),
    ("The way back", "She walked all the way back in her own footprints. She took it slowly, and lifted her feet over every roof."),
    ("The cough", "The sea creatures she had swallowed were still alive inside her. They grew, and she coughed for a whole year."),
    ("The spirits", "The keepers who died never left her. Eight of them had been the choir. They're the spirits who give you gifts."),
    ("The sisters", "Cinder lit the lamps, and her sister Rime put them out. They argued about it every day. Storm told everyone when it would rain."),
    ("The shed", "Rot and Swarm shared a shed and always argued about the door. Bone mended the shell, but left a crack for the birds."),
    ("Hush", "Hush led the choir, and she was the first to stop singing. She still thinks all of this is her fault."),
    ("The fall", "Old Mother lay down at the edge of an empty valley. She took a whole day over it, so she wouldn't crush anything."),
    ("The village", "Years later, people came to live beside her. By then nobody remembered what she was, so they just called her the Hill."),
    ("The dream", "A Titan that sleeps without the song has dreams. When Old Mother dreams about the sea, the ground shakes and roofs fall in."),
    ("The order", "When the well-digger told the village about the heart, everyone was scared. They asked you to stop it. Nobody knew she had a name."),
    ("The climbers", "You weren't the first one they sent. One climber sat down in here to listen, and never left. She's still counting the days."),
    ("The other half", "The spirits only know the song up to where it stopped. That climber wrote a new ending that tells a Titan where the roofs are."),
    ("The rest of the song", "Now you know the whole song. Old Mother hasn't heard it since the axes came. When you reach her heart, you can sing it to her."),
];

/// What a choice says. Whoever knows the whole song has no memory left to find, and gets marrow for it.
pub fn choice_text(event: u8, choice: u8, song: bool) -> String {
    let text = EVENTS[event as usize].choices[choice as usize].text;
    let pay = format!("{MEMORY_MARROW} marrow");
    if song { text.replace("A memory and 30 marrow", &format!("{} marrow", MEMORY_MARROW + 30)).replace("A memory", &pay) } else { text.to_string() }
}

/// What stands in for a memory once all are known.
pub const MEMORY_MARROW: i32 = 50;

/// The events that can come in this world after what was chosen before: those that remember something first.
pub fn events_for(world: u8, marks: &[u8], seen: &[u8]) -> Vec<u8> {
    let fits = |n: &u8| {
        let e = &EVENTS[*n as usize];
        (e.world == world || e.world == 9) && (e.after == 0 || marks.contains(&e.after)) && !seen.contains(n)
    };
    let all: Vec<u8> = (0..EVENTS.len() as u8).filter(fits).collect();
    let remember: Vec<u8> = all.iter().copied().filter(|n| EVENTS[*n as usize].after > 0).collect();
    if remember.is_empty() { all } else { remember }
}
