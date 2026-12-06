//! 波B1-7a m02 のトレース期待値テスト。期待値は原典本体のトレースだけから書いた（実装前確定）。
use fo3_gamebryo_core::reatk_b1_460000a::m02::*;

// ---------- 0x00478b70 ----------
#[test]
fn b70_tree_search_fields() {
    let r = search_tree(
        |s: &mut TreeSearch| {
            assert_eq!(s.unk0c, 0);
            assert_eq!(s.result, 0);
            assert_eq!(s.unk08, 0x12);
            assert_eq!(s.unk04, 1);
            assert_eq!(s.key, 33);
            s.result = 7;
        },
        33,
    );
    assert_eq!(r, 7);
}

// ---------- 0x00474930 ----------
#[test]
fn d930_dispatch_matching_only_in_order() {
    let entries = vec![
        DispatchEntry { id: 1 },
        DispatchEntry { id: 2 },
        DispatchEntry { id: 2 },
        DispatchEntry { id: 3 },
    ];
    let mut got = Vec::new();
    dispatch_by_id(&entries, 2, |idx| got.push(idx));
    assert_eq!(got, vec![1, 2]);
}

// ---------- 0x004789f0 ----------
#[test]
fn f890_flag_bits() {
    let check = |b: bool, c: bool, d: bool, want_flags: i32| {
        let r = collect_with_flags(
            |o: &mut WalkOpts| {
                assert_eq!(o.unk08, 0x12);
                assert_eq!(o.unk04, 1);
                assert_eq!(o.result, 0);
                assert_eq!(o.flags, want_flags);
                o.result = 55;
            },
            b,
            c,
            d,
        );
        assert_eq!(r, 55);
    };
    check(false, false, false, 0);
    check(true, false, false, 1);
    check(false, true, true, 6);
    check(true, true, true, 7);
}

// ---------- 0x0046e5c0 ----------
#[test]
fn e5c0_copy_directions() {
    let mut buf: Vec<BigElement> = (0..8).map(|_| BigElement([0; 16])).collect();
    let mut order = Vec::new();
    copy_elements(&mut buf, 0, 2, 3, |_b, d, s| order.push((d, s)));
    assert_eq!(order, vec![(0, 2), (1, 3), (2, 4)]);
    let mut order2 = Vec::new();
    copy_elements(&mut buf, 3, 0, 3, |_b, d, s| order2.push((d, s)));
    assert_eq!(order2, vec![(5, 2), (4, 1), (3, 0)]);
    let mut order3 = Vec::new();
    copy_elements(&mut buf, 1, 1, 3, |_b, d, s| order3.push((d, s)));
    assert!(order3.is_empty());
    let mut order4 = Vec::new();
    copy_elements(&mut buf, 0, 2, 0, |_b, d, s| order4.push((d, s)));
    assert!(order4.is_empty());
}

// ---------- 0x00470a30 ----------
struct Src;
impl ModelPath for Src {
    fn model_path(&self) -> String {
        "chars\\hero.nif".to_string()
    }
}
struct SrcNoDot;
impl ModelPath for SrcNoDot {
    fn model_path(&self) -> String {
        "chars\\hero".to_string()
    }
}

#[test]
fn a30_first_person_path() {
    let mut seen = Vec::new();
    let r = check_first_person(
        &Src,
        Some(&mut |p: &str| {
            seen.push(p.to_string());
            true
        }),
    );
    assert!(r);
    assert_eq!(seen, vec!["Data\\Meshes\\chars\\hero1st.nif"]);
    // no extension: finder never called
    let mut called = false;
    let r2 = check_first_person(
        &SrcNoDot,
        Some(&mut |_p: &str| {
            called = true;
            true
        }),
    );
    assert!(!r2);
    assert!(!called);
    // finder absent: false without call
    let r3 = check_first_person(&Src, None);
    assert!(!r3);
    // finder says no
    let r4 = check_first_person(&Src, Some(&mut |_p: &str| false));
    assert!(!r4);
}

// ---------- 0x004784d0 ----------
#[test]
fn d4d0_bound_fallback() {
    let default = Bound {
        center: [0.0; 3],
        radius: 1.0,
    };
    let own = Bound {
        center: [9.0; 3],
        radius: 2.0,
    };
    // no owner
    assert!(!check_bound(None, &default, |_b| true));
    // owner without bound uses default
    let o1 = BoundOwner { bound: None };
    let mut got_r = 0.0;
    assert!(check_bound(Some(&o1), &default, |b| {
        got_r = b.radius;
        true
    }));
    assert_eq!(got_r, 1.0);
    // owner with bound
    let o2 = BoundOwner { bound: Some(own) };
    assert!(!check_bound(Some(&o2), &default, |b| {
        got_r = b.radius;
        false
    }));
    assert_eq!(got_r, 2.0);
}

