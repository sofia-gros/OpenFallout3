// Worldspace save/resolve and terminal/menu-icon traces.

/// Writer seam for VA 00502f20 (worldspace save).
pub trait SaveWriter502f20 {
    fn begin(&mut self); // 0x004547d0
    fn write_name(&mut self); // name write
    fn write_form(&mut self, tag: u32, id: u32); // 0x00454890
    fn write_parent_flags(&mut self, tag: u32, flags: u32); // 0x00455780
    fn write_float(&mut self, tag: u32, v: f32); // 0x00455710
    fn write_bytes(&mut self, tag: u32, bytes: &[u8]); // 0x004548c0
    fn write_kind(&mut self, tag: u32, kind: u32); // 0x004556a0
    fn write_u16(&mut self, tag: u32, v: u16); // 0x00455b30 size 2
    fn write_string(&mut self, tag: u32, text: &str, len: usize); // 0x00455560
    fn icon_save(&mut self); // icon write 0x4e4f4349
    fn extra_save(&mut self); // extra->0x00509c90
    fn finish(&mut self); // 0x00454860
}
pub struct WorldSaveState {
    pub encounter: Option<u32>,
    pub parent: Option<(u32, u32)>, // (parent id field, flags written with it)
    pub flags: u32,
    pub climate_present: bool,
    pub waterheight: f32,
    pub minimum: f32,
    pub maximum: f32,
    pub swap: bool, // 0x0106dd0e
    pub map_words: [u32; 4],
    pub offset_words: [u32; 3],
    pub image: Option<u32>,
    pub kind: u32,
    pub first: u16,
    pub second: u16,
    pub zform: Option<u32>,
    pub title: String,
    pub subtitle: String,
    pub extra: bool,
}
pub fn save_00502f20(
    w: &mut dyn SaveWriter502f20,
    st: &mut WorldSaveState,
    climate_id: &dyn Fn() -> u32,
    nam2: &dyn Fn() -> Option<u32>,
    nam3: &dyn Fn() -> Option<u32>,
) {
    w.begin();
    w.write_name();
    if let Some(e) = st.encounter {
        w.write_form(0x4e5a4558, e);
    }
    if let Some((pid, pflags)) = st.parent {
        w.write_form(0x4d414e57, pid);
        w.write_parent_flags(0x4d414e50, pflags);
    }
    if st.flags & 16 == 0 {
        if st.climate_present {
            let id = climate_id();
            w.write_form(0x4d414e43, id);
        }
    }
    if st.flags & 8 == 0 {
        if let Some(id) = nam2() {
            w.write_form(0x324d414e, id);
        }
    }
    if st.flags & 2 == 0 {
        if let Some(id) = nam3() {
            w.write_form(0x334d414e, id);
            w.write_float(0x344d414e, st.waterheight);
        }
    }
    if st.flags & 1 == 0 {
        let mut bounds = [st.minimum.to_bits(), st.maximum.to_bits()];
        if st.swap {
            bounds[0] = bounds[0].swap_bytes();
            bounds[1] = bounds[1].swap_bytes();
        }
        let mut bytes = [0u8; 8];
        bytes[0..4].copy_from_slice(&bounds[0].to_le_bytes());
        bytes[4..8].copy_from_slice(&bounds[1].to_le_bytes());
        w.write_bytes(0x4d414e44, &bytes);
    }
    if st.flags & 4 == 0 {
        w.icon_save();
        if st.swap {
            for x in st.map_words.iter_mut() {
                *x = x.swap_bytes();
            }
        }
        let mut bytes = [0u8; 16];
        for i in 0..4 {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&st.map_words[i].to_le_bytes());
        }
        w.write_bytes(0x4d414e4d, &bytes);
        if st.swap {
            for x in st.map_words.iter_mut() {
                *x = x.swap_bytes();
            }
        }
    }
    if st.swap {
        for x in st.offset_words.iter_mut() {
            *x = x.swap_bytes();
        }
    }
    let mut obytes = [0u8; 12];
    for i in 0..3 {
        obytes[i * 4..i * 4 + 4].copy_from_slice(&st.offset_words[i].to_le_bytes());
    }
    w.write_bytes(0x4d414e4f, &obytes);
    if st.swap {
        for x in st.offset_words.iter_mut() {
            *x = x.swap_bytes();
        }
    }
    if st.flags & 32 == 0 {
        if let Some(img) = st.image {
            w.write_form(0x4d414e49, img);
        }
    }
    w.write_kind(0x41544144, st.kind);
    w.write_u16(0x304d414e, st.first);
    w.write_u16(0x394d414e, st.second);
    if let Some(z) = st.zform {
        w.write_form(0x4d414e5a, z);
    }
    let tl = st.title.len() + 1;
    w.write_string(0x4d414e4e, &st.title.clone(), tl);
    let sl = st.subtitle.len() + 1;
    w.write_string(0x4d414e58, &st.subtitle.clone(), sl);
    if st.extra {
        w.extra_save();
    }
    w.finish();
}

