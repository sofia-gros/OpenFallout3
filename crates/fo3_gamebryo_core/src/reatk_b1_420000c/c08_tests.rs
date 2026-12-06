use super::*;
use std::cell::RefCell;

struct FakeLoader {
    log: Vec<String>,
    ids: Vec<u32>,
    counts: Vec<u32>,
    sizes: Vec<u32>,
    refs_in: Vec<u32>,
    cells: Vec<Option<u32>>,
    cell_idx: usize,
}
impl EntryLoader for FakeLoader {
    fn read_count(&mut self) -> u32 { self.log.push("count".into()); self.counts[0] }
    fn read_id(&mut self) -> u32 { self.log.push("id".into()); self.ids.remove(0) }
    fn resolve_form(&mut self, id: u32) -> u32 { self.log.push(format!("resolve:{id}")); id + 100 }
    fn read_u16(&mut self) -> u32 { self.log.push("u16".into()); 7 }
    fn read_u32(&mut self) -> u32 { self.log.push("u32".into()); self.sizes[0] }
    fn read_ref(&mut self) -> u32 { self.log.push("ref".into()); self.refs_in.remove(0) }
    fn grid_cell(&mut self, _x: u32, _y: u32) -> Option<u32> { let c = self.cells[self.cell_idx]; self.cell_idx += 1; c }
    fn checker(&mut self, form_id: u32) -> bool { form_id == 500 }
    fn resolve_ref(&mut self, ref_id: u32) { self.log.push(format!("resolve_ref:{ref_id}")); }
    fn set_ref(&mut self, cell: u32, ref_id: u32) { self.log.push(format!("set_ref:{cell}:{ref_id}")); }
}

#[test]
fn load_entries_then_grid() {
    let mut loader = FakeLoader {
        log: vec![], ids: vec![1, 2], counts: vec![2], sizes: vec![2],
        refs_in: vec![50, 0, 60, 70],
        cells: vec![Some(500), Some(501), None, Some(500)], cell_idx: 0,
    };
    let entries = load_entries_grid(&mut loader);
    // entries are prepended: last read entry is at the head
    assert_eq!(entries.items, vec![102, 101]);
    assert_eq!(loader.log, vec![
        "count", "id", "resolve:1", "u16", "id", "resolve:2", "u16", "u32",
        "ref", "resolve_ref:50", "set_ref:500:50",
        "ref",
        "ref",
        "ref", "resolve_ref:70", "set_ref:500:70"]);
}

#[test]
fn cleanup_full_order() {
    let events = RefCell::new(Vec::new());
    cleanup_loader(
        &[Some((1, 0)), None, Some((0, 0))], 3,
        &[AnimStep { key: "a".into(), removable: true }, AnimStep { key: "b".into(), removable: false }],
        &[Some((2, 0)), Some((0, 0))], 2,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "report_stats",
        "delete_model", "delete_model",
        "log:MODELS: ModelLoader still contains 1 NIF files.\r\n",
        "remove_anim:a", "delete_anim",
        "delete_anim", "delete_anim",
        "log:ANIMATION: ModelLoader still has 1 KF files.\r\n",
        "delete:models", "delete:animations", "delete:unk1c", "delete:unk18",
        "delete:unk14", "delete:unk10", "delete:unk08", "delete:unk0c",
        "delete:unk28", "delete:unk20", "delete:unk24"]);
}

#[test]
fn cleanup_empty_maps_skip_blocks() {
    let events = RefCell::new(Vec::new());
    cleanup_loader(&[], 0, &[], &[], 0,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "report_stats",
        "delete:models", "delete:animations", "delete:unk1c", "delete:unk18",
        "delete:unk14", "delete:unk10", "delete:unk08", "delete:unk0c",
        "delete:unk28", "delete:unk20", "delete:unk24"]);
}

#[test]
fn load_named_type9_two_misses() {
    let events = RefCell::new(Vec::new());
    load_named("bob", 3, true, 9, "base/",
        &mut |_, _| true,
        &mut |path, i| format!("{path}#{i}"),
        &mut |_| None,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["load_file:base/bob#0:3:1", "load_file:base/bob#1:3:1"]);
}

#[test]
fn load_named_type9_hit_with_parent() {
    let events = RefCell::new(Vec::new());
    load_named("bob", 3, true, 9, "base/",
        &mut |_, _| true,
        &mut |path, i| format!("{path}#{i}"),
        &mut |name| if name.ends_with("#0") { Some((1, 2, 3)) } else { None },
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec![
        "make_task", "task_apply_parent", "task_slot28", "load_file:base/bob#1:3:1"]);
}

#[test]
fn load_named_single_hit_no_parent_and_miss() {
    let events = RefCell::new(Vec::new());
    load_named("bob", 3, false, 4, "base/",
        &mut |_, _| true,
        &mut |path, i| format!("{path}#{i}"),
        &mut |_| Some((1, 2, 3)),
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert!(events.borrow().is_empty());
    load_named("bob", 3, false, 4, "base/",
        &mut |_, _| true,
        &mut |path, i| format!("{path}#{i}"),
        &mut |_| None,
        &mut |e| events.borrow_mut().push(e.to_string()));
    assert_eq!(*events.borrow(), vec!["load_file:base/bob#-1:3:1"]);
}
