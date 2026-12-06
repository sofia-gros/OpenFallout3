//! Batch 7 drafts (addresses in MAPPING.md).

pub struct DispatchItem { pub id: i32, pub sub_byte: u8 }

/// 0x004d85d0: under the lock, each present item that passes its test
/// gets its helper's method call, and each item whose sub byte equals
/// 0x1c gets the helper's other call (helper fetched per branch).
pub fn locked_dispatch_items<FT, FH>(items: &[Option<DispatchItem>],
    lock_count: &mut i32, events: &mut Vec<String>, mut test: FT, mut helper: FH)
where FT: FnMut(i32) -> bool, FH: FnMut(i32) -> i32 {
    events.push("lock".into());
    for item in items {
        if let Some(it) = item {
            if test(it.id) {
                let h = helper(it.id);
                events.push(format!("method:{}", h));
            }
            if it.sub_byte == 0x1c {
                let h = helper(it.id);
                events.push(format!("other:{}", h));
            }
        }
    }
    *lock_count -= 1;
    if *lock_count == 0 { events.push("cas-release".into()); }
}

/// 0x004d9230: with a live self, the node seam receives the child
/// first; the child array push follows (grow seam at the masked
/// capacity boundary, as in the shared array model).
pub fn add_child<FG, FA>(self_present: bool, arr: &mut crate::reatk_b1_4c0000b::m04::PtrArray,
    child: Option<i32>, events: &mut Vec<String>, mut get_node: FG, mut node_add: FA)
where FG: FnMut() -> Option<i32>, FA: FnMut(i32, Option<i32>) {
    if self_present {
        if let Some(n) = get_node() { node_add(n, child); }
    }
    if arr.count as u32 == (arr.cap & 0x3fffffff) {
        events.push("grow".into());
        arr.cap += 4;
        arr.data.resize(arr.cap as usize, None);
    }
    if arr.data.len() <= arr.count { arr.data.resize(arr.count + 1, None); }
    arr.data[arr.count] = child;
    arr.count += 1;
}

/// 0x004dad20: ownership match: an NPC owner matches only itself; a
/// faction owner matches an NPC actor whose faction rank (seam) is at
/// least the clamped extra rank (-1 clamps to 0).
pub fn ownership_matches<FO, FR, FF>(actor: i32, mut owner_of: FO,
    mut rank_of: FR, mut faction_rank: FF) -> bool
where FO: FnMut() -> Option<(i32, bool, bool)>, FR: FnMut() -> i32,
      FF: FnMut(i32, i32) -> Option<i32> {
    let mut result = false;
    if let Some((owner, is_npc, is_faction)) = owner_of() {
        if is_npc {
            if owner == actor { result = true; }
        } else if is_faction {
            let raw = rank_of();
            let required = if raw == -1 { 0 } else { raw };
            if let Some(r) = faction_rank(actor, owner) {
                if r >= required { result = true; }
            }
        }
    }
    result
}

pub struct RangeF { pub min: f32, pub max: f32 }

/// 0x004cd5d0: no data returns the empty range (FLT_MAX, -FLT_MAX).
/// A still-empty stored range is rebuilt: from the four group ranges
/// (min/max folded in order) when flag bit0 is set, else from two
/// separate height seam calls.
pub fn z_range_b<FG, FH>(data: Option<&mut RangeF>, flag: u8,
    mut group: FG, mut height: FH) -> RangeF
where FG: FnMut(i32) -> RangeF, FH: FnMut() -> f32 {
    let Some(range) = data else { return RangeF { min: f32::MAX, max: -f32::MAX } };
    if range.min == f32::MAX || range.max == -f32::MAX {
        if (flag & 1) != 0 {
            for i in 0..4 {
                let r = group(i);
                if r.min < range.min { range.min = r.min; }
                if r.max > range.max { range.max = r.max; }
            }
        } else {
            let h1 = height();
            let h2 = height();
            range.min = h1;
            range.max = h2;
        }
    }
    RangeF { min: range.min, max: range.max }
}

