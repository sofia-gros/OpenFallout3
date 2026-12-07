//! Module m01: package save (007eb1b0), avoid-node build (007edf30),
//! cached path point (007f0c70).
use super::{Pt, Stream};

// ---- v007eb1b0: package save. Prep seam first; when the save-flag seam is
// set, write block tag 0x424c4f4b (4) and a u16 length placeholder, patched
// back at the end with (end - lengthField). Field writes go through the
// buffer write seam (modelled by Stream sizes). value98 only when
// version >= 0x6a. Four form references write id-or-0 (4 each). Condition
// list: size as u16; when nonzero, current-condition and current-entry
// indices as u16 (0xffff when absent). Debug seam reports when enabled.
pub struct Eb1b0In {
    pub save_flag: bool,
    pub version: u32,
    pub value90: u32,
    pub value98: u8,
    pub refs: [Option<u32>; 4], // order: 94, b0, b4, 8c
    pub conditions: Option<(u32, Option<u32>, Option<u32>)>, // size, cond idx, entry idx
    pub debug_on: bool,
    pub debug_header: Option<(u32, u32)>, // form id, flags
}
pub fn v007eb1b0(input: &Eb1b0In, out: &mut Stream, log: &mut Vec<&'static str>,
                 report: &mut Vec<(u32, u32, u32)>) {
    log.push("prep");
    let start_len = out.data.len();
    let mut length_field: Option<usize> = None;
    if input.save_flag {
        out.write(0x424c4f4b, 4);
        length_field = Some(out.data.len());
        out.write(0, 2);
    }
    out.write(input.value90 as u64, 4);
    if input.version >= 0x6a { out.write(input.value98 as u64, 1); }
    for r in input.refs { out.write(r.unwrap_or(0) as u64, 4); }
    if let Some((list_size, cond_idx, entry_idx)) = input.conditions {
        out.write(list_size as u64, 2);
        if (list_size as u16) != 0 {
            log.push("refresh_list");
            out.write(cond_idx.unwrap_or(0xffffffff) as u64, 2);
            out.write(entry_idx.unwrap_or(0xffffffff) as u64, 2);
        }
    } else {
        out.write(0, 2);
    }
    if input.debug_on {
        if let Some((form_id, flags)) = input.debug_header {
            report.push(((out.data.len() - start_len) as u32, form_id, flags));
        }
    }
    if let Some(pos) = length_field {
        let length = (out.data.len() - pos) as u16;
        out.data[pos] = (length & 0xff) as u8;
        out.data[pos + 1] = (length >> 8) as u8;
    }
}

// ---- v007edf30: build avoid-node array. Radius: source value raised to
// 256 minimum, or 512 with no source. Actors with flag bit 11 set or
// excluded are skipped. radiusSquared = max(radius*radius, 100).
#[derive(PartialEq, Debug)]
pub struct AvoidNode { pub pos: Pt, pub radius: f32, pub radius_squared: f32, pub flags: u32 }
pub fn v007edf30(radius_source: Option<f32>,
                 actors: &[(bool, u32, bool, Pt)]) -> Vec<AvoidNode> {
    let radius = match radius_source {
        Some(r) => if r > 256.0 { r } else { 256.0 },
        None => 512.0,
    };
    let mut result = Vec::new();
    for &(present, flags, excluded, pos) in actors {
        if present && ((flags >> 11) & 1) == 0 && !excluded {
            let squared = radius * radius;
            let radius_squared = if squared > 100.0 { squared } else { 100.0 };
            result.push(AvoidNode { pos, radius, radius_squared, flags: 0 });
        }
    }
    result
}

// ---- v007f0c70: cached path point. Sentinel cache miss computes and
// stores the point and returns it. Otherwise records replay in order;
// exhausted records recompute from the cached point (seams).
pub struct F0c70 {
    pub cached: Pt,
    pub sentinel: Pt,
    pub records: Vec<Pt>,
    pub index: usize,
}
pub fn v007f0c70(st: &mut F0c70, initial: &dyn Fn() -> Pt,
                 recompute: &dyn Fn(Pt) -> Pt, cell_query: &dyn Fn(f32, Pt),
                 radius_seam: f32, log: &mut Vec<&'static str>) -> Pt {
    let mut result = st.cached;
    if st.cached == st.sentinel {
        st.cached = initial();
        log.push("initial_query");
        cell_query(300.0, st.cached);
        return st.cached;
    }
    if st.records.is_empty() { log.push("rebuild_path"); }
    if !st.records.is_empty() && st.index < st.records.len() {
        let r = st.records[st.index];
        st.index += 1;
        result = r;
    } else {
        result = recompute(st.cached);
        cell_query(radius_seam, result);
        log.push("recompute_query");
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn eb(version: u32) -> Eb1b0In {
        Eb1b0In { save_flag: true, version, value90: 7, value98: 9,
                  refs: [Some(1), None, Some(3), None],
                  conditions: Some((2, Some(0), None)),
                  debug_on: false, debug_header: None }
    }
    #[test]
    fn t_eb1b0_sizes() {
        let (mut out, mut log, mut rep) = (Stream::default(), Vec::new(), Vec::new());
        v007eb1b0(&eb(0x6a), &mut out, &mut log, &mut rep);
        assert_eq!(out.sizes, vec![4, 2, 4, 1, 4, 4, 4, 4, 2, 2, 2]);
        // length patch: cursor - lengthField = 33 total - 4 tag = 29
        assert_eq!(out.data[4] as u32 | ((out.data[5] as u32) << 8), 29);
    }
    #[test]
    fn t_eb1b0_old_version() {
        let (mut out, mut log, mut rep) = (Stream::default(), Vec::new(), Vec::new());
        v007eb1b0(&eb(0x69), &mut out, &mut log, &mut rep);
        assert_eq!(out.sizes, vec![4, 2, 4, 4, 4, 4, 4, 2, 2, 2]);
    }
    #[test]
    fn t_edf30_radius() {
        let a = [(true, 0, false, Pt::default())];
        assert_eq!(v007edf30(None, &a)[0].radius, 512.0);
        assert_eq!(v007edf30(Some(100.0), &a)[0].radius_squared, 65536.0);
        assert_eq!(v007edf30(Some(300.0), &a)[0].radius_squared, 90000.0);
    }
    #[test]
    fn t_edf30_skip() {
        let a = [(true, 1 << 11, false, Pt::default()), (true, 0, true, Pt::default()),
                 (false, 0, false, Pt::default())];
        assert!(v007edf30(None, &a).is_empty());
    }
    #[test]
    fn t_f0c70_replay() {
        let mut st = F0c70 { cached: Pt::new(1.0, 0.0, 0.0), sentinel: Pt::new(9.0, 9.0, 9.0),
                             records: vec![Pt::new(2.0, 0.0, 0.0), Pt::new(3.0, 0.0, 0.0)], index: 0 };
        let mut log = Vec::new();
        assert_eq!(v007f0c70(&mut st, &|| Pt::default(), &|p| p, &|_, _| {}, 0.0, &mut log).x, 2.0);
        assert_eq!(v007f0c70(&mut st, &|| Pt::default(), &|p| p, &|_, _| {}, 0.0, &mut log).x, 3.0);
        assert_eq!(st.index, 2);
    }
}
