// ---- 0x005beb00: best height-probe entry ---------------------------------------
// Canon gate constants are unidentified: seam parameters (low_gate,
// high_gate, immediate). The +50.0 in the flag computation is identified.
// Trace: no list -> -1. limit starts at -FLT_MAX and is overwritten by the
// region seam when a region exists; flag = p.z < limit + 50.0 (double
// promotion in canon). Flagged entries are skipped; a failed probe skips;
// when flag is false, values below low_gate skip; values above high_gate
// skip; |v| folds as best, returning the id at once when below immediate.
pub trait BestHeightSeams {
    fn fetch_list(&mut self, p: &[f32; 3]) -> Option<Vec<u16>>;
    fn entry_flagged(&mut self, id: u16) -> bool;
    fn probe(&mut self, id: u16, p: &[f32; 3], a3: i32) -> Option<f32>;
    fn region_limit(&mut self, p: &[f32; 3]) -> Option<f32>;
}

// 0x005beb00
pub fn best_height_entry<S: BestHeightSeams>(
    p: &[f32; 3],
    a3: i32,
    low_gate: f32,
    high_gate: f32,
    immediate: f32,
    seams: &mut S,
) -> i16 {
    let list = seams.fetch_list(p);
    let mut best_index: u16 = 0xffff;
    let list = match list {
        None => return best_index as i16,
        Some(l) => l,
    };
    let n = list.len();
    let mut best = f32::MAX;
    let mut limit = -f32::MAX;
    if let Some(l) = seams.region_limit(p) {
        limit = l;
    }
    let flag = (p[2] as f64) < (limit as f64) + 50.0;
    for i in 0..n {
        let id = list[i];
        if seams.entry_flagged(id) {
            continue;
        }
        let mut v = match seams.probe(id, p, a3) {
            None => continue,
            Some(v) => v,
        };
        if !flag && v < low_gate {
            continue;
        }
        if v > high_gate {
            continue;
        }
        v = v.abs();
        if v < best {
            if v < immediate {
                return id as i16;
            }
            best = v;
            best_index = id;
        }
    }
    best_index as i16
}

