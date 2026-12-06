//! 中核アンロック行のテスト。期待値は台帳トレース由来の独立
//! リテラルで書く。

#[cfg(test)]
mod tests {
    use crate::deldtor_unlock_cores::*;
    use crate::deldtor_unlock_shells::*;
    use std::cell::RefCell;
    use std::ptr;
    use std::sync::Mutex;

    static SERIAL: Mutex<()> = Mutex::new(());

    thread_local! {
        static EVENTS: RefCell<Vec<(&'static str, usize, u32)>> = const { RefCell::new(Vec::new()) };
    }

    fn record(name: &'static str, a: usize, b: u32) {
        EVENTS.with(|e| e.borrow_mut().push((name, a, b)));
    }
    fn events() -> Vec<(&'static str, usize, u32)> {
        EVENTS.with(|e| e.borrow().clone())
    }
    fn reset() {
        EVENTS.with(|e| e.borrow_mut().clear());
    }

    fn rec_log(_fmt: usize, p: *mut u8) { record("log", p as usize, 0); }
    fn rec_vf14(p: *mut u8) { record("vf14", p as usize, 0); }
    fn rec_mem_free(p: *mut u8) { record("mem_free", p as usize, 0); }
    fn rec_vf00(p: *mut u8, v: u32) { record("vf00", p as usize, v); }
    fn rec_counter() { record("counter", 0, 0); }
    fn rec_sized_free(p: *mut u8, size: u32) { record("sized_free", p as usize, size); }
    fn rec_target_destroy(p: *mut u8, v: u32) { record("target_destroy", p as usize, v); }
    fn rec_allocator_query() -> *mut u8 { record("alloc_query", 0, 0); 0xA110 as *mut u8 }
    fn rec_allocator_free(a: *mut u8, b: *mut u8, sc: u32, cat: u32) {
        record("alloc_free_a", a as usize, sc);
        record("alloc_free_b", b as usize, cat);
    }
    fn rec_lock() { record("lock", 0, 0); }
    fn rec_unlock() { record("unlock", 0, 0); }
    fn rec_entry(p: *mut u8) { record("entry", p as usize, 0); }
    fn rec_map_clear() { record("map_clear", 0, 0); }
    fn rec_base(p: *mut u8) { record("base", p as usize, 0); }
    fn rec_release(r: *mut u8, t: *mut u8) { record("release_tex", r as usize, t as usize as u32); }
    fn rec_array_free(h: *mut u8, b: *mut u8) { record("array_free", h as usize, b as usize as u32); }
    fn rec_core(p: *mut u8) { record("core", p as usize, 0); }

    fn loaded_hooks() -> LoadedFileTeardownHooks {
        LoadedFileTeardownHooks {
            log_message: rec_log,
            global_interface_word14: rec_vf14,
            memory_free: rec_mem_free,
            interface_word00: rec_vf00,
            counter_decrement: rec_counter,
        }
    }

    #[test]
    fn loaded_file_core_full_path_order() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut state = LoadedFileState {
            table: 0,
            word_0x04: 0,
            name_buffer: 0x1000 as *mut u8,
            held_interface: 0x2000 as *mut u8,
            flag_0x10: 1,
            flag_0x11: 0,
        };
        destroy_loaded_file(&mut state, &loaded_hooks());
        assert_eq!(
            events(),
            vec![
                ("log", 0x1000, 0),
                ("vf14", 0x1000, 0),
                ("mem_free", 0x1000, 0),
                ("vf00", 0x2000, 1),
                ("counter", 0, 0),
            ]
        );
        assert_eq!(state.table, 0xdb7764);
    }

