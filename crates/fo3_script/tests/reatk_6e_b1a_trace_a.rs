use fo3_script::reatk_6e_b1a::m01::*;
use fo3_script::reatk_6e_b1a::m02::*;
use fo3_script::reatk_6e_b1a::m03::*;
use fo3_script::reatk_6e_b1a::m04::*;
use fo3_script::reatk_6e_b1a::m09::*;
use fo3_script::reatk_6e_b1a::Log;

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

// ---------- m01 ----------

#[test]
fn test_cells_mode5_runs_cells_and_counter() {
    let mut st = TestCells { counter: 50, grid_interior: false, interior_present: false, cells: vec![true, false, true] };
    let mut log: Log = vec![];
    test_cells(5, &mut st, &mut log, &mut || 3, &mut || 7, &mut |_| {}, &mut |_, _, _| 9, &mut |_, _| 11, &mut |_| [1.0, 2.0, 3.0], &mut |_, _| {}, 4, 5, 6);
    assert_eq!(log, strings(&[
        "grid_count()", "cell_update(0)", "cell_update(2)",
        "find_ref(0,0,0)", "lookup(data,index,7)->9", "create_ref(base,9)->11", "get_pos(11)", "set_pos(11,[1.0, 2.0, 1003.0])",
        "find_ref(0,0,0)", "lookup(data,index,7)->9", "create_ref(base,9)->11", "get_pos(11)", "set_pos(11,[1.0, 2.0, 1003.0])",
        "find_ref(0,0,0)", "lookup(data,index,7)->9", "create_ref(base,9)->11", "get_pos(11)", "set_pos(11,[1.0, 2.0, 1003.0])",
        "find_ref(0,0,0)", "lookup(data,index,7)->9", "create_ref(base,9)->11", "get_pos(11)", "set_pos(11,[1.0, 2.0, 1003.0])",
        "find_ref(0,0,0)", "lookup(data,index,7)->9", "create_ref(base,9)->11", "get_pos(11)", "set_pos(11,[1.0, 2.0, 1003.0])",
        "format_name(Test All Cells 50.ess)", "save_test(0,name,1)",
    ]));
    assert_eq!(st.counter, 51);
}

#[test]
fn test_cells_other_mode_returns_early() {
    let mut st = TestCells { counter: 0, grid_interior: false, interior_present: false, cells: vec![] };
    let mut log: Log = vec![];
    test_cells(3, &mut st, &mut log, &mut || 0, &mut || 0, &mut |_| {}, &mut |_, _, _| 0, &mut |_, _| 0, &mut |_| [0.0; 3], &mut |_, _| {}, 0, 0, 0);
    assert!(log.is_empty());
    assert_eq!(st.counter, 0);
}

#[test]
fn test_cells_mode4_skips_cells_but_counts() {
    let mut st = TestCells { counter: 49, grid_interior: false, interior_present: false, cells: vec![] };
    let mut log: Log = vec![];
    test_cells(4, &mut st, &mut log, &mut || 0, &mut || 0, &mut |_| {}, &mut |_, _, _| 0, &mut |_, _| 0, &mut |_| [0.0; 3], &mut |_, _| {}, 0, 0, 0);
    assert!(log.is_empty());
    assert_eq!(st.counter, 50);
}

#[test]
fn validated_item_paths() {
    let mut log: Log = vec![];
    assert_eq!(validated_item(&mut log, &mut || 42, &mut |_| true), 42);
    assert_eq!(log, strings(&["item_get()", "item_valid(42)->true"]));
    let mut log: Log = vec![];
    assert_eq!(validated_item(&mut log, &mut || 42, &mut |_| false), 0);
    let mut log: Log = vec![];
    assert_eq!(validated_item(&mut log, &mut || 0, &mut |_| true), 0);
    assert_eq!(log, strings(&["item_get()"]));
}

#[test]
fn queue_form_paths() {
    let form = FormInfo { is_actor_form: false, form_id: 77, name: "F".into() };
    let mut log: Log = vec![];
    queue_form(&form, &mut log, &mut || 5);
    assert_eq!(log, strings(&["queued_data()", "log_missing(name=F,id=77)", "data_release(5)", "heap_free(5)"]));
    let form2 = FormInfo { is_actor_form: true, form_id: 1, name: "G".into() };
    let mut log: Log = vec![];
    queue_form(&form2, &mut log, &mut || 0);
    assert_eq!(log, strings(&["queued_data()", "form_attach(0)"]));
}

