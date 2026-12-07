//! VV-101 batch 1: destructors, constructors, clone/copy helpers and small
//! flag/value functions of the 004a0000 block.
//! Style follows the wv-f4a draft line: descriptive free functions, fields in
//! canon offset order, and seam calls recorded in order in a log vector
//! (no fabricated return values: seam results are supplied by the caller).

pub type SeamLog = Vec<String>;

fn note(log: &mut SeamLog, s: String) {
    log.push(s);
}

// ---- empty destructors / constructors (canon body is empty) ----
// 004a5a90, 004ab6c0, 004aed90, 004b1b50, 004b5730, 004b6100, 004ba680,
// 004a0e90, 004a3900, 004a9540, 004ae2c0, 004af280, 004b6c80 (destructors),
// 004bb570, 004bb5f0 (constructors). The canon bodies perform no field
// writes and no calls, so the port is an explicit no-op marker per row.
pub fn destroy_noop_a5a90() {}
pub fn destroy_noop_ab6c0() {}
pub fn destroy_noop_aed90() {}
pub fn destroy_noop_b1b50() {}
pub fn destroy_noop_b5730() {}
pub fn destroy_noop_b6100() {}
pub fn destroy_noop_ba680() {}
pub fn destroy_noop_a0e90() {}
pub fn destroy_noop_a3900() {}
pub fn destroy_noop_a9540() {}
pub fn destroy_noop_ae2c0() {}
pub fn destroy_noop_af280() {}
pub fn destroy_noop_b6c80() {}
pub fn construct_noop_bb570() {}
pub fn construct_noop_bb5f0() {}

// ---- destructors whose whole body is the base destructor call ----
// 004b9e50, 004a75d0, 004afb10, 004a7530, 004ad9f0, 004aec20, 004b40a0,
// 004ba170: body is exactly the base/CRT destructor call.
pub fn destroy_base_only(log: &mut SeamLog) {
    note(log, "base_dtor".into());
}

// 004a1950: destructor body is the call to the sibling base destroyer.
pub fn destroy_via_sibling(log: &mut SeamLog) {
    note(log, "call_004a18f0".into());
}

// 004a47c0: destructor body is the call to the sibling base destroyer.
pub fn destroy_via_base_part(log: &mut SeamLog) {
    note(log, "call_004a4700".into());
}

// 004a6f10: destructor body destroys the single member.
pub fn destroy_member(log: &mut SeamLog) {
    note(log, "member_slot04_dtor".into());
}

// 004b8ba0: destructor body destroys member at 0x88.
pub fn destroy_member88(log: &mut SeamLog) {
    note(log, "member88_dtor".into());
}

// ---- 004a0510: conditional heap release, then zero pointer and shorts ----
#[derive(Default, Clone, PartialEq, Debug)]
pub struct HeapPtrRecord {
    pub ptr08: u32,
    pub short0c: i16,
    pub short0e: i16,
}

pub fn destroy_heap_ptr_record(rec: &mut HeapPtrRecord, log: &mut SeamLog) {
    if rec.ptr08 != 0 {
        note(log, format!("heap_release({})", rec.ptr08));
    }
    rec.ptr08 = 0;
    rec.short0e = 0;
    rec.short0c = 0;
}

// ---- 004aaa00: conditional heap free, then zero fields in canon order ----
#[derive(Default, Clone, PartialEq, Debug)]
pub struct HeapTailRecord {
    pub ptr_a4: u32,
    pub half_a8: u16,
    pub half_aa: u16,
}

pub fn destroy_heap_tail(rec: &mut HeapTailRecord, log: &mut SeamLog) {
    if rec.ptr_a4 != 0 {
        note(log, format!("heap_free({})", rec.ptr_a4));
    }
    rec.ptr_a4 = 0;
    rec.half_aa = 0;
    rec.half_a8 = 0;
}

// ---- 004aa530: zero the pair at 0x9c, then the 004aaa00 tail sequence ----
pub fn clear_pair_and_destroy_tail(rec: &mut HeapTailRecord, pair9c: &mut [u32; 2], log: &mut SeamLog) {
    *pair9c = [0, 0];
    note(log, "memset_pair9c_0".into());
    destroy_heap_tail(rec, log);
}

// ---- clone-style constructors ----
// 004a0590 / 004a1050: return a copy-constructed clone of the source record.
pub fn clone_record<T: Clone>(source: &T) -> T {
    source.clone()
}

