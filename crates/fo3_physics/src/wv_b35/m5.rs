//! Fifth group: the sweep-and-prune broadphase, key building, an
//! element push with fixups, a collection construct, a second
//! prefix scan, a hash fallback and the fixup collector.

/// One sweep bounds record of 00a450c0 (min xyz + key, max xyz +
/// reserved).
#[derive(Clone, Copy, Default)]
pub struct SweepBounds {
    pub min: [u32; 3],
    pub key: u32,
    pub max: [u32; 3],
}

fn separated_yz(a: &SweepBounds, b: &SweepBounds) -> u32 {
    ((a.max[2].wrapping_sub(b.min[2]))
        | (a.max[1].wrapping_sub(b.min[1]))
        | (b.max[1].wrapping_sub(a.min[1]))
        | (b.max[2].wrapping_sub(a.min[2])))
        & 0x8000_0000
}

fn emit_pair(
    first: u32,
    second: u32,
    out: &mut Vec<(u32, u32)>,
    capacity: usize,
    skipped: &mut i32,
) {
    if out.len() < capacity {
        out.push((first, second));
    } else {
        *skipped += 1;
    }
}

fn collide_one(
    bounds: &SweepBounds,
    scan: &[SweepBounds],
    swapped: bool,
    out: &mut Vec<(u32, u32)>,
    capacity: usize,
    skipped: &mut i32,
) {
    let max_x = bounds.max[0];
    let mut chunks = scan.chunks_exact(4);
    for group in &mut chunks {
        if !(group[0].min[0] < max_x) {
            break;
        }
        let d = [
            separated_yz(bounds, &group[0]),
            separated_yz(bounds, &group[1]),
            separated_yz(bounds, &group[2]),
            separated_yz(bounds, &group[3]),
        ];
        if (d[0] & d[1] & d[2] & d[3]) == 0 {
            for (i, item) in group.iter().enumerate() {
                let emit = if i == 0 {
                    d[0] == 0
                } else {
                    d[i] == 0 && item.min[0] <= max_x
                };
                if emit {
                    if swapped {
                        emit_pair(item.key, bounds.key, out, capacity, skipped);
                    } else {
                        emit_pair(bounds.key, item.key, out, capacity, skipped);
                    }
                }
            }
        }
    }
}

/// 00a450c0: sweep-and-prune of the two sorted lists: the side
/// with the smaller current minimum sweeps against the other in
/// groups of four; pairs are always (A key, B key); the skipped
/// counter grows when the buffer is full; returns the written
/// count. (The scan lists are sentinel-terminated in canon, so the
/// group-of-four reads stay in bounds; the model processes whole
/// groups of four.)
pub fn sweep_prune(
    list_a: &[SweepBounds],
    list_b: &[SweepBounds],
    capacity: usize,
    skipped: &mut i32,
) -> (Vec<(u32, u32)>, i32) {
    let mut out: Vec<(u32, u32)> = Vec::new();
    let mut a = 0usize;
    let mut b = 0usize;
    let mut count_a = list_a.len() as i32;
    let mut count_b = list_b.len() as i32;
    loop {
        if list_a[a].min[0] > list_b[b].min[0] {
            collide_one(&list_b[b], &list_a[a..], true, &mut out, capacity, skipped);
            b += 1;
            count_b -= 1;
            if count_b <= 0 {
                break;
            }
        } else {
            collide_one(&list_a[a], &list_b[b..], false, &mut out, capacity, skipped);
            a += 1;
            count_a -= 1;
            if count_a <= 0 {
                break;
            }
        }
    }
    let written = out.len() as i32;
    (out, written)
}

/// 00a45950: builds the key array: prefix sums land in each
/// element's start, the key array is reserved and sized to the
/// total, and each key is (element index shifted) | sub-index run
/// through the encode seam; built and mode are set at the end.
pub fn build_keys(
    counts: &[i32],
    shift: i32,
    a1: i32,
    a2: i32,
    encode: &dyn Fn(i32, i32, bool) -> u16,
) -> (Vec<i32>, Vec<u16>, bool, i8) {
    let mut starts = Vec::with_capacity(counts.len());
    let mut total = 0i32;
    for count in counts {
        starts.push(total);
        total += count;
    }
    let mut keys = Vec::with_capacity(total as usize);
    for (j, count) in counts.iter().enumerate() {
        for m in 0..*count {
            let key = ((j as i32) << (32 - shift)) | m;
            keys.push(encode(key, a1, a2 != 5));
        }
    }
    (starts, keys, true, a2 as i8)
}

