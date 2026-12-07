//! m37: record slot fetch, recursive tree apply, weapon save.
use crate::common::*;

// ---- 0055f460: record slot fetch ----

/// Same grid fetch as the sibling: only the column is checked.
pub fn fetch_record_index(row: u32, column: u32) -> Option<usize> {
    crate::m18::fetch_slot_index(row, column)
}

// ---- 00542160: recursive tree apply ----

pub enum TreeNode {
    Group(Vec<TreeNode>),
    Leaf(bool),
    Empty,
}

/// Null node returns. A group recurses into each child in order. A
/// leaf looks its data up in the global registry; a hit applies the
/// context (flag false) then the context's secondary field (flag
/// true).
pub fn apply_tree(node: &TreeNode, trace: &mut Trace) {
    match node {
        TreeNode::Group(children) => {
            for child in children {
                apply_tree(child, trace);
            }
        }
        TreeNode::Leaf(found) => {
            if *found {
                ev(trace, "apply:context:false".into());
                ev(trace, "apply:secondary:true".into());
            }
        }
        TreeNode::Empty => {}
    }
}

// ---- 0054eb10: weapon save ----

pub struct WeaponSave {
    pub byte130: u8,
    pub vf188_field: Option<i32>,
    pub vf180_field: Option<i32>,
    pub f134: f32,
    pub f13c: f32,
    pub f138: f32,
    pub f148: i32,
    pub f154: i32,
    pub member_bit: bool,
    pub has_script: bool,
    pub script_field: i32,
    pub field14c: Option<i32>,
    pub field158: Option<i32>,
}

/// Prologue; member saves in D0, DC (model), 7C, 70, 114 (NIFZ/NIFT),
/// 30, 104 order; the raw 4-byte field 12C; RNAM byte; ZNAM/PNAM from
/// the two virtual getters when present; TNAM/BNAM/WNAM floats; NAM4
/// and NAM5 ints. With the member-30 bit, a present script saves
/// through its own call; without it, a present script writes SCRO
/// with its field 0C. CNAM/LNAM write fields 14C/158 when present.
/// Close call.
pub fn save_weapon(input: &WeaponSave, trace: &mut Trace) {
    ev(trace, "save-prologue".into());
    ev(trace, "save-d0-name".into());
    ev(trace, "save-dc-model:MODL:MODT".into());
    ev(trace, "save-7c".into());
    ev(trace, "save-70".into());
    ev(trace, "save-114:NIFZ:NIFT".into());
    ev(trace, "save-30".into());
    ev(trace, "save-104".into());
    ev(trace, "write-field12c:4".into());
    ev(trace, format!("write-rnam:{}", input.byte130));
    if let Some(v) = input.vf188_field {
        ev(trace, format!("write-znam:{}", v));
    }
    if let Some(v) = input.vf180_field {
        ev(trace, format!("write-pnam:{}", v));
    }
    ev(trace, format!("write-tnam:{}", input.f134));
    ev(trace, format!("write-bnam:{}", input.f13c));
    ev(trace, format!("write-wnam:{}", input.f138));
    ev(trace, format!("write-nam4:{}", input.f148));
    ev(trace, format!("write-nam5:{}", input.f154));
    if input.member_bit {
        if input.has_script {
            ev(trace, "script-save".into());
        }
    } else if input.has_script {
        ev(trace, format!("write-scro:{}", input.script_field));
    }
    if let Some(v) = input.field14c {
        ev(trace, format!("write-cnam:{}", v));
    }
    if let Some(v) = input.field158 {
        ev(trace, format!("write-lnam:{}", v));
    }
    ev(trace, "close-save".into());
}
