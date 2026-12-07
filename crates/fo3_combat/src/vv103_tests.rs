//! VV-103 下書きの判別テスト (適用・キャッシュ・キーフレーム群)。

#[cfg(test)]
mod tests_vv103_apply {
    use crate::vv103_apply::*;

    fn empty_part() -> FacePartInput {
        FacePartInput {
            has_model_entry: true, has_texture_entry: true, node_found: true,
            has_source: true, model: Some(1), property_type: Some(7),
            texture_kind: 5, material_map_empty: true,
            item_path: Some("item.dds".into()), full_name: "full.dds".into(),
        }
    }

    #[test]
    fn apply_skips_without_data() {
        let input = FaceApplyInput {
            has_ref: true, has_data: false, percent: 0, mode: 0,
            has_base_array: false, base_enabled: false,
            parts: (0..8).map(|_| empty_part()).collect(),
            base_textures: vec![None; 8], children: vec![],
            packed_color: 0, name1: "a".into(), name2: "b".into(),
            name3: "c".into(), name4: "d".into(), texture_prefix: "tex\\".into(),
            default_texture: 99,
        };
        let mut events = Vec::new();
        let mut detail = |_: i32, _: i8, _: &str| None;
        let mut convert = |s: &str| s.to_string();
        let mut find = |_: &str| None;
        let mut load = |_: &str| Some(3u32);
        let mut alpha = |_: u32| None;
        let mut dmap = || 77u32;
        apply_facegen_textures(&input, &mut detail, &mut convert, &mut find, &mut load, &mut alpha, &mut dmap, &mut events);
        assert!(events.is_empty());
    }

    #[test]
    fn color_unpacking() {
        // 子走査の色: packed 0x00010203 → r=3/255, g=2/255, b=1/255
        let input = FaceApplyInput {
            has_ref: true, has_data: true, percent: -1, mode: 0,
            has_base_array: false, base_enabled: false,
            parts: (0..8).map(|_| empty_part()).collect(),
            base_textures: vec![None; 8],
            children: vec![Some(FaceChildInput { id: 5, name: "zz_top".into(), property_type: Some(7) })],
            packed_color: 0x00010203, name1: "a".into(), name2: "b".into(),
            name3: "c".into(), name4: "zz".into(), texture_prefix: "tex\\".into(),
            default_texture: 99,
        };
        let mut events = Vec::new();
        let mut detail = |_: i32, _: i8, _: &str| None;
        let mut convert = |s: &str| s.to_string();
        let mut find = |_: &str| None;
        let mut load = |_: &str| Some(3u32);
        let mut alpha = |_: u32| None;
        let mut dmap = || 77u32;
        apply_facegen_textures(&input, &mut detail, &mut convert, &mut find, &mut load, &mut alpha, &mut dmap, &mut events);
        let color = events.iter().find_map(|e| match e {
            ApplyEvent::SetColor(r, g, b, a) => Some((*r, *g, *b, *a)),
            _ => None,
        });
        let (r, g, b, a) = color.expect("color event");
        assert!((r - 3.0 / 255.0).abs() < 1e-6);
        assert!((g - 2.0 / 255.0).abs() < 1e-6);
        assert!((b - 1.0 / 255.0).abs() < 1e-6);
        assert_eq!(a, 1.0);
    }
}

#[cfg(test)]
mod tests_vv103_cache {
    use crate::vv103_cache::*;

    #[test]
    fn purge_only_refs1() {
        let entries = vec![("a".to_string(), 1), ("b".to_string(), 2), ("c".to_string(), 1)];
        let mut events = Vec::new();
        let removed = purge_unreferenced_models(&entries, &mut events);
        assert_eq!(removed, vec!["a", "c"]);
        assert_eq!(events.first(), Some(&CacheEvent::Lock));
        assert_eq!(events.last(), Some(&CacheEvent::Unlock));
    }

    #[test]
    fn evict_picks_oldest() {
        let entries = vec![
            CacheEntryInfo { id: 1, tick: 90, amount0: 5, amount1: 0 },
            CacheEntryInfo { id: 2, tick: 10, amount0: 5, amount1: 0 },
            CacheEntryInfo { id: 3, tick: 0, amount0: 0, amount1: 0 },
        ];
        assert_eq!(evict_oldest_entry(&entries, 0, None, 100), Some(2));
        assert_eq!(evict_oldest_entry(&entries, 0, Some(2), 100), Some(1));
        assert_eq!(evict_oldest_entry(&entries, 5, None, 100), None);
    }