/// VA 00501730: worldspace child-form resolution. Field order in canon:
/// climate, imagespace, encounter zone, water, lod water, music,
/// landscape world. Each lookup seam returns the resolved token (0 =
/// not found / wrong type). Error message templates are canon literals.
pub struct WorldResolveState {
    pub resolved_flag: bool, // (unk08 >> 3) & 1
    pub climate: u32,
    pub imagespace: u32,
    pub encounter_zone: u32,
    pub water: u32,
    pub lod_water: u32,
    pub music: u32,
    pub landscape: u32,
    pub unk4c: u32,
    pub has_unk48: bool,
    pub map_entries: Vec<Option<usize>>,
    pub unk34: Option<usize>,
    pub unk3c: usize,
    pub name: String,
    pub form_id: u32,
    pub has_name: bool, // 0x00449cb0() != 0
}
pub struct ResolveSeams<'a> {
    pub intern: &'a dyn Fn(u32) -> u32, // 0x00454a40 with 0x00455470(-1)
    pub lookup_climate: &'a dyn Fn(u32) -> u32,
    pub lookup_imagespace: &'a dyn Fn(u32) -> u32,
    pub lookup_encounter: &'a dyn Fn(u32) -> u32,
    pub lookup_water: &'a dyn Fn(u32) -> u32,
    pub lookup_music: &'a dyn Fn(u32) -> u32,
    pub lookup_world: &'a dyn Fn(u32) -> u32,
    pub impact_swap: &'a mut dyn FnMut(),
    pub set_global_flag: &'a mut dyn FnMut(u32),
    pub visit_value: &'a mut dyn FnMut(usize),
    pub create_tracker: &'a mut dyn FnMut() -> usize,
}
pub fn resolve_00501730(st: &mut WorldResolveState, s: &mut ResolveSeams, log: &mut Vec<String>) {
    if !st.resolved_flag {
        resolve_one(st, 0, s, log, "MASTERFILE: Unable to find climate");
        resolve_one(st, 1, s, log, "MASTERFILE: Unable to find imagespace");
        resolve_one(st, 2, s, log, "Unable to find encounter zone");
        resolve_one(st, 3, s, log, "MASTERFILE: Unable to find water type");
        resolve_one(st, 4, s, log, "MASTERFILE: Unable to find lod water type");
        resolve_one(st, 5, s, log, "MASTERFILE: Unable to find music type");
        let before = st.landscape;
        resolve_one(st, 6, s, log, "MASTERFILE: Unable to find landscape world");
        if before != 0 && st.landscape == 0 {
            // Canon clears the high u16 of unk4c.
            st.unk4c &= 0x0000_ffff;
        }
        if st.has_unk48 {
            (s.impact_swap)();
        }
        (s.set_global_flag)(1);
    }
    // Canon tail: the recovered loop never advances its position handle;
    // modelled as a single pass (see MAPPING).
    for e in &st.map_entries {
        if let Some(v) = e {
            (s.visit_value)(*v);
        }
    }
    if let Some(v) = st.unk34 {
        (s.visit_value)(v);
    }
    st.unk3c = (s.create_tracker)();
}
fn field_mut(st: &mut WorldResolveState, idx: usize) -> &mut u32 {
    match idx {
        0 => &mut st.climate,
        1 => &mut st.imagespace,
        2 => &mut st.encounter_zone,
        3 => &mut st.water,
        4 => &mut st.lod_water,
        5 => &mut st.music,
        _ => &mut st.landscape,
    }
}
fn resolve_one(
    st: &mut WorldResolveState,
    idx: usize,
    s: &ResolveSeams,
    log: &mut Vec<String>,
    msg_base: &str,
) {
    let value = *field_mut(st, idx);
    if value != 0 {
        let interned = (s.intern)(value);
        let resolved = match idx {
            0 => (s.lookup_climate)(interned),
            1 => (s.lookup_imagespace)(interned),
            2 => (s.lookup_encounter)(interned),
            3 | 4 => (s.lookup_water)(interned),
            5 => (s.lookup_music)(interned),
            _ => (s.lookup_world)(interned),
        };
        if resolved == 0 {
            if st.has_name {
                log.push(format!(
                    "{} ({:08X}) on owner worldspace \"{}\".",
                    msg_base, value, st.name
                ));
            } else {
                log.push(format!(
                    "{} ({:08X}) on owner worldspace ({:08X}).",
                    msg_base, value, st.form_id
                ));
            }
        }
        *field_mut(st, idx) = resolved;
    }
}

