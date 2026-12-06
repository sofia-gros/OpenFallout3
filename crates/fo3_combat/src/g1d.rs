//! Group 1D: inventory remove (0x007815b0), inventory add (0x007861e0),
//! save-game writer (0x00799f00), cluster separation test (0x0079f2d0).

use crate::Id;

// ---------- shared inventory model ----------
#[derive(Clone)]
pub struct InvEntry {
    pub form: Id,
    pub count: i32,              // via count get/set calls 0x007270f0 / 0x007237b0
    pub list_head_item: Id,      // entry->list->item, 0 = none
    pub nodes: Vec<Id>,          // extra-data list node items in order
}
pub trait InvHost {
    fn xlist_count(&mut self, x: Id) -> i16; // 0x0040ac80
    fn xlist_set_count(&mut self, x: Id, c: i16); // 0x00410170
    fn xlist_is_empty_extra(&mut self, x: Id) -> bool; // 0x0040c080(0)
    fn xlist_matches(&mut self, a: Id, b: Id) -> bool; // 0x0040a7e0(a, b, true) — true means "differs" per canon use
    fn form_weight(&mut self, form: Id) -> f32; // 0x0045c010
    fn new_entry(&mut self, form: Id, count: i32) -> usize; // entry ctor; returns handle index into host store
    fn new_xlist_copy(&mut self, src: Id, count: i16) -> Id; // copy ctor + copy-from 0x0041b3c0 + set count
    fn entry_attach_new_list(&mut self, entry: usize, x: Id); // result/entry list insert (0x0049fac0 / AddHead)
    fn entry_remove_node_item(&mut self, entry: usize, x: Id); // 0x00421610 on entry list
    fn erase_entry_at(&mut self, index: usize); // array call 0x005e4fb0(i, 1)
}

/// Canon body at 0x007815b0 (remove). Returns created entry handle if keep produced one.
pub fn inv_remove<H: InvHost>(
    h: &mut H,
    entries: &mut Vec<InvEntry>,
    total_weight: &mut f32,
    item: Id,
    xlist: Id,
    count: i32,
    keep: bool,
) -> Option<usize> {
    let mut x = xlist;
    let mut done = false;
    let mut result: Option<usize> = None;
    let mut cnt = count;
    let mut i = 0usize;
    while !done && i < entries.len() {
        if entries[i].form != item {
            i += 1;
            continue;
        }
        if x == 0 {
            if entries[i].list_head_item == 0 {
                if keep {
                    result = Some(h.new_entry(item, cnt));
                }
                if cnt >= entries[i].count {
                    h.erase_entry_at(i);
                    entries.remove(i);
                } else {
                    let remain = entries[i].count - cnt;
                    entries[i].count = remain;
                }
                done = true;
            }
            i += 1;
            continue;
        }
        let nodes = entries[i].nodes.clone();
        for node_item in nodes {
            if done {
                break;
            }
            if node_item == x {
                let whole = h.xlist_count(x) <= count as i16;
                if whole {
                    cnt = h.xlist_count(x) as i32;
                }
                if keep {
                    let handle = h.new_entry(item, cnt);
                    result = Some(handle);
                    let mut tmp = x;
                    if !whole {
                        tmp = h.new_xlist_copy(x, cnt as i16);
                    }
                    h.entry_attach_new_list(handle, tmp);
                }
                if !whole {
                    let remain = h.xlist_count(x) - count as i16;
                    h.xlist_set_count(x, remain);
                } else {
                    h.entry_remove_node_item(i, x);
                    if !keep {
                        x = 0; // canon deletes the list and nulls both aliases
                    }
                }
                if cnt >= entries[i].count {
                    h.erase_entry_at(i);
                    entries.remove(i);
                } else {
                    let remain = entries[i].count - cnt;
                    entries[i].count = remain;
                }
                done = true;
            }
        }
        i += 1;
    }
    *total_weight -= h.form_weight(item) * cnt as f32;
    result
}

