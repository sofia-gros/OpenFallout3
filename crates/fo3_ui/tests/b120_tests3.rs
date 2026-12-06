use fo3_ui::small3::*;
use std::collections::HashMap;

#[derive(Default)]
struct RecHighlight {
    pairs: Vec<(u32, usize, u32)>,
    refreshes: Vec<i32>,
    sets: Vec<(u32, f32)>,
    children: HashMap<u32, Box<RecHighlight>>,
}
impl RecHighlight {
    fn new() -> Self {
        Self::default()
    }
}
impl fo3_ui::seam::HighlightTile for RecHighlight {
    fn child(&mut self, trait_id: u32) -> &mut dyn fo3_ui::seam::HighlightTile {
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
fn pair_refresh_b_type() {
    let mut h = RecHighlight::new();
    pair_refresh_290(Some(&mut h), Some(9), 100, 200, -1.0);
    assert_eq!(
        h.children.get(&100).unwrap().pairs,
        vec![(2000, 9, 4002)]
    );
    assert_eq!(
        h.children.get(&200).unwrap().pairs,
        vec![(2000, 9, 4016)]
    );
}

#[test]
fn pair_refresh_fallback() {
    let mut h = RecHighlight::new();
    pair_refresh_ff0(Some(&mut h), None, 100, 200, -1.0);
    assert_eq!(h.sets, vec![(100, -1.0), (200, 0.0)]);
}

#[test]
fn stage_dispatch_creates_and_clears_flags() {
    let mut pad = false;
    let mut mgr: Option<ManagerStub> = None;
    let mut s1 = 0;
    ui_stage_dispatch(
        1,
        true,
        &mut pad,
        &mut mgr,
        &mut || true,
        &mut || ManagerStub {
            flag_a: true,
            flag_b: true,
        },
        &mut |_, initial| {
            assert!(initial);
            s1 += 1;
        },
        &mut |_| {},
    );
    assert!(pad);
    assert_eq!(s1, 1);
    let m = mgr.unwrap();
    assert!(!m.flag_a && !m.flag_b);
}

#[test]
fn panel_machine_paths() {
    let mut seams = PanelSeams {
        poll: &mut || {},
        panel: &mut |_| {},
        manager_enabled: &mut || true,
        manager_mode: &mut |i| if i == 0 { 3 } else { 0 },
        clear: &mut || {},
    };
    assert!(panel_state_machine(0, &mut seams));
    assert!(!panel_state_machine(1, &mut seams));
    assert!(!panel_state_machine(2, &mut seams));
}

#[test]
fn tile_compare_orders() {
    assert_eq!(tile_compare(true, false, "a", "b", &mut |_, _| 0), -1);
    assert_eq!(tile_compare(false, true, "a", "b", &mut |_, _| 0), 1);
    assert_eq!(
        tile_compare(true, true, "abc", "abd", &mut |l, r| l.cmp(r) as i32),
        -1
    );
}

#[test]
fn menu_reset_current_clears() {
    let mut s = MenuCurrent { tile: 5, item: 7 };
    let mut calls = Vec::new();
    menu_reset_current(&mut s, true, &mut |t, i| calls.push((t, i)));
    assert_eq!(calls, vec![(5, 7)]);
    assert_eq!(s, MenuCurrent { tile: 0, item: 0 });
    let mut s2 = MenuCurrent { tile: 5, item: 7 };
    menu_reset_current(&mut s2, false, &mut |_, _| panic!("must not call"));
    assert_eq!(s2.tile, 0);
}

#[test]
fn alloc_buffers_sizes() {
    let s = alloc_buffers(3);
    assert_eq!(s.count, 3);
    assert_eq!(s.sizes, vec![3, 3, 3]);
}
