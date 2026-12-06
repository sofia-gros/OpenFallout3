//! Group 1A: slot allocator (0x0079bf10), recursive range insert (0x0078bc20),
//! node scaler (0x00795110). Evidence: hex addresses in comments only.

use crate::Id;

// ---------- 0x0079bf10 combat slot allocation ----------
pub struct SlotState {
    pub active: u8,
    pub limit: u8,
    pub width: u8,
    pub start: u8,
    pub flag4: bool,
    pub flag5: bool,
}
pub struct SavedRange {
    pub occupied: u32,
    pub active: u8,
    pub limit: u8,
}
pub trait SlotHost {
    fn fill_from_actor(&mut self, st: &mut SlotState, actor: Id); // 0x0079bce0
    fn width_for_scale(&mut self, scale: f32) -> u8; // 0x0079be90
    fn width_divisor(&self) -> f64; // global double at 0x00de73d0 (seam)
    fn actor_fixed_edge(&self, actor: Id) -> bool;
    fn actor_from_high_edge(&self, actor: Id) -> bool;
    fn actor_edge_check(&mut self, actor: Id) -> bool; // 0x00602060
}

/// Faithful port of the canon body at 0x0079bf10.
pub fn allocate_slot<H: SlotHost>(
    h: &mut H,
    st: &mut SlotState,
    actor: Id,
    scale: f32,
    saved: Option<&SavedRange>,
    first_flag: bool,
    second_flag: bool,
) -> bool {
    let mut occupied: u32 = 0;
    if let Some(s) = saved {
        st.limit = s.limit;
        st.active = s.active;
        occupied = s.occupied;
    } else {
        h.fill_from_actor(st, actor);
    }
    if st.active == 0 || st.limit == 0 {
        return false;
    }
    let limit_before_width = st.limit;
    if st.width == 0 {
        st.width = h.width_for_scale(scale);
    }
    let requested = st.width;
    if ((requested as f64 / h.width_divisor()) as u8) > limit_before_width {
        return false;
    }
    st.width = if requested < limit_before_width { requested } else { limit_before_width };
    if st.start != 0 {
        let previous_mask = ((2u32 << (st.width - 1)) - 1) << st.start;
        st.flag4 = first_flag;
        if occupied & previous_mask == 0 && st.flag5 == second_flag {
            return true;
        }
    }
    st.flag4 = first_flag;
    st.flag5 = second_flag;
    st.start = 0;
    let width_mask = (2u32 << (st.width - 1)) - 1;
    if h.actor_fixed_edge(actor) && !h.actor_edge_check(actor) && !st.flag4 {
        let edge: u8 = if st.flag5 { 0 } else { st.limit - st.width };
        if occupied & (width_mask << edge) == 0 {
            st.start = edge;
            return true;
        }
    } else {
        let range = st.limit as i32;
        let length = st.width as i32;
        if range / length != 2 {
            let half_r = ((st.limit as u32) >> 1) as i32;
            let center = half_r - (((st.width as u32) >> 1) as i32);
            let mut step = 0i32;
            let upper_bound = range - length;
            let mut past_range = false;
            let mut lower = center;
            loop {
                let mut side = 0i32;
                let candidates = if step > 0 { 2 } else { 1 };
                while side < candidates {
                    let selected = if side == 0 { lower } else { step + center };
                    if selected >= 0 && selected <= upper_bound {
                        if occupied & (width_mask << selected) == 0 {
                            st.start = selected as u8;
                            return true;
                        }
                    } else {
                        past_range = true;
                    }
                    side += 1;
                }
                step += 1;
                lower -= 1;
                if past_range {
                    break;
                }
            }
        } else if h.actor_from_high_edge(actor) {
            let mut selected = range - length;
            while selected >= 0 {
                if occupied & (width_mask << selected) == 0 {
                    st.start = selected as u8;
                    return true;
                }
                selected -= 1;
            }
        } else {
            let mut selected = 0i32;
            while selected <= (st.limit - st.width) as i32 {
                if occupied & (width_mask << selected) == 0 {
                    st.start = selected as u8;
                    return true;
                }
                selected += 1;
            }
        }
    }
    st.width = 0;
    st.start = 0;
    st.active = 0;
    st.limit = 0;
    st.flag4 = false;
    st.flag5 = false;
    false
}

