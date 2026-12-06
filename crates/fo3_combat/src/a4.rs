//! 0x007834f0 load fixup.
use crate::Id;

// seam key ids (string addresses in canon, values not in canon)
pub const KEY_A: u32 = 0x00f47aa8;
pub const KEY_B: u32 = 0x00f5c844;
pub const KEY_C: u32 = 0x00f46a30;
pub const KEY_D: u32 = 0x00f460dc;
pub const KEY_E: u32 = 0x00f4e950;
pub const KEY_F: u32 = 0x00f494d0;
pub const KEY_G: u32 = 0x00f460c0;
pub const KEY_BASE: u32 = 0x00f46078;

#[derive(Default)]
pub struct FixupState {
    pub f1c4: Id,
    pub global_ba34: Id,
    pub f648: Id,
    pub f1d0: Id,
    pub f1d4: Id,
    pub f64c: Id,
    pub f698: Id,
    pub f6b4: Id,
    pub f598: Id,
    pub global_ba3c: Id,
    pub f1cc: Id,
    pub f5dc: Id,
    pub flag6e4: u8,
    pub flag6e5: u8,
    pub flag6e6: u8,
    pub flag6e7: u8,
    pub global_list: Vec<Id>, // list at 0x0107bd58; 0 item = empty node marker end
}

pub trait FixupHost {
    fn base_fixup(&mut self, a1: u32, a2: u32); // 0x00728a20
    fn handle_of(&mut self, p: Id) -> Id; // 0x00455190
    fn lookup(&mut self, handle: Id, key: u32) -> Id; // 0x00c0050a with (0, base, key, 0)
    fn resolve_a(&mut self, p: Id) -> Id; // 0x00406050
    fn resolve_b(&mut self, p: Id) -> Id; // 0x006b6cc0
    fn call_f450(&mut self, p: Id, byte_offset: u32); // 0x0076f450
    fn call_f4c0(&mut self, p: Id); // 0x0076f4c0
    fn version_byte(&mut self) -> u8; // global struct +0x80
    fn link_call(&mut self, a: Id, this: Id); // 0x006a2190
    fn sub_v58(&mut self);
    fn sub1c_init(&mut self, this: Id); // 0x00557430
    fn set_control_visible(&mut self, v: i32); // v258 slot
    fn call_f0c20(&mut self, p: Id); // 0x00780c20
    fn sub7b0_init(&mut self, a1: u32, a2: u32); // 0x00634f80
    fn list_remove_first(&mut self, list: &mut Vec<Id>);
    fn list_remove_by_key(&mut self, list: &mut Vec<Id>, index: usize);
}

fn any_flag(s: &FixupState) -> bool {
    s.flag6e4 != 0 || s.flag6e5 != 0 || s.flag6e6 != 0 || s.flag6e7 != 0
}

fn reset_control_a<H: FixupHost>(s: &mut FixupState, h: &mut H, value: u8) {
    s.flag6e4 = value;
    h.set_control_visible(if any_flag(s) { 0 } else { 1 });
}
fn reset_control_b<H: FixupHost>(s: &mut FixupState, h: &mut H, value: u8) {
    s.flag6e5 = value;
    h.set_control_visible(if any_flag(s) { 0 } else { 1 });
}

