// Camera update. Canon address in comments: 0x00508630. Globals/callees are seams; arithmetic exact.

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl Vec3 {
    fn add(self, b: Vec3) -> Vec3 { Vec3 { x: self.x + b.x, y: self.y + b.y, z: self.z + b.z } }
    fn sub(self, b: Vec3) -> Vec3 { Vec3 { x: self.x - b.x, y: self.y - b.y, z: self.z - b.z } }
    fn scale(self, s: f32) -> Vec3 { Vec3 { x: self.x * s, y: self.y * s, z: self.z * s } }
    fn len(self) -> f32 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
}

#[derive(Clone, Copy, Default)]
pub struct Rect7 {
    pub f: [f32; 7],
}

pub struct CamState {
    pub pos: Vec3,
    pub tag_vec: Vec3,
    pub saved: Vec3,
    pub delta: Vec3,
    pub blend_active: bool,
    pub blend_suppress: bool,
    pub blend_t: f32,
    pub blend_ratio: f32,
    pub blend_dur: f32, // seam global at 0x0107197c
    pub arrived: bool,
    pub threshold_a: f32, // seam constant at 0x00f50860
    pub threshold_b: f32, // seam constant at 0x00f5086c
    pub scale_const: f64, // seam constant at 0x00dc13b8
    pub calls: Vec<String>,
}

pub struct Ctrl {
    pub pos: Vec3,
    pub queue_len: i32,
    pub first_rect: Option<Rect7>,
}
pub struct Target {
    pub field34: u32,
    pub off: Vec3,
}

pub struct Seams<'a> {
    pub obj_check0: &'a mut dyn FnMut() -> bool,
    pub obj_set1: &'a mut dyn FnMut(),
    pub place: &'a mut dyn FnMut(u32),
    pub tag_match: &'a mut dyn FnMut() -> bool,
    pub tag_vec_value: Vec3,
    pub place2: &'a mut dyn FnMut(Vec3, Vec3),
    pub sound: &'a mut dyn FnMut(&str, u32),
    pub temp_pos: &'a mut dyn FnMut() -> Vec3,
    pub counts: &'a mut dyn FnMut() -> (u32, u32),
    pub apply_rect: &'a mut dyn FnMut(Rect7),
    pub base_rect: Rect7,
}

// 0x00508630
#[allow(clippy::too_many_arguments)]
pub fn camera_update(
    st: &mut CamState,
    ctrl: Option<&Ctrl>,
    target: Option<&Target>,
    other: Option<u32>,
    global_other: u32,
    flags: u32,
    mode: u32,
    mode38: u32,
    dt: f32,
    seams: &mut Seams,
) {
    let Some(ctrl) = ctrl else { return };
    st.calls.push(format!("update_params dt={dt} a=true"));
    st.pos = ctrl.pos;
    let mut v = st.pos;
    if st.arrived {
        if !(seams.obj_check0)() {
            (seams.obj_set1)();
            tail(st, &mut v, seams);
            return;
        }
    }
    if flags & 1 != 0 {
        if ((!(flags >> 2)) as u8 & 1) == 1 {
            if let (Some(field), 2) = (other, mode) {
                (seams.place)(field);
            } else {
                (seams.place)(global_other);
            }
        } else {
            (seams.place)(global_other);
        }
    } else if let Some(t) = target {
        (seams.place)(t.field34);
    }
    if let Some(t) = target {
        let mut flag = false;
        if (seams.tag_match)() {
            st.tag_vec = seams.tag_vec_value;
            flag = true;
        }
        let off = t.off;
        v = v.add(off);
        (seams.place2)(v, off);
        st.saved = v;
        if st.blend_active {
            let dv = v.sub(st.tag_vec);
            st.delta = dv;
            let len = dv.len();
            if len <= st.threshold_a {
                st.blend_active = false;
                st.blend_t = 0.0;
            } else if mode38 == 0 {
                st.blend_active = false;
                st.blend_t = 0.0;
            } else {
                if flag && !st.blend_suppress {
                    (seams.sound)("UIVATSCameraIn", 0x121);
                    st.calls.push("sound_start 0".into());
                }
                st.blend_ratio = (dt - st.blend_t) * (1.0f32 / st.blend_dur);
                if st.blend_ratio >= 1.0 {
                    st.blend_active = false;
                    st.blend_t = 0.0;
                } else {
                    st.saved = st.delta.scale(st.blend_ratio).add(st.tag_vec);
                }
            }
        }
        if ctrl.queue_len > 0 {
            if let Some(c1) = ctrl.first_rect {
                let (a_u, b_u) = (seams.counts)();
                let a = a_u as f32 as f64;
                let b = b_u as f32 as f64;
                let f = (a / b / st.scale_const) as f32;
                let mut c2 = seams.base_rect;
                c2.f[0] = c1.f[0] * f;
                c2.f[1] = c1.f[1] * f;
                c2.f[2] = c1.f[2];
                c2.f[3] = c1.f[3];
                (seams.apply_rect)(c2);
            }
        }
    }
    tail(st, &mut v, seams);
}

fn tail(st: &mut CamState, v: &mut Vec3, seams: &mut Seams) {
    let tp = (seams.temp_pos)();
    let d = tp.sub(*v);
    if d.len() <= st.threshold_b {
        st.arrived = true;
    }
    let _ = v;
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> CamState {
        CamState { pos: Vec3::default(), tag_vec: Vec3::default(), saved: Vec3::default(), delta: Vec3::default(), blend_active: false, blend_suppress: false, blend_t: 0.0, blend_ratio: 0.0, blend_dur: 2.0, arrived: false, threshold_a: 1.0, threshold_b: 0.5, scale_const: 1.0, calls: Vec::new() }
    }
    #[test]
    fn no_ctrl() {
        let mut st = state();
        let mut s = Seams { obj_check0: &mut || true, obj_set1: &mut || {}, place: &mut |_| {}, tag_match: &mut || false, tag_vec_value: Vec3::default(), place2: &mut |_, _| {}, sound: &mut |_, _| {}, temp_pos: &mut Vec3::default, counts: &mut || (0, 1), apply_rect: &mut |_| {}, base_rect: Rect7::default() };
        camera_update(&mut st, None, None, None, 0, 0, 0, 0, 0.016, &mut s);
        assert!(st.calls.is_empty() && !st.arrived);
    }
    #[test]
    fn blend_half() {
        let mut st = state();
        st.blend_active = true;
        let ctrl = Ctrl { pos: Vec3::default(), queue_len: 0, first_rect: None };
        let tgt = Target { field34: 5, off: Vec3 { x: 10.0, y: 0.0, z: 0.0 } };
        let mut s = Seams { obj_check0: &mut || true, obj_set1: &mut || {}, place: &mut |_| {}, tag_match: &mut || false, tag_vec_value: Vec3::default(), place2: &mut |_, _| {}, sound: &mut |_, _| {}, temp_pos: &mut || Vec3 { x: 10.0, y: 0.0, z: 0.0 }, counts: &mut || (0, 1), apply_rect: &mut |_| {}, base_rect: Rect7::default() };
        camera_update(&mut st, Some(&ctrl), Some(&tgt), None, 0, 0, 0, 1, 1.0, &mut s);
        assert_eq!(st.saved, Vec3 { x: 5.0, y: 0.0, z: 0.0 });
        assert!(st.blend_active && st.arrived);
    }
}
