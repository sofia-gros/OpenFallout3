//! Fifteenth group: vertex filtering and compaction, candidate
//! pair merging, entry transfer and triangle extraction.

/// 00a59d00: in-place filter keeping the elements whose w is
/// exactly zero; afterwards the capacity check runs against the
/// new size (canon's post-shrink growth check, preserved).
pub fn filter_zero_w(data: &mut Vec<[f32; 4]>, capacity_and_flags: i32, events: &mut Vec<i32>) {
    let mut write = 0usize;
    for read in 0..data.len() {
        if data[read][3] == 0.0 {
            data[write] = data[read];
            write += 1;
        }
    }
    let new_size = write;
    let capacity = capacity_and_flags & 0x3fff_ffff;
    if capacity < new_size as i32 {
        let mut cap = capacity * 2;
        if new_size as i32 >= cap {
            cap = new_size as i32;
        }
        events.push(cap);
    }
    data.truncate(new_size);
}

/// A candidate of 00a5a1f0.
#[derive(Clone, Copy)]
pub struct Candidate {
    pub node: u16,
    pub score: f32,
}

/// A merged result of 00a5a1f0.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PairResult {
    pub left: u16,
    pub right: u16,
    pub tag: u16,
    pub score: f32,
}

fn merge_result(output: &mut Vec<PairResult>, value: PairResult) {
    for existing in output.iter_mut() {
        if existing.left == value.left && existing.right == value.right && existing.tag == value.tag {
            if existing.score < value.score {
                *existing = value;
            }
            return;
        }
    }
    output.push(value);
}

/// 00a5a1f0: merges candidate pairs: the baseline is the other
/// side's first score when one side is empty, else the min of the
/// first scores; each side's candidates within the threshold of
/// the baseline produce results merged by (left, right, tag)
/// keeping the larger score.
pub fn merge_candidates(
    threshold: f32,
    pair_left: u16,
    pair_right: u16,
    base_score: f32,
    first: &[Candidate],
    second: &[Candidate],
    output: &mut Vec<PairResult>,
) {
    let base = if first.is_empty() {
        second[0].score
    } else if second.is_empty() {
        first[0].score
    } else {
        first[0].score.min(second[0].score)
    };
    for candidate in first {
        let delta = candidate.score - base;
        if delta > threshold {
            break;
        }
        merge_result(output, PairResult {
            left: candidate.node,
            right: pair_right,
            tag: pair_left,
            score: delta + base_score,
        });
    }
    for candidate in second {
        let delta = candidate.score - base;
        if delta > threshold {
            break;
        }
        merge_result(output, PairResult {
            left: pair_left,
            right: candidate.node,
            tag: pair_right,
            score: delta + base_score,
        });
    }
}

/// 00a5d5d0: vertex compaction: triangle first indices mark their
/// vertices (w = 2); marked vertices compact to the front with a
/// remap (unmarked get -1); the capacity check runs; triangle
/// first indices are remapped (only the first — canon as
/// written); finally the remapped vertices' w is zeroed.
pub fn compact_vertices(
    triangles: &mut [[u16; 4]],
    verts: &mut Vec<[f32; 4]>,
    capacity_and_flags: i32,
    events: &mut Vec<i32>,
) {
    for triangle in triangles.iter() {
        verts[triangle[0] as usize][3] = 2.0;
    }
    let mut remap = vec![-1i32; verts.len()];
    let mut count = 0usize;
    for j in 0..verts.len() {
        if verts[j][3] == 2.0 {
            verts[count] = verts[j];
            remap[j] = count as i32;
            count += 1;
        }
    }
    let capacity = capacity_and_flags & 0x3fff_ffff;
    if capacity < count as i32 {
        let doubled = capacity * 2;
        events.push(if (count as i32) < doubled { doubled } else { count as i32 });
    }
    verts.truncate(count);
    for triangle in triangles.iter_mut() {
        triangle[0] = remap[triangle[0] as usize] as u16;
    }
    for triangle in triangles.iter() {
        verts[triangle[0] as usize][3] = 0.0;
    }
}

/// One entry of 00a5d780.
#[derive(Clone, Copy, Default)]
pub struct TransferEntry {
    pub u0: u16,
    pub u2: u16,
    pub u4: u16,
    pub kind: u16,
}

/// 00a5d780: transfers entries of type 1 or 2 from source to
/// destination, recording new indices in the remap (others get
/// 0xffff); the transferred entries then have their u2/u4 fields
/// remapped.
pub fn transfer_entries(
    src: &[TransferEntry],
    dst: &mut Vec<TransferEntry>,
    remap: &mut Vec<u16>,
) {
    remap.clear();
    remap.resize(src.len(), 0);
    let old_size = dst.len();
    for (i, entry) in src.iter().enumerate() {
        if entry.kind == 1 || entry.kind == 2 {
            remap[i] = dst.len() as u16;
            dst.push(*entry);
        } else {
            remap[i] = 0xffff;
        }
    }
    for j in old_size..dst.len() {
        let u2 = dst[j].u2;
        let u4 = dst[j].u4;
        dst[j].u2 = remap[u2 as usize];
        dst[j].u4 = remap[u4 as usize];
    }
}

/// 00a5d870: extracts triangles from the node array: an element
/// whose index reaches its d field or the linked node's v2 is
/// skipped; the triangle takes the element's truncated id and the
/// two linked nodes' first fields.
pub fn extract_triangles(
    data: &[(u32, u16)],
    nodes: &[[u16; 4]],
    out: &mut Vec<[u32; 3]>,
    capacity_and_flags: i32,
    events: &mut Vec<i32>,
) {
    for (i, (id, d)) in data.iter().enumerate() {
        let d = *d as usize;
        if i >= d {
            continue;
        }
        let ee = nodes[d][2] as usize;
        if i >= ee {
            continue;
        }
        let triangle = [
            (*id as u16) as u32,
            nodes[nodes[d][2] as usize][0] as u32,
            nodes[d][0] as u32,
        ];
        let m = out.len() as i32 + 1;
        if (capacity_and_flags & 0x3fff_ffff) < m {
            let mut cap = (capacity_and_flags & 0x3fff_ffff) * 2;
            if m >= cap {
                cap = m;
            }
            events.push(cap);
        }
        out.push(triangle);
    }
}
