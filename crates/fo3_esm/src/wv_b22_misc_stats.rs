//! Data-row draft: the misc-stat name table with its build and lookup
//! semantics.

pub type Trace = Vec<String>;

fn ev(trace: &mut Trace, event: String) {
    trace.push(event);
}

// ---- 0106f2f8: misc-stat name table, build and lookup ----

/// The 26 misc-stat names, in canon order.
pub const MISC_STAT_NAMES: [&str; 26] = [
    "Quests Completed",
    "Locations Discovered",
    "People Killed",
    "Creatures Killed",
    "Locks Picked",
    "Computers Hacked",
    "Stimpaks Taken",
    "Rad-X Taken",
    "RadAway Taken",
    "Chems Taken",
    "Times Addicted",
    "Mines Disarmed",
    "Speech Successes",
    "Pockets Picked",
    "Pants Exploded",
    "Books Read",
    "Bobbleheads Found",
    "Weapons Created",
    "People Mezzed",
    "Captives Rescued",
    "Sandman Kills",
    "Paralyzing Punches",
    "Robots Disabled",
    "Contracts Completed",
    "Corpses Eaten",
    "Mysterious Stranger Visits",
];

/// The miss result of the name lookup: the table count itself.
pub const MISC_STAT_COUNT: u32 = 26;

/// Build the stat entries in index order: each is created with its
/// table name, its own index, and a zero initial value.
pub fn build_misc_stats(trace: &mut Trace) -> Vec<(&'static str, u32, i32)> {
    let mut entries = Vec::new();
    for (i, name) in MISC_STAT_NAMES.iter().enumerate() {
        ev(trace, format!("create-misc-stat:{}:{}", i, name));
        entries.push((*name, i as u32, 0));
    }
    entries
}

/// Case-insensitive name lookup over the table, in order. A hit
/// returns the entry index. A miss logs the canon message and returns
/// the count (26).
pub fn misc_stat_index(name: &str, trace: &mut Trace) -> u32 {
    for (i, entry) in MISC_STAT_NAMES.iter().enumerate() {
        if entry.eq_ignore_ascii_case(name) {
            return i as u32;
        }
    }
    ev(trace, format!("log:misc-stat-not-found:{}", name));
    MISC_STAT_COUNT
}
