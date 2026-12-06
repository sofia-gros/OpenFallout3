//! Group 3 drafts: combined check, tree apply, form lookup flag, caps count,
//! cell save decision, NPC slot, kind tree update, shader sequence.

#[derive(Clone, Copy)]
pub struct CheckForm {
    pub vf_f8: bool,
    pub extra_check: bool,
    pub sub_check: bool,
}

/// 0x004e79b0: base present and virtual check passes, then the extra-list
/// check, else the sub-object check.
pub fn combined_check(base: Option<&CheckForm>) -> bool {
    let mut result = false;
    if let Some(f) = base {
        if f.vf_f8 {
            if f.extra_check {
                result = true;
            } else if f.sub_check {
                result = true;
            }
        }
    }
    result
}

#[derive(Clone)]
pub struct TransformedObj {
    pub check_a: bool,
    pub check_b: bool,
    pub sibling: bool,
}

#[derive(Clone)]
pub struct ObjInfo {
    pub rtti_has_a: bool,
    pub check_b: bool,
    pub check_c: bool,
    pub sibling: bool,
    pub transformed: Option<Box<TransformedObj>>,
}

#[derive(Clone)]
pub struct TreeNode {
    pub chain_obj: Option<ObjInfo>,
    pub kids: Vec<TreeNode>,
}

/// 0x004eed40: per node: set the option, build the matrix, resolve the chain
/// object, classify it through the RTTI walk / kind checks (with one
/// transform-and-recheck), apply to its sibling, then recurse into children.
pub fn apply_to_tree(node: &TreeNode, log: &mut Vec<String>) {
    log.push("vb8:0:1".to_string());
    log.push("build_mat".to_string());
    if let Some(e) = &node.chain_obj {
        if e.rtti_has_a {
            if e.sibling {
                log.push("apply_a:orig".to_string());
            }
        } else if e.check_b {
            if e.sibling {
                log.push("apply_b:orig".to_string());
            }
        } else if e.check_c {
            if let Some(t) = &e.transformed {
                if t.check_a {
                    if t.sibling {
                        log.push("apply_a:trans".to_string());
                    }
                } else if t.check_b {
                    if t.sibling {
                        log.push("apply_b:trans".to_string());
                    }
                }
            }
        }
    }
    for kid in &node.kids {
        apply_to_tree(kid, log);
    }
}

#[derive(Clone, Copy)]
pub struct LookupForm {
    pub type_id: u8,
    pub flag1: bool,
    pub av_value: f32,
}

/// 0x004f3a60: type 8 -> flag bit1; type 0x2a -> lookup, presumed true unless
/// a found entry's actor value maps to a range other than 2 or 4.
/// The form argument falls back to the seam-provided current form.
pub fn form_flag(
    form: Option<&LookupForm>,
    fallback: Option<&LookupForm>,
    lookup_av: Option<f32>,
    range_of: &dyn Fn(f32) -> i32,
) -> bool {
    let mut result = false;
    let form = form.or(fallback);
    if let Some(form) = form {
        if form.type_id == 8 {
            if form.flag1 {
                return true;
            }
        } else if form.type_id == 0x2a {
            result = true;
            if let Some(av) = lookup_av {
                let range = range_of(av);
                if range != 2 && range != 4 {
                    return false;
                }
            }
        }
    }
    result
}

/// 0x004ef030: container bases (0x1b, 0x2a, 0x2b) count the caps item (0xf)
/// through the inventory changes; empty entries reset the extra list.
pub fn count_caps(
    base_type: Option<u8>,
    caps_present: bool,
    caps_count: Option<i32>,
    entries_empty: bool,
    log: &mut Vec<String>,
) -> i32 {
    let mut count = 0;
    if let Some(t) = base_type {
        let container = matches!(t, 0x1b | 0x2a | 0x2b);
        if container {
            if caps_present {
                if let Some(c) = caps_count {
                    count = c;
                }
            }
            if entries_empty {
                log.push("extra_reset".to_string());
            }
        }
    }
    count
}

#[derive(Clone, Copy)]
pub struct ListedRef {
    pub file: Option<i32>,
    pub flag2: bool,
}

#[derive(Clone, Copy)]
pub struct RefListNode {
    pub empty: bool,
    pub item: Option<ListedRef>,
}

pub struct SaveInput {
    pub deleted: bool,
    pub flag2: bool,
    pub form_id: u32,
    pub header_type: i32,
    pub nodes: Vec<RefListNode>,
    pub self_file0: Option<i32>,
}

/// 0x004e0700: decide and perform a cell save. The lock is entered and left
/// around the decision; the file check seam is evaluated once for the
/// decision and once again after the header write, as in the canon trace.
pub fn save_cell(
    inp: &mut SaveInput,
    file_token: i32,
    file_check: &mut dyn FnMut() -> bool,
    log: &mut Vec<String>,
) -> bool {
    if inp.deleted {
        return false;
    }
    let mut b_save = false;
    log.push("lock".to_string());
    if file_check() || inp.flag2 {
        b_save = true;
    } else {
        for node in &inp.nodes {
            if node.empty {
                break;
            }
            let r = match &node.item {
                Some(r) => r,
                None => break,
            };
            if r.file == Some(file_token) || r.file.is_none() || r.flag2 {
                b_save = true;
                break;
            }
        }
    }
    log.push("leave".to_string());
    if !b_save {
        return false;
    }
    log.push("vslot".to_string());
    log.push("write_form".to_string());
    log.push(format!(
        "header:{}:{}:6:0:0",
        inp.header_type, inp.form_id
    ));
    if !file_check() || inp.self_file0 == Some(file_token) {
        log.push("save_children".to_string());
    }
    true
}

