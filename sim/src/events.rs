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
    pub choices: &'static [Choice],
}

const fn c(name: &'static str, text: &'static str, does: &'static [Outcome], price: i32) -> Choice {
    Choice { name, text, does, price }
}

use Outcome::*;

const LEAVE: Choice = c("Walk on", "Nothing happens", &[Nothing], 0);

pub const EVENTS: &[EventInfo] = &[
    EventInfo {
        name: "A drip of gold",
        text: "Golden sap drips from a crack. It smells sweet.",
        world: 0,
        choices: &[
            c("Drink", "Heal 40% of your health", &[Heal(40)], 0),
            c("Fill a bottle", "50 marrow", &[Marrow(50)], 0),
            c("Push your arm in", "A relic, and lose 25% of your health", &[Relic, Hurt(25)], 0),
        ],
    },
    EventInfo {
        name: "Bird's nest",
        text: "Birds nest in this crack. One egg is left, and it is warm.",
        world: 0,
        choices: &[
            c("Keep it warm", "60 more health for this run", &[Life(60)], 0),
            c("Eat it", "Heal 60% of your health", &[Heal(60)], 0),
            LEAVE,
        ],
    },
    EventInfo {
        name: "Daylight",
        text: "A hole in the shell shows the sky. The wind outside is loud.",
        world: 0,
        choices: &[
            c("Close the hole", "The Titan sleeps deeper: 12%", &[Wake(-120)], 0),
            c("Rest in the sun", "Heal 30% of your health and improve a random gift. The Titan sleeps less deeply: 4%", &[Heal(30), Improve, Wake(40)], 0),
        ],
    },
    EventInfo {
        name: "The first climbers",
        text: "Two rucksacks and a rope. Whoever left them went on without them.",
        world: 0,
        choices: &[
            c("Look through them", "A memory, and 30 marrow", &[Memory, Marrow(30)], 0),
            c("Take the rope", "A relic. It makes a lot of noise: 9%", &[Relic, Wake(90)], 0),
        ],
    },
    EventInfo {
        name: "A held breath",
        text: "The wind stops. Everything here waits for the next breath.",
        world: 1,
        choices: &[
            c("Wait too", "The Titan sleeps deeper: 14%", &[Wake(-140)], 0),
            c("Shout", "Gifts that are at least rare. The Titan hears it: 10%", &[RareGifts, Wake(100)], 0),
        ],
    },
    EventInfo {
        name: "Hanging lights",
        text: "Hundreds of small lights hang from threads and turn towards you.",
        world: 1,
        choices: &[
            c("Touch one", "Gifts from a spirit", &[Gifts], 0),
            c("Swallow one", "8% more damage for this run, and 60 less health", &[Might(8), Life(-60)], 0),
            LEAVE,
        ],
    },
    EventInfo {
        name: "Someone breathing",
        text: "A second, smaller breath comes from behind the wall.",
        world: 1,
        choices: &[
            c("Cut the wall open", "A fight, and a relic after it", &[Ambush], 0),
            c("Knock", "A memory", &[Memory], 0),
        ],
    },
    EventInfo {
        name: "A whale's rib",
        text: "The Titan drank a sea once. A rib as long as a ship lies across the room.",
        world: 2,
        choices: &[
            c("Break off a piece", "100 more health for this run. Lose 20% of your health", &[Life(100), Hurt(20)], 0),
            c("Read the carvings", "A memory", &[Memory], 0),
            c("Dig out the marrow", "70 marrow", &[Marrow(70)], 0),
        ],
    },
    EventInfo {
        name: "The swallowed house",
        text: "A small house, door closed, lamp still burning.",
        world: 2,
        choices: &[
            c("Go in and sleep", "Heal all your health. The Titan sleeps less deeply: 8%", &[Heal(100), Wake(80)], 0),
            c("Search it", "A relic. The Titan sleeps less deeply: 3%", &[Relic, Wake(30)], 0),
            c("Knock and wait", "A memory", &[Memory], 0),
        ],
    },
    EventInfo {
        name: "Acid bath",
        text: "The pool takes the skin off a pebble. What is left of the pebble shines.",
        world: 2,
        choices: &[
            c("Dip your weapon", "10% more damage for this run. Lose 30% of your health", &[Might(10), Hurt(30)], 0),
            c("Throw in a gift", "Lose a random gift, then choose from gifts that are at least rare", &[LoseGift, RareGifts], 0),
            LEAVE,
        ],
    },
    EventInfo {
        name: "The small heart",
        text: "A second heart, no bigger than an apple, beats beside the great vein.",
        world: 3,
        choices: &[
            c("Hold it", "The Titan sleeps deeper: 16%", &[Wake(-160)], 0),
            c("Eat it", "120 more health and 8% more damage for this run. The Titan feels it: 15%", &[Life(120), Might(8), Wake(150)], 0),
            c("Listen", "A memory", &[Memory], 0),
        ],
    },
    EventInfo {
        name: "A guard asleep",
        text: "An Antibody stands in its niche with its eyes closed.",
        world: 3,
        choices: &[
            c("Take its shield", "A fight, and a relic after it", &[Ambush], 0),
            c("Study its armour", "Improve a random gift", &[Improve], 0),
        ],
    },
    EventInfo {
        name: "Two spirits",
        text: "Two spirits argue about you. They stop when you come closer.",
        world: 9,
        choices: &[
            c("Listen to the first", "Gifts from a spirit", &[Gifts], 0),
            c("Listen to the second", "Improve a random gift, twice", &[Improve, Improve], 0),
            c("Send them away", "The Titan sleeps deeper: 7%", &[Wake(-70)], 0),
        ],
    },
    EventInfo {
        name: "The toll",
        text: "A narrow bridge. Something under it holds up a hand.",
        world: 9,
        choices: &[
            c("Pay", "60 marrow for a relic", &[Relic], 60),
            c("Pay in blood", "Lose 35% of your health for a relic", &[Hurt(35), Relic], 0),
            c("Climb around", "Nothing happens", &[Nothing], 0),
        ],
    },
    EventInfo {
        name: "A clean spring",
        text: "Clear water. You can see the bottom, and something shines on it.",
        world: 9,
        choices: &[
            c("Drink", "Heal 50% of your health", &[Heal(50)], 0),
            c("Dive", "80 marrow, and lose 15% of your health", &[Marrow(80), Hurt(15)], 0),
        ],
    },
    EventInfo {
        name: "Marks on the wall",
        text: "Someone counted days here. The last mark is fresh.",
        world: 9,
        choices: &[
            c("Read them", "A memory", &[Memory], 0),
            c("Add your own", "Gifts from a spirit. Lose 10% of your health", &[Gifts, Hurt(10)], 0),
        ],
    },
];