/// Canon body at 0x007861e0 (add).
pub fn inv_add<H: InvHost>(h: &mut H, entries: &mut Vec<InvEntry>, total_weight: &mut f32, item: Id, xdata: Id, count: i32) {
    let mut done = false;
    let mut i = 0usize;
    while !done && i < entries.len() {
        if entries[i].form != item {
            i += 1;
            continue;
        }
        let no_extra = entries[i].list_head_item == 0 || h.xlist_is_empty_extra(entries[i].list_head_item);
        if xdata == 0 {
            if no_extra {
                entries[i].count += count;
                done = true;
            }
            i += 1;
            continue;
        }
        let nodes = entries[i].nodes.clone();
        for node_item in nodes {
            if done {
                break;
            }
            if !h.xlist_matches(node_item, xdata) && !h.xlist_matches(xdata, node_item) {
                entries[i].count += count;
                let c = h.xlist_count(node_item);
                h.xlist_set_count(node_item, c + count as i16);
                done = true;
            }
        }
        if !done && h.xlist_is_empty_extra(xdata) && no_extra {
            let copy = h.new_xlist_copy(xdata, count as i16);
            entries[i].nodes.push(copy);
            if entries[i].list_head_item == 0 {
                entries[i].list_head_item = copy;
            }
            entries[i].count += count;
            done = true;
        }
        i += 1;
    }
    if !done {
        let handle = h.new_entry(item, count);
        let mut e = InvEntry { form: item, count, list_head_item: 0, nodes: vec![] };
        if xdata != 0 {
            let copy = h.new_xlist_copy(xdata, count as i16);
            e.list_head_item = copy;
            e.nodes.push(copy);
        }
        entries.push(e);
        let _ = handle;
    }
    *total_weight += h.form_weight(item) * count as f32;
}

// ---------- 0x00799f00 save writer ----------
pub trait SaveHost {
    fn base_save(&mut self); // 0x005a6ed0(buffer)
    fn write_ptr(&mut self, v: Id, flag: u32); // 0x006e17e0
    fn write_bytes(&mut self, tag: &str, size: u32, flag: u32); // 0x006e1830, tag = field label for test recording
    fn write_count(&mut self, n: u32); // 0x006e18e0
    fn sub_save_9c(&mut self); // 0x007ad900
    fn sub_save_a0(&mut self); // 0x007a9600
    fn sub_save_b4(&mut self); // 0x007b75a0
    fn vobj_tag(&mut self, o: Id) -> u8; // virtual +0x34
    fn vobj_save(&mut self, o: Id); // virtual +0x38
    fn field80_word4(&self) -> i32; // (unk80)->unk04
    fn a8_byte24(&self) -> u8; // (unkA8)->unk24
}
pub struct SaveState {
    pub ptr_bc: Id,
    pub ptr_c0: Id,
    pub ref80: Id,
    pub obj84: Id,
    pub obj88: Id,
    pub arr: Vec<Id>,
    pub sub_a0: Id,
    pub obj_a8: Id,
}
/// Faithful port of 0x00799f00 (write order and 0xFF null tags preserved).
pub fn save_object<H: SaveHost>(h: &mut H, s: &SaveState) {
    let flag = 0u32;
    h.base_save();
    h.write_ptr(s.ptr_bc, flag);
    h.write_ptr(s.ptr_c0, flag);
    let _tmp = h.field80_word4();
    h.write_bytes("f80+4", 4, flag);
    h.sub_save_9c();
    for obj in [s.obj84, s.obj88] {
        let v = if obj != 0 { h.vobj_tag(obj) } else { 0xff };
        h.write_bytes(&format!("tag:{v}"), 1, 0);
        if obj != 0 {
            h.vobj_save(obj);
        }
    }
    let count = s.arr.len() as u32;
    h.write_count(count);
    let mut i = 0u32;
    if count > i {
        loop {
            let slot = s.arr[i as usize];
            let v = if slot != 0 { h.vobj_tag(slot) } else { 0xff };
            h.write_bytes(&format!("tag:{v}"), 1, 0);
            if slot != 0 {
                h.vobj_save(slot);
            }
            i += 1;
            if i >= count {
                break;
            }
        }
    }
    let has = s.sub_a0 != 0;
    h.write_bytes(if has { "has:1" } else { "has:0" }, 1, 0);
    if has {
        h.sub_save_a0();
    }
    let va8 = if s.obj_a8 != 0 { h.a8_byte24() } else { 0xff };
    h.write_bytes(&format!("a8:{va8}"), 1, 0);
    h.write_bytes("b0", 4, 0);
    h.sub_save_b4();
    for (tag, size) in [("c7", 1), ("c8", 4), ("d8", 4), ("dc", 4), ("e4", 1), ("f125", 1), ("f126", 1), ("f144", 4), ("f148", 4)] {
        h.write_bytes(tag, size, 0);
    }
    for j in 0..2 {
        h.write_bytes(&format!("blk128:{j}"), 12, 0);
        h.write_bytes(&format!("f140:{j}"), 1, 0);
    }
    h.write_bytes("f142", 1, 0);
    h.write_bytes("c6", 1, 0);
    h.write_bytes("c5", 1, 0);
}