#[test]
fn drain_map_attached_and_detached() {
    let objs = vec![
        (MapObj { id: 1, tls_owner: false, tls_node: 0, holder_node: 3, ..Default::default() }, 10),
        (MapObj { id: 2, tls_owner: false, tls_node: 0, holder_node: 0, ..Default::default() }, 20),
    ];
    let mut log: Log = vec![];
    drain_map(0, &objs, &mut log, &mut |_| true, &mut |id| id == 2);
    assert_eq!(log, strings(&[
        "obj_is_actor_form(1)", "entry_f50(1)",
        "obj_is_actor_form(2)", "obj_is_actor(2)", "heap_free(20)",
        "map_clear(0)",
    ]));
    // kind 1 detached without actor check passing: not actor-form -> attached
    let objs2 = vec![(MapObj { id: 9, ..Default::default() }, 30)];
    let mut log: Log = vec![];
    drain_map(2, &objs2, &mut log, &mut |_| false, &mut |_| false);
    assert_eq!(log, strings(&["entry_bf0(9)", "map_clear(2)"]));
}

#[test]
fn validated_form_and_target() {
    let mut log: Log = vec![];
    assert_eq!(validated_form(&mut log, &mut || 3, &mut |_| true), 3);
    let mut log: Log = vec![];
    assert_eq!(validated_form(&mut log, &mut || 3, &mut |_| false), 0);
    let mut log: Log = vec![];
    assert_eq!(validated_target(&mut log, &mut || 0, &mut |_| true), 0);
    assert_eq!(log, strings(&["get_target()"]));
    let mut log: Log = vec![];
    assert_eq!(validated_target(&mut log, &mut || 8, &mut |_| true), 8);
}

#[test]
fn load_buffer_fields() {
    let mut log: Log = vec![];
    let b = load_buffer(&[0b1100_0000, 0xAB], &mut log, &mut |ty, size| {
        assert_eq!(ty, 3);
        *size = 100;
        10
    });
    assert_eq!(b, LoadBuffer { byte1c: 0xAB, decoded_size: 100, read: 10, total: 12, buffer_len: 112 });
    assert_eq!(log, strings(&["buffer_alloc()", "decode(type=3)->read=10,size=100", "buffer_init(len=112,start=12)"]));
}

#[test]
fn step_machine_cases() {
    let mut st = StepState { wait_counter: 4999 };
    let mut done = false;
    let mut log: Log = vec![];
    let r = step_machine(7, &mut done, false, &mut st, &mut log, &mut || None, &mut || false, &mut || 0, &mut || false, &mut |_| {});
    assert_eq!(r, 7);
    assert_eq!(st.wait_counter, 5000);
    assert_eq!(log, strings(&["sleep(1)"]));
    // step 5 main + pred true -> step becomes 4, returns 5
    let mut st = StepState { wait_counter: 0 };
    let mut log: Log = vec![];
    let r = step_machine(5, &mut done, true, &mut st, &mut log, &mut || None, &mut || false, &mut || 0, &mut || true, &mut |_| {});
    assert_eq!(r, 5);
    assert_eq!(log, strings(&["step_2d90(0)", "game_pred()->true", "game_3420(0)", "step_2d90(1)", "step_39c0()", "aaaa80()"]));
    // step 2 menu chain
    let mut st = StepState { wait_counter: 0 };
    let mut log: Log = vec![];
    let mut calls = 0;
    let r = step_machine(2, &mut done, true, &mut st, &mut log, &mut || { calls += 1; Some(true) }, &mut || true, &mut || 1, &mut || false, &mut |_| {});
    assert_eq!(r, 3);
    assert_eq!(calls, 3);
    assert_eq!(log, strings(&["menu_get()", "menu_get()", "menu_ready()", "menu_get()->refresh()", "menu_close()"]));
}

// ---------- m02 ----------

#[test]
fn movie_tick_skip() {
    let mut log: Log = vec![];
    let r = movie_tick(true, false, &mut log, &mut |_| true, &mut || 0, &mut |k, _| k == 5, &mut || true);
    assert!(!r);
    assert_eq!(log, strings(&["coop_level()->0", "input_poll()", "key(5,1)->true", "can_stop()->true", "stop_movie()", "input_poll()"]));
    let mut log: Log = vec![];
    assert!(!movie_tick(false, false, &mut log, &mut |_| false, &mut || 0, &mut |_, _| false, &mut || false));
    let mut log: Log = vec![];
    assert!(movie_tick(false, false, &mut log, &mut |_| true, &mut || 0, &mut |_, _| false, &mut || false));
}

