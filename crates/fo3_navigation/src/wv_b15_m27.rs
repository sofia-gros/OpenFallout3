//! Twenty-seventh group of the 005e0000 block: the variable
//! cross-reference build and the location validate.

/// A three-field key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Key3 {
    pub id: i32,
    pub index: u16,
    pub extra: i32,
}

/// One variable entry for the cross-reference build.
pub struct VarEntry {
    pub kind: u32,
    pub index08: u16,
    pub word0c: i32,
    pub reference: Key3,
}

/// A built record.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct CrossRecord {
    pub k1: Key3,
    pub k2: Key3,
    pub flag: bool,
}

/// 0x005e27a0: builds the cross references: each variable of
/// kind 4 with an index other than 0xFFFF produces a record
/// (k2 = key (0, index, word), k1 = the variable's reference,
/// flag true) appended to the record array (grow event). The
/// primary find for k1 (predicate modelled as full key equality)
/// either records the found index in the id list (once) or, when
/// absent, ensures k1 exists in the secondary list; k2 is ensured
/// in the primary list. Afterwards the id list is sorted (the
/// canon sort seam) and the primary entries at those indices are
/// removed from the back with shrinking (events).
pub fn build_cross_references(
    vars: &[VarEntry],
    records: &mut Vec<CrossRecord>,
    primary: &mut Vec<Key3>,
    secondary: &mut Vec<Key3>,
    events: &mut Vec<(&'static str, i32)>,
) {
    let mut ids: Vec<i32> = Vec::new();
    for var in vars {
        if var.kind != 4 || var.index08 == 0xffff {
            continue;
        }
        let rec = CrossRecord {
            k1: var.reference,
            k2: Key3 { id: 0, index: var.index08, extra: var.word0c },
            flag: true,
        };
        records.push(rec);
        events.push(("record_add", var.word0c));
        match primary.iter().position(|k| *k == rec.k1) {
            Some(found) => {
                if !ids.contains(&(found as i32)) {
                    ids.push(found as i32);
                    events.push(("id_add", found as i32));
                }
            }
            None => {
                if !secondary.contains(&rec.k1) {
                    secondary.push(rec.k1);
                    events.push(("secondary_add", rec.k1.id));
                }
            }
        }
        if !primary.contains(&rec.k2) {
            primary.push(rec.k2);
            events.push(("primary_add", rec.k2.extra));
        }
    }
    if !ids.is_empty() {
        ids.sort();
        for back in (0..ids.len()).rev() {
            let index = ids[back] as usize;
            primary.remove(index);
            events.push(("primary_remove", ids[back]));
        }
    }
}

/// Inputs for the location validate.
pub struct ValidateInfo {
    pub token: u64,
    pub bounds_contains: Option<bool>,
    pub mesh_deleted: Option<bool>,
}

/// 0x005fdde0: validates the location: the invalid flag (bit 1)
/// fails at once; with neither info nor source it fails; with an
/// info, its disabled bit decides. With only a source, the info
/// list is collected (seam) and pruned: an info with bounds keeps
/// only itself when the bounds contain the location (clear + add
/// + break), and is removed when they do not; an info without
/// bounds is removed when its mesh resolves and is deleted.
/// Exactly one survivor is adopted (source cleared, valid set,
/// true); otherwise the graph check (0x005fd770) decides the
/// valid flag and the result.
pub fn validate_location(
    invalid: bool,
    has_info: bool,
    info_disabled: bool,
    has_source: bool,
    collect: &dyn Fn() -> Vec<ValidateInfo>,
    graph_check: &dyn Fn() -> bool,
    events: &mut Vec<(&'static str, u64)>,
) -> (bool, Option<u64>, bool) {
    if invalid {
        return (false, None, false);
    }
    if !has_info && !has_source {
        return (false, None, false);
    }
    if has_info {
        return (!info_disabled, None, !info_disabled);
    }
    let mut infos = collect();
    let mut i = 0usize;
    while i < infos.len() {
        let info = &infos[i];
        match info.bounds_contains {
            Some(true) => {
                let token = info.token;
                infos.clear();
                infos.push(ValidateInfo { token, bounds_contains: None, mesh_deleted: None });
                events.push(("adopt_bounds", token));
                break;
            }
            Some(false) => {
                let token = info.token;
                infos.remove(i);
                events.push(("remove_info", token));
            }
            None => {
                if info.mesh_deleted == Some(true) {
                    let token = info.token;
                    infos.remove(i);
                    events.push(("remove_info", token));
                } else {
                    i += 1;
                }
            }
        }
    }
    if infos.len() == 1 {
        let token = infos[0].token;
        events.push(("adopt_info", token));
        (true, Some(token), true)
    } else {
        let valid = graph_check();
        events.push(("graph_check", valid as u64));
        (valid, None, valid)
    }
}
