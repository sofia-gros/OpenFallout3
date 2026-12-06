// 0057f120: constructor zeroing fields in canon order, then allocating the
// queue-like member with (100, 1, 1).
#[derive(Default, PartialEq, Debug)]
pub struct QueueInit { pub m4: i32, pub m8: i32, pub mc: i32, pub m10: i32, pub m14: i32,
    pub m1c: i32, pub unk20: f32, pub m18: i32, pub unk24: i32, pub queue_args: (i32, i32, i32) }
pub fn construct_0057f120() -> QueueInit {
    let mut q = QueueInit::default();
    q.m4 = 0; q.m8 = 0; q.mc = 0; q.m10 = 0; q.m14 = 0; q.m1c = 0;
    q.unk20 = 0.0; q.m18 = 0; q.unk24 = 0;
    q.queue_args = (100, 1, 1);
    q
}
// 005678d0: entry (+0x10 interior) routing. Null singleton: no-op. Mode flag
// set: compare entry interior with the chain interior (+0x10 each) and call
// the notify seam with 0 on equality. Mode clear: look the world up by the
// entry interior and notify when it is the singleton itself.
pub fn route_005678d0(singleton: Option<bool>, chain_interior: Option<usize>, entry: usize,
                      world_lookup: &dyn Fn(usize) -> usize, singleton_addr: usize,
                      notified: &mut Vec<i32>) {
    let mode = match singleton { None => return, Some(m) => m };
    if mode {
        let derived = match chain_interior { Some(p) => p + 0x10, None => 0 };
        if entry + 0x10 == derived { notified.push(0); }
    } else {
        if world_lookup(entry + 0x10) == singleton_addr { notified.push(0); }
    }
}
// 00565120: find-or-create a list item by form id. Serialized items match on
// either loaded-form id; plain items match on either stored id. The walk
// stops at the first node whose item matched or when the list ends; a miss
// creates a new item with first.id = id and appends it.
#[derive(Clone, PartialEq, Debug)]
pub struct ListItem { pub serialized: bool, pub first_loaded: Option<u32>, pub second_loaded: Option<u32>,
    pub first_id: u32, pub second_id: u32 }
pub fn find_or_create_00565120(items: &[ListItem], id: u32) -> Option<ListItem> {
    if id == 0 { return None; }
    for it in items {
        let matched = if it.serialized {
            it.first_loaded == Some(id) || it.second_loaded == Some(id)
        } else { it.first_id == id || it.second_id == id };
        if matched { return Some(it.clone()); }
    }
    Some(ListItem { serialized: false, first_loaded: None, second_loaded: None, first_id: id, second_id: 0 })
}
