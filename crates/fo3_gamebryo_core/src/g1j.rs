//! g1j: 0054c5c0 (animation group construction from note keys).
use crate::common::*;

pub struct KeyIn {
    pub text: Option<String>,
    pub time: f32,
}

#[derive(Default)]
pub struct AnimGroupIn {
    pub root_name: String,
    pub blocks: Vec<String>,
    pub keys: Vec<KeyIn>,
}

fn starts_ci(s: &str, prefix: &str) -> bool {
    s.len() >= prefix.len() && s[..prefix.len()].eq_ignore_ascii_case(prefix)
}

fn atol(s: &str) -> i64 {
    // C atol: skip spaces, optional sign, digits
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let mut sign = 1i64;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        if b[i] == b'-' {
            sign = -1;
        }
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as i64;
        i += 1;
    }
    sign * v
}

pub fn animgroup(inp: &AnimGroupIn) -> (Trace, bool) {
    let mut t = Vec::new();
    let mut warned = false;
    ev(&mut t, "mute:1".into());
    let non_accum = format!("{} NonAccum", inp.root_name);
    let mut root_index: i32 = -1;
    let mut non_accum_index: i32 = -1;
    for (i, name) in inp.blocks.iter().enumerate() {
        if name.is_empty() {
            ev(&mut t, format!("warn:no-name:{}", i));
        } else if name.eq_ignore_ascii_case(&inp.root_name) {
            root_index = i as i32;
        } else if name.eq_ignore_ascii_case(&non_accum) {
            non_accum_index = i as i32;
        }
        if root_index != -1 && non_accum_index != -1 {
            ev(&mut t, format!("prio:{}->{}", root_index, non_accum_index));
            break;
        }
    }
    ev(&mut t, "path:parse".into());
    let mut group_created = false;
    // The canon morph-key prefix is an unidentified seam string constant;
    // lines matching it cannot be recognised in the draft and fall to the
    // generic line record (FIN item, see PLACEMENT.md).
    let _morph_prefix_seam = ();
    for key in &inp.keys {
        let text = match &key.text {
            Some(s) => s.clone(),
            None => {
                ev(&mut t, "warn:empty-key".into());
                warned = true;
                continue;
            }
        };
        if starts_ci(&text, "prn:") {
            // canon dereferences the group even when null (UB class);
            // the draft emits the event only when a group exists.
            if group_created {
                let off = if text.as_bytes().get(4) == Some(&b' ') { 5 } else { 4 };
                ev(&mut t, format!("parent:{}", &text[off..]));
            } else {
                ev(&mut t, "note:prn-before-group".into());
            }
            continue;
        }
        for line in text.split('\r') {
            if line.is_empty() {
                continue;
            }
            if starts_ci(line, "BlendIn:") {
                let off = if line.as_bytes().get(8) == Some(&b' ') { 9 } else { 8 };
                ev(&mut t, format!("blendin:{}", atol(&line[off..])));
            } else if starts_ci(line, "BlendOut:") {
                let off = if line.as_bytes().get(9) == Some(&b' ') { 10 } else { 9 };
                ev(&mut t, format!("blendout:{}", atol(&line[off..])));
            } else if starts_ci(line, "Blend:") {
                let off = if line.as_bytes().get(6) == Some(&b' ') { 7 } else { 6 };
                ev(&mut t, format!("blend:{}", atol(&line[off..])));
            } else if starts_ci(line, "Decal:") {
                let off = if line.as_bytes().get(6) == Some(&b' ') { 7 } else { 6 };
                ev(&mut t, format!("decal:{}", atol(&line[off..])));
            } else {
                // group-action lines and Sound:/Enum: lines are resolved
                // against seam tables at placement; the draft records
                // the line for FIN element-level matching.
                ev(&mut t, format!("line:{}", line));
                group_created = true;
            }
        }
    }
    if group_created {
        ev(&mut t, "finalise:sequence".into());
    }
    ev(&mut t, "mute:0".into());
    if warned {
        ev(&mut t, "warn:summary".into());
    }
    (t, warned)
}

/// Phase 4 finalisation: kind-driven last-slot selection and time fixes.
/// Returns (warned, trace). Times are the group's slot times [0..4].
pub fn animgroup_finalise(kind: u32, times_in: [f32; 4], blend: i32, blend_in: i32, blend_out: i32) -> (bool, Trace) {
    let mut t = Vec::new();
    let mut times = times_in;
    let mut warned = false;
    let first = 0usize;
    let last: usize = match kind {
        7 => 4,
        8 => 3,
        9 => 3,
        5 => {
            if times[2] < times[1] {
                times[2] = times[1];
                ev(&mut t, format!("fix:2={}", times[2]));
            }
            4
        }
        6 => 2,
        2 => {
            if times[1] < times[0] {
                times[1] = times[0];
                ev(&mut t, format!("fix:1={}", times[1]));
            }
            if times[2] <= times[1] {
                times[2] = times[3];
                ev(&mut t, format!("fix:2={}", times[2]));
            }
            3
        }
        3 | 4 => 2,
        _ => 1,
    };
    // slot index 4 exists in canon (array is larger); the draft models
    // times beyond index 3 as the last provided value.
    let last_time = if last <= 3 { times[last] } else { times[3] };
    if last_time <= times[first] {
        ev(&mut t, "warn:end-le-start".into());
        warned = true;
    }
    if blend != 0 && (blend_in != 0 || blend_out != 0) {
        ev(&mut t, "warn:blend-conflict".into());
        warned = true;
    }
    (warned, t)
}
