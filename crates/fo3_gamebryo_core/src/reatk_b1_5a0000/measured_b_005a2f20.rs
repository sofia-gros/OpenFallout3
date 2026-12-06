//! Module group B: seven drafted functions from the 0x005a0000 staging file.
//! Hex addresses in comments are evidence pointers to the canon bodies.

// ---- 0x005a2f20: lazily register an actor-value info ----------------------
// Trace: only when the registry slot is empty: construct info with
// (index, name), copy section/flags/derived/mapping/callback, clamp enum
// count to 15, copy that many vararg values only when count > 0, publish.
#[derive(Clone, Default)]
pub struct ActorValueInfo {
    pub section: i32,
    pub flags: u32,
    pub derived: usize,
    pub mapping: usize,
    pub callback: usize,
    pub enum_count: i32,
    pub values: [i32; 15],
}

pub fn register_actor_value(
    registry: &mut Vec<Option<ActorValueInfo>>,
    index: usize,
    section: i32,
    flags: u32,
    derived: usize,
    mapping: usize,
    callback: usize,
    count: i32,
    varargs: &[i32],
) {
    if registry[index].is_none() {
        let mut info = ActorValueInfo::default();
        info.section = section;
        info.flags = flags;
        info.derived = derived;
        info.mapping = mapping;
        info.callback = callback;
        let mut n = count;
        if n >= 15 {
            n = 15;
        }
        info.enum_count = n;
        if count > 0 {
            for i in 0..info.enum_count {
                info.values[i as usize] = varargs[i as usize];
            }
        }
        registry[index] = Some(info);
    }
}

