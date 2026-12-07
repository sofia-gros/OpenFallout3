//! m23: NPC difference/init, body-part resolution, conditional stream writes.
use crate::common::*;

// ---- 005559d0: NPC difference ----

pub struct NpcView {
    pub data_differs: bool,
    pub f130_differs: bool,
    pub f198: i32,
    pub other_198: i32,
    pub f19c_differs: bool,
    pub f1a0_differs: bool,
    pub f1b8_differs: bool,
    pub payload_differs: bool,
    pub style: u32,
    pub other_style: u32,
    pub sub16: i32,
    pub other_sub16: i32,
    pub item_count: u32,
    pub other_item_count: u32,
    pub items_contained: bool,
    pub f1d4_differs: bool,
    pub f1d8_differs: bool,
}

/// Cast failure or base difference means different; then the 28-byte
/// data block, fields 130, 198 (against the other's *derived* 198),
/// 19C, 1A0, 1B8; the payload comparator; combat style; the sub-object
/// virtual; the item-list counts; containment of every own item in the
/// other list; finally floats 1D4 and 1D8.
pub fn npc_differs(cast: Option<(bool, NpcView)>) -> bool {
    let (base_differs, o) = match cast {
        None => return true,
        Some(p) => p,
    };
    if base_differs {
        return true;
    }
    if o.data_differs || o.f130_differs {
        return true;
    }
    if o.f198 != o.other_198 {
        return true;
    }
    if o.f19c_differs || o.f1a0_differs || o.f1b8_differs {
        return true;
    }
    if o.payload_differs {
        return true;
    }
    if o.style != o.other_style {
        return true;
    }
    if o.sub16 != o.other_sub16 {
        return true;
    }
    if o.item_count != o.other_item_count {
        return true;
    }
    if !o.items_contained {
        return true;
    }
    if o.f1d4_differs || o.f1d8_differs {
        return true;
    }
    false
}

// ---- 00557780: NPC post-load init ----

pub struct NpcInit {
    pub deleted: bool,
    pub acbs_flag2: bool,
    pub has_class: bool,
    pub vtable_pred: bool,
    pub combat_style: Option<u32>,
    pub combat_resolved: Option<u32>,
    pub package_count: i32,
    pub height: f32,
    pub default_height: f32,
}

/// Deleted (flag bit 3) returns at once. ACBS flag bit 2 registers the
/// NPC in the global list. Eight member inits run in f4, 64, 90, 10c,
/// 30, 7c, 70, 104 order. The class pointer resolves silently. The
/// vtable predicate (slot 0x144) true runs the init call with false.
/// The combat style resolves with the MASTERFILE log on failure; a
/// missing style is defaulted. An empty package list triggers the
/// count call with 1; a zero height takes the default height. A final
/// call with 1 closes.
pub fn init_npc(input: &NpcInit, height: &mut f32, style: &mut Option<u32>, trace: &mut Trace) {
    if input.deleted {
        return;
    }
    if input.acbs_flag2 {
        ev(trace, "register-npc-list".into());
    }
    for name in ["f4", "64", "90", "10c", "30", "7c", "70", "104"] {
        ev(trace, format!("member-init:{}", name));
    }
    if input.has_class {
        ev(trace, "resolve-class".into());
    }
    if input.vtable_pred {
        ev(trace, "init-call:false".into());
    }
    if let Some(raw) = input.combat_style {
        ev(trace, format!("resolve-style:{}", raw));
        *style = input.combat_resolved;
        if style.is_none() {
            ev(trace, "log:combat-style-not-found".into());
        }
    }
    if style.is_none() {
        ev(trace, "set-default-style".into());
        *style = Some(0);
    }
    if input.package_count <= 0 {
        ev(trace, "package-call:1".into());
    }
    if input.height == 0.0 {
        *height = input.default_height;
    }
    ev(trace, "final-call:1".into());
}

// ---- 00541e80: body-part reference resolution ----

