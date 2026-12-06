//! Band group 4: planner target, path setup, cell filing, grid gather, grid load, id serialise.
use crate::reatk_b1_5c0000b::{sqr, sub, swap16, swap32, P3};

#[derive(Debug, PartialEq)]
pub struct OutCf370 { pub d: f32, pub key: u32, pub dispatched: bool, pub result: bool }
/// 005cf370: target starts from the init seam; locator seam may set radius and target.
/// Key position comes from the centre seam for (ref, index); p = key pos - target;
/// len = sqrt(|p|^2); d = radius - len clamped into [0, radius]; register seam with
/// key (ref<<16)|index and d; thread seam byte is stored; a non-zero target seam result is
/// dispatched; returns whether the output record field is non-zero.
pub fn v005cf370(target: P3, locator: Option<(f32, P3)>, key_pos: P3, radius0: f32, ref_id: u32, index: u32, target_result: i32, out_field: u32) -> OutCf370 {
    let (mut radius, mut tgt) = (radius0, target);
    if let Some((r, t)) = locator { radius = r; tgt = t; }
    let p = sub(key_pos, tgt);
    let len = sqr(p).sqrt();
    let mut d = radius - len;
    if d > radius { d = radius; } else if d < 0.0 { d = 0.0; }
    OutCf370 { d, key: (ref_id << 16) | index, dispatched: target_result != 0, result: out_field != 0 }
}

#[derive(Debug, PartialEq)]
pub struct OutDc8d0 { pub flag: bool, pub r: f32, pub chosen: i32, pub result: bool, pub dispatched: bool }
/// 005dc8d0: fields are copied from the four records first (order traced in MAPPING.md).
/// flag: cast seam on the second record succeeds and both cast results are equal.
/// r = sqrt(|dest - current pos|^2) * scale seam when flag, else 1.0. The setup seam receives r;
/// the thread byte seam runs; x = search seam result; ok = x != 0; chosen = x or the fallback
/// field when x == 0; a non-zero chosen value is dispatched. Returns ok.
pub fn v005dc8d0(cast_a: Option<u32>, cast_b: Option<u32>, dest: P3, cur_pos: P3, scale_seam: f32, search: i32, fallback: i32) -> OutDc8d0 {
    let flag = match cast_a { Some(a) => Some(a) == cast_b, None => false };
    let r = if flag { sqr(sub(dest, cur_pos)).sqrt() * scale_seam } else { 1.0 };
    let ok = search != 0;
    let chosen = if search != 0 { search } else { fallback };
    OutDc8d0 { flag, r, chosen, result: ok, dispatched: chosen != 0 }
}

/// 005db4a0: key = cell pointer seam id when present else the alternate field; id = 0 when a cell
/// is present else parent id. Missing cell map: hash size 103, or 1009 when id==0 or when the form
/// seam exists and its check seam is false; create it. Missing array: create it. The info record
/// is added only when not already present. Returns (created hash size, added).
pub fn v005db4a0(has_cell: bool, parent_id: u32, map_present: bool, form: Option<bool>, array_present: bool, already_present: bool) -> (Option<u32>, bool) {
    let id = if has_cell { 0 } else { parent_id };
    let mut created = None;
    if !map_present {
        let mut hs = 103u32;
        if id == 0 { hs = 1009; } else if let Some(check) = form { if !check { hs = 1009; } }
        created = Some(hs);
    }
    let _ = array_present;
    (created, !already_present)
}

/// 005c3dd0: start cell from floor((point - min) / cell size), end cell from the ToCell seam
/// (modelled by the same formula), both clamped to [0, count-1] on each axis (y clamped before x
/// at each stage, as traced). Gather row-major cells[count*j + i] for j in y0..=y1, i in x0..=x1.
/// Empty -> return. Sort seam (ascending here), collect indices i+1 of adjacent equal pairs,
/// stop when none, else remove those indices in reverse order.
pub fn v005c3dd0(point: [f32; 2], min: [f32; 2], cell: [f32; 2], count: i32, cells: &[Vec<u16>]) -> Vec<u16> {
    let clamp = |v: i32| v.clamp(0, count - 1);
    let mut x0 = ((point[0] - min[0]) / cell[0]).floor() as i32;
    let mut y0 = ((point[1] - min[1]) / cell[1]).floor() as i32;
    y0 = clamp(y0); x0 = clamp(x0);
    let mut x1 = ((point[0] - min[0]) / cell[0]).floor() as i32;
    let mut y1 = ((point[1] - min[1]) / cell[1]).floor() as i32;
    y1 = clamp(y1); x1 = clamp(x1);
    let mut out = Vec::new();
    for j in y0..=y1 { for i in x0..=x1 { out.extend_from_slice(&cells[(count * j + i) as usize]); } }
    if out.is_empty() { return out; }
    out.sort_unstable();
    let mut removed = Vec::new();
    for i in 0..out.len() - 1 { if out[i + 1] == out[i] { removed.push(i + 1); } }
    if removed.is_empty() { return out; }
    for i in removed.iter().rev() { out.remove(*i); }
    out
}

/// 005c3a70: copy the 9-word header, swapping each word when the file IsSwapped seam is set.
/// dimension==0 -> cells cleared, false. Else dimension^2 cells follow: per cell a u16 count
/// (swapped when the swapEndian seam is set), that many u16 values copied (range swapped first
/// when swapEndian). Returns success and the cells.
pub fn v005c3a70(source: &[u8], is_swapped: bool, swap_endian: bool) -> (bool, Vec<Vec<u16>>) {
    let mut header = [0u32; 9];
    for (i, h) in header.iter_mut().enumerate() { let v = u32::from_le_bytes([source[i * 4], source[i * 4 + 1], source[i * 4 + 2], source[i * 4 + 3]]); *h = if is_swapped { swap32(v) } else { v }; }
    let dim = header[0] as usize;
    if dim == 0 { return (false, Vec::new()); }
    let mut off = 36usize; let mut cells = Vec::new();
    for _ in 0..dim * dim {
        let raw = u16::from_le_bytes([source[off], source[off + 1]]); off += 2;
        let count = if swap_endian { swap16(raw) } else { raw } as usize;
        let mut vals = Vec::new();
        for k in 0..count { let v = u16::from_le_bytes([source[off + k * 2], source[off + k * 2 + 1]]); vals.push(if swap_endian { swap16(v) } else { v }); }
        off += count * 2;
        cells.push(vals);
    }
    (true, cells)
}

/// 005d89e0: three groups, each: write the count (byte-swapped when the swap seam is set; the
/// loop count is re-read from the unswapped field), then one slot per entry. Groups 1-2 write the
/// held object's id (swapped when set) only when the entry reference is present -- an absent
/// reference leaves the slot unwritten in the original (modelled as None). Group 3 writes the
/// form id or 0 when absent.
pub fn v005d89e0(g1: (u32, &[Option<u32>]), g2: (u32, &[Option<u32>]), g3: (u32, &[Option<u32>]), swap: bool) -> Vec<Option<u32>> {
    let sw = |v: u32| if swap { swap32(v) } else { v };
    let mut out = Vec::new();
    for (count, entries) in [g1, g2] {
        out.push(Some(sw(count)));
        for i in 0..count as usize { out.push(entries.get(i).copied().flatten().map(sw)); }
    }
    out.push(Some(sw(g3.0)));
    for i in 0..g3.0 as usize { out.push(Some(sw(g3.1.get(i).copied().flatten().unwrap_or(0)))); }
    out
}
