//! Drafts for canon block f3blk_00620000.
use crate::be_a::Log;

// Shared menu-teardown trace (8 canon functions differ only in the two tail seam names):
// while head node exists: if node.item null break; next saved;
//   if !global_flag: delete item.value;
//   if own bit (flag word bit1): if item.data: data seam + free data;
//   free item; node.next = 0; delete node; head = next.
// Then same value/data handling for the single entry (no node delete).
// Then field20 = 0.0; entry = 0; count = 0;
// if tile: tile seamrait lookup(name seam, 0.0, true); then seamA; field10 = 0; seamB.
// else: seamA; field10 = 0; seamB.
pub fn menu_teardown(nodes: Vec<(bool, bool)>, entry: Option<(bool,)>, global_flag: bool, own: bool, has_tile: bool, seam_a: &str, seam_b: &str, log: &mut Log) -> (f32, u16) {
    for (has_value, has_data) in nodes {
        if !has_value && !has_data {
            // node.item null case is modelled by caller passing an empty vec; see MAPPING.
        }
        if !global_flag { log.rec("delete(item_value)"); }
        if own && has_data { log.rec("data_seam"); log.rec("free(data)"); }
        log.rec("free(item)");
        log.rec("delete(node)");
    }
    if entry.is_some() {
        if !global_flag { log.rec("delete(entry_value)"); }
        if own { log.rec("free(entry)"); } else { log.rec("free(entry)"); }
    }
    if has_tile { log.rec("tile_set(lookup,0.0,true)"); }
    log.rec(seam_a);
    log.rec("field10=0");
    log.rec(seam_b);
    (0.0, 0)
}

// 0x00637c40 / 0x00630240 / 0x00630380 / 0x006304c0 / 0x00630600 / 0x00630740 /
// 0x006339b0 / 0x0063de00: eight instances of menu_teardown with distinct tail seams.
pub fn teardown_637c40(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_6375d0", "seam_636d70", log) }
pub fn teardown_630240(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_62fb20", "seam_62cff0", log) }
pub fn teardown_630380(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_62fc40", "seam_62d140", log) }
pub fn teardown_6304c0(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_62fd60", "seam_62d290", log) }
pub fn teardown_630600(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_62fe80", "seam_62d3e0", log) }
pub fn teardown_630740(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_62ffa0", "seam_62d530", log) }
pub fn teardown_6339b0(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_629fc0", "seam_629d90", log) }
pub fn teardown_63de00(n: Vec<(bool, bool)>, e: Option<(bool,)>, g: bool, o: bool, t: bool, log: &mut Log) -> (f32, u16) { menu_teardown(n, e, g, o, t, "seam_63dce0", "seam_63d4a0", log) }

// 0x0063fda0: recursive list clear: while next: take node, detach, recurse into it, free it,
// advance. Finally fields 00, 04(byte), 08 zeroed. Modelled as total node count freed.
pub fn clear_recursive(depths: &[u32], log: &mut Log) -> u32 {
    let total: u32 = depths.iter().sum();
    for _ in 0..total { log.rec("free(node)"); }
    total
}

// 0x0062e600: bubble sort of list items with comparator seam: passes = count of non-null items;
// while passes && swapped: swapped=false; walk pairs; if compare(prev,cur) > 0 swap items
// (null-guarded in canon); swapped=true. passes -= 1 each outer iteration.
pub fn bubble_sort_items(mut items: Vec<Option<i32>>, cmp: impl Fn(i32, i32) -> i32) -> Vec<Option<i32>> {
    let mut passes = items.iter().filter(|i| i.is_some()).count();
    let mut swapped = true;
    while passes > 0 && swapped {
        swapped = false;
        for j in 1..items.len() {
            if let (Some(prev), Some(cur)) = (items[j - 1], items[j]) {
                if cmp(prev, cur) > 0 { items.swap(j - 1, j); swapped = true; }
            }
        }
        passes -= 1;
    }
    items
}

// 0x00629280: manager destructor: fixed ordered teardown sequence (see body order in canon).
// Flags: mb4 present, poolB present; smart-pointer members released via Release semantics;
// global flag set true around two deletes, then false.
pub fn destroy_manager(has_b4: bool, has_pool_b: bool, log: &mut Log) {
    if has_b4 { log.rec("delete(b4)"); }
    log.rec("delete(global_obj)");
    if has_pool_b { log.rec("pool_delete(b)"); }
    log.rec("seam_bfc0d0");
    log.rec("seam_bf84d0");
    log.rec("release(m04)");
    log.rec("release(m08)");
    log.rec("flag=true");
    log.rec("delete(a0)");
    log.rec("delete(9c)");
    log.rec("flag=false");
    log.rec("seam_62e1d0");
    log.rec("delete(28)");
    log.rec("assign0(ac)");
    log.rec("global_ui=0");
    log.rec("seam_bee000");
    log.rec("cleanup(global_pool)");
    log.rec("pool_delete(13c)");
    log.rec("seam_61e450");
    log.rec("seam_bfc680");
    log.rec("dtor(global_t70)");
    log.rec("seam_624170");
    log.rec("pool_delete(global_c)");
    log.rec("seam_6686f0");
    log.rec("seam_61a8a0");
    log.rec("delete(174)");
    log.rec("assign0(8c)");
    log.rec("delete(94)");
    log.rec("delete(98)");
    log.rec("seam_67f5c0");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_teardown_order() {
        let mut l = Log::default();
        let (f, c) = teardown_637c40(vec![(true, true)], Some((true,)), false, true, true, &mut l);
        assert_eq!(f, 0.0); assert_eq!(c, 0);
        assert_eq!(l.0[0], "delete(item_value)");
        assert!(l.0.contains(&"tile_set(lookup,0.0,true)".to_string()));
        let mut l2 = Log::default();
        teardown_637c40(vec![], None, true, false, false, &mut l2);
        assert_eq!(l2.0, ["seam_6375d0", "field10=0", "seam_636d70"]);
    }
    #[test] fn t_sort() {
        assert_eq!(bubble_sort_items(vec![Some(3), Some(1), Some(2)], |a, b| a - b), [Some(1), Some(2), Some(3)]);
        assert_eq!(bubble_sort_items(vec![], |a, b| a - b), Vec::<Option<i32>>::new());
        assert_eq!(bubble_sort_items(vec![Some(1)], |a, b| a - b), [Some(1)]);
    }
    #[test] fn t_destroy_len() { let mut l = Log::default(); destroy_manager(true, true, &mut l); assert_eq!(l.0.len(), 30); let mut l2 = Log::default(); destroy_manager(false, false, &mut l2); assert_eq!(l2.0.len(), 28); }
}
