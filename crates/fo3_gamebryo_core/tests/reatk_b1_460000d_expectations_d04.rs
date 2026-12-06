//! d04 のトレース期待値（本体トレースだけから実装より先に記述）。
//! 対象: 0x0047df80, 0x004704a0, 0x0046fbd0。
use fo3_gamebryo_core::reatk_b1_460000d::d04::*;

// ---------- 0x0047df80 ----------

#[derive(Default)]
struct InitRec {
    log: Vec<String>,
    ref_check: bool,
}

impl InitSeams for InitRec {
    fn alloc_pair(&mut self) -> usize { self.log.push("alloc_pair".into()); 11 }
    fn create_singleton(&mut self) -> usize { self.log.push("create_singleton".into()); 22 }
    fn singleton_init(&mut self, _s: usize) { self.log.push("singleton_init".into()); }
    fn ref_check(&mut self, _r: usize) -> bool { self.ref_check }
    fn ref_set(&mut self, r: usize, v: f32) { self.log.push(format!("ref_set:{r}:{v}")); }
}

#[test]
fn init_creates_singleton_once_and_sets_fields() {
    let mut obj = InitObj::default();
    let mut g = InitGlobals::default();
    let mut rec = InitRec { ref_check: true, ..Default::default() };
    let mut tag = 5;
    init_obj(&mut obj, &mut g, Some(7), &mut tag, &mut rec);
    assert_eq!(tag, 5);
    assert_eq!(obj.ref_token, Some(7));
    assert_eq!(obj.pair, Some(11));
    assert_eq!((obj.f08, obj.f0c), (-1.0, -1.0));
    assert!(!obj.b10);
    assert_eq!(rec.log, vec!["alloc_pair", "create_singleton", "singleton_init", "ref_set:7:-1"]);
    // 2回目はシングルトンを作らない
    let mut obj2 = InitObj::default();
    init_obj(&mut obj2, &mut g, None, &mut tag, &mut rec);
    assert_eq!(rec.log.len(), 4 + 1);
}

#[test]
fn init_ref_check_false_skips_set() {
    let mut obj = InitObj::default();
    let mut g = InitGlobals { singleton: Some(22) };
    let mut rec = InitRec { ref_check: false, ..Default::default() };
    let mut tag = 0;
    init_obj(&mut obj, &mut g, Some(7), &mut tag, &mut rec);
    assert!(!rec.log.iter().any(|l| l.starts_with("ref_set")));
}

// ---------- 0x004704a0 ----------

#[derive(Default)]
struct TravRec {
    log: Vec<String>,
    lookup_found: bool,
}

impl TravSeams for TravRec {
    fn lookup_contains(&mut self, r: Option<usize>) -> bool {
        self.log.push(format!("lookup:{r:?}"));
        self.lookup_found
    }
    fn visit(&mut self, extra: usize, pair_value: Option<usize>) {
        self.log.push(format!("visit:{extra}:{pair_value:?}"));
    }
}

fn geom_obj(extra: Option<ExtraInfo2>) -> TravObject {
    TravObject { flags: 0, node: None, geometry: Some(TravGeom { extra }) }
}

#[test]
fn trav_flagged_object_skipped() {
    let mut owner = TravOwner::default();
    let mut rec = TravRec::default();
    let obj = TravObject { flags: 1, ..geom_obj(Some(ExtraInfo2 { id: 5, index: 0 })) };
    traverse(&mut owner, &obj, false, &mut rec);
    assert!(rec.log.is_empty());
}

#[test]
fn trav_geometry_visits_with_owner_value() {
    let mut owner = TravOwner { value: Some(99), ..Default::default() };
    let mut rec = TravRec::default();
    let obj = geom_obj(Some(ExtraInfo2 { id: 5, index: 2 }));
    traverse(&mut owner, &obj, false, &mut rec);
    assert_eq!(rec.log, vec!["visit:5:Some(99)"]);
}

#[test]
fn trav_geometry_negative_index_skipped() {
    let mut owner = TravOwner::default();
    let mut rec = TravRec::default();
    let obj = geom_obj(Some(ExtraInfo2 { id: 5, index: -1 }));
    traverse(&mut owner, &obj, false, &mut rec);
    assert!(rec.log.is_empty());
}

#[test]
fn trav_node_hit_returns_early() {
    let mut owner = TravOwner { has_lookup: true, ..Default::default() };
    let mut rec = TravRec { lookup_found: true, ..Default::default() };
    let node = TravNode {
        test_result: true,
        ref_info: Some(RefInfo { id: 8, kind_type: 0x10, check_result: false }),
        children: vec![geom_obj(Some(ExtraInfo2 { id: 5, index: 0 }))],
    };
    let obj = TravObject { flags: 0, node: Some(node), geometry: None };
    traverse(&mut owner, &obj, false, &mut rec);
    assert_eq!(rec.log, vec!["lookup:Some(8)"]);
}

#[test]
fn trav_node_type_range_blocked_unless_forced() {
    for force in [false, true] {
        let mut owner = TravOwner::default();
        let mut rec = TravRec::default();
        let node = TravNode {
            test_result: true,
            ref_info: Some(RefInfo { id: 8, kind_type: 0x2b, check_result: false }),
            children: vec![geom_obj(Some(ExtraInfo2 { id: 5, index: 0 }))],
        };
        let obj = TravObject { flags: 0, node: Some(node), geometry: None };
        traverse(&mut owner, &obj, force, &mut rec);
        if force {
            assert_eq!(rec.log, vec!["visit:5:Some(8)"], "forced は子を辿り現在参照を使う");
            assert_eq!(owner.global_current, None, "復帰時に消去される");
        } else {
            assert!(rec.log.is_empty());
        }
    }
}