/// Null owner or an owner with the deleted flag returns. Six fields
/// resolve in order: 6C explosion, 68 debris, 80 explosion, 7C debris,
/// A0 and A4 impact-data sets — each only when its stored id is
/// nonzero.
pub fn resolve_body_part(
    owner: Option<bool>,
    fields: &mut [Option<u32>; 6],
    resolved: &[Option<u32>; 6],
    trace: &mut Trace,
) {
    let deleted = match owner {
        None => return,
        Some(d) => d,
    };
    if deleted {
        return;
    }
    let kinds = ["explosion", "debris", "explosion", "debris", "impact-set", "impact-set"];
    for (i, field) in fields.iter_mut().enumerate() {
        if let Some(id) = *field {
            ev(trace, format!("resolve:{}:{}", kinds[i], id));
            *field = resolved[i];
        }
    }
}

// ---- 0055d4a0: conditional stream write ----

pub struct GroupWrite {
    pub byte00: u8,
    pub byte01: u8,
    pub children: Vec<(u8, Option<u32>)>,
}

/// Base write first. Stream flag bit 1 writes field 3C (1 byte); bit 2
/// writes field 40 (4 bytes). The sign flag writes the groups under a
/// count mark: per group its two bytes, then children under their own
/// mark (kind byte, has byte, and the 4-byte value when present),
/// patching both counts. Bit 30 runs the saver member; bit 29 writes
/// the links (only those with a nonzero target: id then target, 4
/// bytes each) under a count mark.
pub fn write_conditional(
    stream_flags: u32,
    groups: &[GroupWrite],
    links: &[(i32, i32)],
    has_saver: bool,
    trace: &mut Trace,
) {
    ev(trace, "base-write".into());
    if (stream_flags >> 1) & 1 == 1 {
        ev(trace, "write:3c:1".into());
    }
    if (stream_flags >> 2) & 1 == 1 {
        ev(trace, "write:40:4".into());
    }
    if stream_flags & 0x8000_0000 != 0 {
        let mut group_count = 0u32;
        ev(trace, "mark-groups".into());
        for group in groups {
            ev(trace, format!("write-group-bytes:{}:{}", group.byte00, group.byte01));
            let mut child_count = 0u32;
            ev(trace, "mark-children".into());
            for (kind, value) in &group.children {
                ev(trace, format!("write-child-kind:{}", kind));
                ev(trace, format!("write-child-has:{}", value.is_some()));
                if let Some(v) = value {
                    ev(trace, format!("write-child-value:{}", v));
                }
                child_count += 1;
            }
            ev(trace, format!("patch-child-count:{}", child_count));
            group_count += 1;
        }
        ev(trace, format!("patch-group-count:{}", group_count));
    }
    if (stream_flags >> 30) & 1 == 1 && has_saver {
        ev(trace, "saver-call".into());
    }
    if (stream_flags >> 29) & 1 == 1 {
        let mut link_count = 0u32;
        ev(trace, "mark-links".into());
        for (id, target) in links {
            if *target != 0 {
                ev(trace, format!("write-link:{}:{}", id, target));
                link_count += 1;
            }
        }
        ev(trace, format!("patch-link-count:{}", link_count));
    }
}

// ---- 00546230: single resource resolution ----

/// A nonzero stored id resolves through the source's file context.
/// Failure logs one of two messages depending on the source's own
/// predicate (with name, or with id).
pub fn resolve_single_resource(
    stored: &mut Option<u32>,
    source_has_context: bool,
    resolved_ok: bool,
    trace: &mut Trace,
) {
    if let Some(id) = *stored {
        ev(trace, format!("resolve-resource:{}", id));
        if !resolved_ok {
            if source_has_context {
                ev(trace, format!("log:resource-missing-name:{}", id));
            } else {
                ev(trace, format!("log:resource-missing-id:{}", id));
            }
            *stored = None;
        }
    }
}