// ---------- 0x0078bc20 recursive range insert ----------
pub struct RangeInsert {
    pub starts: [u32; 4],
    pub ends: [u32; 4],
    pub data: Vec<u32>,
    pub cursors: [u32; 4], // fields at +0x30,+0x34,+0x38,+0x3C
    pub capacity_short: u16, // field at +0x0A
}
pub trait RangeHost {
    fn append_value(&mut self, index_value: u32, child: u32); // owner call at 0x005b3880
    fn grow(&mut self, amount: i32); // 0x0078bac0
}
/// Faithful port of the canon body at 0x0078bc20 (recursive).
pub fn range_insert<H: RangeHost>(h: &mut H, s: &mut RangeInsert, child: u32, index: i32) {
    if index != -1 {
        let next_index = index + 1;
        if index < 3 {
            let start = s.starts[next_index as usize];
            let limit = s.ends[index as usize] + 1;
            if limit > start {
                let child_index = s.data[start as usize];
                range_insert(h, s, child_index, next_index);
                s.starts[next_index as usize] = s.ends[index as usize] + 1;
            }
        }
        h.append_value(s.ends[index as usize], child);
        s.ends[index as usize] += 1;
        if s.ends[index as usize] >= s.capacity_short as u32 {
            h.grow(100);
        }
    }
    for k in 0..4 {
        let current = s.cursors[k];
        let begin = s.starts[k];
        let end = s.ends[k];
        if !(current >= begin && current < end) {
            s.cursors[k] = begin;
        }
    }
}