// 004a0a30: construct a child record from the source record pointer.
// The canon body passes only `this` to the child constructor; the seam
// result (the child's own initial state) is produced by the caller-side
// constructor, here represented by the supplied factory.
pub fn construct_child_from<T, U>(source: &T, factory: impl FnOnce(&T) -> U) -> U {
    factory(source)
}

// ---- 004a3960: initialise the global fixed string to "ASH" ----
pub fn init_global_ash_string(global: &mut Option<String>, log: &mut SeamLog) {
    *global = Some("ASH".to_string());
    note(log, "new_fixed_string(ASH)".into());
}

// ---- single-call forwarding bodies ----
// 004a63c0
pub fn forward_part_action04(log: &mut SeamLog) {
    note(log, "part_action04".into());
}

// 004b2380: Action14C(value, 0)
pub fn forward_action14c(value: u32, log: &mut SeamLog) {
    note(log, format!("action14c({value},0)"));
}

// 004b23a0: SetValue(seam_result_of_this_query())
pub fn refresh_value_from_query(current: &mut i32, query_result: i32, log: &mut SeamLog) {
    note(log, "query_value(this)".into());
    *current = query_result;
    note(log, format!("set_value({query_result})"));
}

// 004a7c70: prepare context, then conditional context call with value84.
pub fn prepare_context_then_maybe_apply(value84: u32, context_flag: bool, log: &mut SeamLog) {
    note(log, "call_004b3db0(ctx)".into());
    if context_flag {
        note(log, format!("ctx_apply({value84},0)"));
    }
}

// 004a7d30: load context, then conditional zero of value84.
pub fn load_context_then_maybe_clear(value84: &mut u32, context_flag: bool, log: &mut SeamLog) {
    note(log, "call_0078c030(ctx)".into());
    if context_flag {
        *value84 = 0;
    }
}

// 004a83c0: flag38 = 0 first, then component call whose second argument is
// the extras query result (evaluated before the component call).
pub fn clear_flag_and_forward(flag38: &mut u8, object_present: bool, extras_result: i32, log: &mut SeamLog) {
    *flag38 = 0;
    if object_present {
        note(log, "extras_query(0,1)".into());
    }
    note(log, format!("component_forward(obj,{extras_result})"));
}

// 004aa3c0 / 004b4fc0 / 004b9de0 / 004bc800: identical two-call bodies:
// global pair-call first, then the component pair-call, same arguments.
pub fn forward_pair_both(first: u32, second: u32, log: &mut SeamLog) {
    note(log, format!("pair_global({first},{second})"));
    note(log, format!("pair_component({first},{second})"));
}

// 004ada70: value84 = 0, then the reset call.
pub fn clear_value84_then_reset(value84: &mut u32, log: &mut SeamLog) {
    *value84 = 0;
    note(log, "call_004b3410".into());
}

// 004a7650: field88 = 0, then the reset call.
pub fn clear_field88_then_reset(field88: &mut u32, log: &mut SeamLog) {
    *field88 = 0;
    note(log, "call_004b3410".into());
}

// 004a8360: reset call first, then value94 = 0 and value98 = 0.
pub fn reset_then_clear_pair(value94: &mut u32, value98: &mut u32, log: &mut SeamLog) {
    note(log, "call_004b3410".into());
    *value94 = 0;
    *value98 = 0;
}

// 004bfaa0: value20 = value, then SetChanged(0x80000000).
pub fn set_value20_and_mark_changed(value20: &mut u32, value: u32, log: &mut SeamLog) {
    *value20 = value;
    note(log, "set_changed(0x80000000)".into());
}

// 004aa370 / 004b0b70: u16 result of the global count plus the component
// count, with u16 wraparound exactly as the canon unsigned-short arithmetic.
pub fn counted_sum(global_count: u16, component_count: u16, log: &mut SeamLog) -> u16 {
    note(log, "count_global".into());
    note(log, "count_component".into());
    global_count.wrapping_add(component_count)
}

// ---- constructors with a type id and follow-up calls ----
// 004acfd0: typeID = 0x4f, then member at 0x18 Init().
pub fn construct_type4f(type_id: &mut u32, log: &mut SeamLog) {
    *type_id = 0x4f;
    note(log, "member18_init".into());
}

