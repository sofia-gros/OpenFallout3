//! d05 のトレース期待値（本体トレースだけから実装より先に記述）。
//! 対象: 0x0047eae0, 0x00470190, 0x004655b0。
use fo3_gamebryo_core::reatk_b1_460000d::d05::*;

// ---------- 0x0047eae0 ----------

#[derive(Default)]
struct InvRec {
    log: Vec<String>,
    by_id: bool,
    cat_check: bool,
    entries_by_form: Vec<(usize, Option<EntryInfo>)>,
    process: Option<usize>,
}

impl InvSeams for InvRec {
    fn check_by_id(&mut self, id: u32) -> bool { self.log.push(format!("by_id:{id}")); self.by_id }
    fn category_check(&mut self, _form: usize, _cat: i32) -> bool { self.cat_check }
    fn find_entry(&mut self, form: usize, _u: i32, _id: u32) -> Option<EntryInfo> {
        self.log.push(format!("find:{form}"));
        self.entries_by_form.iter().find(|(f, _)| *f == form).and_then(|(_, e)| *e)
    }
    fn category_of(&mut self, form: usize) -> i32 { (form * 10) as i32 }
    fn actor_process(&mut self, _actor: Option<usize>) -> Option<usize> { self.process }
    fn notify_item(&mut self, _proc: usize, form: usize) { self.log.push(format!("notify:{form}")); }
}

fn inv_data(items: Vec<Option<ContainerItem>>, entries: Vec<Option<EntryInfo>>) -> CheckData {
    CheckData { owner_container: Some(items), entries }
}

#[test]
fn inv_form_id_short_circuits() {
    let mut rec = InvRec { by_id: true, ..Default::default() };
    let data = inv_data(vec![], vec![]);
    let mut out = -1;
    assert!(check_inventory(&data, None, 0, 0, &mut out, 123, None, &mut rec));
    assert_eq!(rec.log, vec!["by_id:123"]);
    assert_eq!(out, -1);
}

#[test]
fn inv_missing_entry_notifies_and_returns_category() {
    let mut rec = InvRec { process: Some(9), ..Default::default() };
    let data = inv_data(vec![Some(ContainerItem { form: Some(5), count: 3 })], vec![]);
    let mut out = -1;
    let cand = Some(CandidateInfo { id: 77, is_actor: true });
    assert!(check_inventory(&data, Some(5), 0, 1, &mut out, 0, cand, &mut rec));
    assert_eq!(out, 50);
    assert!(rec.log.contains(&"notify:5".to_string()));
}

#[test]
fn inv_negative_base_count_returns_true_without_out() {
    let mut rec = InvRec::default();
    rec.entries_by_form = vec![(5, Some(EntryInfo { form: 5, count: 2 }))];
    let data = inv_data(vec![Some(ContainerItem { form: Some(5), count: -4 })], vec![]);
    let mut out = -1;
    assert!(check_inventory(&data, Some(5), 0, 1, &mut out, 0, None, &mut rec));
    assert_eq!(out, -1);
}

#[test]
fn inv_accumulates_until_required() {
    let mut rec = InvRec { cat_check: true, ..Default::default() };
    rec.entries_by_form = vec![
        (5, Some(EntryInfo { form: 5, count: 1 })),
        (6, Some(EntryInfo { form: 6, count: 2 })),
    ];
    let data = inv_data(vec![
        Some(ContainerItem { form: Some(5), count: 2 }),
        Some(ContainerItem { form: Some(6), count: 1 }),
    ], vec![]);
    let mut out = -1;
    // total = (2+1) + (1+2) = 6 >= 5
    assert!(check_inventory(&data, None, 3, 5, &mut out, 0, None, &mut rec));
    assert_eq!(out, 60);
}

#[test]
fn inv_exact_fallback_checks_single_entry() {
    let mut rec = InvRec::default();
    rec.entries_by_form = vec![(5, Some(EntryInfo { form: 5, count: 7 }))];
    let data = inv_data(vec![], vec![]);
    let mut out = -1;
    assert!(check_inventory(&data, Some(5), 0, 7, &mut out, 0, None, &mut rec));
    assert_eq!(out, 50);
}

#[test]
fn inv_entries_fallback_requires_category() {
    let mut rec = InvRec { cat_check: true, ..Default::default() };
    let data = inv_data(vec![], vec![Some(EntryInfo { form: 8, count: 4 })]);
    let mut out = -1;
    assert!(check_inventory(&data, None, 2, 4, &mut out, 0, None, &mut rec));
    assert_eq!(out, 80);
    // category 0 では不成立
    let mut out2 = -1;
    assert!(!check_inventory(&data, None, 0, 4, &mut out2, 0, None, &mut rec));
}

// ---------- 0x00470190 ----------

#[derive(Default)]
struct WriteRec {
    log: Vec<String>,
    open_ok: bool,
    casts: Vec<Option<usize>>,
}

