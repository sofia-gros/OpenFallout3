use fo3_ui::ctors::*;
use fo3_ui::renumber::*;
use fo3_ui::scroll::*;
use fo3_ui::seam::{HighlightTile, TileProps};
use fo3_ui::select::*;
use fo3_ui::settings::*;
use fo3_ui::small::*;
use fo3_ui::small4::*;
use fo3_ui::ctors2::*;
use fo3_ui::small2::*;
use std::collections::HashMap;

#[derive(Default, Clone)]
struct RecTile {
    floats: HashMap<u32, f32>,
    bools: HashMap<u32, bool>,
    log: Vec<(u32, f32)>,
}
impl TileProps for RecTile {
    fn get_f32(&mut self, id: u32) -> f32 {
        *self.floats.get(&id).unwrap_or(&0.0)
    }
    fn set_f32(&mut self, id: u32, value: f32, _notify: bool) {
        self.floats.insert(id, value);
        self.log.push((id, value));
    }
    fn get_bool(&mut self, id: u32) -> bool {
        *self.bools.get(&id).unwrap_or(&false)
    }
}

#[test]
fn renumber_a_assigns_visible_indices() {
    let mut o = RenOwner {
        total: 9.0,
        count: 9,
        nodes: vec![
            Some(RenItem {
                hidden: false,
                tile: RecTile::default(),
            }),
            Some(RenItem {
                hidden: true,
                tile: RecTile::default(),
            }),
            Some(RenItem {
                hidden: false,
                tile: RecTile::default(),
            }),
        ],
    };
    let mut refreshed = 0;
    let mut after1 = 0;
    let mut after2 = 0;
    renumber_a0e0(
        &mut o,
        &mut |_| refreshed += 1,
        &mut || after1 += 1,
        &mut || after2 += 1,
    );
    let afters = after1 + after2;
    assert_eq!(o.total, 0.0);
    assert_eq!(o.count, 2);
    assert_eq!(refreshed, 2);
    assert_eq!(afters, 2);
    let t0 = o.nodes[0].as_ref().unwrap();
    let t2 = o.nodes[2].as_ref().unwrap();
    assert_eq!(t0.tile.log, vec![(0xfac, 0.0)]);
    assert_eq!(t2.tile.log, vec![(0xfac, 1.0)]);
}

#[test]
fn renumber_b_skips_flagged_and_breaks() {
    let mut o = FlagOwner {
        unk20: 5.0,
        count: 5,
        nodes: vec![
            Some(FlagItem {
                flag: true,
                value: RecTile::default(),
            }),
            Some(FlagItem {
                flag: false,
                value: RecTile::default(),
            }),
            None,
            Some(FlagItem {
                flag: false,
                value: RecTile::default(),
            }),
        ],
    };
    let mut refreshed = 0;
    renumber_0880(&mut o, &mut |_| refreshed += 1, &mut || {}, &mut || {});
    assert_eq!(o.unk20, 0.0);
    assert_eq!(o.count, 1);
    assert_eq!(refreshed, 1);
}

#[test]
fn scroll_update_computes_count() {
    let mut primary = RecTile::default();
    primary.floats.insert(0xfb0, 30.0);
    let mut o = ScrollOwner {
        primary: Some(primary),
        secondary: Some(RecTile::default()),
        elapsed: 100.0,
    };
    scroll_update_9fc0(&mut o, &mut || 10, &mut |f| f.round(), 100, 101);
    let p = o.primary.as_ref().unwrap();
    assert_eq!(p.log, vec![(100, 10.0)]);
    let s = o.secondary.as_ref().unwrap();
    assert_eq!(s.log, vec![(101, 8.0)]);
}

#[test]
fn scroll_update_no_primary() {
    let mut o = ScrollOwner::<RecTile> {
        primary: None,
        secondary: Some(RecTile::default()),
        elapsed: 100.0,
    };
    scroll_update_9fc0(&mut o, &mut || 10, &mut |f| f, 100, 101);
    assert!(o.secondary.as_ref().unwrap().log.is_empty());
}

