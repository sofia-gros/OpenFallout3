// ---- 0x005becd0: nearest-entry query -----------------------------------------
// The near threshold constant in canon is unidentified: seam parameter.
// Trace (list branch): entries flagged with bit 0 are skipped; a height
// probe hit tracks the best (smallest) |height|, returning immediately when
// below the threshold; a miss tracks the best squared distance. Without a
// list, ids 0..count-1 are probed with no flag check. A found near entry
// wins over the distance fallback; no candidates at all -> (0xffff, false).
#[derive(Clone, Copy, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub trait NearestSeams {
    fn fetch_list(&mut self, p: &Vec3) -> Option<Vec<u16>>;
    fn entry_flagged(&mut self, id: u16) -> bool;
    fn height_probe(&mut self, id: u16, p: &Vec3) -> Option<f32>;
    fn entry_point(&mut self, id: u16) -> Vec3;
    fn fallback_count(&mut self) -> u32;
}

// 0x005becd0
pub fn nearest_entry<S: NearestSeams>(
    p: &Vec3,
    near_threshold: f32,
    seams: &mut S,
) -> (u16, bool) {
    let mut best_dist = f32::MAX;
    let mut dist_index: u16 = 0xffff;
    let mut near_index: u16 = 0xffff;
    if let Some(list) = seams.fetch_list(p) {
        let mut best_near = f32::MAX;
        let n = list.len();
        for i in 0..n {
            let id = list[i];
            if !seams.entry_flagged(id) {
                match seams.height_probe(id, p) {
                    Some(h) => {
                        let height = h.abs();
                        if height < best_near {
                            if height < near_threshold {
                                return (id, true);
                            }
                            best_near = height;
                            near_index = id;
                        }
                    }
                    None => {
                        let pt = seams.entry_point(id);
                        let dx = pt.x - p.x;
                        let dy = pt.y - p.y;
                        let dz = pt.z - p.z;
                        let d = dx * dx + dy * dy + dz * dz;
                        if d < best_dist {
                            best_dist = d;
                            dist_index = id;
                        }
                    }
                }
            }
        }
        if near_index != 0xffff {
            return (near_index, true);
        }
    } else {
        let mut best_near = f32::MAX;
        let n = seams.fallback_count();
        for i in 0..n {
            let id = i as u16;
            match seams.height_probe(id, p) {
                Some(h) => {
                    let height = h.abs();
                    if height < best_near {
                        if height < near_threshold {
                            return (id, true);
                        }
                        best_near = height;
                        near_index = id;
                    }
                }
                None => {
                    let pt = seams.entry_point(id);
                    let dx = pt.x - p.x;
                    let dy = pt.y - p.y;
                    let dz = pt.z - p.z;
                    let d = dx * dx + dy * dy + dz * dz;
                    if d < best_dist {
                        best_dist = d;
                        dist_index = id;
                    }
                }
            }
        }
        if near_index != 0xffff {
            return (near_index, true);
        }
    }
    if dist_index == 0xffff {
        return (0xffff, false);
    }
    (dist_index, false)
}

