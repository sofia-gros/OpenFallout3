// Group g1h: frame / LOD selection.
// Evidence: 0x00ba2a80, 0x00ba23d0, 0x00ba4bd0.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameOut {
    pub active: u8,
    pub data: Option<usize>, // element offset into the list data (i32 elements; canon offset = index*8 elements)
    pub value: i32,
    pub weight: f32,
    pub index: i16,
    pub data2: Option<usize>,
    pub value2: i32,
    pub weight2: f32,
    pub index2: i16,
    pub blend: u8,
}

pub trait FrameHost {
    fn prep(&self, out: &mut FrameOut); // seam: frame prep (0x00ba26e0)
    fn global_vec_a(&self) -> [f32; 3]; // seam: global vector at 0x01068af4
    fn global_vec_b(&self) -> [f32; 3]; // seam: global vector at 0x01068b04
    fn degrees_factor(&self) -> f64; // seam constant at 0x00e31f80
    fn full_turn(&self) -> f32; // seam constant at 0x00de7c38
    fn lod_select(&self, start: f32, count: u16, x: f32, z: f32, p: f32, base: f32) -> (f32, f32, i16, i16); // seam: frame weight selection (0x00ba14c0)
}

fn lerp(t: f32, a: f32, b: f32) -> f32 {
    a + (b - a) * t
}