/// 0x004e76e0: NPC bases only: the extra-list flag goes through the base
/// slot and its result is returned; anything else yields 0.
pub fn npc_slot_value(
    base_type: Option<u8>,
    extra_flag: bool,
    slot: &mut dyn FnMut(bool) -> i32,
    _log: &mut Vec<String>,
) -> i32 {
    let mut result = 0;
    if let Some(t) = base_type {
        if t == 0x25 {
            result = slot(extra_flag);
        }
    }
    result
}

pub struct FormInfo {
    pub text: Option<String>,
    pub len38: u16,
}

pub struct ChildNode {
    pub as_node: Option<KindNode>,
}

pub struct KindNode {
    pub is_kind: bool,
    pub form: Option<FormInfo>,
    pub count_a8: u16,
    pub children: Vec<Option<Box<ChildNode>>>,
}

fn form_length(f: &FormInfo) -> usize {
    if f.len38 == 0xffff {
        f.text.as_ref().map(|t| t.len()).unwrap_or(0)
    } else {
        f.len38 as usize
    }
}

/// 0x004ef270: kind-of nodes with a named form and children get cleared and
/// updated; every child node is then visited recursively (results discarded).
pub fn update_tree(node: &KindNode, log: &mut Vec<String>) -> bool {
    let mut result = false;
    if node.is_kind {
        log.push("detach".to_string());
        if let Some(form) = &node.form {
            if form_length(form) > 0 && node.count_a8 != 0 {
                log.push("form_clear".to_string());
                log.push("update".to_string());
                result = true;
            }
        }
    }
    for child in &node.children {
        if let Some(child) = child {
            if let Some(n) = &child.as_node {
                update_tree(n, log);
            }
        }
    }
    result
}

#[derive(Clone, Copy, Default)]
pub struct Obj2State {
    pub m1d: bool,
}

#[derive(Clone, Copy)]
pub struct DataTokens {
    pub m0: i32,
    pub m4: i32,
    pub m8: i32,
    pub mc: i32,
    pub m10: i32,
    pub m14: i32,
    pub m18: i32,
}

#[derive(Clone, Copy)]
pub struct G6Tokens {
    pub ma6: u16,
    pub m14: i32,
}

pub struct SeqInput {
    pub m24: u8,
    pub from_ref: Option<Obj2State>,
    pub global_obj: Option<Obj2State>,
    pub cafd_zero: bool,
    pub byte_2bdc: u8,
    pub glob210: bool,
    pub shader_check: i32,
    pub shader_m4c: i32,
    pub holder: Option<DataTokens>,
    pub g6: G6Tokens,
    pub x_token: i32,
}

#[derive(Default)]
pub struct SeqState {
    pub m26: u8,
    pub md1: u8,
}

/// 0x004e4e60: fixed call sequence under a scoped context value (restored at
/// the end). All callees and globals are seams; order follows the canon trace.
pub fn run_sequence(st: &mut SeqState, inp: &mut SeqInput, log: &mut Vec<String>) {
    log.push("ctx:26".to_string());
    let x = inp.x_token;
    st.m26 = 5;
    log.push(format!("arg_set:{}:1", x));
    let from_ref = inp.m24 & 1 != 0;
    let obj = if from_ref { &mut inp.from_ref } else { &mut inp.global_obj };
    if let Some(o) = obj {
        if !from_ref {
            log.push("reset".to_string());
        }
        o.m1d = inp.cafd_zero;
        log.push(format!("obj_call:{}", inp.byte_2bdc));
    }
    log.push("seq:1".to_string());
    log.push("seq:1".to_string());
    log.push("seq:1".to_string());
    if inp.glob210 {
        log.push("glob_call:1".to_string());
    }
    log.push("seq8410".to_string());
    log.push("seq8520".to_string());
    log.push("mgr_call".to_string());
    log.push("g6_call".to_string());
    let h = inp.holder;
    let hv = |pick: fn(&DataTokens) -> i32| -> i32 {
        match &h {
            Some(d) => pick(d),
            None => 0,
        }
    };
    if inp.shader_check == 0 {
        log.push(format!("set46:{}", hv(|d| d.m10)));
        log.push(format!("set46:{}", hv(|d| d.m0)));
        let third = if inp.g6.ma6 <= 5 { 0 } else { inp.g6.m14 };
        log.push(format!("set46:{}", third));
    }
    log.push(format!("target_set:{}:{}:1", hv(|d| d.m18), inp.shader_m4c));
    log.push(format!("set43:{}", hv(|d| d.mc)));
    log.push(format!("set43:{}", hv(|d| d.m0)));
    log.push(format!("set43:{}", hv(|d| d.m8)));
    log.push(format!("set43:{}", hv(|d| d.m4)));
    st.md1 = 0;
    log.push("ctx_restore".to_string());
}