    #[test]
    fn report_format() {
        let entries = vec![("face".to_string(), 3, 2048, 1024)];
        let mut seen = Vec::new();
        let mut proc = |line: &str, _: i32| seen.push(line.to_string());
        let lines = report_cache_entries(&entries, true, &mut proc);
        assert_eq!(lines, vec!["FACEGEN:\t  2\tface\t2KB\t1KB\r\n"]);
        assert_eq!(seen, lines);
    }

    #[test]
    fn service_alt_lookup() {
        let req = ServiceRequest { name: Some("main".into()), alt: Some("alt".into()) };
        let mut lookup = |name: &str| if name == "alt" { Some(9) } else { None };
        let mut events = Vec::new();
        let mut post = |_| {};
        let mut prep = |_| {};
        assert!(service_touch_model(Some(&req), &mut lookup, 5, &mut events, &mut post, &mut prep));
        assert!(events.contains(&CacheEvent::MarkDirty));
        let empty = ServiceRequest { name: Some(String::new()), alt: None };
        let mut events2 = Vec::new();
        assert!(!service_touch_model(Some(&empty), &mut lookup, 5, &mut events2, &mut post, &mut prep));
        assert!(events2.is_empty());
    }

    #[test]
    fn extract_calls_slot37_twice() {
        // 正典: スロット 37 は 2 回呼び、1 回目はチェックのみ、
        // 2 回目の戻りが次段へ渡る (旧形の 1 回再利用では落ちる)
        use std::cell::Cell;
        let calls = Cell::new(0u32);
        let mut slot37 = |_: u32| {
            calls.set(calls.get() + 1);
            Some(100 + calls.get())
        };
        let mut fetch = || Some(7u32);
        let refined_arg = Cell::new(0u32);
        let mut refine = |v: u32| {
            refined_arg.set(v);
            Some(v)
        };
        let mut check = |v: u32| Some(v);
        let got = extract_actor_model(true, &mut fetch, &mut slot37, &mut refine, &mut check);
        assert_eq!(calls.get(), 2);
        assert_eq!(refined_arg.get(), 102);
        assert_eq!(got, Some(102));
        // 1 回目が無しなら 2 回目は呼ばれず失敗
        let calls2 = Cell::new(0u32);
        let mut slot37_none = |_: u32| {
            calls2.set(calls2.get() + 1);
            None
        };
        let got2 = extract_actor_model(true, &mut fetch, &mut slot37_none, &mut refine, &mut check);
        assert_eq!(got2, None);
        assert_eq!(calls2.get(), 1);
    }

    #[test]
    fn dispose_selective_keeps_map_with_valueless_entries() {
        // 正典: 破棄条件は全エントリ数 == 0。値が無いエントリだけが
        // 残る場合はマップを破棄しない (旧形では誤って破棄する)
        let entries = vec![(1u32, false, None), (2u32, true, Some(1i64))];
        let mut events = Vec::new();
        dispose_map(true, true, &entries, &mut events);
        assert!(events.contains(&CacheEvent::Remove("2".to_string())));
        assert!(!events.contains(&CacheEvent::Remove("<map>".to_string())));
        // 全エントリが削除できれば破棄する
        let entries2 = vec![(2u32, true, Some(1i64))];
        let mut events2 = Vec::new();
        dispose_map(true, true, &entries2, &mut events2);
        assert!(events2.contains(&CacheEvent::Remove("<map>".to_string())));
    }

    #[test]
    fn slot_creation() {
        let mut slots: [Option<(u32, i32)>; 1] = [None];
        let mut create = || 42u32;
        let mut events = Vec::new();
        let got = get_or_create_slot(Some(&mut slots), 1, 7, &mut create, &mut events);
        assert_eq!(got, Some(42));
        assert_eq!(slots[0], Some((42, 7)));
        let mut events2 = Vec::new();
        let got2 = get_or_create_slot(Some(&mut slots), 1, 7, &mut create, &mut events2);
        assert_eq!(got2, Some(42));
    }
}

#[cfg(test)]
mod tests_vv103_facegen {
    use crate::vv103_facegen::*;
    use std::cell::RefCell;

    struct Frame {
        log: Rc<VecLog>,
    }
    type VecLog = RefCell<Vec<String>>;
    use std::rc::Rc;
    impl KeyframeSeam for Frame {
        fn set_time(&mut self, t: f32) {
            self.log.borrow_mut().push(format!("time:{t}"));
        }
        fn set_value(&mut self, i: u32, v: f32) {
            self.log.borrow_mut().push(format!("set:{i}:{v}"));
        }
        fn apply_to(&mut self, l: u32) {
            self.log.borrow_mut().push(format!("apply:{l:x}"));
        }
    }