#[test]
fn package_register_grows_and_sets() {
    let mut arr = PtrArray { capacity: 2, size: 2, used: 1, grow_by: 3, items: vec![5, 6] };
    let mut log: Log = vec![];
    package_register(9, true, &mut arr, &mut log, &mut |want| want as u16);
    assert_eq!(arr.size, 3);
    assert_eq!(arr.used, 2);
    assert_eq!(arr.items, vec![5, 6, 9]);
    assert_eq!(log, strings(&["cleanup_lock()", "incref(9)", "array_grow(5)", "incref(9)", "decref(9)", "cleanup_unlock()"]));
    let mut log: Log = vec![];
    package_register(9, false, &mut arr, &mut log, &mut |w| w as u16);
    assert_eq!(log, strings(&["cleanup_lock()", "cleanup_unlock()"]));
}

#[test]
fn scale_watch_cases() {
    let mut st = ScaleWatch { prev_translate: [100.0, 100.0, 100.0], prev_column: [50.0, 50.0, 50.0], flag: 9 };
    scale_watch(None, &mut st, [1.0, 2.0, 3.0]);
    assert_eq!(st.prev_column, [1.0, 2.0, 3.0]);
    assert_eq!(st.flag, 0);
    let mut st = ScaleWatch { prev_translate: [100.0, 100.0, 100.0], prev_column: [50.0, 50.0, 50.0], flag: 0 };
    scale_watch(Some(([102.0, 100.0, 100.0], [50.0, 50.0, 50.0])), &mut st, [0.0; 3]);
    assert_eq!(st.flag, 1);
    assert_eq!(st.prev_translate, [102.0, 100.0, 100.0]);
    scale_watch(Some(([102.5, 100.0, 100.0], [50.0, 50.0, 50.0])), &mut st, [0.0; 3]);
    assert_eq!(st.flag, 0);
}

#[test]
fn user_paths_full_branch() {
    let mut log: Log = vec![];
    let mut n = 0;
    user_paths(&mut log, &mut || { n += 1; true }, &mut |csidl| format!("F{csidl}"), &mut || -1);
    assert_eq!(n, 2);
    assert_eq!(log, strings(&[
        "format_path(fmt_a,str1)", "format_path(fmt_a,str2)", "reg_check()->true",
        "shell_folder(28)->F28", "append(folder,suffix1)", "create_dir(folder,0)", "store_global1(folder)",
        "shell_folder(5)->F5", "append(folder,suffix2)", "create_dir(folder,0)", "append(folder,suffix3)", "create_dir(folder,0)", "store_global2(folder)",
        "copy_path(global2)", "append(path,str2)", "ensure_path(path_a)", "ensure_path(path_b)", "ensure_path(path_c)",
        "file_check()->-1", "copy_file(default_ini,path,1)",
    ]));
}

#[test]
fn error_box_suppressed_and_silent() {
    let mut st = ErrorBox { suppressed: 1, custom_enabled: true, os_present: true, svc_present: true, svc_flags: 0, is_owner_thread: false, silent_flag: false, silent_value: 0, val_e0: 0, val_ec: 0, val_f8: 0, os_field: 0 };
    let mut log: Log = vec![];
    assert_eq!(error_box("body","title",0x12, &mut st, &mut log, &mut |_, _, _, _, _, _| false, &mut |_, _, _| 99), 5);
    assert!(log.is_empty());
    // silent path: custom enabled, dialog declined, silent set, t=2 -> 5
    let mut st = ErrorBox { suppressed: 0, custom_enabled: true, os_present: true, svc_present: true, svc_flags: 0, is_owner_thread: false, silent_flag: true, silent_value: 1, val_e0: 1, val_ec: 2, val_f8: 3, os_field: 4 };
    let mut log: Log = vec![];
    assert_eq!(error_box("body","title",2, &mut st, &mut log, &mut |_, _, _, _, _, _| false, &mut |_, _, _| 99), 5);
    assert_eq!(log, strings(&["guard_acquire()", "custom_enabled=false", "custom_enabled=true", "guard_release()"]));
    // message box path via else-branch
    let mut st = ErrorBox { suppressed: 0, custom_enabled: false, os_present: true, svc_present: true, svc_flags: 0, is_owner_thread: false, silent_flag: false, silent_value: 0, val_e0: 0, val_ec: 0, val_f8: 0, os_field: 0 };
    let mut log: Log = vec![];
    assert_eq!(error_box("body","title",0, &mut st, &mut log, &mut |_, _, _, _, _, _| false, &mut |_, _, _| 7), 7);
    assert_eq!(log, strings(&["guard_acquire()", "svc_release_focus(1)", "message_box(0)->7", "guard_release()"]));
}