// 004aeb70: byte at 0x04 = 0x2e, then the flag call with 1.
pub fn construct_byte2e(byte04: &mut u8, log: &mut SeamLog) {
    *byte04 = 0x2e;
    note(log, "call_00454240(1)".into());
}

// 004af6c0: typeID = 0x34, then InitDefaults().
pub fn construct_type34(type_id: &mut u32, log: &mut SeamLog) {
    *type_id = 0x34;
    note(log, "init_defaults".into());
}

// 004aed00: typeID = 0x2d, base constructor call, then flag call with 1.
pub fn construct_type2d(type_id: &mut u32, log: &mut SeamLog) {
    *type_id = 0x2d;
    note(log, "base_ctor".into());
    note(log, "call_00454240(1)".into());
}

// 004af1f0: typeID = 0x2c, base constructor call, then flag call with 1.
pub fn construct_type2c(type_id: &mut u32, log: &mut SeamLog) {
    *type_id = 0x2c;
    note(log, "base_ctor".into());
    note(log, "call_00454240(1)".into());
}

// 004a8670: formType = 0x17, reset call, then unk94 = 0 and unk98 = 0.
pub fn construct_type17(form_type: &mut u32, field94: &mut u32, field98: &mut u32, log: &mut SeamLog) {
    *form_type = 0x17;
    note(log, "call_004b3410".into());
    *field94 = 0;
    *field98 = 0;
}

// 004a6330: settings.Init(), member Reset(), then field = 1, in this order.
pub fn construct_settings_record(field_bc: &mut u32, log: &mut SeamLog) {
    note(log, "settings_init".into());
    note(log, "member_a4_reset".into());
    *field_bc = 1;
}

// 004a8530: signed-char query with -1 sentinel; negative falls back.
pub fn query_signed_or_fallback(object: Option<i8>, fallback: i32) -> i32 {
    let mut value: i8 = -1;
    if let Some(v) = object {
        value = v;
    }
    if value < 0 {
        return fallback;
    }
    value as i32
}

// 004b4300: save body: begin, model save with the MODL/MODT/MODS tag
// triple, conditional DATA registration, finish.
pub fn save_with_data_tag(data38_id0c: Option<u32>, log: &mut SeamLog) {
    note(log, "save_begin".into());
    note(log, "model18_save(0x4c444f4d,0x54444f4d,0x53444f4d)".into());
    if let Some(id) = data38_id0c {
        note(log, format!("save_tag(0x41544144,{id})"));
    }
    note(log, "save_finish".into());
}

// 004b7dd0: predicate wrapper: false unless the item exists, in which case
// the checker seam decides through the out-flag.
pub fn item_predicate(item_present: bool, checker_result: bool) -> bool {
    let mut r = false;
    if item_present {
        r = checker_result;
    }
    r
}

// 004a17a0: return the supplied object, otherwise create one from the two
// member queries (evaluated in argument order by the caller seam).
pub fn get_or_create_object(existing: Option<u32>, created: u32, query04: u32, query0c: u32, log: &mut SeamLog) -> u32 {
    if let Some(p) = existing {
        return p;
    }
    // The created object's identity comes from the allocator seam
    // (`created`); the two member queries are its constructor arguments.
    note(log, format!("create_object({query04},{query0c})"));
    created
}

// 004a4670: walk the entry list; for entries with a non-empty name, forward
// (name, data, a, b, 1, 1, 0, 0) to the global registrar in list order.
pub fn register_named_entries(entries: &[(Option<&str>, u32)], a: i32, b: i32, log: &mut SeamLog) {
    for (name, data) in entries {
        if let Some(n) = name {
            if !n.is_empty() {
                note(log, format!("register({n},{data},{a},{b},1,1,0,0)"));
            }
        }
    }
}

// 004aa0c0: build the output record: field from source, then two seam
// queries in field order, returning the output.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct ConvertedRecord {
    pub field00: u32,
    pub field04: u32,
    pub field08: u32,
}

pub fn convert_record(source_field1c: u32, sub_query_result: u32, self_query_result: u32, log: &mut SeamLog) -> ConvertedRecord {
    let mut out = ConvertedRecord::default();
    out.field00 = source_field1c;
    note(log, "sub40_query".into());
    out.field04 = sub_query_result;
    note(log, "self_query_006f6ff0".into());
    out.field08 = self_query_result;
    out
}