    #[test]
    fn loaded_file_core_flag11_suppresses_only_log() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut state = LoadedFileState {
            table: 0,
            word_0x04: 0,
            name_buffer: 0x1000 as *mut u8,
            held_interface: ptr::null_mut(),
            flag_0x10: 1,
            flag_0x11: 1,
        };
        destroy_loaded_file(&mut state, &loaded_hooks());
        // ログなし、全域呼出あり、解放は無条件、インターフェース
        // が null なので vf00 なし。
        assert_eq!(
            events(),
            vec![("vf14", 0x1000, 0), ("mem_free", 0x1000, 0), ("counter", 0, 0)]
        );
        assert_eq!(state.table, 0xdb7764);
    }

    #[test]
    fn loaded_file_core_flag10_clear_skips_log_and_global() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut state = LoadedFileState {
            table: 0,
            word_0x04: 0,
            name_buffer: 0x1000 as *mut u8,
            held_interface: 0x2000 as *mut u8,
            flag_0x10: 0,
            flag_0x11: 0,
        };
        destroy_loaded_file(&mut state, &loaded_hooks());
        assert_eq!(
            events(),
            vec![("mem_free", 0x1000, 0), ("vf00", 0x2000, 1), ("counter", 0, 0)]
        );
    }

    #[test]
    fn conditional_owner_destroys_only_when_owned() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut state = ConditionalOwnerState {
            table: 0,
            word_0x04: 0,
            target: 0x3000 as *mut u8,
            owns_target: true,
        };
        destroy_conditional_owner(&mut state, rec_target_destroy);
        assert_eq!(events(), vec![("target_destroy", 0x3000, 1)]);
        assert_eq!(state.table, 0xdcc494);

        reset();
        let mut state = ConditionalOwnerState {
            table: 0,
            word_0x04: 0,
            target: 0x3000 as *mut u8,
            owns_target: false,
        };
        destroy_conditional_owner(&mut state, rec_target_destroy);
        assert!(events().is_empty());
        assert_eq!(state.table, 0xdcc494);
    }

    #[test]
    fn grid_map_core_scans_entries_in_order() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let hooks = GridMapTeardownHooks {
            lock_acquire: rec_lock,
            lock_release: rec_unlock,
            entry_teardown: rec_entry,
            memory_free: rec_mem_free,
            map_clear: rec_map_clear,
            counter_decrement: rec_counter,
        };
        let mut state = PathingLosGridMapState {
            entries_in_scan_order: vec![0x4000 as *mut u8, ptr::null_mut(), 0x5000 as *mut u8],
        };
        destroy_pathing_los_grid_map(&mut state, &hooks);
        assert_eq!(
            events(),
            vec![
                ("lock", 0, 0),
                ("entry", 0x4000, 0),
                ("mem_free", 0x4000, 0),
                ("entry", 0x5000, 0),
                ("mem_free", 0x5000, 0),
                ("map_clear", 0, 0),
                ("unlock", 0, 0),
                ("counter", 0, 0),
            ]
        );
    }

    #[test]
    fn shadow_scene_light_core_order_and_array_rules() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let hooks = ShadowSceneLightTeardownHooks {
            base_light_teardown: rec_base,
            release_rendered_texture: rec_release,
            array_buffer_free: rec_array_free,
        };
        let arr = |b: usize| ShadowArrayState { buffer: b as *mut u8, storage: 9, size: 7 };
        let mut state = ShadowSceneLightState {
            shadow_texture: 0x10 as *mut u8,
            menu_light: 0x20 as *mut u8,
            light_rendered_texture: 0x30 as *mut u8,
            enabled_state: 5,
            scene_object: 0x40 as *mut u8,
            camera: 0x50 as *mut u8,
            light_node: 0x60 as *mut u8,
            shadow_shader_accumulator: 0x70 as *mut u8,
            shadow_data: 0x80 as *mut u8,
            shadow_geometry: 0x90 as *mut u8,
            multi_bound_nodes: arr(0xA0),
            shadow_light_data_1: arr(0),
            shadow_light_data_2: arr(0xC0),
            renderer_global: 0xD0 as *mut u8,
        };
        destroy_shadow_scene_light(&mut state, 0xE0 as *mut u8, &hooks);
        assert_eq!(
            events(),
            vec![
                ("base", 0xE0, 0),
                ("release_tex", 0xD0, 0x30),
                ("array_free", 0xE0, 0xA0),
                ("array_free", 0xE0, 0xC0),
            ]
        );
        assert!(state.shadow_texture.is_null());
        assert!(state.menu_light.is_null());
        assert!(state.light_rendered_texture.is_null());
        assert_eq!(state.enabled_state, 0);
        assert!(state.scene_object.is_null());
        assert!(state.camera.is_null());
        assert!(state.light_node.is_null());
        assert!(state.shadow_shader_accumulator.is_null());
        assert!(state.shadow_data.is_null());
        assert!(state.shadow_geometry.is_null());
        assert!(state.multi_bound_nodes.buffer.is_null());
        assert_eq!(state.multi_bound_nodes.storage, 0);
        assert_eq!(state.multi_bound_nodes.size, 0);
        // バッファが null の配列は何も変わらない。
        assert_eq!(state.shadow_light_data_1.storage, 9);
        assert_eq!(state.shadow_light_data_1.size, 7);
    }

    #[test]
    fn debug_text_string_core_frees_and_zeroes() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let mut state = DebugTextStringState {
            base_words: [1, 2, 3, 4],
            data: 0x6000 as *mut u8,
            length: 11,
            capacity: 16,
        };
        destroy_debug_text_string(&mut state, rec_mem_free);
        assert_eq!(events(), vec![("mem_free", 0x6000, 0)]);
        assert!(state.data.is_null());
        assert_eq!(state.capacity, 0);
        assert_eq!(state.length, 0);

        reset();
        let mut state = DebugTextStringState {
            base_words: [0; 4],
            data: ptr::null_mut(),
            length: 3,
            capacity: 4,
        };
        destroy_debug_text_string(&mut state, rec_mem_free);
        assert!(events().is_empty());
        assert_eq!(state.length, 0);
        assert_eq!(state.capacity, 0);
    }

    #[test]
    fn full_shells_free_only_on_flag_bit0() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        // 読み込み済みファイル: サイズ 0x14。
        reset();
        let mut state = LoadedFileState {
            table: 0,
            word_0x04: 0,
            name_buffer: ptr::null_mut(),
            held_interface: ptr::null_mut(),
            flag_0x10: 0,
            flag_0x11: 0,
        };
        let object = &mut state as *mut LoadedFileState as usize;
        let returned = scalar_deleting_destroy_loaded_file(&mut state, 2, &loaded_hooks(), rec_sized_free);
        assert_eq!(returned as usize, object);
        assert!(events().iter().all(|e| e.0 != "sized_free"));
        reset();
        let mut state = LoadedFileState {
            table: 0,
            word_0x04: 0,
            name_buffer: ptr::null_mut(),
            held_interface: ptr::null_mut(),
            flag_0x10: 0,
            flag_0x11: 0,
        };
        let object2 = &mut state as *mut LoadedFileState as usize;
        scalar_deleting_destroy_loaded_file(&mut state, 1, &loaded_hooks(), rec_sized_free);
        assert!(events().contains(&("sized_free", object2, 0x14)));

        // 書き込み側ストリームバッファ: カテゴリ 0x1a、サイズ
        // クラスは引数の16ビットがそのまま渡る。
        reset();
        let mut state = ConditionalOwnerState {
            table: 0,
            word_0x04: 0,
            target: ptr::null_mut(),
            owns_target: false,
        };
        scalar_deleting_destroy_streambuf_writer(
            &mut state,
            0x123,
            1,
            rec_target_destroy,
            rec_allocator_query,
            rec_allocator_free,
        );
        assert_eq!(
            events(),
            vec![("alloc_query", 0, 0), ("alloc_free_a", 0xA110, 0x123), ("alloc_free_b", events()[2].1, 0x1a)]
        );

        // グリッドマップ: サイズ 0x54。デバッグ文字列: 0x20。
        reset();
        let hooks = GridMapTeardownHooks {
            lock_acquire: rec_lock,
            lock_release: rec_unlock,
            entry_teardown: rec_entry,
            memory_free: rec_mem_free,
            map_clear: rec_map_clear,
            counter_decrement: rec_counter,
        };
        let mut state = PathingLosGridMapState { entries_in_scan_order: vec![] };
        let object = &mut state as *mut PathingLosGridMapState as usize;
        scalar_deleting_destroy_pathing_los_grid_map(&mut state, 1, &hooks, rec_sized_free);
        assert!(events().contains(&("sized_free", object, 0x54)));

        reset();
        let mut state = DebugTextStringState {
            base_words: [0; 4],
            data: ptr::null_mut(),
            length: 0,
            capacity: 0,
        };
        let object = &mut state as *mut DebugTextStringState as usize;
        scalar_deleting_destroy_debug_text_string(&mut state, 1, rec_mem_free, rec_sized_free);
        assert_eq!(events(), vec![("sized_free", object, 0x20)]);
    }

    #[test]
    fn seam_shell_runners_match_mechanical_shape() {
        let _g = SERIAL.lock().unwrap_or_else(|p| p.into_inner());
        reset();
        let object = 0x7000 as *mut u8;
        let returned = run_seam_shell_sized_block(object, 0, rec_core, rec_sized_free, 0x114);
        assert_eq!(returned, object);
        assert_eq!(events(), vec![("core", 0x7000, 0)]);
        reset();
        run_seam_shell_sized_block(object, 1, rec_core, rec_sized_free, 0x114);
        assert_eq!(events(), vec![("core", 0x7000, 0), ("sized_free", 0x7000, 0x114)]);

        reset();
        run_seam_shell_memory_manager(object, 1, rec_core, rec_mem_free);
        assert_eq!(events(), vec![("core", 0x7000, 0), ("mem_free", 0x7000, 0)]);

        reset();
        run_seam_shell_allocator(object, 0x77, 1, rec_core, rec_allocator_query, rec_allocator_free, 0x0e);
        assert_eq!(
            events(),
            vec![
                ("core", 0x7000, 0),
                ("alloc_query", 0, 0),
                ("alloc_free_a", 0xA110, 0x77),
                ("alloc_free_b", 0x7000, 0x0e),
            ]
        );
    }

    #[test]
    fn seam_shell_registry_census() {
        assert_eq!(SEAM_SHELLS.len(), 28);
        let mut sized = 0;
        let mut mm = 0;
        let mut alloc = 0;
        for (i, row) in SEAM_SHELLS.iter().enumerate() {
            match row.free_kind {
                SeamShellFreeKind::SizedBlock(_) => sized += 1,
                SeamShellFreeKind::MemoryManager => mm += 1,
                SeamShellFreeKind::AllocatorCategory(_) => alloc += 1,
            }
            for other in &SEAM_SHELLS[..i] {
                assert_ne!(row.owner_description, other.owner_description);
            }
        }
        assert_eq!((sized, mm, alloc), (14, 10, 4));
    }
}