#[test]
fn scroll_update_remaining_over_elapsed() {
    let mut primary = RecTile::default();
    primary.floats.insert(0xfb0, 150.0);
    let mut o = ScrollOwner {
        primary: Some(primary),
        secondary: Some(RecTile::default()),
        elapsed: 100.0,
    };
    scroll_update_9fc0(&mut o, &mut || 10, &mut |f| f, 100, 101);
    assert!(o.primary.as_ref().unwrap().log.is_empty());
    assert_eq!(o.secondary.as_ref().unwrap().log, vec![(101, 1.0)]);
}

#[test]
fn select_paths() {
    let mut selected: Option<Candidate> = None;
    let mut refreshed = 0;
    assert!(!select_e690(false, None, &mut selected, &mut || refreshed += 1));
    assert!(select_e690(true, None, &mut selected, &mut || refreshed += 1));
    assert_eq!(refreshed, 1);
    assert_eq!(selected, None);
    let bad = Candidate {
        kind_ok: false,
        trait_on: true,
    };
    assert!(!select_e690(true, Some(bad), &mut selected, &mut || refreshed += 1));
    let good = Candidate {
        kind_ok: true,
        trait_on: true,
    };
    assert!(select_e690(true, Some(good), &mut selected, &mut || refreshed += 1));
    assert_eq!(selected, Some(good));
}

#[test]
fn enabled_checks() {
    let mut t = RecTile::default();
    assert!(!enabled_e2d0(Some(&mut t), 5));
    t.bools.insert(5, true);
    assert!(enabled_e2d0(Some(&mut t), 5));
    assert!(!enabled_e2d0(None::<&mut RecTile>, 5));
}

struct RecHighlight {
    pairs: Vec<(u32, usize, u32)>,
    refreshes: Vec<i32>,
    sets: Vec<(u32, f32)>,
    children: HashMap<u32, Box<RecHighlight>>,
}
impl RecHighlight {
    fn new() -> Self {
        RecHighlight {
            pairs: Vec::new(),
            refreshes: Vec::new(),
            sets: Vec::new(),
            children: HashMap::new(),
        }
    }
}
impl HighlightTile for RecHighlight {
    fn child(&mut self, trait_id: u32) -> &mut dyn HighlightTile {
        let b = self
            .children
            .entry(trait_id)
            .or_insert_with(|| Box::new(RecHighlight::new()));
        &mut **b
    }
    fn set_pair(&mut self, kind: u32, target: usize, src_id: u32) {
        self.pairs.push((kind, target, src_id));
    }
    fn refresh(&mut self, arg: i32) {
        self.refreshes.push(arg);
    }
    fn set_f32(&mut self, id: u32, value: f32, _notify: bool) {
        self.sets.push((id, value));
    }
}

#[test]
fn highlight_with_target() {
    let mut h = RecHighlight::new();
    highlight_9d90(Some(&mut h), Some(42), 11, 12);
    let a = h.children.get(&11).unwrap();
    assert_eq!(a.pairs, vec![(0x7d0, 42, 0xfa2)]);
    assert_eq!(a.refreshes, vec![0]);
    let b = h.children.get(&12).unwrap();
    assert_eq!(b.pairs, vec![(0x7d0, 42, 0xfb0)]);
}

#[test]
fn highlight_without_target() {
    let mut h = RecHighlight::new();
    highlight_d4a0(Some(&mut h), None, 11, 12);
    assert_eq!(h.sets, vec![(11, -1.0), (12, 0.0)]);
}

#[test]
fn bounded_counter_clamps() {
    let mut c = BoundedCounter {
        value: 5,
        maximum: 10,
    };
    bounded_counter_add(&mut c, 7, 0);
    assert_eq!(c.value, 10);
    bounded_counter_add(&mut c, -20, 0);
    assert_eq!(c.value, 0);
    let mut c2 = BoundedCounter {
        value: 8,
        maximum: 10,
    };
    bounded_counter_add(&mut c2, 1, 0);
    assert_eq!(c2.value, 9);
}

