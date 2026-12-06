// ---- 0x005af5a0: debris fade update ---------------------------------------
// The range limit constant in canon is unidentified: named seam parameter.
pub trait DebrisSeams {
    fn base_update(&mut self, a1: f32) -> bool;
    fn debris_node(&mut self) -> Option<usize>;
    fn node_of(&mut self, obj: usize) -> Option<usize>;
    fn apply_fade(&mut self, node: usize, ratio: f32);
}

pub struct Debris {
    pub field08: f32, // +0x08
    pub field10: f32, // +0x10
    pub flag21: bool, // +0x21
}

// 0x005af5a0
pub fn debris_update<S: DebrisSeams>(
    debris: &Debris,
    a1: f32,
    range_limit: f32,
    seams: &mut S,
) -> bool {
    let result = seams.base_update(a1);
    if debris.flag21 {
        return false;
    }
    if result {
        let d = debris.field08 - debris.field10;
        if d >= 0.0 && d <= range_limit {
            if let Some(obj) = seams.debris_node() {
                if let Some(node) = seams.node_of(obj) {
                    seams.apply_fade(node, d / range_limit);
                }
            }
        }
    }
    result
}