/// One element of 00a45c30 (fields 0x20, 0x28, 0x30 modelled).
#[derive(Clone, Copy, Default)]
pub struct FixupElement {
    pub field20: i32,
    pub field28: i32,
    pub field30: i32,
}

/// 00a45c30: pushes the element (growing through the seam event
/// when full), copies it, and when the copy's field20 is zero sets
/// field30 to 1 and both pointer fields to the global token.
pub fn push_element(
    data: &mut Vec<FixupElement>,
    capacity_and_flags: i32,
    source: FixupElement,
    global_token: i32,
    events: &mut Vec<i32>,
) {
    if data.len() as i32 == (capacity_and_flags & 0x3fff_ffff) {
        events.push(0x38);
    }
    data.push(source);
    let destination = data.last_mut().unwrap();
    if destination.field20 == 0 {
        destination.field30 = 1;
        destination.field28 = global_token;
        destination.field20 = global_token;
    }
}

/// 00a45d60: collection construct: when finishing, every part with
/// material type 0 becomes 1; the type field ends at 0x16.
pub fn collection_construct(material_types: &mut [u8], finishing: bool) -> i32 {
    if finishing {
        for material in material_types.iter_mut() {
            if *material == 0 {
                *material = 1;
            }
        }
    }
    0x16
}

/// 00a45f20: the second prefix-table scan (same shape as the
/// earlier one, a different global table).
pub fn has_known_prefix_b(
    input: &str,
    table: &[&str],
    compare_prefix: &dyn Fn(&str, &str, usize) -> i32,
) -> bool {
    for entry in table {
        if compare_prefix(input, entry, entry.len()) == 0 {
            return true;
        }
    }
    false
}

/// 00a461c0: with a sub-object, returns its hash lookup of its
/// stored key with hint 0; without one, falls back to the grid
/// lookup body.
pub fn hash_or_fallback(
    sub: Option<(i32, &dyn Fn(i32, i32) -> i32)>,
    fallback: &dyn Fn() -> i32,
) -> i32 {
    match sub {
        Some((key, find)) => find(key, 0),
        None => fallback(),
    }
}

/// One fixup output item of 00a461e0.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct FixupItem {
    pub object: usize,
    pub section: i32,
    pub offset: i32,
}

/// Section geometry for 00a461e0.
#[derive(Clone, Copy, Default)]
pub struct SectionGeom {
    pub local_fixups_offset: i32,
    pub virtual_fixups_offset: i32,
    pub exports_offset: i32,
}

/// 00a461e0: collects fixup items. The legacy path (old file
/// version and a differing version string) reads word pairs from
/// the named section's local fixups, stopping the whole call at a
/// -1 section word; the modern path reads word triples from every
/// section's virtual fixups and keeps those whose resolved name
/// equals the global name.
#[allow(clippy::too_many_arguments)]
pub fn collect_fixups(
    file_version: i32,
    version_differs: bool,
    named_section: i32,
    sections: &[SectionGeom],
    section_data: &[Option<&[i32]>],
    section_bases: &[usize],
    resolve: &dyn Fn(i32, i32) -> Option<usize>,
    resolve_name: &dyn Fn(i32, i32) -> Option<String>,
    target_name: &str,
) -> Vec<FixupItem> {
    let mut output = Vec::new();
    if file_version < 4 && version_differs {
        let index = named_section;
        if index < 0 {
            return output;
        }
        let bytes = sections[index as usize].local_fixups_offset;
        let words = match section_data[index as usize] {
            Some(words) if bytes != 0 => words,
            _ => return output,
        };
        let count = (bytes / 4) as usize;
        let mut i = 0;
        while i < count {
            let section = words[i];
            if section == -1 {
                return output;
            }
            let offset = words[i + 1];
            if let Some(object) = resolve(section, offset) {
                output.push(FixupItem { object, section, offset });
            }
            i += 2;
        }
        return output;
    }
    for (index, section) in sections.iter().enumerate() {
        if let Some(data) = section_data[index] {
            let start = (section.virtual_fixups_offset / 4) as usize;
            let words = &data[start..];
            let virtual_size = section.exports_offset - section.virtual_fixups_offset;
            let mut i = 0;
            while i < (virtual_size / 4) as usize {
                let source_offset = words[i];
                if source_offset != -1 {
                    let dest_section = words[i + 1];
                    let dest_offset = words[i + 2];
                    if let Some(name) = resolve_name(dest_section, dest_offset) {
                        if name == target_name {
                            output.push(FixupItem {
                                object: section_bases[index] + source_offset as usize,
                                section: dest_section,
                                offset: dest_offset,
                            });
                        }
                    }
                }
                i += 3;
            }
        }
    }
    output
}