/// VA 0050c8c0: create a node named by the fixed-string seam (vf130).
pub fn create_0050c8c0(
    fixed_string: &dyn Fn() -> String,
    create_node: &mut dyn FnMut(String) -> usize,
) -> usize {
    create_node(fixed_string())
}

/// VA 00517510: cached indexed item resolution. Items are indices into
/// the seam node list; `resolved` mirrors item->resolved writes.
pub struct Item517510 {
    pub id: u32,
    pub resolved: u32,
}
pub struct Cache517510 {
    pub owner: usize,
    pub index: u32,
    pub context: usize,
    pub item: usize,
}
pub struct Owner517510 {
    pub token: usize,
    pub count: u32,
    pub items: Vec<Item517510>,
    pub cache: Cache517510,
}
pub fn resolve_00517510(
    owner: &mut Owner517510,
    index: u32,
    context: usize,
    node_at: &dyn Fn(u32) -> Option<usize>,
    resolve_value: &dyn Fn(u32, usize) -> f64,
    lookup_form: &dyn Fn(u32) -> u32,
) -> Option<usize> {
    if index == 0 {
        return None;
    }
    if index > owner.count {
        return None;
    }
    if owner.cache.owner == owner.token
        && owner.cache.index == index
        && owner.cache.context == context
    {
        return Some(owner.cache.item);
    }
    let node = node_at(index)?;
    let item_idx = node;
    if owner.items[item_idx].id != 0 && context != 0 {
        let value = resolve_value(owner.items[item_idx].id, owner.token);
        let low = (value.to_bits() & 0xffff_ffff) as u32;
        if low != 0 {
            owner.items[item_idx].resolved = lookup_form(low);
        }
    }
    owner.cache.owner = owner.token;
    owner.cache.context = context;
    owner.cache.item = item_idx;
    owner.cache.index = index;
    Some(item_idx)
}

/// VA 0050b070: terminal icon resolution + per-entry condition checks
/// with the global error-counter save/restore dance.
pub struct TerminalState {
    pub flags: u32,
    pub icon: u32,
    pub name: String,
    pub form_id: u32,
}
pub struct ErrorCounters {
    pub counter: i32,      // 0x0116d6bc (interlocked)
    pub error_count: i32,  // 0x0117c29c
}
pub fn terminal_0050b070(
    st: &mut TerminalState,
    entries: &[(bool, bool)], // (has item, has next) per node in order
    counters: &mut ErrorCounters,
    intern: &dyn Fn(u32) -> u32,
    cast_icon: &dyn Fn(u32) -> u32,
    eval_conditions: &mut dyn FnMut(usize),
    set_global_flag: &mut dyn FnMut(bool),
    log: &mut Vec<String>,
) {
    if (st.flags >> 3) & 1 != 0 {
        return;
    }
    let icon_id = st.icon;
    if icon_id != 0 {
        let interned = intern(icon_id);
        st.icon = cast_icon(interned);
        if st.icon == 0 {
            log.push(format!(
                "0050b070 icon {:08X} not found on {} ({:08X})",
                icon_id, st.name, st.form_id
            ));
        }
    }
    let mut index: i32 = 0;
    let mut node_i = 0usize;
    loop {
        if node_i >= entries.len() {
            break;
        }
        let (has_item, has_next) = entries[node_i];
        if !(has_next || has_item) {
            break;
        }
        node_i += 1;
        if has_item {
            eval_conditions(node_i - 1);
        }
        let previous = counters.error_count;
        counters.counter += 1;
        if counters.counter < 0 {
            counters.counter = 0;
        }
        counters.error_count = 0;
        counters.counter -= 1;
        if counters.counter < 0 {
            counters.counter = 0;
        }
        let errors = counters.error_count;
        counters.error_count = previous;
        if errors != 0 {
            log.push(format!(
                "0050b070 conditions error at index {} on {} ({:08X})",
                index, st.name, st.form_id
            ));
        }
        index += 1;
    }
    set_global_flag(true);
}