// ---------- 0x0079f2d0 cluster separation ----------
#[derive(Clone, Copy, Default)]
pub struct P3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl P3 {
    pub fn add(self, o: P3) -> P3 { P3 { x: self.x + o.x, y: self.y + o.y, z: self.z + o.z } }
    pub fn sub(self, o: P3) -> P3 { P3 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
    pub fn mul(self, s: f32) -> P3 { P3 { x: self.x * s, y: self.y * s, z: self.z * s } }
    pub fn dot(self, o: P3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
}
pub trait ClusterHost {
    fn position(&mut self, obj: Id) -> P3;
    fn normalize(&mut self, v: P3) -> P3; // 0x00457910 in-place normalize
    fn threshold_hi(&self) -> f32; // global at 0x00dc5c98 (seam)
    fn threshold_lo(&self) -> f32; // global at 0x00e19fdc (seam)
}
/// Faithful port of 0x0079f2d0. Default point global (0x0108ec68) is the zero vector in this model.
pub fn clusters_separated<H: ClusterHost>(h: &mut H, first: &[Id], second: &[Id]) -> bool {
    let m = second.len();
    let n = first.len();
    if m == 0 || n == 0 || (m == 1 && n == 1) {
        return false;
    }
    let mut b = vec![P3::default(); m];
    let mut a = vec![P3::default(); n];
    let mut mean_b = P3::default();
    let mut mean_a = P3::default();
    for i in 0..m {
        b[i] = h.position(second[i]);
        mean_b = mean_b.add(b[i]);
    }
    for j in 0..n {
        a[j] = h.position(first[j]);
        mean_a = mean_a.add(a[j]);
    }
    let mut midpoint = mean_a.add(mean_b);
    mean_b = mean_b.mul(1.0 / m as f32);
    mean_a = mean_a.mul(1.0 / n as f32);
    midpoint = midpoint.mul(1.0 / (n + m) as f32);
    let mut direction = mean_a.sub(mean_b);
    mean_a = midpoint.sub(mean_b);
    let distance = mean_a.dot(direction).sqrt();
    direction = h.normalize(direction);
    midpoint = direction.mul(distance);
    let plane = mean_b.add(midpoint);
    mean_a = mean_b.sub(plane);
    let mut pass_b = 0u32;
    let mut pass_a = 0u32;
    for k in 0..m {
        let d = b[k].sub(plane);
        if d.dot(mean_a) < 0.0 {
            pass_b += 1;
        }
    }
    for k in 0..n {
        let d = a[k].sub(plane);
        if d.dot(mean_a) < 0.0 {
            pass_a += 1;
        }
    }
    let ratio_b = pass_b as f32 / m as f32;
    let ratio_a = pass_a as f32 / n as f32;
    let hi = h.threshold_hi();
    let lo = h.threshold_lo();
    if (ratio_b > hi && ratio_a > hi) || (lo > ratio_b && lo > ratio_a) {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct IH { counts: std::collections::HashMap<Id, i16> }
    impl InvHost for IH {
        fn xlist_count(&mut self, x: Id) -> i16 { *self.counts.get(&x).unwrap_or(&0) }
        fn xlist_set_count(&mut self, x: Id, c: i16) { self.counts.insert(x, c); }
        fn xlist_is_empty_extra(&mut self, _x: Id) -> bool { true }
        fn xlist_matches(&mut self, _a: Id, _b: Id) -> bool { false }
        fn form_weight(&mut self, _f: Id) -> f32 { 1.5 }
        fn new_entry(&mut self, _f: Id, _c: i32) -> usize { 999 }
        fn new_xlist_copy(&mut self, src: Id, count: i16) -> Id { self.counts.insert(1000 + src, count); 1000 + src }
        fn entry_attach_new_list(&mut self, _e: usize, _x: Id) {}
        fn entry_remove_node_item(&mut self, _e: usize, _x: Id) {}
        fn erase_entry_at(&mut self, _i: usize) {}
    }
    #[test]
    fn remove_weight_once() {
        // precondition: one entry form 7 count 5, no list, remove 2, keep=false
        let mut h = IH::default();
        let mut entries = vec![InvEntry { form: 7, count: 5, list_head_item: 0, nodes: vec![] }];
        let mut total = 10.0f32;
        let r = inv_remove(&mut h, &mut entries, &mut total, 7, 0, 2, false);
        assert!(r.is_none());
        assert_eq!(entries[0].count, 3);
        assert_eq!(total, 7.0);
    }
    #[test]
    fn add_new_entry_weight() {
        let mut h = IH::default();
        let mut entries: Vec<InvEntry> = vec![];
        let mut total = 0.0f32;
        inv_add(&mut h, &mut entries, &mut total, 7, 0, 4);
        assert_eq!(entries.len(), 1);
        assert_eq!(total, 6.0);
    }
    struct SH { log: Vec<String> }
    impl SaveHost for SH {
        fn base_save(&mut self) { self.log.push("base".into()); }
        fn write_ptr(&mut self, _v: Id, _f: u32) { self.log.push("ptr".into()); }
        fn write_bytes(&mut self, tag: &str, _s: u32, _f: u32) { self.log.push(tag.to_string()); }
        fn write_count(&mut self, n: u32) { self.log.push(format!("count:{n}")); }
        fn sub_save_9c(&mut self) { self.log.push("sub9c".into()); }
        fn sub_save_a0(&mut self) {}
        fn sub_save_b4(&mut self) { self.log.push("subb4".into()); }
        fn vobj_tag(&mut self, _o: Id) -> u8 { 1 }
        fn vobj_save(&mut self, _o: Id) {}
        fn field80_word4(&self) -> i32 { 0 }
        fn a8_byte24(&self) -> u8 { 0 }
    }
    #[test]
    fn save_order_all_null() {
        // precondition: all optional pointers null, array empty
        let mut h = SH { log: vec![] };
        let s = SaveState { ptr_bc: 0, ptr_c0: 0, ref80: 1, obj84: 0, obj88: 0, arr: vec![], sub_a0: 0, obj_a8: 0 };
        save_object(&mut h, &s);
        assert_eq!(&h.log[..8], &["base", "ptr", "ptr", "f80+4", "sub9c", "tag:255", "tag:255", "count:0"]);
        assert_eq!(h.log[8], "has:0");
        assert_eq!(h.log[9], "a8:255");
    }
    struct CH;
    impl ClusterHost for CH {
        fn position(&mut self, obj: Id) -> P3 { P3 { x: obj as f32, y: 0.0, z: 0.0 } }
        fn normalize(&mut self, v: P3) -> P3 { let l = v.dot(v).sqrt(); if l == 0.0 { v } else { v.mul(1.0 / l) } }
        fn threshold_hi(&self) -> f32 { 0.9 }
        fn threshold_lo(&self) -> f32 { 0.1 }
    }
    #[test]
    fn cluster_small_cases() {
        let mut h = CH;
        assert!(!clusters_separated(&mut h, &[], &[1]));
        assert!(!clusters_separated(&mut h, &[1], &[2]));
    }
}