/// What happened to the Titan, in order. Found one at a time.
pub const MEMORIES: [(&str, &str); 24] = [
    ("The first step", "Before there were villages there were Titans. They walked in a line, one behind the other, around the whole world."),
    ("The garden", "Each Titan carried a garden on its back. Seeds fell where it walked. Every forest you know began as a footprint."),
    ("The keepers", "People lived in the gardens. They called themselves keepers. They swept the shell and sang in the evening."),
    ("The song", "The song had one job. A Titan that hears it sleeps while it walks, and doesn't notice what is under its feet."),
    ("Our Titan", "Ours was the last in the line. The keepers called it Old Mother."),
    ("The long summer", "One year no rain fell. The Titans walked faster, looking for water, and Old Mother fell behind."),
    ("The sea", "Old Mother found a sea and drank all of it, with the ships and the houses on the shore. She didn't know. She was asleep."),
    ("The people below", "The people of the shore had lost everything. They climbed up to the garden with axes."),
    ("The axes", "The keepers had never seen an axe used on a person. The song stopped in the middle."),
    ("Awake", "Without the song Old Mother woke, for the first time in ten thousand years. She looked behind her and saw what she had walked on."),
    ("The turn", "She turned around. No Titan had ever turned around. The line went on without her."),
    ("The way back", "She walked back along her own footprints, very slowly, and lifted each foot over each roof."),
    ("The cough", "The things from the sea were still alive in her. They grew. She coughed for a year."),
    ("The spirits", "The keepers who died in the garden stayed. Eight of them had been the choir. They are the ones who give you gifts."),
    ("The sisters", "Cinder lit the lamps, Rime put them out. They were sisters and argued about it every day. Storm sat on the highest plate and told them when it would rain."),
    ("The shed", "Bone repaired the shell, and left one crack open because birds liked it. Blood set broken arms. Rot kept the compost and Swarm the bees. Those two shared a shed and never agreed about the door."),
    ("Hush", "Hush led the choir. She was the one who stopped singing. She thinks all of this is her fault."),
    ("The fall", "Old Mother lay down at the edge of the valley, where nobody lived. It took her a whole day, so as not to break anything."),
    ("The village", "Then people came to live in her shade. They forgot what she was. They called her the Hill."),
    ("The dream", "A Titan that sleeps without the song dreams. When she dreams of the sea, the ground shakes, and roofs fall in the village."),
    ("The order", "A well-digger broke through the shell and heard a heart. The village sent you to stop it. They were afraid. Nobody told them she had a name."),
    ("The climbers", "Others were sent before you. One of them sat down in here to listen, and forgot to go on. She still counts the days."),
    ("The other half", "The choir knows the song up to where it stopped. The climber on the wall has made a new ending for it. It tells a Titan where the roofs are."),
    ("The rest of the song", "You know the song to the end now. She has not heard it since the axes. At the heart you can sing it."),
];

/// What a choice says. Whoever knows the whole song has no memory left to find, and gets marrow for it.
pub fn choice_text(event: u8, choice: u8, song: bool) -> String {
    let text = EVENTS[event as usize].choices[choice as usize].text;
    let pay = format!("{MEMORY_MARROW} marrow");
    if song { text.replace("A memory, and 30 marrow", &format!("{} marrow", MEMORY_MARROW + 30)).replace("A memory", &pay) } else { text.to_string() }
}

/// What stands in for a memory once all are known.
pub const MEMORY_MARROW: i32 = 50;

pub fn events_for(world: u8) -> Vec<u8> {
    (0..EVENTS.len()).filter(|n| EVENTS[*n].world == world || EVENTS[*n].world == 9).map(|n| n as u8).collect()
}
