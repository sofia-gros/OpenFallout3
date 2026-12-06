//! Drafts for canon block f3blk_00aa0000 (stream load/save family).
//! Stream reads/writes are seams; byte order of multi-byte stream values is the
//! stream's own (recorded in MAPPING: no direct byte-buffer writes in this group
//! except through the binary-stream seam, which writes values in machine order).
use crate::be_a::Log;

// 0x00ab9b50: base seam(stream); stream seam with field at +0x08.
pub fn save_9b50(field08: u32, log: &mut Log) { log.rec("base_save"); log.rec(&format!("stream_write({field08})")); }

// 0x00ab92d0: base seam(stream); input = stream+0x24c; read 4 bytes into this+0x20.
pub fn load_92d0(log: &mut Log) { log.rec("base_load"); log.rec("read4(this+0x20)"); }

// 0x00ab0830: base seam; Save(count as u32); then count times item save seam.
pub fn save_0830(count: u32, log: &mut Log) {
    log.rec("base_save");
    log.rec(&format!("save_u32({count})"));
    for _ in 0..count { log.rec("save_item"); }
}

// 0x00ab9f60: LinkObject seam; then count times: slot = GetLoadedObject seam.
pub fn load_9f60(count: u32, log: &mut Log) -> u32 {
    log.rec("link_object");
    for _ in 0..count { log.rec("get_loaded"); }
    count
}

// 0x00aaf6a0: base seam; for each list (skip null): for j in size: SetAt(j, load seam).
pub fn load_f6a0(lists: &[Option<u32>], log: &mut Log) {
    log.rec("base_load");
    for l in lists.iter().flatten() { for _ in 0..*l { log.rec("set_at(loaded)"); } }
}

// 0x00ab7120: base seam; if stream.version > 0xf: count = read seam; if count: grow seam(count);
// count times insert seam(i, load seam).
pub fn load_7120(version: u32, count: u32, log: &mut Log) {
    log.rec("base_load");
    if version > 0xf {
        if count != 0 {
            log.rec(&format!("grow({count})"));
            for _ in 0..count { log.rec("insert(loaded)"); }
        }
    }
}

// 0x00aa4690: w = TLS Get (or create seam); call wrapper seam with inner slot20(a, b, a, b, c).
pub fn call_4690(a: i32, b: i32, c: i32, log: &mut Log) {
    log.rec("tls_get");
    log.rec(&format!("slot20({a},{b},{a},{b},{c})"));
    log.rec("wrapper_call(result)");
}

// 0x00ab5120: base seam; load u32 count; if count < 1 count = 1; target = load-object seam.
pub fn load_5120(raw_count: u32, log: &mut Log) -> u32 {
    log.rec("base_load");
    log.rec("load_u32");
    let count = if raw_count < 1 { 1 } else { raw_count };
    log.rec("load_target");
    count
}

// 0x00ab5180: base seam; save flags (binary); SaveLinkID(target).
pub fn save_5180(log: &mut Log) { log.rec("base_save"); log.rec("save_binary(flags)"); log.rec("save_link(target)"); }

// 0x00aa9b20: base seam; load -> flagAE; load -> flagAF; load value; seam(value).
pub fn load_9b20(v1: u8, v2: u8, v3: i32, log: &mut Log) -> (u8, u8) {
    log.rec("base_load"); log.rec("load"); log.rec("load"); log.rec("load");
    log.rec(&format!("apply({v3})"));
    (v1, v2)
}

// 0x00aa9bd0: base seam; save flagAE, flagAF, flagAD as three u8 binary writes in order.
pub fn save_9bd0(ae: u8, af: u8, ad: u8, log: &mut Log) {
    log.rec("base_save");
    log.rec(&format!("save_u8({ae})")); log.rec(&format!("save_u8({af})")); log.rec(&format!("save_u8({ad})"));
}

// 0x00aa4100: ctx = TlsGetValue or create seam; return ctx seam(arg1, &arg2).
pub fn call_4100(arg1: i32, tls_hit: bool, seam: impl Fn(i32) -> bool, log: &mut Log) -> bool {
    if !tls_hit { log.rec("tls_create"); }
    seam(arg1)
}

// 0x00aa46e0: w = TLS Get; wrapper seam(inner slot20(a1,a2), a1, a2, a3, a4).
pub fn call_46e0(a1: u32, a2: u32, a3: u32, a4: u32, log: &mut Log) {
    log.rec("tls_get");
    log.rec(&format!("slot20({a1},{a2})"));
    log.rec(&format!("wrapper(result,{a1},{a2},{a3},{a4})"));
}

// 0x00ab9d80: base seam; value = count * 2 (u32 wrap); save value; for each child non-null:
// SaveLinkID(child.target) then SaveLinkID(child).
pub fn save_9d80(count: u32, children: &[bool], log: &mut Log) {
    log.rec("base_save");
    log.rec(&format!("save_u32({})", count.wrapping_mul(2)));
    for c in children { if *c { log.rec("save_link(child_target)"); log.rec("save_link(child)"); } }
}

// 0x00aa41a0: value = TlsGetValue(tls.field04) or create seam; call seam on value with (a1..a5).
pub fn call_41a0(tls_hit: bool, log: &mut Log) {
    if !tls_hit { log.rec("tls_create"); }
    log.rec("call(a1,a2,a3,a4,a5)");
}

// 0x00aa7280: base seam; Save(fieldB0); Save(fieldAC) - in that order.
pub fn save_7280(b0: i32, ac: i32, log: &mut Log) {
    log.rec("base_save");
    log.rec(&format!("save({b0})")); log.rec(&format!("save({ac})"));
}

