// Stream load/save functions: 0x0094d280, 0x00951970, 0x0094ffc0, 0x00949df0.
use crate::common::Vec4;

// ---- shared swap helper ----
pub fn swap4(v: &mut [u32; 4]) {
    for x in v.iter_mut() {
        *x = x.swap_bytes();
    }
}

// ---- 0x0094d280: save owner with a paired frame ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SaveOwner94d280 {
    pub frame: [u32; 8],
    pub log: Vec<&'static str>,
    pub written: Vec<[u32; 4]>,
}

pub fn save_owner_94d280(o: &mut SaveOwner94d280, endian: u8) {
    o.log.push("save_binary_base");
    if endian != 1 {
        // canon swaps the whole 8-word frame in place
        for x in o.frame.iter_mut() {
            *x = x.swap_bytes();
        }
    }
    let first: [u32; 4] = o.frame[0..4].try_into().unwrap();
    let second: [u32; 4] = o.frame[4..8].try_into().unwrap();
    o.written.push(first);
    o.written.push(second);
    if endian != 1 {
        let mut f: [u32; 4] = o.frame[0..4].try_into().unwrap();
        swap4(&mut f);
        o.frame[0..4].copy_from_slice(&f);
        let mut s: [u32; 4] = o.frame[4..8].try_into().unwrap();
        swap4(&mut s);
        o.frame[4..8].copy_from_slice(&s);
    }
}

// ---- 0x00951970: shader apply ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shader951970 {
    pub link_inner_target: Option<i32>,
    pub has_link: bool,
    pub log: Vec<&'static str>,
    pub target_set: Option<Option<i32>>,
    pub prepare_calls: u32,
}

pub fn apply_shader_951970(s: &mut Shader951970) {
    let target = if s.has_link {
        s.link_inner_target
    } else {
        None
    };
    // canon: target pointer is null when any link in the chain is missing;
    // here None target and missing chain both surface as None.
    s.target_set = Some(target);
    s.log.push("set_target");
    s.log.push("get_block");
    s.prepare_calls += 1;
    s.log.push("prepare");
    s.log.push("base_apply");
    s.prepare_calls += 1;
    s.log.push("prepare");
}

// ---- 0x0094ffc0: rigid body save ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigidBody94ffc0 {
    pub entity_mass: f32,
    pub entity_value: Vec4,
    pub linked: i32,
    pub log: Vec<&'static str>,
    pub written_mass: Option<f32>,
    pub written_value: Option<Vec4>,
    pub saved_link: Option<i32>,
}

pub fn save_rigid_body_94ffc0(b: &mut RigidBody94ffc0) {
    b.log.push("lock");
    b.log.push("save_base");
    b.written_mass = Some(b.entity_mass);
    b.written_value = Some(b.entity_value);
    b.saved_link = Some(b.linked);
    b.log.push("save_link");
    b.log.push("unlock");
}

// ---- 0x00949df0: transform-pair object load ----
#[derive(Clone, Debug)]
pub struct LoadObj949df0 {
    pub ta_cols: [Vec4; 3],
    pub ta_translation: Vec4,
    pub tb_cols: [Vec4; 3],
    pub tb_translation: Vec4,
    pub f11c: i32,
    pub f12c: i32,
    pub f130: i32,
    pub f104: i32,
    pub f108: i32,
    pub f_f8: f32,
    pub c_a2: u8,
    pub log: Vec<&'static str>,
    pub pos: i32,
}

impl Default for LoadObj949df0 {
    fn default() -> Self {
        LoadObj949df0 {
            ta_cols: [Vec4::default(); 3],
            ta_translation: Vec4::default(),
            tb_cols: [Vec4::default(); 3],
            tb_translation: Vec4::default(),
            f11c: 0,
            f12c: 0,
            f130: 0,
            f104: 0,
            f108: 0,
            f_f8: 0.0,
            c_a2: 0,
            log: Vec::new(),
            pos: 0,
        }
    }
}

pub struct Ref949df0 {
    pub w04: i32,
    pub w06: i32,
    pub deleted: bool,
}

// Read seam: supplies field values in canon read order and advances pos by
// the byte counts the canon reader reports (modelled as the requested size).
pub struct LoadInput949df0 {
    pub ta: ([Vec4; 3], Vec4),
    pub tb: ([Vec4; 3], Vec4),
    pub ints: [i32; 5], // 11c, 12c, 130, 104, 108 in read order
    pub f_f8: f32,
    pub version: u32,
    pub ref_obj: Option<Ref949df0>,
    pub c_a2: u8,
}

pub fn load_object_949df0(o: &mut LoadObj949df0, input: &LoadInput949df0) -> Option<Ref949df0> {
    o.log.push("load_binary_base");
    o.ta_cols = input.ta.0;
    o.ta_translation = input.ta.1;
    o.pos += 0x40;
    o.tb_cols = input.tb.0;
    o.tb_translation = input.tb.1;
    o.pos += 0x40;
    o.f11c = input.ints[0];
    o.pos += 4;
    o.f12c = input.ints[1];
    o.pos += 4;
    o.f130 = input.ints[2];
    o.pos += 4;
    o.f104 = input.ints[3];
    o.pos += 4;
    o.f108 = input.ints[4];
    o.pos += 4;
    o.f_f8 = input.f_f8;
    o.pos += 4;

    if o.f_f8 == 0.0 {
        o.f_f8 = 100.0;
    }

    o.ta_cols[1] = o.ta_cols[1].normalize3();
    o.ta_cols[0] = o.ta_cols[0].normalize3();
    o.tb_cols[1] = o.tb_cols[1].normalize3();
    o.tb_cols[0] = o.tb_cols[0].normalize3();

    let mut ref_obj = input.ref_obj.as_ref().map(|r| Ref949df0 {
        w04: r.w04,
        w06: r.w06,
        deleted: false,
    });
    if input.version > 0x1d {
        o.log.push("resolve_ref");
        o.log.push("attach_a");
        o.log.push("attach_b");
        o.log.push("attach_c");
        if let Some(r) = ref_obj.as_mut() {
            o.c_a2 = input.c_a2;
            o.pos += 1;
            if r.w04 != 0 {
                r.w06 -= 1;
                if r.w06 == 0 {
                    r.deleted = true;
                }
            }
        }
    }
    ref_obj
}