#[test]
fn overlay_draw_show_and_hide() {
    let mut st = Overlay { holder_node: 0, menu_node_id: 0, menu_node_hidden: false };
    let mut log: Log = vec![];
    overlay_draw(&mut st, true, false, &mut log, &mut || true, &mut || true, &mut || true, &mut || true, &mut |_| false, &mut |_, _| true, &mut || 55);
    assert_eq!(log, strings(&[
        "tls_set(13)", "was_active=true", "overlay_reset()", "create_node(44)->55",
        "menu_node_hide(prev=false)", "draw(55,true,0)", "menu_node_restore(false)", "tls_restore()",
    ]));
    assert!(!st.menu_node_hidden);
}

#[test]
fn startup_finish_sequence() {
    let mut st = StartupFinish { has_part4: true, result: 3, owner_field: 4, self_a: 10, self_b: 20, flag_f230: false, has_reset_obj: true, has_parent: true, parent_refs: 1 };
    let mut log: Log = vec![];
    startup_finish(&mut st, &mut log);
    assert_eq!(log, strings(&[
        "part4_update()", "scene_touch(4)", "loader_load(3)", "sub_a8890()", "sub_a68e0()",
        "global_ada4c0()", "global_ad59e0()", "manager_node_update()",
        "device_set_indices(0)", "device_set_stream(0,0,0,0)", "sem_increment()", "sem_release(1)",
        "create_notice(first=20,second=10,parent,800,600)", "parent_delete()", "parent_clear()", "global_b0e510()",
    ]));
}

#[test]
fn global_shutdown_sequence() {
    let mut st = Shutdown {
        manager_present: true,
        ptrs: vec![("p1".into(), true, 1)],
        special_present: true, special_flag: false,
        arrays: vec![("arr".into(), vec![true, false, true])],
        thread_count: 2,
        refs: vec![("r1".into(), true, 2)],
    };
    let mut log: Log = vec![];
    global_shutdown(&mut st, &mut log);
    assert_eq!(log, strings(&[
        "global_bca4b0()", "manager_8d40()", "globals_zero(3)", "manager_bea260()", "heap_free(manager)", "manager_clear()",
        "delete_this(p1)", "clear(p1)", "delete_this(special,1)",
        "delete_this(arr[0],1)", "delete_this(arr[2],1)",
        "queue1_wait()", "queue2_wait()", "global_f0da0()", "clear(r1)",
    ]));
}

// ---------- m03 ----------

#[test]
fn startup_run_sequence() {
    let st = StartupRun { thread_count: 2, has_reset_obj: true, reset_flag: true, flag_ef94: false, manager: 0, context: 0 };
    let mut log: Log = vec![];
    startup_run(9, &st, &mut log, &mut |_, _, _, _| 31, &mut |id, _| id == 0x41e);
    assert_eq!(log, strings(&[
        "reset_4c170()", "stage_dd50(3)", "stage_5e90(ctx,9,false,true)->31", "stage_6580(mgr,ctx,true,9)",
        "menu_aa50()", "global_aeeb20()", "stage_7be0(31,mgr,ctx,false)",
    ]));
}

#[test]
fn render_target_build_sequence() {
    let st = TargetBuild { mode: 1, fov_a: 2.5, fov_b: 3.5, pair_a: 0, pair_b: 8 };
    let mut log: Log = vec![];
    render_target_build(77, 5, &st, &mut log, &mut || 12);
    assert_eq!(log, strings(&[
        "renderer_eaf0(2.5,0,0,0)", "global_da410(2.5)", "pair_create(0x101)", "factory_make()->12",
        "renderer_eaf0(3.5,0,12,0)", "tls_set(0x27)", "target_8fb0(factory,12,5)->on 77", "delete(12)",
        "tls_restore()", "delete(pair_b=8)",
    ]));
}

