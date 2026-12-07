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
    /// Sequence name matched against the group table in the group scan.
    pub sequence_name: String,
    /// Sequence cycle type (0 = not looping) for the looping warnings.
    pub cycle_type: u32,
    /// Sound name resolution: (name, sound pointer value) pairs that the
    /// global sound manager can find; anything else is a bad note.
    pub sound_ids: Vec<(String, u32)>,
    /// Path-parse outputs used when a group type is made for a group
    /// other than group 2.
    pub move_kind: i32,
    pub weapon_kind: i32,
    pub power_kind: i32,
}

/// Enum note names, in kind order 0..16 (real values, INV-13 appendix).
pub static ENUM_NAMES: &[&str] = &[
    "Left", "Right", "BackLeft", "BackRight", "Idle", "Aware", "Attack", "Hit", "Death", "Equip",
    "Unequip", "CameraShake", "StopSounds", "HitShader", "RiderSoft", "RiderLoud", "Weapon1",
];

/// Slot name table [slot][kind], kind 0..9 (real values, INV-13 appendix).
/// Only slots 0..4 exist; the scan uses action values 0..4 and the
/// literal slot 3 of the two special cases.
pub static SLOT_NAMES: &[&[&str; 10]] = &[
    &["Start", "Start", "Start", "Start", "Start", "Start", "Start", "Start", "Start", "Start"],
    &["End", "End", "StartLoop", "Attach", "Detach", "Hit", "Hit", "Hold", "Release", "Fire"],
    &["", "", "EndLoop", "End", "End", "Eject", "End", "Release", "Attach", "Loop"],
    &["", "", "End", "", "", "a:", "", "Attach", "End", "End"],
    &["", "", "", "", "", "End", "", "End", "", ""],
];

/// One constructed note entry: 16 bytes.
/// +0x00 time (f32), +0x04 flag byte, +0x08 word (enum data / sound
/// third-parameter float bits), +0x0c word (sound pointer as int).
#[derive(Clone, Debug, PartialEq)]
pub struct AnimEntry {
    pub time: f32,
    pub flag: u8,
    pub word8: u32,
    pub word12: i32,
}

impl AnimEntry {
    pub fn new() -> Self {
        // Fresh-element initial values from the array grow routine.
        AnimEntry { time: 0.0, flag: 0xFA, word8: 1.0f32.to_bits(), word12: 0 }
    }
}

/// Entry array with the canon writer guards. The guards are asymmetric:
/// every writer requires index < count except the enum writer, which
/// also allows index == count.
#[derive(Default)]
pub struct AnimEntries {
    pub entries: Vec<AnimEntry>,
}

impl AnimEntries {
    pub fn grow(&mut self, new_count: usize) {
        while self.entries.len() < new_count {
            self.entries.push(AnimEntry::new());
        }
    }
    pub fn set_time(&mut self, index: usize, time: f32) -> bool {
        if index < self.entries.len() {
            self.entries[index].time = time;
            true
        } else {
            false
        }
    }
    pub fn set_sound_ptr(&mut self, index: usize, ptr: i32) -> bool {
        if index < self.entries.len() {
            self.entries[index].word12 = ptr;
            true
        } else {
            false
        }
    }
    pub fn set_word8_f32(&mut self, index: usize, v: f32) -> bool {
        if index < self.entries.len() {
            self.entries[index].word8 = v.to_bits();
            true
        } else {
            false
        }
    }
    /// Sound second parameter: byte = (u8)((float)value * 250.0), the
    /// multiplication done in double after the float conversion,
    /// truncated on conversion.
    pub fn set_byte_from_f64(&mut self, index: usize, value: f64) -> bool {
        if index < self.entries.len() {
            let v = value as f32;
            self.entries[index].flag = ((v as f64) * 250.0) as u8;
            true
        } else {
            false
        }
    }
    /// Enum writer: the only writer whose guard allows index == count.
    pub fn set_enum(&mut self, index: usize, kind: u8, data: i32) -> bool {
        if index <= self.entries.len() {
            if index == self.entries.len() {
                // Writing at count would land past the grown array in the
                // original layout; the model records the guard verdict
                // only, without growing.
                return true;
            }
            self.entries[index].flag = kind;
            self.entries[index].word8 = data as u32;
            true
        } else {
            false
        }
    }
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

/// C atof for the note parameters: optional spaces/sign, digits with an
/// optional fraction and exponent; no digits at all yields 0.0.
fn atof(s: &str) -> f64 {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i] == b' ' || b[i] == b'\t') {
        i += 1;
    }
    let start = i;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        i += 1;
    }
    let mut any = false;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        any = true;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            any = true;
        }
    }
    if !any {
        return 0.0;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'-' || b[j] == b'+') {
            j += 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            i = j;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
        }
    }
    s[start..i].parse::<f64>().unwrap_or(0.0)
}