#[test]
fn trav_node_ref_check_blocks_children() {
    let mut owner = TravOwner::default();
    let mut rec = TravRec::default();
    let node = TravNode {
        test_result: true,
        ref_info: Some(RefInfo { id: 8, kind_type: 0x10, check_result: true }),
        children: vec![geom_obj(Some(ExtraInfo2 { id: 5, index: 0 }))],
    };
    let obj = TravObject { flags: 0, node: Some(node), geometry: None };
    traverse(&mut owner, &obj, false, &mut rec);
    assert!(rec.log.is_empty());
    assert_eq!(owner.global_current, None);
}

// ---------- 0x0046fbd0 ----------

#[derive(Default)]
struct BudgetRec {
    log: Vec<String>,
    interior: Option<usize>,
    grid_size: u32,
    grid: Vec<Option<usize>>,
    values: Vec<f32>,
    slots: Vec<f32>,
    tex_total: f32,
}

impl BudgetSeams for BudgetRec {
    fn prep(&mut self) { self.log.push("prep".into()); }
    fn get_interior_cell(&mut self) -> Option<usize> { self.log.push("interior".into()); self.interior }
    fn worldspace_of(&mut self, cell: usize) -> usize { cell + 1000 }
    fn get_grid_size(&mut self) -> u32 { self.grid_size }
    fn get_grid_cell(&mut self, ix: u32, iy: u32) -> Option<usize> {
        self.log.push(format!("grid:{ix}:{iy}"));
        self.grid.pop().flatten()
    }
    fn new_info(&mut self) -> usize { self.log.push("new_info".into()); 1 }
    fn info_set_cell(&mut self, _i: usize, _c: usize) { self.log.push("set_cell".into()); }
    fn info_collect_a(&mut self, _i: usize, _ws: usize, _addon: bool, _f: bool) { self.log.push("collect_a".into()); }
    fn info_collect_b(&mut self, _i: usize, _c: usize) { self.log.push("collect_b".into()); }
    fn texmap_collect(&mut self, _ws: usize, _c: usize, _a: i32) { self.log.push("texmap".into()); }
    fn info_value_at(&mut self, _i: usize, _idx: i32) -> f32 { self.values.pop().unwrap_or(0.0) }
    fn info_scaled_slot(&mut self, _i: usize, _s: i32) -> f32 { self.slots.pop().unwrap_or(0.0) }
    fn info_delete(&mut self, _i: usize, _f: i32) { self.log.push("delete".into()); }
    fn texmap_total(&mut self) -> f32 { self.log.push("tex_total".into()); self.tex_total }
    fn global_map_clear(&mut self) { self.log.push("map_clear".into()); }
}

#[test]
fn budget_interior_order_and_totals() {
    let mut rec = BudgetRec {
        interior: Some(10),
        values: vec![30.0],
        slots: vec![1.0; 16],
        tex_total: 5.0,
        ..Default::default()
    };
    let mut out = BudgetOut::default();
    let disabled = [false; 16];
    collect_budget(&mut out, true, false, &disabled, &mut rec);
    // 内部セル経路の順序: collect_a → collect_b → texmap
    let pos = |s: &str| rec.log.iter().position(|l| l == s).unwrap();
    assert!(pos("collect_a") < pos("collect_b") && pos("collect_b") < pos("texmap"), "{:?}", rec.log);
    assert_eq!(out.m, 30.0 + 5.0);
    assert_eq!(out.t, 16.0);
    assert_eq!(rec.log.last().unwrap(), "map_clear");
}

#[test]
fn budget_exterior_grid_range_and_order() {
    // grid_size=3 → icenter=1, imin=0, imax=2 → 3x3=9 回引き、全部空
    let mut rec = BudgetRec { grid_size: 3, grid: vec![None; 9], ..Default::default() };
    let mut out = BudgetOut::default();
    let disabled = [false; 16];
    collect_budget(&mut out, false, false, &disabled, &mut rec);
    assert_eq!(rec.log.iter().filter(|l| l.starts_with("grid:")).count(), 9);
    assert_eq!((out.t, out.m), (0.0, 0.0));
}

#[test]
fn budget_exterior_order_differs_from_interior() {
    // 1セルだけ存在: pop 順のため末尾に置く
    let mut grid = vec![None; 9];
    grid[8] = Some(20);
    let mut rec = BudgetRec {
        grid_size: 3,
        grid,
        values: vec![2.0],
        slots: vec![0.5; 16],
        ..Default::default()
    };
    let mut out = BudgetOut::default();
    let mut disabled = [false; 16];
    disabled[3] = true;
    collect_budget(&mut out, false, true, &disabled, &mut rec);
    let pos = |s: &str| rec.log.iter().position(|l| l == s).unwrap();
    // 外部経路の順序: collect_a → texmap → collect_b
    assert!(pos("collect_a") < pos("texmap") && pos("texmap") < pos("collect_b"), "{:?}", rec.log);
    assert_eq!(out.t, 0.5 * 15.0);
    assert_eq!(out.m, 2.0);
}