// 0x00ba2a80: animated frame selection.
#[allow(clippy::too_many_arguments)]
pub fn frame_select_2a80<H: FrameHost>(
    host: &H,
    out: &mut FrameOut,
    pass_count: u16,
    list: Option<usize>, // base id of the frame data list
    f20: f32,
    f28: f32,
    min_value: u8,
    flags: u32,
) {
    host.prep(out);
    if out.active != 0 && pass_count != 0 {
        let scale2 = (out.weight - min_value as f32) / (255.0f32 - min_value as f32);
        let _va = host.global_vec_a();
        let vb = host.global_vec_b();
        let neg = [-vb[0], -vb[1], -vb[2]];
        let mut angle = ((neg[1] as f64).atan2(neg[0] as f64) * host.degrees_factor()) as f32;
        if angle < 0.0 {
            angle += host.full_turn();
        }
        let mut w3 = -1.0f32;
        let mut wtmp = -1.0f32;
        let mut sa: i16 = -1;
        let mut s3: i16 = -1;
        let us_n = pass_count;
        let half = 0.5f32 / us_n as f32;
        let tval = lerp(angle / host.full_turn(), half, 1.0f32 - half);
        let (a, b, c, d) = host.lod_select(tval, us_n, half, f28, f20, min_value as f32);
        w3 = a;
        wtmp = b;
        sa = c;
        s3 = d;
        sa = pass_count as i16 - 1 - sa;
        s3 = pass_count as i16 - 1 - s3;
        while sa >= us_n as i16 {
            sa -= us_n as i16;
        }
        while s3 >= us_n as i16 {
            s3 -= us_n as i16;
        }
        if flags & 0x20 != 0 {
            out.active = 1;
            if w3 < wtmp {
                out.data = list.map(|b| b + sa as usize * 8);
                out.weight = lerp(scale2, min_value as f32, 255.0);
                out.blend = 0;
            } else {
                out.data = list.map(|b| b + s3 as usize * 8);
                out.weight = lerp(scale2, min_value as f32, 255.0);
                out.blend = 0;
            }
        } else {
            out.data = list.map(|b| b + sa as usize * 8);
            out.weight = lerp(scale2, w3, 255.0);
            out.index = sa;
            out.value2 = out.value;
            out.data2 = list.map(|b| b + s3 as usize * 8);
            out.index2 = s3;
            out.blend = 1;
            out.weight2 = lerp(scale2, wtmp, 255.0);
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GeomSlot {
    pub active: bool,
    pub alpha: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RuntimeOut {
    pub first: GeomSlot,
    pub second: GeomSlot,
}

pub trait RuntimeHost {
    fn data_count(&self) -> u32; // seam: tree data count
    fn extra_flag(&self) -> bool; // seam flag at 0x01178274
    fn global_vec_b(&self) -> [f32; 3]; // seam: global vector at 0x01068b04
    fn setup_slot(&mut self, slot: u8, index: u16, angle: f32, angle2: f32, scale: f32); // seam: geometry setup (two variants share this seam; variant recorded by caller context)
    fn setup_base(&mut self, slot: u8, index: u16, angle: f32, angle2: f32, scale: f32); // seam: geometry base setup
    fn lod_select(&self, start: f32, count: u16, x: f32, z: f32, p: f32, base: f32) -> (f32, f32, i16, i16); // seam (0x00ba14c0)
    fn lod_value(&self) -> f32; // seam: current LOD value (state or data)
    fn pick_index(&self, v: f32) -> u16; // seam: LOD index pick (0x00ba1f80)
}

// 0x00ba23d0: runtime frame/LOD fill.
#[allow(clippy::too_many_arguments)]
pub fn runtime_frame_23d0<H: RuntimeHost>(
    host: &mut H,
    out: &mut RuntimeOut,
    forced_lod: i16,
    lod_mode: i32,
    lod_near: f32,
    lod_far: f32,
    scale: f32,
    lod_transition: f32,
    alpha: u8,
) {
    let count4 = (host.data_count() & 0xffff) as u16;
    let count2 = count4 + (host.extra_flag() as u16);
    let pos2 = host.global_vec_b();
    let pos1 = pos2;
    let angle_val = ((pos1[1] as f64).atan2(pos1[0] as f64) * 57.295780181884766f64) as f32;
    let angle5 = (((pos1[2] as f64).asin()) * -57.295780181884766f64) as f32;
    let mut index_ = 0u16;
    while index_ < count4 {
        host.setup_base(0, index_, angle_val, angle5, scale);
        index_ += 1;
    }
    if forced_lod > -1 {
        host.setup_slot(0, forced_lod as u16, angle_val, angle5, scale);
        out.first.active = true;
        out.first.alpha = alpha as f32;
        out.second.active = false;
    } else if lod_mode == 1 {
        let mut a_angle = -1.0f32;
        let mut angle3 = -1.0f32;
        let mut index6: i16 = -1;
        let mut index_x: i16 = -1;
        let (a, b, c, d) = host.lod_select(host.lod_value(), count2, lod_near, lod_transition, lod_far, alpha as f32);
        a_angle = a;
        angle3 = b;
        index6 = c;
        index_x = d;
        out.first.active = index6 != -1 && index6 < count4 as i16;
        if out.first.active {
            host.setup_slot(0, index6 as u16, angle_val, angle5, scale);
            out.first.alpha = a_angle;
        }
        out.second.active = index_x != -1 && index_x < count4 as i16;
        if out.second.active {
            host.setup_slot(1, index_x as u16, angle_val, angle5, scale);
            out.second.alpha = angle3;
        }
    } else if lod_mode == 3 {
        host.setup_slot(0, 0, angle_val, angle5, scale);
        out.first.active = true;
        out.first.alpha = alpha as f32;
        out.second.active = false;
    } else {
        let index_val = host.pick_index(-1.0);
        if index_val < count4 {
            host.setup_slot(0, index_val, angle_val, angle5, scale);
            out.first.active = true;
            out.first.alpha = alpha as f32;
        }
        out.second.active = false;
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeomVectors {
    pub v58: Vec<f32>,
    pub v68: Vec<f32>,
    pub v78: Vec<f32>,
    pub v88: Vec<f32>,
    pub v98: Vec<f32>,
    pub va8: Vec<f32>,
    pub vb8: Vec<f32>,
    pub vc8: Vec<f32>,
    pub vd8: Vec<f32>,
    pub ve8: Vec<f32>,
    pub vf8: Vec<f32>,
    pub v108: Vec<i8>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeomOut {
    pub level: i32,
    pub count: i16,
    pub data: u32,
    pub extra: u32,
    pub vertices: u16,
    pub positions: bool,
    pub normals: bool,
    pub texcoords: bool,
    pub colors: bool,
    pub indices: bool,
    pub tangents: bool,
    pub attr1: bool,
    pub attr2: bool,
    pub bytes: bool,
    pub blend: f32,
}

pub trait GeomHost {
    fn count_for(&self, index: u16) -> i16; // seam: geometry count query
    fn data_for(&self, index: u16) -> u32; // seam: geometry data query
    fn extra_for(&self, index: u16) -> u32; // seam: geometry extra query
    fn pick_level(&self, v: f32) -> u16; // seam: level pick (0x00ba1f20)
    fn extra_flag(&self) -> bool; // seam flag at 0x01178274
    fn lod_select4(&self, start: f32, count: u16, x: f32, z: f32, p: f32, base: f32, out2: &mut f32) -> (f32, i16); // seam: lod select variant whose last output overwrites the distance local
    fn log_error(&mut self, msg_id: u32, len: usize); // seam: logger (message at 0x00ea72a0, length 0x44)
}

// 0x00ba4bd0: geometry output fill.
#[allow(clippy::too_many_arguments)]
pub fn geom_output_4bd0<H: GeomHost>(
    host: &mut H,
    out: &mut GeomOut,
    geom: Option<&GeomVectors>,
    level: i16,
    tree_levels: u16,
    tree_distance: f32,
    override_distance: Option<f32>,
    a: f32,
    b: f32,
    d: f32,
    blend_byte: u8,
) {
    match geom {
        Some(g) => {
            out.vertices = (g.v68.len() / 3) as u16;
            out.positions = !g.v58.is_empty();
            out.indices = !g.v68.is_empty();
            out.normals = !g.v88.is_empty();
            out.texcoords = !g.v98.is_empty();
            out.colors = !g.va8.is_empty();
            out.tangents = !g.vb8.is_empty();
            out.attr1 = !g.ve8.is_empty();
            out.attr2 = !g.vf8.is_empty();
            out.bytes = !g.v108.is_empty();
            let index = if level == -1 { host.pick_level(-1.0) } else { level as u16 };
            out.level = index as i16 as i32;
            out.count = host.count_for(index);
            out.data = host.data_for(index);
            out.extra = host.extra_for(index);
            if host.extra_flag() {
                let count = tree_levels + 1;
                let mut weight_a = -1.0f32;
                let mut selected_a: i16 = -1;
                let mut distance = override_distance.unwrap_or(tree_distance);
                let weight_b = blend_byte as f32;
                let mut aux = 0.0f32;
                let (wa, sa) = host.lod_select4(distance, count, a, d, b, weight_b, &mut aux);
                weight_a = wa;
                selected_a = sa;
                // canon passes &distance as the final output: aux write lands in distance (unused afterwards)
                distance = aux;
                let _ = distance;
                if selected_a == (count - 2) as i16 {
                    out.blend = weight_a;
                } else if selected_a == (count - 1) as i16 {
                    out.blend = 255.0;
                    out.level = -1;
                } else {
                    out.blend = weight_b;
                }
            } else {
                out.blend = blend_byte as f32;
            }
        }
        None => {
            host.log_error(1, 0x44);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct FH;
    impl FrameHost for FH {
        fn prep(&self, out: &mut FrameOut) { out.active = 1; out.weight = 0.0; out.value = 42; }
        fn global_vec_a(&self) -> [f32; 3] { [1.0, 0.0, 0.0] }
        fn global_vec_b(&self) -> [f32; 3] { [0.0, 1.0, 0.0] }
        fn degrees_factor(&self) -> f64 { 57.295780181884766 }
        fn full_turn(&self) -> f32 { 360.0 }
        fn lod_select(&self, _s: f32, _c: u16, _x: f32, _z: f32, _p: f32, _b: f32) -> (f32, f32, i16, i16) {
            (10.0, 20.0, 1, 2)
        }
    }

    #[test]
    fn frame_select_blend_branch() {
        let mut out = FrameOut::default();
        frame_select_2a80(&FH, &mut out, 4, Some(1000), 1.0, 2.0, 0, 0);
        // sa = 4-1-1 = 2; s3 = 4-1-2 = 1
        assert_eq!(out.data, Some(1000 + 2 * 8));
        assert_eq!(out.data2, Some(1000 + 1 * 8));
        assert_eq!(out.index, 2);
        assert_eq!(out.index2, 1);
        assert_eq!(out.weight, 10.0); // lerp(0, 10, 255) with scale2 = 0
        assert_eq!(out.weight2, 20.0);
        assert_eq!(out.blend, 1);
        assert_eq!(out.value2, 42);
    }

    #[derive(Default)]
    struct RH {
        calls: RefCell<Vec<String>>,
    }
    impl RuntimeHost for RH {
        fn data_count(&self) -> u32 { 2 }
        fn extra_flag(&self) -> bool { false }
        fn global_vec_b(&self) -> [f32; 3] { [0.0, 1.0, 0.0] }
        fn setup_slot(&mut self, slot: u8, index: u16, _a: f32, _b: f32, _s: f32) {
            self.calls.borrow_mut().push(format!("slot {slot} {index}"));
        }
        fn setup_base(&mut self, slot: u8, index: u16, _a: f32, _b: f32, _s: f32) {
            self.calls.borrow_mut().push(format!("base {slot} {index}"));
        }
        fn lod_select(&self, _s: f32, _c: u16, _x: f32, _z: f32, _p: f32, _b: f32) -> (f32, f32, i16, i16) {
            (30.0, 40.0, 0, 1)
        }
        fn lod_value(&self) -> f32 { 0.5 }
        fn pick_index(&self, _v: f32) -> u16 { 0 }
    }

    #[test]
    fn runtime_forced_and_mode1() {
        let mut h = RH::default();
        let mut out = RuntimeOut::default();
        runtime_frame_23d0(&mut h, &mut out, 0, 0, 0.1, 0.9, 1.0, 0.5, 200);
        assert!(out.first.active);
        assert_eq!(out.first.alpha, 200.0);
        assert!(!out.second.active);
        let mut h2 = RH::default();
        let mut out2 = RuntimeOut::default();
        runtime_frame_23d0(&mut h2, &mut out2, -1, 1, 0.1, 0.9, 1.0, 0.5, 200);
        assert!(out2.first.active && out2.second.active);
        assert_eq!(out2.first.alpha, 30.0);
        assert_eq!(out2.second.alpha, 40.0);
    }

    #[derive(Default)]
    struct GH {
        logged: RefCell<Vec<usize>>,
    }
    impl GeomHost for GH {
        fn count_for(&self, _i: u16) -> i16 { 3 }
        fn data_for(&self, _i: u16) -> u32 { 11 }
        fn extra_for(&self, _i: u16) -> u32 { 12 }
        fn pick_level(&self, _v: f32) -> u16 { 0 }
        fn extra_flag(&self) -> bool { true }
        fn lod_select4(&self, _s: f32, _c: u16, _x: f32, _z: f32, _p: f32, _b: f32, out2: &mut f32) -> (f32, i16) {
            *out2 = 0.0;
            (77.0, 0) // selected == count-2 when count = 2
        }
        fn log_error(&mut self, _id: u32, len: usize) { self.logged.borrow_mut().push(len); }
    }

    #[test]
    fn geom_output_cases() {
        let mut h = GH::default();
        let mut out = GeomOut::default();
        let g = GeomVectors { v68: vec![0.0; 9], v58: vec![1.0], ..Default::default() };
        geom_output_4bd0(&mut h, &mut out, Some(&g), -1, 1, 5.0, None, 0.1, 0.2, 0.3, 9);
        assert_eq!(out.vertices, 3);
        assert_eq!(out.blend, 77.0);
        assert_eq!(out.level, 0);
        let mut out2 = GeomOut::default();
        geom_output_4bd0(&mut h, &mut out2, None, -1, 1, 5.0, None, 0.1, 0.2, 0.3, 9);
        assert_eq!(*h.logged.borrow(), vec![0x44]);
    }
}