/// 0x004d4480: construction: base constructed with kind 4, the source
/// stored, the reference set from the value (refcount seam events),
/// the resolved slot emptied, flags zeroed, then resolved assigned
/// from the source's resolve seam.
pub fn construct_resolved<FR>(source: i32, value: Option<i32>, events: &mut Vec<String>,
    mut resolve: FR) -> (i32, Option<i32>, Option<i32>, u8)
where FR: FnMut(i32) -> Option<i32> {
    events.push("base:4".into());
    if let Some(v) = value { events.push(format!("incref:{}", v)); }
    let resolved = resolve(source);
    if let Some(v) = resolved { events.push(format!("incref:{}", v)); }
    (source, value, resolved, 0)
}

/// 0x004d46f0: shutdown: a present owner receives the object's slot
/// value (or nothing), is deleted and cleared; a present object is
/// decremented and cleared; the global int is zeroed in all cases.
pub fn shutdown_globals<FS, FC>(owner: &mut Option<i32>, object: &mut Option<i32>,
    global: &mut i32, events: &mut Vec<String>, mut slot: FS, mut consume: FC)
where FS: FnMut(i32) -> Option<i32>, FC: FnMut(Option<i32>) {
    if let Some(o) = *owner {
        let p = object.and_then(|ob| slot(ob));
        consume(p);
        events.push(format!("delete:{}", o));
        *owner = None;
    }
    if let Some(ob) = *object {
        events.push(format!("decref:{}", ob));
        *object = None;
    }
    *global = 0;
}

/// 0x004d5540: when not flagged and a reference exists, a replacement
/// within the epsilon seam of the reference's standard value is
/// replaced by the near-constant seam value; otherwise the value is
/// the replacement itself.
pub fn set_value_near<FS>(flags: u8, reference: Option<i32>, replacement: f32,
    eps: f64, near_value: f32, mut standard: FS) -> f32
where FS: FnMut(i32) -> f32 {
    if (flags & 1) == 0 {
        if let Some(r) = reference {
            let std = standard(r) as f64;
            let rep = replacement as f64;
            let near = if std > rep { std - rep < eps } else { rep - std < eps };
            if near { return near_value; }
        }
    }
    replacement
}

/// 0x004d4e60: colour unpack: the packed colour comes from the
/// runtime seam when the shifted flag bit (shift 2) is set and a
/// runtime exists, else from the source, else zero; channels are
/// scaled by 1/255 in r, g, b order.
pub fn color_out<FR>(flags24: u32, source: Option<u32>, flags_dc: u32,
    has_runtime: bool, mut runtime: FR) -> [f32; 3]
where FR: FnMut() -> u32 {
    let value: u32;
    if (flags24 & 1) != 0 {
        if let Some(s) = source {
            if (((flags_dc >> 2) as u8) & 1) != 0 && has_runtime {
                value = runtime();
            } else {
                value = s;
            }
        } else {
            value = 0;
        }
    } else {
        value = 0;
    }
    let ch = value.to_le_bytes();
    [ch[0] as f32 / 255.0, ch[1] as f32 / 255.0, ch[2] as f32 / 255.0]
}

pub struct MobileItem { pub id: i32, pub is_mobile: bool, pub disabled: bool,
    pub has_unk60: bool, pub check: i32 }

/// 0x004d6de0: reference-count update for the type-9 extra data: when
/// missing and adding, create and register it, then under the lock
/// register every mobile, enabled, linked item whose check returns 3
/// (the list advances before each item is examined, as in the body).
/// The count then moves by +1/-1 and removes the data at zero.
pub fn ref_count_update<FC, FM>(has_data: bool, add: bool,
    items: &[Option<MobileItem>], count: &mut i32, lock_count: &mut i32,
    events: &mut Vec<String>, mut create: FC, mut mgr: FM)