#[test]
fn setting_add_packs_color() {
    let mut l = SettingList {
        items: Vec::new(),
        pool_count: 0,
        next_id: 5,
    };
    setting_add_7510(&mut l, 1, 0x12, 0x34, 0x56, 3);
    assert_eq!(l.items[0].id, 5);
    assert_eq!(l.items[0].packed, 0x123456ff);
    assert_eq!(l.pool_count, 1);
    assert_eq!(l.next_id, 6);
}

#[test]
fn setting_add_with_pointer() {
    let mut l = SettingList::default();
    let mut global = 99u32;
    let mut fallback = 0u32;
    let mut word = 0u32;
    setting_add_7410(&mut l, 1, 0x12, 0x34, 0x56, Some(0x1000), Some(&mut word), &mut fallback, 2, &mut global);
    assert_eq!(word, 0x123456ff);
    assert_eq!(global, 99);
    assert_eq!(l.items[0].ptr, 0x1000);
    // ポインタなし: グローバルが 0 になり、フォールバック先へ書く
    let mut l2 = SettingList::default();
    setting_add_7410(&mut l2, 1, 0x12, 0x34, 0x56, None, None, &mut fallback, 2, &mut global);
    assert_eq!(global, 0);
    assert_eq!(fallback, 0x123456ff);
}

#[test]
fn queue_pop_order() {
    let mut q = TextQueue {
        items: ["a".to_string(), "b".to_string()].into_iter().collect(),
        count: 2,
    };
    let mut destroyed = Vec::new();
    let r = queue_pop(&mut q, &mut |s| destroyed.push(s));
    assert_eq!(r, "a");
    assert_eq!(q.count, 1);
    assert_eq!(destroyed, vec!["a".to_string()]);
}

#[test]
fn pending_update_and_clear() {
    let mut l = PendingList {
        data: vec![
            PendingEntry {
                handle: 1,
                has_body: true,
                unk34: true,
            },
            PendingEntry {
                handle: 2,
                has_body: false,
                unk34: true,
            },
        ],
    };
    let mut calls = Vec::new();
    pending_update_all(
        &mut l,
        &mut |h, f, b1, b2| calls.push((h, f, b1, b2)),
        &mut || false,
    );
    assert_eq!(calls.len(), 1);
    assert!(l.data.iter().all(|e| !e.unk34));
    pending_update_all(&mut l, &mut |_, _, _, _| {}, &mut || true);
    assert!(l.data.is_empty());
}

#[test]
fn hex_format() {
    let mut out = [0u8; 7];
    let last = format_hex(0x1a2b, 0x2573, &mut out, &mut |d| {
        b"0123456789abcdef"[d as usize]
    });
    assert_eq!(out, [0x73, 0x25, b'1', b'a', b'2', b'b', 0]);
    assert_eq!(last, b'1');
}

#[test]
fn matching_positions() {
    assert_eq!(
        count_matching_positions(Some(b"abcde"), Some(b"abxde")),
        4
    );
    assert_eq!(count_matching_positions(None, Some(b"x")), 0);
}

#[test]
fn buffer_counts() {
    assert_eq!(buffer_max_count(&[1, 1, 2, 40]), 2);
    assert_eq!(buffer_max_count(&[]), 0);
}

#[test]
fn slots_scans() {
    let all = [true; 16];
    let mut idx = -1;
    assert!(slots_scan_16(&all, &mut idx));
    assert_eq!(idx, 16);
    let mut some = [true; 16];
    some[3] = false;
    assert!(!slots_scan_16(&some, &mut idx));
    assert_eq!(idx, 3);
}

#[test]
fn sample_offset_two_calls() {
    let mut vals = [10.0f32, 4.0].into_iter();
    let r = sample_offset(1.0, &mut || vals.next().unwrap());
    assert_eq!(r, 7);
}

#[test]
fn sorted_insert_middle() {
    let mut chain = vec![
        ChainNode { data: Some(5) },
        ChainNode { data: Some(9) },
    ];
    sorted_insert(
        &mut chain,
        Some(7),
        &mut |a: &i32, b: &i32| a - b,
        &mut |_, _| panic!("head seam must not be called"),
    );
    let vals: Vec<i32> = chain.iter().map(|n| n.data.unwrap()).collect();
    assert_eq!(vals, vec![5, 7, 9]);
}