impl WriteSeams for WriteRec {
    fn file_open(&mut self, _path: &str, _mode: i32, _buf: i32, _flag: bool) -> usize { self.log.push("open".into()); 1 }
    fn file_open_check(&mut self, _f: usize, _a: bool, _b: bool) -> bool { self.open_ok }
    fn file_close(&mut self, _f: usize) { self.log.push("close".into()); }
    fn dyn_cast_texture(&mut self, _e: usize) -> Option<usize> { self.casts.pop().flatten() }
    fn write_usage(&mut self, tex: usize, usage: usize, _f: usize) { self.log.push(format!("write:{tex}:{usage}")); }
}

#[test]
fn write_open_failure_returns_false() {
    let mut rec = WriteRec { open_ok: false, ..Default::default() };
    let entries = vec![UsageEntryPair { entry: Some(1), usage: Some(2) }];
    assert!(!write_usage_report(&entries, "x.txt", &mut rec));
    assert_eq!(rec.log, vec!["open"]);
}

#[test]
fn write_only_complete_pairs_written() {
    let mut rec = WriteRec { open_ok: true, casts: vec![None, Some(31)], ..Default::default() };
    let entries = vec![
        UsageEntryPair { entry: Some(10), usage: Some(20) },
        UsageEntryPair { entry: Some(11), usage: None },
        UsageEntryPair { entry: None, usage: Some(22) },
    ];
    assert!(write_usage_report(&entries, "x.txt", &mut rec));
    // cast は entry のある要素だけ: pop 順で 11→None, 10→Some(31)
    assert_eq!(rec.log, vec!["open", "write:31:20", "close"]);
}

// ---------- 0x004655b0 ----------

#[derive(Default)]
struct OutRec {
    log: Vec<String>,
    overlap: bool,
}

impl OutlineSeams for OutRec {
    fn land_of(&mut self, _cell: usize) -> usize { 500 }
    fn world_offset(&mut self, _land: usize, _block: i32) -> Point3 { Point3 { x: 1.0, y: 2.0, z: 0.0 } }
    fn cell_height(&mut self, _cell: usize) -> f32 { 3.0 }
    fn poly_process_a(&mut self, id: usize) { self.log.push(format!("proc_a:{id}")); }
    fn poly_process_b(&mut self, id: usize) { self.log.push(format!("proc_b:{id}")); }
    fn discard_outline(&mut self, count: usize) { self.log.push(format!("discard_outline:{count}")); }
    fn discard_poly(&mut self, id: usize) { self.log.push(format!("discard_poly:{id}")); }
    fn polygons_overlap(&mut self, _a: usize, _b: usize) -> bool { self.overlap }
}

fn pt(x: f32, y: f32) -> Point3 { Point3 { x, y, z: 0.0 } }

#[test]
fn outline_closed_triangle_becomes_polygon() {
    let a = pt(0.0, 0.0);
    let b = pt(10.0, 0.0);
    let c = pt(0.0, 10.0);
    let mut segments = vec![a, b, b, c, c, a];
    let mut store = PolyStore::default();
    let mut rec = OutRec::default();
    let mut tag = 0;
    build_outlines(&mut segments, 1, &mut store, &mut tag, &mut rec);
    assert_eq!(store.polys.len(), 1);
    assert_eq!(store.polys[0].points.len(), 3);
    assert!(rec.log.contains(&"proc_a:0".to_string()) && rec.log.contains(&"proc_b:0".to_string()));
    // 閉路に使われなかった最後のペアは次の輪郭として処理され破棄される
    assert!(rec.log.contains(&"discard_outline:2".to_string()));
}

#[test]
fn outline_open_chain_discarded() {
    let mut segments = vec![pt(0.0, 0.0), pt(10.0, 0.0), pt(50.0, 50.0), pt(60.0, 50.0)];
    let mut store = PolyStore::default();
    let mut rec = OutRec::default();
    let mut tag = 0;
    build_outlines(&mut segments, 1, &mut store, &mut tag, &mut rec);
    assert!(store.polys.is_empty());
    assert!(rec.log.contains(&"discard_outline:2".to_string()));
}

#[test]
fn outline_prepend_branch_extends_front() {
    let mut segments = vec![pt(10.0, 0.0), pt(20.0, 0.0), pt(0.0, 0.0), pt(10.0, 0.0)];
    let mut store = PolyStore::default();
    let mut rec = OutRec::default();
    let mut tag = 0;
    build_outlines(&mut segments, 1, &mut store, &mut tag, &mut rec);
    assert!(rec.log.contains(&"discard_outline:3".to_string()), "{:?}", rec.log);
}

#[test]
fn outline_overlap_dedup_removes_first_of_pair() {
    let mut segments: Vec<Point3> = vec![];
    let mut store = PolyStore::default();
    store.polys.push(Poly { id: 10, points: vec![pt(0.0, 0.0); 3] });
    store.polys.push(Poly { id: 11, points: vec![pt(5.0, 5.0); 3] });
    let mut rec = OutRec { overlap: true, ..Default::default() };
    let mut tag = 0;
    build_outlines(&mut segments, 1, &mut store, &mut tag, &mut rec);
    assert_eq!(store.polys.len(), 1);
    assert_eq!(store.polys[0].id, 11);
}