where FC: FnMut(), FM: FnMut(i32) {
    let mut data = has_data;
    if !data && add {
        create();
        events.push("add-data".into());
        data = true;
        events.push("lock".into());
        for item in items {
            if let Some(it) = item {
                if it.is_mobile && !it.disabled && it.has_unk60 && it.check == 3 {
                    mgr(it.id);
                }
            }
        }
        *lock_count -= 1;
        if *lock_count == 0 { events.push("cas-release".into()); }
    }
    if data {
        if add { *count += 1; } else { *count -= 1; }
        if *count == 0 { events.push("remove-data".into()); }
    }
}

/// 0x004d7490: text width accumulation in body order, with the
/// diagnostic log seam fired at the end when the global flag byte is
/// set and a record exists; the log's width argument is
/// total - after_text. All arithmetic is u16 wrapping.
pub fn text_width<FW, FC, FS, FL>(flags: u32, text: Option<&str>, default_text: &str,
    global_flag: bool, record: Option<(u32, i32)>, mut width: FW,
    mut stream_ok: FC, mut cell_extra: FS, mut log: FL) -> u16
where FW: FnMut(u32) -> u16, FC: FnMut() -> bool, FS: FnMut() -> u16,
      FL: FnMut(u16, u32, i32) {
    let mut total: u16 = 0;
    if (flags & 0x40000000) != 0 { total = 4; }
    total = total.wrapping_add(width(flags));
    let after_text = total;
    if stream_ok() { total = total.wrapping_add(6); }
    if (flags & 2) != 0 { total = total.wrapping_add(1); }
    if (flags & 0x80000000) != 0 { total = total.wrapping_add(cell_extra()); }
    if (flags & 4) != 0 {
        total = total.wrapping_add(1);
        let t = text.unwrap_or(default_text);
        total = total.wrapping_add(t.len() as u16);
    }
    if (flags & 8) != 0 { total = total.wrapping_add(4); }
    if global_flag {
        if let Some((id, changed)) = record {
            log(total.wrapping_sub(after_text), id, changed);
        }
    }
    total
}

/// 0x004c3670: float settings defaults, applied in the body's exact
/// assignment order (offset, value) pairs.
pub fn float_settings_init(fields: &mut [f32; 39]) {
    let pairs: [(usize, f32); 32] = [
        (0x18, 0.5), (0x1c, 7.0), (0x24, 1.0), (0x28, 1.0), (0x2c, 1.0),
        (0x30, 2.25), (0x34, 0.22499999404), (0x38, 1.0), (0x3c, 0.0),
        (0x40, 0.0), (0x44, 1.5), (0x48, 1.5), (0x4c, 1.0), (0x20, 1.0),
        (0x54, 0.0299999993294), (0x5c, 0.20000000298), (0x58, 0.699999988079),
        (0x60, 0.5), (0x64, 0.5), (0x68, 0.019999999553), (0x78, 2.5),
        (0x6c, 0.209999993443), (0x70, 0.5), (0x74, 0.77999997139),
        (0x88, 1.0), (0x80, 0.5), (0x84, 1.0), (0x7c, 1.0), (0x98, 0.0),
        (0x8c, 1.0), (0x90, 1.0), (0x94, 1.0),
    ];
    for (off, v) in pairs {
        fields[off / 4] = v;
    }
}

pub struct GeomData { pub vertex_count: u16, pub rev: u32, pub stream_count: u32,
    pub streams_null: bool, pub blocks_size: u16, pub blocks_esize: u16, pub data_size: u32 }

/// 0x004ce3e0: geometry data construction: store the vertex count,
/// zero the revision, stream count, stream pointer and data size, and
/// remove-all the block array (size and effective size zeroed).
pub fn geom_data_construct(vertex_count: u16) -> GeomData {
    GeomData { vertex_count, rev: 0, stream_count: 0, streams_null: true,
        blocks_size: 0, blocks_esize: 0, data_size: 0 }
}