#[test]
fn frame_present_ok_path() {
    let mut st = FramePresent { thread_count: 1, has_reset_obj: false, reset_flag: false, helper_value: 0, quiet_flag: false, context_field: 0, flag_ef94: false, counter: 3, manager: 0, context: 0 };
    let mut log: Log = vec![];
    frame_present(4, false, &mut st, &mut log, &mut || 0, &mut || 21, &mut || true, &mut |_, _, _| 22, &mut |_| 23);
    assert_eq!(log, strings(&[
        "pair_b0e0d0(1,1)", "stage_5bd0()->21", "stage_5ae0()", "stage_6460()->true", "stage_8da0()",
        "stage_5e90(ctx,4,false,false)->22", "stage_b5e0(21,true,1,true)", "stage_65f0()", "surface_ec60(false,23)",
        "stage_6a40(ctx,0,21,22)", "global_aeeb20()", "pair_b0e0d0(0,0)", "global_aeeb20()", "stage_7be0(22,mgr,ctx,false)",
    ]));
    assert_eq!(st.counter, 2);
}

#[test]
fn frame_dispatch_paths() {
    let mut log: Log = vec![];
    frame_dispatch(1, true, false, true, [7, 8, 9], &mut log, &mut |_, _| false);
    assert_eq!(log, strings(&["set_origin([7, 8, 9])", "path_ab10(1,true)"]));
    let mut log: Log = vec![];
    frame_dispatch(1, false, true, false, [0; 3], &mut log, &mut |_, _| panic!("must not be called"));
    assert_eq!(log, strings(&["set_origin([0, 0, 0])", "path_ec680(1,true)"]));
}

#[test]
fn setting_ctor_registers() {
    let mut st = SettingCtor { registry_present: false, registered: vec![] };
    let mut log: Log = vec![];
    setting_ctor("MySetting", 42, &mut st, &mut log);
    assert_eq!(log, strings(&["base_init(MySetting,42)", "registry_alloc()", "registry_list_init()", "registry_register(MySetting)"]));
    let mut log: Log = vec![];
    setting_ctor("Other", 1, &mut st, &mut log);
    assert_eq!(log, strings(&["base_init(Other,1)", "registry_register(Other)"]));
}

#[test]
fn state_lock_saves() {
    let mut state = LockState::default();
    let mut g = 123;
    let mut log: Log = vec![];
    state_lock(&mut state, true, false, &mut g, &mut log);
    assert_eq!(state.saved, 123);
    assert_eq!(g, 0x7fff_ffff);
    assert_eq!(log, strings(&["manager_2820()", "menu_58a850()", "enter_critical()", "global_6195b0()"]));
}

#[test]
fn view_distance_cases() {
    let s = ViewSettings { near_value: 100.0, mid_value: 500.0, mid_ptr_value: 600.0, blend: 0.5 };
    let mut log: Log = vec![];
    assert_eq!(view_distance(true, None, &s, &mut log, &mut || None, &mut || 0.0), 20480.0);
    assert_eq!(view_distance(false, None, &s, &mut log, &mut || None, &mut || 0.0), 353840.0);
    let tes = TesView { obj_handler_m4: None, camera: None, state_mode: 0 };
    let mut calls = 0;
    let mut log: Log = vec![];
    let r = view_distance(false, Some(&tes), &s, &mut log, &mut || { calls += 1; Some(0) }, &mut || 0.0);
    assert_eq!(calls, 2);
    // no camera -> t = mid_value 500; interp: 100 + (500-100)*0.5 = 300
    assert_eq!(r, 300.0);
    let tes2 = TesView { obj_handler_m4: None, camera: Some(1.0), state_mode: 1 };
    let mut log: Log = vec![];
    let r = view_distance(false, Some(&tes2), &s, &mut log, &mut || None, &mut || 99999.0);
    assert_eq!(r, 99999.0);
    let mut log: Log = vec![];
    let r = view_distance(false, Some(&tes2), &s, &mut log, &mut || None, &mut || 400000.0);
    assert_eq!(r, 353840.0);
}

#[test]
fn ref_ctor_registers() {
    let mut st = RefCtor { manager_present: false, registry: vec![] };
    let mut log: Log = vec![];
    ref_ctor(10, 2, 99, &mut st, &mut log);
    assert_eq!(log, strings(&["owner_init(10,2)", "manager_alloc()", "manager_add(99)"]));
    assert_eq!(st.registry, vec![99]);
}

// ---------- m04 ----------