// 0x00aa7200: base seam; load -> fieldB0; if stream field04 > 0x18: load -> fieldAC.
pub fn load_7200(version_field: u32, log: &mut Log) -> bool {
    log.rec("base_load"); log.rec("load_b0");
    if version_field > 0x18 { log.rec("load_ac"); return true; }
    false
}

// 0x00aa65e0: registration: 26 register(name seam, loader seam) calls in canon order.
// Names/loaders are unidentified constants -> named seams; count is trace-derived.
pub fn register_all(log: &mut Log) { for i in 0..26 { log.rec(&format!("register(#{i})")); } }

// 0x00aafb10: base save seam; save LOD, LODCount, groupCount(u16 as u32); per group:
// null -> save 0; else save group count, then that many SaveLinkID(element).
pub fn save_fb10(groups: &[Option<u32>], log: &mut Log) {
    log.rec("base_save"); log.rec("save(lod)"); log.rec("save(lod_count)");
    log.rec(&format!("save_u32({})", groups.len()));
    for g in groups {
        match g {
            None => log.rec("save_u32(0)"),
            Some(n) => { log.rec(&format!("save_u32({n})")); for _ in 0..*n { log.rec("save_link(elem)"); } }
        }
    }
}

// 0x00aa3000: TLS guard(6); n = source.count * 3; copy n entries; filter list: nodes whose
// pointer is in entries are kept (prepended, reversing order, counted); others get
// source slot24(node.item, node.field04) then delete. head = kept list; count = kept count.
pub fn filter_nodes(nodes: Vec<(usize, i32)>, keep_set: &[usize], log: &mut Log) -> (Vec<usize>, u32) {
    log.rec("tls_guard(6)");
    let mut kept: Vec<usize> = Vec::new();
    let mut count = 0u32;
    for (ptr, item) in nodes {
        if keep_set.contains(&ptr) { kept.insert(0, ptr); count += 1; }
        else { log.rec(&format!("slot24({item})")); log.rec("delete_node"); }
    }
    (kept, count)
}

// 0x00ab05a0: base seam; Save(flags); Save(value); Save(value) - same field written twice.
pub fn save_05a0(flags: i32, value: i32, log: &mut Log) {
    log.rec("base_save");
    log.rec(&format!("save({flags})")); log.rec(&format!("save({value})")); log.rec(&format!("save({value})"));
}

// 0x00ab04e0: base seam; load value, flag, unused; if value < 0: seam((value / 1000.0) as f32->f64).
// Canon computes value/1000.0 in double from the int value.
pub fn load_04e0(value: i32, log: &mut Log) {
    log.rec("base_load"); log.rec("load3");
    if value < 0 { log.rec(&format!("apply({})", value as f64 / 1000.0)); }
}

// 0x00aba140: base save seam; write count (4 bytes); count times SaveLinkedObject(item).
pub fn save_a140(count: u32, log: &mut Log) {
    log.rec("base_save");
    log.rec(&format!("write_u32({count})"));
    for _ in 0..count { log.rec("save_linked(item)"); }
}

// 0x00ab7280: base seam; save fieldBA; save linkCount; linkCount times SaveLink(links[i]).
pub fn save_7280_links(field_ba: i32, link_count: u32, log: &mut Log) {
    log.rec("base_save");
    log.rec(&format!("save({field_ba})")); log.rec(&format!("save_u32({link_count})"));
    for _ in 0..link_count { log.rec("save_link"); }
}

// 0x00aafcc0: base seam; load LOD, numLODs, numArrays; per array: new set, SetAtGrow(i,set),
// load numBones; per bone: set.Add(this), stream seam().
pub fn load_fcc0(arrays_bones: &[u32], log: &mut Log) {
    log.rec("base_load"); log.rec("load(lod)"); log.rec("load(num_lods)"); log.rec("load(num_arrays)");
    for (i, bones) in arrays_bones.iter().enumerate() {
        log.rec(&format!("set_at_grow({i})")); log.rec("load(num_bones)");
        for _ in 0..*bones { log.rec("add(this)"); log.rec("stream_seam"); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_5120_clamp() { let mut l = Log::default(); assert_eq!(load_5120(0, &mut l), 1); assert_eq!(load_5120(1, &mut l), 1); assert_eq!(load_5120(7, &mut l), 7); }
    #[test] fn t_7120_version() {
        let mut l = Log::default(); load_7120(0xf, 3, &mut l); assert_eq!(l.0, ["base_load"]);
        let mut l2 = Log::default(); load_7120(0x10, 2, &mut l2); assert_eq!(l2.0.len(), 4);
        let mut l3 = Log::default(); load_7120(0x10, 0, &mut l3); assert_eq!(l3.0, ["base_load"]);
    }
    #[test] fn t_7200() { let mut l = Log::default(); assert!(!load_7200(0x18, &mut l)); assert!(load_7200(0x19, &mut l)); }
    #[test] fn t_9d80() { let mut l = Log::default(); save_9d80(3, &[true, false, true], &mut l); assert_eq!(l.0[1], "save_u32(6)"); assert_eq!(l.0.len(), 6); }
    #[test] fn t_filter() {
        let mut l = Log::default();
        let (kept, n) = filter_nodes(vec![(10, 1), (20, 2), (30, 3)], &[10, 30], &mut l);
        assert_eq!(kept, [30, 10]); assert_eq!(n, 2);
    }
    #[test] fn t_04e0() { let mut l = Log::default(); load_04e0(-1500, &mut l); assert_eq!(l.0[2], "apply(-1.5)"); let mut l2 = Log::default(); load_04e0(0, &mut l2); assert_eq!(l2.0.len(), 2); }
    #[test] fn t_register_count() { let mut l = Log::default(); register_all(&mut l); assert_eq!(l.0.len(), 26); }
}