// ---------- 0x0047ba30 ----------
#[derive(Default)]
struct RelRec {
    log: Vec<String>,
    check_result: i32,
}
impl ReleaseOps for RelRec {
    fn check(&mut self, id: usize) -> i32 {
        self.log.push(format!("check:{id}"));
        self.check_result
    }
    fn release(&mut self, id: usize) {
        self.log.push(format!("release:{id}"));
    }
    fn notify(&mut self, id: usize) {
        self.log.push(format!("notify:{id}"));
    }
}

#[test]
fn ba30_release_sequence() {
    let mut g = ReleaseGlobals {
        shared: Some(10),
        member: Some(20),
        flag: false,
    };
    let mut ops = RelRec {
        log: vec![],
        check_result: 0,
    };
    release_all(&mut g, &mut ops);
    assert_eq!(
        ops.log,
        vec!["check:10", "release:10", "notify:20", "check:20", "release:20"]
    );
    assert_eq!(g.shared, None);
    assert_eq!(g.member, None);
    assert!(g.flag);
    // check != 0: no releases
    let mut g2 = ReleaseGlobals {
        shared: Some(1),
        member: Some(2),
        flag: false,
    };
    let mut ops2 = RelRec {
        log: vec![],
        check_result: 3,
    };
    release_all(&mut g2, &mut ops2);
    assert_eq!(ops2.log, vec!["check:1", "notify:2", "check:2"]);
    assert!(g2.flag);
    // member none: immediate return, nothing happens
    let mut g3 = ReleaseGlobals {
        shared: Some(1),
        member: None,
        flag: false,
    };
    let mut ops3 = RelRec::default();
    release_all(&mut g3, &mut ops3);
    assert!(ops3.log.is_empty());
    assert!(!g3.flag);
    assert_eq!(g3.shared, Some(1));
}

// ---------- 0x0047def0 ----------
#[derive(Default)]
struct StreamRec {
    log: Vec<String>,
    pos: i32,
}
impl SaveStream for StreamRec {
    fn write_header(&mut self, v: i32) {
        self.log.push(format!("hdr:{v}"));
    }
    fn write_block(&mut self, v: i32) {
        self.log.push(format!("blk:{v}"));
    }
    fn position(&mut self) -> i32 {
        self.log.push("pos".into());
        self.pos
    }
    fn patch_count(&mut self, count: i32, pos: i32) {
        self.log.push(format!("patch:{count}@{pos}"));
    }
}

#[test]
fn ef0_save_list_counts_items_only() {
    let nodes = vec![
        SaveNode {
            item: Some(5),
            next: Some(1),
        },
        SaveNode {
            item: None,
            next: Some(2),
        },
        SaveNode {
            item: Some(6),
            next: None,
        },
    ];
    let mut s = StreamRec {
        log: vec![],
        pos: 123,
    };
    save_list(&mut s, Some(0), &nodes, 44, 45, |st: &mut StreamRec, item| {
        st.log.push(format!("item:{item}"));
    });
    assert_eq!(
        s.log,
        vec!["hdr:45", "blk:44", "pos", "item:5", "item:6", "patch:2@123"]
    );
}

// ---------- 0x004707c0 ----------
struct LoadRec {
    log: Vec<String>,
    find_ok: bool,
    normal: String,
}
impl KeyFinder for LoadRec {
    fn find(&mut self, key: i32, out: &mut String) -> bool {
        self.log.push(format!("find:{key}"));
        if self.find_ok {
            *out = "p\\a.nif".to_string();
        }
        self.find_ok
    }
}
impl PathLoader for LoadRec {
    fn load(&mut self, path: &str, a3: i32, flags: i32) {
        self.log.push(format!("load:{path}:{a3}:{flags}"));
    }
}

#[test]
fn c70_load_by_key() {
    let mut r = LoadRec {
        log: vec![],
        find_ok: true,
        normal: String::new(),
    };
    let normal = r.normal.clone();
    load_by_key(&mut r, 7, 1, 2, "SUF", move |_path: &str, _s: &str| normal);
    assert_eq!(r.log, vec!["find:7", "load:p\\a.nif:1:2"]);
    // non-empty normal path: second load
    let mut r2 = LoadRec {
        log: vec![],
        find_ok: true,
        normal: String::new(),
    };
    load_by_key(&mut r2, 7, 1, 2, "SUF", |path: &str, _s: &str| {
        assert_eq!(path, "p\\a.nif");
        "n\\b.nif".to_string()
    });
    assert_eq!(
        r2.log,
        vec!["find:7", "load:p\\a.nif:1:2", "load:n\\b.nif:1:2"]
    );
    // find fails: nothing
    let mut r3 = LoadRec {
        log: vec![],
        find_ok: false,
        normal: String::new(),
    };
    load_by_key(&mut r3, 9, 0, 0, "SUF", |_p: &str, _s: &str| "x".to_string());
    assert_eq!(r3.log, vec!["find:9"]);
}