// ---------- 0x00795110 node scaler ----------
#[derive(Clone, Copy, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub struct ScaleNode {
    pub radius: f32,
    pub center: Vec3,
    pub has_data: bool,
    pub data_is_geometry: bool, // kind check vs RTTI at 0x0116ec50
    pub rtti_pass: bool,         // helper at 0x00424d20 vs 0x0116ebd8
    pub children: Vec<(bool, f32)>, // (kind matches 0x0116ec00, value)
    pub stream_locked: bool,
    pub stream_count: i32,
    pub stream_stride: usize,
    pub stream_bytes: Vec<u8>, // y at element offset +4, element size = stride
    pub lock_ok: bool,
    pub vertices: Vec<Vec3>,
    pub coord_v: Vec<f32>,
}
pub trait ScaleHost {
    fn stream_begin(&mut self, n: &mut ScaleNode) -> bool; // 0x00831680(true)
    fn stream_lock(&mut self, n: &mut ScaleNode); // 0x00831730
    fn stream_end(&mut self, n: &mut ScaleNode); // 0x008316f0
}
/// Faithful port of the canon body at 0x00795110. Null node / null data early-outs preserved.
pub fn scale_node<H: ScaleHost>(h: &mut H, node: Option<&mut ScaleNode>, ratio: f32) {
    let node = match node {
        Some(n) => n,
        None => return,
    };
    node.radius *= ratio;
    node.center.x = ratio * node.center.x;
    node.center.y *= ratio;
    node.center.z = ratio * node.center.z;
    if !node.has_data {
        return;
    }
    if node.data_is_geometry {
        if node.rtti_pass {
            for (matches, value) in node.children.iter_mut() {
                if *matches {
                    *value = ratio * *value;
                }
            }
        }
        return;
    }
    if node.stream_locked {
        if !h.stream_begin(node) {
            return;
        }
        h.stream_lock(node);
        let mut i = 0i32;
        while i < node.stream_count {
            let off = node.stream_stride * i as usize + 4;
            let mut b = [0u8; 4];
            b.copy_from_slice(&node.stream_bytes[off..off + 4]);
            let y = f32::from_le_bytes(b) * ratio;
            node.stream_bytes[off..off + 4].copy_from_slice(&y.to_le_bytes());
            i += 1;
        }
        h.stream_end(node);
    } else if !node.vertices.is_empty() || !node.coord_v.is_empty() {
        let n = node.vertices.len();
        for i in 0..n {
            node.vertices[i].y *= ratio;
            node.coord_v[i] *= ratio;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct SlotH {
        divisor: f64,
        fixed: bool,
        high: bool,
    }
    impl SlotHost for SlotH {
        fn fill_from_actor(&mut self, st: &mut SlotState, _a: Id) {
            st.active = 1;
            st.limit = 4;
        }
        fn width_for_scale(&mut self, _s: f32) -> u8 { 2 }
        fn width_divisor(&self) -> f64 { self.divisor }
        fn actor_fixed_edge(&self, _a: Id) -> bool { self.fixed }
        fn actor_from_high_edge(&self, _a: Id) -> bool { self.high }
        fn actor_edge_check(&mut self, _a: Id) -> bool { false }
    }
    fn st() -> SlotState { SlotState { active: 0, limit: 0, width: 2, start: 0, flag4: false, flag5: false } }
    #[test]
    fn bf10_saved_inactive() {
        let mut h = SlotH { divisor: 1.0, fixed: false, high: false };
        let mut s = st();
        let saved = SavedRange { occupied: 0, active: 0, limit: 4 };
        assert!(!allocate_slot(&mut h, &mut s, 1, 1.0, Some(&saved), false, false));
        assert_eq!(s.limit, 4);
    }
    #[test]
    fn bf10_forward_scan_ratio2() {
        // precondition: saved null -> host fills active=1, limit=4; width preset 2; occupied 0
        let mut h = SlotH { divisor: 1.0, fixed: false, high: false };
        let mut s = st();
        assert!(allocate_slot(&mut h, &mut s, 1, 1.0, None, false, false));
        assert_eq!(s.start, 0);
    }
    #[test]
    fn bf10_too_wide() {
        let mut h = SlotH { divisor: 1.0, fixed: false, high: false };
        let mut s = st();
        s.width = 8;
        let saved = SavedRange { occupied: 0, active: 1, limit: 4 };
        assert!(!allocate_slot(&mut h, &mut s, 1, 1.0, Some(&saved), false, false));
        assert_eq!(s.width, 8); // early return before clamp/zero tail
    }
    #[test]
    fn bf10_fail_tail_zeroes() {
        let mut h = SlotH { divisor: 1.0, fixed: false, high: false };
        let mut s = st();
        let saved = SavedRange { occupied: u32::MAX, active: 1, limit: 4 };
        assert!(!allocate_slot(&mut h, &mut s, 1, 1.0, Some(&saved), true, true));
        assert_eq!((s.width, s.start, s.active, s.limit, s.flag4, s.flag5), (0, 0, 0, 0, false, false));
    }
    struct RH { appends: Vec<(u32, u32)>, grows: Vec<i32> }
    impl RangeHost for RH {
        fn append_value(&mut self, i: u32, c: u32) { self.appends.push((i, c)); }
        fn grow(&mut self, a: i32) { self.grows.push(a); }
    }
    #[test]
    fn bc20_clamp_only() {
        let mut h = RH { appends: vec![], grows: vec![] };
        let mut s = RangeInsert { starts: [10, 20, 30, 40], ends: [15, 25, 35, 45], data: vec![], cursors: [5, 22, 99, 40], capacity_short: 100 };
        range_insert(&mut h, &mut s, 7, -1);
        assert_eq!(s.cursors, [10, 22, 30, 40]);
        assert!(h.appends.is_empty());
    }
    #[test]
    fn bc20_append_and_grow() {
        // precondition: index 0, ends[0]+1 <= starts[1] so no recursion; capacity 16
        let mut h = RH { appends: vec![], grows: vec![] };
        let mut s = RangeInsert { starts: [0, 16, 30, 40], ends: [15, 25, 35, 45], data: vec![0; 64], cursors: [0, 22, 32, 42], capacity_short: 16 };
        range_insert(&mut h, &mut s, 9, 0);
        assert_eq!(h.appends, vec![(15, 9)]);
        assert_eq!(s.ends[0], 16);
        assert_eq!(h.grows, vec![100]);
    }
    struct SH;
    impl ScaleHost for SH {
        fn stream_begin(&mut self, _n: &mut ScaleNode) -> bool { true }
        fn stream_lock(&mut self, _n: &mut ScaleNode) {}
        fn stream_end(&mut self, _n: &mut ScaleNode) {}
    }
    fn node() -> ScaleNode {
        ScaleNode { radius: 1.0, center: Vec3 { x: 1.0, y: 2.0, z: 3.0 }, has_data: true, data_is_geometry: false, rtti_pass: false, children: vec![], stream_locked: false, stream_count: 0, stream_stride: 12, stream_bytes: vec![], lock_ok: true, vertices: vec![], coord_v: vec![] }
    }
    #[test]
    fn scale_geometry_child() {
        let mut n = node();
        n.data_is_geometry = true;
        n.rtti_pass = true;
        n.children = vec![(true, 2.0), (false, 3.0)];
        scale_node(&mut SH, Some(&mut n), 2.0);
        assert_eq!(n.children, vec![(true, 4.0), (false, 3.0)]);
        assert_eq!(n.radius, 2.0);
    }
    #[test]
    fn scale_vertices_fallback() {
        let mut n = node();
        n.vertices = vec![Vec3 { x: 1.0, y: 2.0, z: 3.0 }, Vec3 { x: 4.0, y: 5.0, z: 6.0 }];
        n.coord_v = vec![7.0, 8.0];
        scale_node(&mut SH, Some(&mut n), 3.0);
        assert_eq!(n.vertices[0].y, 6.0);
        assert_eq!(n.vertices[1].y, 15.0);
        assert_eq!(n.coord_v, vec![21.0, 24.0]);
        assert_eq!(n.vertices[0].x, 1.0);
    }
}