// 0x007834f0
pub fn load_fixup<H: FixupHost>(s: &mut FixupState, h: &mut H, a1: u32, a2: u32, this: Id) {
    h.base_fixup(a1, a2);
    if s.f1c4 != 0 {
        let hd = h.handle_of(s.f1c4);
        s.f1c4 = h.lookup(hd, KEY_B);
    }
    if s.global_ba34 != 0 {
        let hd = h.handle_of(s.global_ba34);
        s.global_ba34 = h.lookup(hd, KEY_A);
    }
    let old = s.f648;
    s.f648 = 0;
    if old != 0 {
        let hd = h.handle_of(old);
        let a = h.lookup(hd, KEY_C);
        let b = h.lookup(hd, KEY_D);
        if a != 0 {
            h.call_f450(a, 0x18);
        } else if b != 0 {
            h.call_f450(b, 0x30);
        }
    }
    if s.f1d0 != 0 {
        s.f1d0 = h.resolve_a(s.f1d0);
    }
    if s.f1d4 != 0 {
        s.f1d4 = h.resolve_b(s.f1d4);
    }
    if s.f64c != 0 {
        let hd = h.handle_of(s.f64c);
        let v = h.lookup(hd, KEY_E);
        h.call_f4c0(v);
    }
    if s.f698 != 0 {
        let hd = h.handle_of(s.f698);
        s.f698 = h.lookup(hd, KEY_F);
    }
    if s.f6b4 != 0 {
        let hd = h.handle_of(s.f6b4);
        s.f6b4 = h.lookup(hd, KEY_G);
    }
    if h.version_byte() >= 0x40 && s.f598 != 0 {
        let hd = h.handle_of(s.f598);
        s.f598 = h.lookup(hd, KEY_A);
    }
    if h.version_byte() >= 0x42 && s.global_ba3c != 0 {
        let hd = h.handle_of(s.global_ba3c);
        s.global_ba3c = h.lookup(hd, KEY_A);
    }
    if h.version_byte() >= 0x63 {
        // canon: cursor starts null; loop never iterates (preserved, FIN note)
    }
    if h.version_byte() >= 0x73 {
        // modelled list: item sequence of the linked nodes, head first.
        // loop condition in canon: node exists && !(node has no next && no item)
        let mut cur = 0usize;
        let mut prev: Option<usize> = None;
        while cur < s.global_list.len()
            && !(cur == s.global_list.len() - 1 && s.global_list[cur] == 0)
        {
            let item = s.global_list[cur];
            let mut newh: Id = 0;
            if item != 0 {
                let hd = h.handle_of(item);
                newh = h.lookup(hd, KEY_A);
                if newh != 0 {
                    s.global_list[cur] = newh;
                }
            }
            if newh == 0 {
                match prev {
                    None => {
                        h.list_remove_first(&mut s.global_list);
                        cur = 0; // head node content replaced by successor
                    }
                    Some(p) => {
                        h.list_remove_by_key(&mut s.global_list, cur);
                        cur = p + 1; // canon: current = prev->next
                    }
                }
            } else {
                prev = Some(cur);
                cur += 1;
            }
        }
    }
    h.link_call(s.f1cc, this);
    h.sub_v58();
    h.sub1c_init(this);
    reset_control_a(s, h, 0);
    reset_control_b(s, h, 0);
    h.call_f0c20(s.f5dc);
    h.sub7b0_init(a1, a2);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Mock {
        version: u8,
        lookup_map: std::collections::HashMap<(Id, u32), Id>,
        calls: Vec<String>,
    }
    impl FixupHost for Mock {
        fn base_fixup(&mut self, _a: u32, _b: u32) { self.calls.push("base".into()); }
        fn handle_of(&mut self, p: Id) -> Id { p + 1000 }
        fn lookup(&mut self, hd: Id, key: u32) -> Id {
            *self.lookup_map.get(&(hd, key)).unwrap_or(&0)
        }
        fn resolve_a(&mut self, p: Id) -> Id { p }
        fn resolve_b(&mut self, p: Id) -> Id { p }
        fn call_f450(&mut self, p: Id, off: u32) { self.calls.push(format!("f450:{p}:{off}")); }
        fn call_f4c0(&mut self, _p: Id) { self.calls.push("f4c0".into()); }
        fn version_byte(&mut self) -> u8 { self.version }
        fn link_call(&mut self, _a: Id, _t: Id) { self.calls.push("link".into()); }
        fn sub_v58(&mut self) { self.calls.push("v58".into()); }
        fn sub1c_init(&mut self, _t: Id) { self.calls.push("sub1c".into()); }
        fn set_control_visible(&mut self, v: i32) { self.calls.push(format!("vis:{v}")); }
        fn call_f0c20(&mut self, _p: Id) { self.calls.push("f0c20".into()); }
        fn sub7b0_init(&mut self, _a: u32, _b: u32) { self.calls.push("sub7b0".into()); }
        fn list_remove_first(&mut self, list: &mut Vec<Id>) {
            // head takes successor's item/next: net item sequence drops the first item
            if !list.is_empty() {
                list.remove(0);
            }
        }
        fn list_remove_by_key(&mut self, list: &mut Vec<Id>, index: usize) { list.remove(index); }
    }

    #[test]
    fn fixup_version_low() {
        let mut s = FixupState { f598: 5, global_ba3c: 6, global_list: vec![1], ..Default::default() };
        let mut h = Mock { version: 0x30, ..Default::default() };
        load_fixup(&mut s, &mut h, 1, 2, 77);
        assert_eq!(s.f598, 5); // gated, untouched
        assert_eq!(s.global_ba3c, 6);
        assert_eq!(
            h.calls,
            vec!["base", "link", "v58", "sub1c", "vis:1", "vis:1", "f0c20", "sub7b0"]
        );
    }

    #[test]
    fn fixup_list_remove() {
        // head node item=10 (bad: lookup fails), next item=20 (good: -> 21)
        let mut s = FixupState { global_list: vec![10, 20], ..Default::default() };
        let mut h = Mock { version: 0x73, ..Default::default() };
        h.lookup_map.insert((1020, KEY_A), 21);
        load_fixup(&mut s, &mut h, 1, 2, 77);
        assert_eq!(s.global_list, vec![21]);
    }
}