#[test]
fn grid_fill_bits() {
    let bits = vec![0b101u32];
    let mut log: Log = vec![];
    let mut next = 100;
    grid_fill(true, [10.0, 20.0, 30.0], 3, &bits, 2.0, 9.0, &mut log, &mut |_| { next += 1; next });
    assert_eq!(log, strings(&[
        "create_obj(2)->101", "attach_child(101,true)", "set_translate(101,[11.0, 21.0, 30.0])",
        "create_obj(2)->102", "attach_child(102,true)", "set_translate(102,[15.0, 21.0, 30.0])",
    ]));
    let mut log: Log = vec![];
    grid_fill(false, [0.0; 3], 3, &bits, 2.0, 9.0, &mut log, &mut |_| 0);
    assert!(log.is_empty());
}

#[test]
fn grid_point_fallback() {
    assert_eq!(grid_point(5, 3, 2.0, 9.0), [9.0, 9.0, 9.0]);
    assert_eq!(grid_point(0x21, 100, 2.0, 9.0), [2.0, 4.0, 0.0]);
}

#[test]
fn update_node_at_cases() {
    let mut log: Log = vec![];
    update_node_at(&[0, 7], 1, &mut log);
    assert_eq!(log, strings(&["update_node(7,time=0,flags=00000)"]));
    let mut log: Log = vec![];
    update_node_at(&[0, 7], 0, &mut log);
    assert!(log.is_empty());
}

#[test]
fn flatten_nodes_mixed() {
    let mut src = SrcArray { nodes: vec![
        SrcNode { id: 1, count: 2, children: vec![] },
        SrcNode { id: 2, count: 12, children: (0..12).map(|i| if i == 3 { 0 } else { 100 + i }).collect() },
    ], has_buffer: true };
    let mut out = OutArray::default();
    let mut log: Log = vec![];
    let mut idx = 0;
    flatten_nodes(&mut src, &mut out, &mut log, &mut || { let v = idx; idx += 1; v });
    assert_eq!(log[0], "out_append(1)");
    assert_eq!(log[1], "out_alloc(4)");
    assert_eq!(out.size, 11);
    assert_eq!(log.last().unwrap(), "src_clear_buffer(2)");
    assert!(src.nodes.is_empty());
}

#[test]
fn device_ctor_success_and_failure() {
    let mut log: Log = vec![];
    let obj = device_ctor(&mut log, 8, &mut || 3, &mut || 0x411, &mut || 0, &mut || false, &mut |_, _| 44);
    assert!(obj.flag_a820);
    assert_eq!(obj.handle, 44);
    assert_eq!(obj.f0c, -1);
    assert_eq!(log, strings(&["renderer_get_dc(0)", "desc(size=0x1c,kind=4,field=8,dc=3,lang=1041)", "device_init(1)", "create_handle(0x2f,0)->44"]));
    let mut log: Log = vec![];
    let obj = device_ctor(&mut log, 8, &mut || 3, &mut || 0x411, &mut || -1, &mut || false, &mut |_, _| 44);
    assert!(!obj.flag_a820);
    assert_eq!(obj.handle, 0);
}

#[test]
fn set_float_indirect_cases() {
    let mut targets = vec![FloatTarget::default(), FloatTarget::default()];
    set_float_indirect(true, Some(1), None, &mut targets, 2.5);
    assert_eq!(targets[1].value, 2.5);
    set_float_indirect(false, None, None, &mut targets, 9.0);
    assert_eq!(targets[0].value, 0.0);
    set_float_indirect(false, None, Some(Some(0)), &mut targets, 7.0);
    assert_eq!(targets[0].value, 7.0);
    set_float_indirect(true, None, Some(None), &mut targets, 1.0);
    assert_eq!(targets[0].value, 7.0);
}

#[test]
fn set_vector_scaled_cases() {
    let mut st = ScaledVec { pending: true, dirty: true, ..Default::default() };
    let mut log: Log = vec![];
    set_vector_scaled([7.0, 0.0, -7.0], true, &mut st, &mut log);
    assert!((st.x - 1.0001371).abs() < 1e-6);
    assert_eq!(st.w, 0.0);
    assert!(!st.pending && !st.dirty);
    assert_eq!(log, strings(&["refresh_c2e0(true)"]));
}

#[test]
fn get_value_and_child_marked() {
    let mut log: Log = vec![];
    assert_eq!(get_value_indirect(&mut log, &mut || 6), 6);
    assert_eq!(child_if_marked(Some((5, b'A'))), 5);
    assert_eq!(child_if_marked(Some((5, b'B'))), 0);
    assert_eq!(child_if_marked(None), 0);
}