#[test]
fn sorted_insert_head_seam() {
    let mut chain = vec![ChainNode { data: Some(5) }];
    let mut head_calls = 0;
    sorted_insert(
        &mut chain,
        Some(3),
        &mut |a: &i32, b: &i32| a - b,
        &mut |slot, v| {
            head_calls += 1;
            *slot = Some(v);
        },
    );
    assert_eq!(head_calls, 1);
}

#[test]
fn list26_insert_and_callback() {
    let mut l = List26::default();
    let mut invoked = Vec::new();
    list26_insert(&mut l, 1, 2, Some(77), -1, &mut |cb, f, i| invoked.push((cb, f, i)));
    assert_eq!(l.items.len(), 1);
    assert_eq!(invoked, vec![(77, 0.0, 1)]);
    list26_insert(&mut l, 3, 4, None, 0, &mut |_, _, _| {});
    assert_eq!(l.items[0].key, 3);
    assert_eq!(l.items[1].key, 1);
}

#[test]
fn dlg_pop_paths() {
    let mut s = DlgSpeaker {
        head: Some(Box::new(DlgNode {
            unk00: 55,
            unk04: None,
        })),
        unk098: 0,
        unk0a8: 0,
    };
    let mut a = 0;
    let mut b = 0;
    dlg_pop(&mut s, &mut |_| {}, &mut |_| {}, &mut || a += 1, &mut || b += 1);
    assert_eq!(s.unk098, 55);
    assert_eq!(s.unk0a8, 55);
    assert_eq!(a, 1);
    dlg_pop(&mut s, &mut |_| {}, &mut |_| {}, &mut || a += 1, &mut || b += 1);
    assert_eq!(s.unk098, 0);
    assert_eq!(b, 1);
}

#[test]
fn menu_size_globals() {
    let mut g = MenuSizeGlobals::default();
    g.alt_width = 111;
    g.alt_height = 222;
    let mut tile = RecTile::default();
    menu_set_size(&mut g, &mut tile, 800, 600, &mut || false, 1920.0, 1080.0, 42.0, 43.0);
    assert_eq!(g.width, 800);
    assert_eq!(g.height, 600);
    assert_eq!(tile.log[0], (0xfc0, 800.0));
    assert_eq!(tile.log[1], (0xfbf, 600.0));
    assert!((tile.log[2].1 - 1920.0 / 1080.0 * 960.0).abs() < 0.01);
    assert_eq!(tile.log[3], (0xfb0, 43.0));
}

#[test]
fn ctors_registry_and_fields() {
    let mut reg = Registry::default();
    let f = ctor_e200(&mut reg, 10);
    assert_eq!(f.f2c, 1);
    assert_eq!(reg.current, Some(10));
    let _ = ctor_e200(&mut reg, 20);
    assert_eq!(reg.current, Some(20));
    assert_eq!(reg.nodes, vec![10]);
    let s = ctor_5550();
    assert_eq!(s.f14, -1);
    assert_eq!(s.f18, 1);
}

#[test]
fn owner246_init_fields() {
    let o = owner246_init(&mut || 5.0, 111, 222, &mut || {});
    assert_eq!(o.f02c, 8);
    assert_eq!(o.f030, 111);
    assert_eq!(o.f034, 222);
    assert!(o.path_zeroed);
}

#[test]
fn path_segment_search() {
    // 比較はスラッシュ位置から始まるため、6 バイトの針は先頭がバックスラッシュ
    let needle = b"\\Menus";
    let mut path_of = |_: usize| b"C:\\Data\\Menus\\Main\\x.xml".to_vec();
    assert!(path_has_segment(Some(1), &mut path_of, needle));
    let mut path_of2 = |_: usize| b"C:\\Data\\Other\\x.xml".to_vec();
    assert!(!path_has_segment(Some(1), &mut path_of2, needle));
    assert!(!path_has_segment(None, &mut path_of, needle));
}
