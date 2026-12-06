//! Band F2: package procedure select 0x005a9540.
//! References are ids; 0 = absent.

pub use crate::band_f::RefId;

// ---- 0x005a9540: package procedure select --------------------------------
// Trace: a switch on the package type; the full mapping table is in
// MAPPING.md. Early returns set 0x16 in the form-type sub-switches.
// When the final procedure value is -1 (0xffffffff), a message is
// formatted (seam), the procedure becomes 0 and the package type is set
// to 6. In type 0 with a target whose three references are all absent,
// canon leaves the previous procedure value untouched (the draft
// preserves the incoming field value).
// The form-type lookup is a composition of two seams (object reference,
// then form type), except type 2 / kind 1, where canon applies the form
// type directly to the acoustic reference.
pub trait ProcedureSeams {
    fn object_reference(&mut self, r: RefId) -> RefId;
    fn form_type(&mut self, r: RefId) -> u32;
    fn location_valid(&mut self) -> bool;
    fn location2_mode(&mut self) -> Option<Loc2Info>;
    fn invalid_package_message(&mut self);
    fn set_package_type(&mut self, t: i32);
}

#[derive(Clone, Copy, Default)]
pub struct TargetInfo {
    pub kind: i32,
    pub obj_ref: RefId,
    pub acoustic_ref: RefId,
    pub type2_value: i32,
}

#[derive(Clone, Copy, Default)]
pub struct Loc2Info {
    pub mode_is_6: bool,
    pub has_obj: bool,
    pub has_c: bool,
    pub has_d: bool,
}

pub struct ProcedurePkg {
    pub pack_type: i32,
    pub procedure: i32,
    pub target: Option<TargetInfo>,
    pub has_location: bool,
    pub linked_ref: RefId,
}

const INVALID: i32 = -1;

pub fn package_procedure<S: ProcedureSeams>(pkg: &mut ProcedurePkg, seams: &mut S) {
    let mut procedure = pkg.procedure;
    match pkg.pack_type {
        5 => procedure = 1,
        6 => procedure = 0,
        0 => match pkg.target {
            None => {
                procedure = if pkg.has_location && seams.location_valid() {
                    1
                } else {
                    0
                };
            }
            Some(t) => {
                if t.obj_ref != 0 || t.acoustic_ref != 0 || t.type2_value != 0 {
                    let mut has_result = false;
                    match t.kind {
                        0 => {
                            let r = seams.object_reference(t.obj_ref);
                            let ft = seams.form_type(r);
                            match ft {
                                0x2a => {
                                    pkg.procedure = 0x16;
                                    return;
                                }
                                0x15 | 0x1b | 0x1c | 0x20 | 0x21 | 0x25 | 0x26 | 0x27 | 0x2b => {
                                    has_result = true;
                                }
                                _ => {}
                            }
                        }
                        3 => {
                            if pkg.linked_ref != 0 {
                                let r = seams.object_reference(pkg.linked_ref);
                                let ft = seams.form_type(r);
                                match ft {
                                    0x2a => {
                                        pkg.procedure = 0x16;
                                        return;
                                    }
                                    0x15 | 0x1b | 0x1c | 0x20 | 0x21 | 0x25 | 0x26 | 0x27
                                    | 0x2b => {
                                        has_result = true;
                                    }
                                    _ => {}
                                }
                            }
                        }
                        1 => {
                            let r = seams.object_reference(t.acoustic_ref);
                            let ft = seams.form_type(r);
                            match ft {
                                0x2a => {
                                    pkg.procedure = 0x16;
                                    return;
                                }
                                0x15 | 0x1c | 0x20 | 0x21 | 0x25 | 0x26 | 0x27 | 0x2b => {
                                    has_result = true;
                                }
                                _ => {
                                    pkg.procedure = 0x1a;
                                    return;
                                }
                            }
                        }
                        2 => match t.type2_value {
                            0xe => {
                                pkg.procedure = 0x16;
                                return;
                            }
                            1 | 6 | 10 | 11 | 0xf => {
                                has_result = true;
                            }
                            _ => {
                                pkg.procedure = 0x1a;
                                return;
                            }
                        },
                        _ => {}
                    }
                    procedure = if has_result { 2 } else { 3 };
                }
            }
        },
        3 => procedure = 5,
        4 => procedure = 4,
        1 => {
            if pkg.target.is_some() {
                match seams.location2_mode() {
                    Some(info) if info.mode_is_6 || info.has_obj || info.has_c || info.has_d => {
                        procedure = 7;
                    }
                    _ => procedure = 0x2d,
                }
            } else {
                procedure = INVALID;
            }
        }
        15 => procedure = 0xa,
        2 => {
            if let Some(t) = pkg.target {
                let mut has_result = false;
                match t.kind {
                    0 => {
                        if t.obj_ref != 0 {
                            let r = seams.object_reference(t.obj_ref);
                            if r != 0
                                && (seams.form_type(r) == 0x2a || seams.form_type(r) == 0x2b)
                            {
                                has_result = true;
                            }
                        }
                    }
                    3 => {
                        if pkg.linked_ref != 0 {
                            let r = seams.object_reference(pkg.linked_ref);
                            if r != 0
                                && (seams.form_type(r) == 0x2a || seams.form_type(r) == 0x2b)
                            {
                                has_result = true;
                            }
                        }
                    }
                    1 => {
                        if (t.acoustic_ref != 0 && seams.form_type(t.acoustic_ref) == 0x2a)
                            || seams.form_type(t.acoustic_ref) == 0x2b
                        {
                            has_result = true;
                        }
                    }
                    2 => {
                        if t.type2_value == 0xe || t.type2_value == 0xf {
                            has_result = true;
                        }
                    }
                    _ => {}
                }
                procedure = if has_result { 8 } else { 9 };
            } else {
                procedure = INVALID;
            }
        }
        18 => procedure = 0xc,
        28 => procedure = 0xa,
        20 => procedure = 0xd,
        21 => procedure = 0xb,
        23 => procedure = 0x14,
        26 => procedure = 0x15,
        27 => procedure = 0x19,
        7 => procedure = 0x1b,
        8 => procedure = 0x1c,
        16 => procedure = 0x2c,
        9 => procedure = 0x1e,
        29 => procedure = 0x1f,
        22 => procedure = 0x13,
        10 => procedure = 0x20,
        24 => procedure = 0xf,
        30 => procedure = 0x21,
        31 => procedure = 0x24,
        12 => procedure = 0x25,
        13 => procedure = 0x26,
        32 => procedure = 0x27,
        33 => procedure = 0x28,
        14 => procedure = 0x29,
        34 => procedure = 0x2a,
        35 => procedure = 0x2b,
        36 => procedure = 0x2e,
        _ => procedure = INVALID,
    }
    pkg.procedure = procedure;
    if pkg.procedure == INVALID {
        seams.invalid_package_message();
        pkg.procedure = 0;
        seams.set_package_type(6);
        pkg.pack_type = 6;
    }
}