/// Group table: 183 entries x (name, looping, kind, actions[5]).
/// Real values read from the original program data (INV-13 appendix);
/// the per-entry flag word is unused by this function and is not modelled.
pub static GROUP_TABLE: &[(&str, i32, u32, [i32; 5])] = &[
    ("Idle", 0, 1, [0,1,-1,0,0]),
    ("DynamicIdle", 0, 1, [0,1,-1,0,0]),
    ("SpecialIdle", 7, 2, [0,1,2,3,-1]),
    ("Forward", 1, 1, [0,1,-1,0,0]),
    ("Backward", 1, 1, [0,1,-1,0,0]),
    ("Left", 1, 1, [0,1,-1,0,0]),
    ("Right", 1, 1, [0,1,-1,0,0]),
    ("FastForward", 1, 1, [0,1,-1,0,0]),
    ("FastBackward", 1, 1, [0,1,-1,0,0]),
    ("FastLeft", 1, 1, [0,1,-1,0,0]),
    ("FastRight", 1, 1, [0,1,-1,0,0]),
    ("DodgeForward", 1, 0, [0,1,-1,0,0]),
    ("DodgeBack", 1, 0, [0,1,-1,0,0]),
    ("DodgeLeft", 1, 0, [0,1,-1,0,0]),
    ("DodgeRight", 1, 0, [0,1,-1,0,0]),
    ("TurnLeft", 1, 1, [0,1,-1,0,0]),
    ("TurnRight", 1, 1, [0,1,-1,0,0]),
    ("Aim", 4, 1, [0,1,-1,0,0]),
    ("AimUp", 5, 1, [0,1,-1,0,0]),
    ("AimDown", 6, 1, [0,1,-1,0,0]),
    ("AimIS", 4, 1, [0,1,-1,0,0]),
    ("AimISUp", 5, 1, [0,1,-1,0,0]),
    ("AimISDown", 6, 1, [0,1,-1,0,0]),
    ("Holster", 4, 0, [0,1,-1,0,0]),
    ("Equip", 4, 3, [0,1,2,-1,0]),
    ("Unequip", 4, 4, [0,1,2,-1,0]),
    ("AttackLeft", 4, 5, [0,1,2,3,4]),
    ("AttackLeftUp", 5, 5, [0,1,2,3,4]),
    ("AttackLeftDown", 6, 5, [0,1,2,3,4]),
    ("AttackLeftIS", 4, 5, [0,1,2,3,4]),
    ("AttackLeftISUp", 5, 5, [0,1,2,3,4]),
    ("AttackLeftISDown", 6, 5, [0,1,2,3,4]),
    ("AttackRight", 4, 5, [0,1,2,3,4]),
    ("AttackRightUp", 5, 5, [0,1,2,3,4]),
    ("AttackRightDown", 6, 5, [0,1,2,3,4]),
    ("AttackRightIS", 4, 5, [0,1,2,3,4]),
    ("AttackRightISUp", 5, 5, [0,1,2,3,4]),
    ("AttackRightISDown", 6, 5, [0,1,2,3,4]),
    ("Attack3", 4, 5, [0,1,2,3,4]),
    ("Attack3Up", 5, 5, [0,1,2,3,4]),
    ("Attack3Down", 6, 5, [0,1,2,3,4]),
    ("Attack3IS", 4, 5, [0,1,2,3,4]),
    ("Attack3ISUp", 5, 5, [0,1,2,3,4]),
    ("Attack3ISDown", 6, 5, [0,1,2,3,4]),
    ("Attack4", 4, 5, [0,1,2,3,4]),
    ("Attack4Up", 5, 5, [0,1,2,3,4]),
    ("Attack4Down", 6, 5, [0,1,2,3,4]),
    ("Attack4IS", 4, 5, [0,1,2,3,4]),
    ("Attack4ISUp", 5, 5, [0,1,2,3,4]),
    ("Attack4ISDown", 6, 5, [0,1,2,3,4]),
    ("Attack5", 4, 5, [0,1,2,3,4]),
    ("Attack5Up", 5, 5, [0,1,2,3,4]),
    ("Attack5Down", 6, 5, [0,1,2,3,4]),
    ("Attack5IS", 4, 5, [0,1,2,3,4]),
    ("Attack5ISUp", 5, 5, [0,1,2,3,4]),
    ("Attack5ISDown", 6, 5, [0,1,2,3,4]),
    ("Attack6", 4, 5, [0,1,2,3,4]),
    ("Attack6Up", 5, 5, [0,1,2,3,4]),
    ("Attack6Down", 6, 5, [0,1,2,3,4]),
    ("Attack6IS", 4, 5, [0,1,2,3,4]),
    ("Attack6ISUp", 5, 5, [0,1,2,3,4]),
    ("Attack6ISDown", 6, 5, [0,1,2,3,4]),
    ("Attack7", 4, 5, [0,1,2,3,4]),
    ("Attack7Up", 5, 5, [0,1,2,3,4]),
    ("Attack7Down", 6, 5, [0,1,2,3,4]),
    ("Attack7IS", 4, 5, [0,1,2,3,4]),
    ("Attack7ISUp", 5, 5, [0,1,2,3,4]),
    ("Attack7ISDown", 6, 5, [0,1,2,3,4]),
    ("Attack8", 4, 5, [0,1,2,3,4]),
    ("Attack8Up", 5, 5, [0,1,2,3,4]),
    ("Attack8Down", 6, 5, [0,1,2,3,4]),
    ("Attack8IS", 4, 5, [0,1,2,3,4]),
    ("Attack8ISUp", 5, 5, [0,1,2,3,4]),
    ("Attack8ISDown", 6, 5, [0,1,2,3,4]),
    ("AttackLoop", 4, 1, [0,1,-1,0,0]),
    ("AttackLoopUp", 5, 1, [0,1,-1,0,0]),
    ("AttackLoopDown", 6, 1, [0,1,-1,0,0]),
    ("AttackLoopIS", 4, 1, [0,1,-1,0,0]),
    ("AttackLoopISUp", 5, 1, [0,1,-1,0,0]),
    ("AttackLoopISDown", 6, 1, [0,1,-1,0,0]),
    ("AttackSpin", 4, 9, [0,1,2,3,-1]),
    ("AttackSpinUp", 5, 9, [0,1,2,3,-1]),
    ("AttackSpinDown", 6, 9, [0,1,2,3,-1]),
    ("AttackSpinIS", 4, 9, [0,1,2,3,-1]),
    ("AttackSpinISUp", 5, 9, [0,1,2,3,-1]),
    ("AttackSpinISDown", 6, 9, [0,1,2,3,-1]),
    ("AttackSpin2", 4, 9, [0,1,2,3,-1]),
    ("AttackSpin2Up", 5, 9, [0,1,2,3,-1]),
    ("AttackSpin2Down", 6, 9, [0,1,2,3,-1]),
    ("AttackSpin2IS", 4, 9, [0,1,2,3,-1]),
    ("AttackSpin2ISUp", 5, 9, [0,1,2,3,-1]),
    ("AttackSpin2ISDown", 6, 9, [0,1,2,3,-1]),
    ("AttackPower", 4, 6, [0,1,2,-1,0]),
    ("AttackForwardPower", 4, 6, [0,1,2,-1,0]),
    ("AttackBackPower", 4, 6, [0,1,2,-1,0]),
    ("AttackLeftPower", 4, 6, [0,1,2,-1,0]),
    ("AttackRightPower", 4, 6, [0,1,2,-1,0]),
    ("PlaceMine", 4, 8, [0,1,2,3,-1]),
    ("PlaceMineUp", 5, 8, [0,1,2,3,-1]),
    ("PlaceMineDown", 6, 8, [0,1,2,3,-1]),
    ("PlaceMineIS", 4, 8, [0,1,2,3,-1]),
    ("PlaceMineISUp", 5, 8, [0,1,2,3,-1]),
    ("PlaceMineISDown", 6, 8, [0,1,2,3,-1]),
    ("PlaceMine2", 4, 8, [0,1,2,3,-1]),
    ("PlaceMine2Up", 5, 8, [0,1,2,3,-1]),
    ("PlaceMine2Down", 6, 8, [0,1,2,3,-1]),
    ("PlaceMine2IS", 4, 8, [0,1,2,3,-1]),
    ("PlaceMine2ISUp", 5, 8, [0,1,2,3,-1]),
    ("PlaceMine2ISDown", 6, 8, [0,1,2,3,-1]),
    ("AttackThrow", 4, 7, [0,1,2,3,4]),
    ("AttackThrowUp", 5, 7, [0,1,2,3,4]),
    ("AttackThrowDown", 6, 7, [0,1,2,3,4]),
    ("AttackThrowIS", 4, 7, [0,1,2,3,4]),
    ("AttackThrowISUp", 5, 7, [0,1,2,3,4]),
    ("AttackThrowISDown", 6, 7, [0,1,2,3,4]),
    ("AttackThrow2", 4, 7, [0,1,2,3,4]),
    ("AttackThrow2Up", 5, 7, [0,1,2,3,4]),
    ("AttackThrow2Down", 6, 7, [0,1,2,3,4]),
    ("AttackThrow2IS", 4, 7, [0,1,2,3,4]),
    ("AttackThrow2ISUp", 5, 7, [0,1,2,3,4]),
    ("AttackThrow2ISDown", 6, 7, [0,1,2,3,4]),
    ("AttackThrow3", 4, 7, [0,1,2,3,4]),
    ("AttackThrow3Up", 5, 7, [0,1,2,3,4]),
    ("AttackThrow3Down", 6, 7, [0,1,2,3,4]),
    ("AttackThrow3IS", 4, 7, [0,1,2,3,4]),
    ("AttackThrow3ISUp", 5, 7, [0,1,2,3,4]),
    ("AttackThrow3ISDown", 6, 7, [0,1,2,3,4]),
    ("AttackThrow4", 4, 7, [0,1,2,3,4]),
    ("AttackThrow4Up", 5, 7, [0,1,2,3,4]),
    ("AttackThrow4Down", 6, 7, [0,1,2,3,4]),
    ("AttackThrow4IS", 4, 7, [0,1,2,3,4]),
    ("AttackThrow4ISUp", 5, 7, [0,1,2,3,4]),
    ("AttackThrow4ISDown", 6, 7, [0,1,2,3,4]),
    ("AttackThrow5", 4, 7, [0,1,2,3,4]),
    ("AttackThrow5Up", 5, 7, [0,1,2,3,4]),
    ("AttackThrow5Down", 6, 7, [0,1,2,3,4]),
    ("AttackThrow5IS", 4, 7, [0,1,2,3,4]),
    ("AttackThrow5ISUp", 5, 7, [0,1,2,3,4]),
    ("AttackThrow5ISDown", 6, 7, [0,1,2,3,4]),
    ("BlockIdle", 2, 1, [0,1,-1,0,0]),
    ("BlockHit", 4, 0, [0,1,-1,0,0]),
    ("Recoil", 4, 0, [0,1,-1,0,0]),
    ("ReloadA", 4, 0, [0,1,-1,0,0]),
    ("ReloadB", 4, 0, [0,1,-1,0,0]),
    ("ReloadC", 4, 0, [0,1,-1,0,0]),
    ("ReloadD", 4, 0, [0,1,-1,0,0]),
    ("ReloadE", 4, 0, [0,1,-1,0,0]),
    ("ReloadF", 4, 0, [0,1,-1,0,0]),
    ("ReloadG", 4, 0, [0,1,-1,0,0]),
    ("ReloadH", 4, 0, [0,1,-1,0,0]),
    ("ReloadI", 4, 0, [0,1,-1,0,0]),
    ("ReloadJ", 4, 0, [0,1,-1,0,0]),
    ("ReloadK", 4, 0, [0,1,-1,0,0]),
    ("JamA", 4, 0, [0,1,-1,0,0]),
    ("JamB", 4, 0, [0,1,-1,0,0]),
    ("JamC", 4, 0, [0,1,-1,0,0]),
    ("JamD", 4, 0, [0,1,-1,0,0]),
    ("JamE", 4, 0, [0,1,-1,0,0]),
    ("JamF", 4, 0, [0,1,-1,0,0]),
    ("JamG", 4, 0, [0,1,-1,0,0]),
    ("JamH", 4, 0, [0,1,-1,0,0]),
    ("JamI", 4, 0, [0,1,-1,0,0]),
    ("JamJ", 4, 0, [0,1,-1,0,0]),
    ("JamK", 4, 0, [0,1,-1,0,0]),
    ("Stagger", 1, 0, [0,1,-1,0,0]),
    ("Death", 20, 0, [0,1,-1,0,0]),
    ("Talking", 3, 0, [0,1,-1,0,0]),
    ("PipBoy", 2, 6, [0,1,2,-1,0]),
    ("JumpStart", 1, 0, [0,1,-1,0,0]),
    ("JumpLoop", 1, 1, [0,1,-1,0,0]),
    ("JumpLand", 1, 0, [0,1,-1,0,0]),
    ("HandGrip1", 2, 1, [0,1,-1,0,0]),
    ("HandGrip2", 2, 1, [0,1,-1,0,0]),
    ("HandGrip3", 2, 1, [0,1,-1,0,0]),
    ("JumpLoopForward", 1, 1, [0,1,-1,0,0]),
    ("JumpLoopBackward", 1, 1, [0,1,-1,0,0]),
    ("JumpLoopLeft", 1, 1, [0,1,-1,0,0]),
    ("JumpLoopRight", 1, 1, [0,1,-1,0,0]),
    ("PipBoyChild", 2, 6, [0,1,2,-1,0]),
    ("JumpLandForward", 1, 0, [0,1,-1,0,0]),
    ("JumpLandBackward", 1, 0, [0,1,-1,0,0]),
    ("JumpLandLeft", 1, 0, [0,1,-1,0,0]),
    ("JumpLandRight", 1, 0, [0,1,-1,0,0]),
];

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
    let mut morph_set = false;
    let mut entries = AnimEntries::default();
    // Group-scan state persists across every line and key of the call.
    let mut action: usize = 0;
    let mut prev_group: Option<usize> = None;
    let mut abort_all = false;
    for (key_index, key) in inp.keys.iter().enumerate() {
        if abort_all {
            break;
        }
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
        let mut line_offset = 0usize;
        for line in text.split('\r') {
            let this_offset = line_offset;
            line_offset += line.len() + 1;
            if line.is_empty() {
                continue;
            }
            if starts_ci(line, "m:") {
                // Morph line: first in the line chain. The character
                // after the prefix is stored only while the group's
                // morph byte is still 0. With no group the original
                // dereferences null (UB class, not reproduced).
                if group_created {
                    if !morph_set {
                        morph_set = true;
                        let ch = line[2..].chars().next().unwrap_or('\0');
                        ev(&mut t, format!("morph:{}", ch));
                    }
                } else {
                    ev(&mut t, "note:morph-before-group".into());
                }
            } else if starts_ci(line, "BlendIn:") {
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
            } else if starts_ci(line, "Sound:") || starts_ci(line, "Enum:") {
                let is_enum = starts_ci(line, "Enum:");
                // With no group the whole branch is skipped silently.
                if group_created {
                    // The value offset skips prefix + one character
                    // unconditionally (Enum: line+6, Sound: line+7).
                    let value = if line.len() > if is_enum { 6 } else { 7 } {
                        &line[if is_enum { 6 } else { 7 }..]
                    } else {
                        ""
                    };
                    // Split inside a copy: first ',' else first ' ';
                    // the second part's leading spaces are skipped; the
                    // third part is not trimmed.
                    let mut name = value;
                    let mut second: Option<&str> = None;
                    let mut third: Option<&str> = None;
                    if let Some(sep) = value.find(',').or_else(|| value.find(' ')) {
                        name = &value[..sep];
                        second = Some(&value[sep + 1..]);
                    }
                    if let Some(sec) = second {
                        let sec = sec.trim_start_matches(' ');
                        second = Some(sec);
                        if let Some(sep) = sec.find(',').or_else(|| sec.find(' ')) {
                            second = Some(&sec[..sep]);
                            third = Some(&sec[sep + 1..]);
                        }
                    }
                    let mut bad = false;
                    if is_enum {
                        let kind = ENUM_NAMES.iter().position(|n| n.eq_ignore_ascii_case(name));
                        match kind {
                            Some(kind) => {
                                let data = ((this_offset as i32) << 8) | key_index as i32;
                                let index = entries.entries.len();
                                entries.grow(index + 1);
                                entries.set_time(index, key.time);
                                entries.set_enum(index, kind as u8, data);
                                ev(&mut t, format!("entry:enum:{}:{}:{}", index, kind, data));
                            }
                            None => bad = true,
                        }
                    } else {
                        let found = inp.sound_ids.iter().find(|(n, _)| n.eq_ignore_ascii_case(name));
                        match found {
                            Some((_, ptr)) => {
                                let ptr = *ptr;
                                // The preload call happens before the
                                // entry is grown and written.
                                ev(&mut t, format!("sound:preload:{}", ptr));
                                let index = entries.entries.len();
                                entries.grow(index + 1);
                                entries.set_time(index, key.time);
                                entries.set_sound_ptr(index, ptr as i32);
                                ev(&mut t, format!("entry:sound:{}:{}", index, ptr));
                                if let Some(sec) = second {
                                    if !sec.is_empty() {
                                        entries.set_byte_from_f64(index, atof(sec));
                                        ev(&mut t, format!("entry:byte:{}:{}", index, entries.entries[index].flag));
                                    }
                                }
                                if let Some(th) = third {
                                    entries.set_word8_f32(index, atof(th) as f32);
                                    ev(&mut t, format!("entry:word8:{}:{}", index, entries.entries[index].word8));
                                }
                            }
                            None => bad = true,
                        }
                    }
                    if bad {
                        let frame = (key.time as f64 * 30.0) as i32;
                        ev(&mut t, format!("warn:bad-note:{}:{}", line, frame));
                        warned = true;
                    }
                }
            } else {
                // Group scan over the 183-entry group table.
                let mut group = 0usize;
                let mut scan_done = false;
                while group < GROUP_TABLE.len() {
                    if let Some(pg) = prev_group {
                        group = pg;
                    }
                    let (gname, looping, gkind, actions) = GROUP_TABLE[group];
                    if inp.sequence_name.eq_ignore_ascii_case(gname) {
                        prev_group = Some(group);
                        if action >= actions.len() {
                            // Out-of-table action: no slot can match, and
                            // the bad-note check below fires on action.
                            ev(&mut t, format!("warn:bad-note:{}:{}", line, (key.time as f64 * 30.0) as i32));
                            warned = true;
                            scan_done = true;
                            break;
                        }
                        let mut slot = actions[action];
                        if slot == -1 {
                            scan_done = true;
                            break;
                        }
                        // Special A: group 2, action 1, line starts with
                        // the slot-3 name for group 2's kind.
                        if group == 2 && action == 1 && starts_ci(line, SLOT_NAMES[3][gkind as usize]) {
                            action = 3;
                            slot = 3;
                        }
                        // Special B: kind 5, action 2, line starts with
                        // the slot-3 name for kind 5.
                        if gkind == 5 && action == 2 && starts_ci(line, SLOT_NAMES[3][5]) {
                            action = 3;
                            slot = 3;
                        }
                        if starts_ci(line, SLOT_NAMES[slot as usize][gkind as usize]) {
                            if !group_created {
                                group_created = true;
                                if group == 2 {
                                    ev(&mut t, "group:create:2:type:2".into());
                                } else {
                                    ev(
                                        &mut t,
                                        format!(
                                            "group:create:{}:maketype:{}:{}:{}",
                                            group, inp.move_kind, inp.weapon_kind, inp.power_kind
                                        ),
                                    );
                                }
                            }
                            if key.time > -1.0 {
                                ev(&mut t, format!("group:slot-time:{}:{}", slot, key.time));
                            }
                            if gkind == 1 && inp.cycle_type != 0 {
                                if looping != 1 {
                                    ev(&mut t, "warn:should-loop".into());
                                    warned = true;
                                }
                            } else if gkind != 1 && inp.cycle_type == 0 {
                                ev(&mut t, "warn:should-not-loop".into());
                                warned = true;
                            }
                            action += 1;
                            scan_done = true;
                            break;
                        }
                        if action == 5 || actions[action] == -1 {
                            ev(&mut t, format!("warn:bad-note:{}:{}", line, (key.time as f64 * 30.0) as i32));
                            warned = true;
                        }
                        scan_done = true;
                        break;
                    } else if prev_group == Some(group) {
                        scan_done = true;
                        break;
                    }
                    group += 1;
                }
                let _ = scan_done;
                if group >= GROUP_TABLE.len() && prev_group.is_none() {
                    // No group matched the sequence name: warn and cut
                    // off all remaining lines and keys.
                    ev(&mut t, format!("warn:unable-to-find:{}", inp.sequence_name));
                    warned = true;
                    abort_all = true;
                    break;
                }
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