    #[test]
    fn phoneme_range_gate() {
        let log: VecLog = RefCell::new(Vec::new());
        let mut frame = Frame { log: Rc::new(RefCell::new(Vec::new())) };
        let _ = &log;
        let mut bad = [0.5f32; 16];
        bad[3] = 1.5;
        apply_phoneme_frame(&mut frame, false, Some(&bad), 0.25);
        assert!(frame.log.borrow().is_empty());
        let good = [0.5f32; 16];
        apply_phoneme_frame(&mut frame, false, Some(&good), 0.25);
        let entries = frame.log.borrow();
        assert_eq!(entries.len(), 18);
        assert_eq!(entries[0], "time:0.25");
        assert_eq!(entries[17], "apply:bc");
    }

    #[test]
    fn modifier_nan_weight_passes() {
        let mut frame = Frame { log: Rc::new(RefCell::new(Vec::new())) };
        apply_modifier_frame(&mut frame, false, Some(&[1.0f32; 17]), f32::NAN);
        assert_eq!(frame.log.borrow().len(), 19);
        let mut frame2 = Frame { log: Rc::new(RefCell::new(Vec::new())) };
        apply_modifier_frame(&mut frame2, false, Some(&[1.0f32; 17]), -0.5);
        assert!(frame2.log.borrow().is_empty());
    }

    #[test]
    fn typed_frame_branches() {
        let log: Rc<VecLog> = Rc::new(RefCell::new(Vec::new()));
        let log2 = log.clone();
        let mut make = move |t: u32, n: u32| -> Box<dyn KeyframeSeam> {
            log2.borrow_mut().push(format!("make:{t}:{n}"));
            Box::new(Frame { log: log2.clone() })
        };
        apply_typed_frame(&mut make, false, 1, 0.0);
        assert!(log.borrow().is_empty());
        apply_typed_frame(&mut make, false, 3, 2.0);
        let entries = log.borrow();
        assert_eq!(entries[0], "make:3:1");
        assert_eq!(entries[2], "apply:f0");
    }

    struct Target {
        value: f32,
        resets: Vec<bool>,
        log: Vec<String>,
    }
    impl ValueResetTarget for Target {
        fn get_value(&mut self) -> f32 { self.value }
        fn set_value(&mut self, v: f32) { self.value = v; self.log.push("set".into()); }
        fn reset_at(&mut self, i: u32) -> bool { self.log.push(format!("reset:{i}")); self.resets[i as usize] }
        fn resize_keep(&mut self, c: u32, a: i32) { self.log.push(format!("resize:{c}:{a}")); }
        fn count(&self) -> u32 { self.resets.len() as u32 }
    }

    #[test]
    fn reset_breaks_on_first_change() {
        let mut t = Target { value: 0.0, resets: vec![false, true, true], log: Vec::new() };
        assert!(reset_all_values(&mut t, 7));
        assert_eq!(t.log, vec!["set", "reset:0", "reset:1", "resize:3:7"]);
    }

    #[test]
    fn stick_clamps() {
        let mut m = StickMover { x: 0.0, y: 0.0, goal_x: 10.0, goal_y: -10.0, disabled: false, speed: 2.0 };
        let mut idx = || 99i32;
        let mut adj = |_: i32, _: &mut f32, _: &mut f32, _: f32| {};
        let applied: Rc<RefCell<Vec<(f32, f32)>>> = Rc::new(RefCell::new(Vec::new()));
        let applied2 = applied.clone();
        let mut app = move |x: f32, y: f32| applied2.borrow_mut().push((x, y));
        assert!(step_stick_movement(&mut m, 0.5, &mut idx, &mut adj, &mut app));
        assert_eq!(*applied.borrow(), vec![(1.0, -1.0)]);
        let mut m2 = StickMover { disabled: true, ..StickMover { x: 0.0, y: 0.0, goal_x: 0.0, goal_y: 0.0, disabled: true, speed: 1.0 } };
        assert!(!step_stick_movement(&mut m2, 0.5, &mut idx, &mut adj, &mut app));
    }

    #[test]
    fn append_frame_gates() {
        let mut called = 0;
        let mut append = || called += 1;
        let st = FrameAppendState { own_time: -1.0, own_type: 1, list_count: 0, has_tail: false, tail_valid: false, tail_type: 0 };
        assert!(!append_frame_if_valid(&st, true, &mut append));
        let st2 = FrameAppendState { own_time: 0.0, ..FrameAppendState { own_time: 0.0, own_type: 1, list_count: 0, has_tail: false, tail_valid: false, tail_type: 0 } };
        assert!(append_frame_if_valid(&st2, true, &mut append));
        assert_eq!(called, 1);
    }
}
