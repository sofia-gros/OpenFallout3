//! テスト期待値は各行の原典トレースだけから、実装に先立って書いた。
use fo3_script::reatk_b141::m1_axis::*;
use fo3_script::reatk_b141::m2_modes::*;
use fo3_script::reatk_b141::m3_values::*;
use fo3_script::reatk_b141::m4_misc::*;
use fo3_script::reatk_b141::m5_files::*;
use fo3_script::reatk_b141::support::ParamBag;

fn fail(_: &mut ParamBag) -> bool { false }
fn set_text(bag: &mut ParamBag, s: &str) {
    bag.text = [0u8; 512];
    bag.text[..s.len()].copy_from_slice(s.as_bytes());
}

// ---- m1 ----
#[test]
fn r5_parse_failure_returns_false() {
    let mut st = AxisState::default();
    assert!(!set_position_on_axis(&mut st, &mut fail));
    assert!(st.events.is_empty());
}
#[test]
fn r5_axis_y_sets_only_y_and_calls_with_flag1() {
    let mut st = AxisState { self_object: Some(7), ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.byte = b'Y'; b.f[0] = 2.5; true };
    assert!(set_position_on_axis(&mut st, &mut p));
    assert_eq!(st.events, vec![AxisEvent::Apply { object: 7, vector: [0.0, 2.5, 0.0], flag: 1 }]);
}
#[test]
fn r5_no_self_no_call_but_true() {
    let mut st = AxisState::default();
    let mut p = |b: &mut ParamBag| { b.byte = b'X'; b.f[0] = 1.0; true };
    assert!(set_position_on_axis(&mut st, &mut p));
    assert!(st.events.is_empty());
}
#[test]
fn r9_empty_text_uses_print_fn_path() {
    let mut st = DebugTextState::default();
    let mut p = |_: &mut ParamBag| true;
    assert!(set_debug_text(&mut st, &mut p));
    assert_eq!(st.events, vec![DebugTextEvent::UsePrintFunction]);
}
#[test]
fn r9_nonempty_text_writes_ini() {
    let mut st = DebugTextState { ini_base: "C:/game/".into(), ..Default::default() };
    let mut p = |b: &mut ParamBag| { set_text(b, "hello"); b.u[0] = 42; true };
    assert!(set_debug_text(&mut st, &mut p));
    assert_eq!(st.events, vec![
        DebugTextEvent::SetText { text: "hello".into(), value: 42 },
        DebugTextEvent::WriteIni { section: "Display".into(), key: "sDebugText".into(), text: "hello".into(), file: "C:/game/Custom.ini".into() },
    ]);
}
#[test]
fn r10_defaults_z1_and_w_ignored() {
    let mut st = Vec3State::default();
    let mut p = |b: &mut ParamBag| { b.f = [1.0, 2.0, 3.0, 9.0, 0.0]; true };
    assert!(set_vector3(&mut st, &mut p));
    assert_eq!(st.events, vec![Vec3Event::Apply(1.0, 2.0, 3.0)]);
}
#[test]
fn r11_default_value_15_and_gate() {
    let mut st = TimedState { self_present: true, self_check: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(timed_effect(&mut st, &mut p));
    assert_eq!(st.events, vec![TimedEvent::Apply { value: 15 }]);
    assert_eq!(st.manager_field0, Some(0));
}
#[test]
fn r11_no_self_check_no_events() {
    let mut st = TimedState { self_present: true, self_check: false, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(timed_effect(&mut st, &mut p));
    assert!(st.events.is_empty());
}
#[test]
fn r12_active_set_when_object_present() {
    let mut st = StartEffectState { self_present: true, self_object: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(start_effect(&mut st, &mut p));
    assert_eq!(st.manager_active, Some(1));
    assert_eq!(st.events.len(), 2);
}
#[test]
fn r13_active_cleared() {
    let mut st = StartEffectState { self_present: true, self_object: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(stop_effect(&mut st, &mut p));
    assert_eq!(st.manager_active, Some(0));
}
#[test]
fn r14_defaults_500_01_005() {
    let mut st = TripleState::default();
    let mut p = |_: &mut ParamBag| true;
    assert!(apply_triple(&mut st, &mut p));
    assert_eq!(st.events, vec![TripleEvent::Apply(500.0, 0.1, 0.05)]);
}
#[test]
fn r15_creates_and_activates() {
    let mut st = IndexedState { scale_constant: 3.0, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i[0] = 4; b.i[1] = 9; true };
    assert!(indexed_activate(&mut st, &mut p));
    assert_eq!(st.events, vec![IndexedEvent::Create { index: 4, value: 9, constant: 3.0, flag: 1 }, IndexedEvent::Activate]);
}
#[test]
fn r16_stores_form() {
    let mut st = StoreState::default();
    // 正典は float スロットを読み float 大域へ格納する。form スロットの値は無関係
    let mut p = |b: &mut ParamBag| { b.form = 77; b.f[0] = 2.5; true };
    assert!(store_result_form(&mut st, &mut p));
    assert_eq!(st.stored, 2.5);
}
#[test]
fn r17_both_negative_toggles_flag() {
    let mut st = FadeState { toggle: true, field_1f0: [1, 2, 3], ..Default::default() };
    let mut p = |_: &mut ParamBag| true; // f1=f2=-1 既定
    assert!(fade_pair(&mut st, &mut p));
    assert_eq!(st.events, vec![FadeEvent::Apply { flag: false, field: [1, 2, 3], f1: -1.0, f2: -1.0 }]);
    assert!(!st.toggle);
}
#[test]
fn r17_positive_sets_true() {
    let mut st = FadeState::default();
    let mut p = |b: &mut ParamBag| { b.f[0] = 0.5; b.f[1] = -1.0; true };
    assert!(fade_pair(&mut st, &mut p));
    assert!(st.toggle);
}
#[test]
fn r19_failure_after_destroy() {
    let mut st = CreateState { existing: Some(Created { flags: 0 }), ..Default::default() };
    assert!(!create_ranged(&mut st, &mut fail));
    assert!(st.existing.is_none());
    assert_eq!(st.events, vec![CreateEvent::Destroy]);
}
#[test]
fn r19_success_sets_flag_bits() {
    let mut st = CreateState { create_result: Some(Created { flags: 2 }), range_constant: 8.0, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.f = [1.0, 2.0, 3.0, 4.0, 5.0]; true };
    assert!(create_ranged(&mut st, &mut p));
    assert_eq!(st.existing.unwrap().flags, 3); // 2 | success(1)
    assert_eq!(st.events, vec![CreateEvent::Create { values: [1.0, 2.0, 3.0, 4.0, 5.0], range: [8.0, 8.0] }]);
}

// ---- m2 ----
#[test]
fn r23_actor_toggles_and_prints() {
    let mut st = AiState { console_echo: true, ..Default::default() };
    st.actors.insert(5, ActorInfo { enabled: false, name: "Bob".into() });
    let mut p = |b: &mut ParamBag| { b.form = 5; true };
    assert!(toggle_ai_processing(&mut st, &mut p));
    assert!(st.actors[&5].enabled);
    assert_eq!(st.prints, vec!["Bob processing is  On".to_string()]);
}
#[test]
fn r23_no_actor_toggles_global_and_resets_when_off() {
    let mut st = AiState { all_ai: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(toggle_ai_processing(&mut st, &mut p));
    assert!(!st.all_ai);
    assert_eq!(st.events, vec![AiEvent::ResetAll]);
}
#[test]
fn r23_ref_cast_fallback() {
    let mut st = AiState { ref_actor: Some(9), ..Default::default() };
    st.actors.insert(9, ActorInfo { enabled: true, name: "A".into() });
    let mut p = |_: &mut ParamBag| true;
    assert!(toggle_ai_processing(&mut st, &mut p));
    assert!(!st.actors[&9].enabled);
}
#[test]
fn r25_store_nonzero() {
    let mut st = FlagStore::default();
    let mut p = |b: &mut ParamBag| { b.i[0] = 3; true };
    assert!(store_requested_flag(&mut st, &mut p));
    assert!(st.stored);
}
#[test]
fn r26_store_zero() {
    let mut st = FlagStore::default();
    let mut p = |_: &mut ParamBag| true;
    assert!(store_value_flag(&mut st, &mut p));
    assert!(!st.stored);
}
#[test]
fn r27_mode4_never_sets() {
    let mut st = ModeSetState { manager_check_result: true, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i[0] = 4; true };
    assert!(set_mode_flag(&mut st, &mut p));
    assert_eq!(st.events, vec![ModeSetEvent::Apply(false)]);
}
#[test]
fn r27_mode1_sets_when_check_passes() {
    let mut st = ModeSetState { manager_check_result: true, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i[0] = 1; true };
    assert!(set_mode_flag(&mut st, &mut p));
    assert_eq!(st.events, vec![ModeSetEvent::Apply(true)]);
    assert_eq!(st.checked_with, Some(true)); // (1>=1 && 1<=2) || 1==5
}
#[test]
fn r34_mode_over_6_becomes_4_then_not_active() {
    let mut st = UiModeState { manager_active: false, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.u[0] = 9; true };
    assert!(set_ui_mode(&mut st, &mut p));
    // uiMode 9 -> 4 -> !active = 1 (真を数値化) ... 原典: uiMode = !bActive (bool->unsigned = 1)
    assert_eq!(st.saved_mode, 1);
    assert!(st.flag_e);
}
#[test]
fn r34_mode0_turns_off() {
    let mut st = UiModeState { manager_active: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true; // 既定 uiMode は抽出で上書きされる行: テストでは 0 を入れる
    let mut p2 = |b: &mut ParamBag| { b.u[0] = 0; true };
    let _ = p;
    assert!(set_ui_mode(&mut st, &mut p2));
    assert!(!st.flag_e);
    assert_eq!(st.events, vec![UiEvent::SetActive(false)]);
}
#[test]
fn r34_mode5_inactive_becomes_0() {
    let mut st = UiModeState { manager_active: false, flag_c: false, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.u[0] = 5; true };
    assert!(set_ui_mode(&mut st, &mut p));
    assert!(st.flag_c); // トグルされた
    assert!(!st.flag_e);
    assert_eq!(st.events, vec![UiEvent::SetActive(false)]);
}
#[test]
fn r34_exterior_grid_applies_all_cells_in_order() {
    let mut st = UiModeState { manager_active: false, grid: Some(GridInfo { interior: false, center: (10, 20), radius_setting: 3, current_cell: 99 }), ..Default::default() };
    for x in 9..=11 { for y in 19..=21 { st.cell_lookup.insert((x, y), (x * 100 + y) as u32); } }
    // radius = (3-1)/2 = 1 -> x:9..=11, y:19..=21 の9セル
    let mut p = |b: &mut ParamBag| { b.u[0] = 2; true };
    assert!(set_ui_mode(&mut st, &mut p));
    let cells: Vec<u32> = st.events.iter().filter_map(|e| match e { UiEvent::ApplyCell(c) => Some(*c), _ => None }).collect();
    assert_eq!(cells.len(), 9);
    assert_eq!(st.events.last(), Some(&UiEvent::SetActive(true)));
    assert_eq!(st.events.first(), Some(&UiEvent::SetUnknownFlag(true))); // uiMode==2
}
#[test]
fn r35_id_zero_no_call() {
    let mut st = IdCallState::default();
    // "x" は16進数として読めず走査結果は 0 になる
    let mut p = |b: &mut ParamBag| { set_text(b, "x"); true };
    assert!(call_by_scanned_id_a(&mut st, &mut p));
    assert!(st.events.is_empty());
}
#[test]
fn r35_id_nonzero_calls_5520() {
    let mut st = IdCallState { script_parent: Some(3), ..Default::default() };
    // テキスト "c" を "%x" で走査すると id = 12
    let mut p = |b: &mut ParamBag| { set_text(b, "c"); true };
    assert!(call_by_scanned_id_a(&mut st, &mut p));
    assert_eq!(st.events, vec![IdEvent::Register { id: 12, parent: 3 }, IdEvent::Call5520(12)]);
}
#[test]
fn r36_hex_scan_and_call_5500() {
    let mut st = IdCallState::default();
    let mut p = |b: &mut ParamBag| { set_text(b, "1a"); true };
    assert!(call_by_scanned_id_b(&mut st, &mut p));
    assert_eq!(st.events, vec![IdEvent::Call5500(0x1a)]);
}
#[test]
fn r38_calls_in_order() {
    let mut st = TextNotifyState::default();
    let mut p = |b: &mut ParamBag| { set_text(b, "hi"); true };
    assert!(notify_text(&mut st, &mut p));
    assert_eq!(st.events, vec![TextEvent::Notify, TextEvent::PlayerCall { text: "hi".into(), arg: 0 }]);
}
#[test]
fn r39_null_object_returns_false() {
    let mut st = LookupState::default();
    let mut p = |_: &mut ParamBag| true;
    assert!(!lookup_and_call(&mut st, &mut p));
}
#[test]
fn r39_fallback_chain_and_changed_flag() {
    let mut st = LookupState { lookup1: None, lookup2: None, lookup3: Some(8), ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.form = 4; b.i[0] = 1; b.i[1] = 2; true };
    assert!(lookup_and_call(&mut st, &mut p));
    assert_eq!(st.player_changed, 1);
    assert_eq!(st.events, vec![TextEvent::Notify, TextEvent::PlayerCall { text: String::new(), arg: 8 }]);
}

// ---- m3 ----
#[test]
fn r43_gate_blocks_when_value_out_of_range() {
    let mut st = ActorValueState { tls_echo: true, actor: Some(ActorValues::sample()), ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i[0] = 0x49; true };
    assert!(print_actor_value(&mut st, &mut p));
    assert!(st.prints.is_empty());
}
#[test]
fn r43_prints_full_sequence() {
    let mut st = ActorValueState { tls_echo: true, actor: Some(ActorValues::sample()), ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i[0] = 3; true };
    assert!(print_actor_value(&mut st, &mut p));
    assert_eq!(st.prints.len(), 8);
}
#[test]
fn r45_no_target_no_event() {
    let mut st = CastApplyState { cast_object: Some(1), target: None, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(apply_to_cast_object(&mut st, &mut p));
    assert!(st.events.is_empty());
}
#[test]
fn r45_applies_value() {
    let mut st = CastApplyState { cast_object: Some(1), target: Some(2), ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.f[0] = 4.5; true };
    assert!(apply_to_cast_object(&mut st, &mut p));
    assert_eq!(st.events, vec![CastEvent::Apply { target: 2, value: 4.5 }]);
}
#[test]
fn r50_parse_result_ignored_and_direct_path() {
    let mut st = PackageState { cast_actor: Some(1), check010: false, global_check: false, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i = [10, 2, 7, 0]; true };
    assert!(apply_package(&mut st, &mut p));
    assert_eq!(st.events, vec![PackageEvent::SetDirect { actor: 1, v1: 10 }, PackageEvent::SetTriple { actor: 1, v2: 7, v0: 2, v1: 10 }]);
}
#[test]
fn r50_player_with_check_resets_v0() {
    let mut st = PackageState { cast_actor: Some(1), player_id: 1, check010: false, check1a0: true, global_check: false, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i = [10, 2, 7, 0]; true };
    assert!(apply_package(&mut st, &mut p));
    // v0 が -1 に戻るため SetTriple は出ない
    assert_eq!(st.events, vec![PackageEvent::SetDirect { actor: 1, v1: 10 }]);
}
#[test]
fn r50_global_path_allocates() {
    let mut st = PackageState { cast_actor: Some(1), check010: false, global_check: true, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i = [10, 2, 7, 0]; true };
    assert!(apply_package(&mut st, &mut p));
    assert_eq!(st.actor_field_b8, Some(10));
    assert_eq!(st.events, vec![PackageEvent::ManagerApply { actor: 1, target: Some(PackageTarget { unk04: 7, unk00: 2, unk08: 10 }) }]);
}
#[test]
fn r61_name_absent_no_writes() {
    let mut st = ShaderState { name_present: false, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(set_shader_values(&mut st, &mut p));
    assert_eq!(st.name_float11, 0.0);
}
#[test]
fn r61_both_zero_sets_flag() {
    let mut st = ShaderState { name_present: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(set_shader_values(&mut st, &mut p));
    assert!(st.flag18);
}
#[test]
fn r62_order_x_z_y() {
    let mut st = VecGlobalsState { g1: 1.0, g2: 2.0, g3: 3.0, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(set_global_vector(&mut st, &mut p));
    assert_eq!(st.events, vec![VecEvent::SetX(1.0), VecEvent::SetZ(2.0), VecEvent::SetY(3.0)]);
}
#[test]
fn r65_color_scaled_and_alpha1() {
    let mut st = ColorState { scale: 0.5, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i = [2, 4, 6, 0]; true };
    assert!(set_color(&mut st, &mut p));
    assert_eq!(st.stored, [1.0, 2.0, 3.0, 1.0]);
}
#[test]
fn r76_argument_order_first_third_second() {
    let mut st = InnerState { actor_present: true, inner_check: true, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i = [10, 20, 30, 0]; true };
    assert!(inner_apply(&mut st, &mut p));
    assert_eq!(st.events, vec![InnerEvent::Apply { first: 10, third: 30, second: 20, neg: -1 }, InnerEvent::SetFlag(true)]);
}

// ---- m4 ----
#[test]
fn r64_found_file_closes() {
    let mut st = FileCloseState { console_echo: true, file_lookup: Some(3), ..Default::default() };
    let mut p = |b: &mut ParamBag| { set_text(b, "a.txt"); true };
    assert!(close_named_file(&mut st, &mut p));
    assert_eq!(st.events, vec![FileEvent::Close(3)]);
    assert_eq!(st.prints, vec!["Closed file 'a.txt'.".to_string()]);
    assert!(!st.closing);
}
#[test]
fn r64_empty_name_prints_no_filename() {
    let mut st = FileCloseState { console_echo: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(close_named_file(&mut st, &mut p));
    assert_eq!(st.prints, vec!["ERR: No Filename.".to_string()]);
}
#[test]
fn r85_type4_blocked() {
    let mut st = SequenceState { actor_present: true, sequence_type: 4, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.form = 5; true };
    assert!(play_sequence(&mut st, &mut p));
    assert!(st.events.is_empty());
}
#[test]
fn r85_plays_when_cell_checks_pass() {
    let mut st = SequenceState { actor_present: true, sequence_type: 1, cell: Some(9), cell_check1: true, cell_check0: true, controller: 2, other: 3, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.form = 5; true };
    assert!(play_sequence(&mut st, &mut p));
    assert_eq!(st.events, vec![SeqEvent::Reset(2), SeqEvent::Play { controller: 2, sequence: 5, other: 3 }]);
}
#[test]
fn r89_parse_failure_returns_false() {
    let mut st = ResourceState::default();
    assert!(!load_resource(&mut st, &mut fail));
}
#[test]
fn r89_success_without_actor_still_true() {
    let mut st = ResourceState::default();
    let mut p = |b: &mut ParamBag| { b.form = 5; true };
    assert!(load_resource(&mut st, &mut p));
    assert!(st.events.is_empty());
}
#[test]
fn r91_only_on_parse_success() {
    let mut st = TripleCallState::default();
    assert!(apply_triple_calls(&mut st, &mut fail));
    assert!(st.events.is_empty());
    let mut p = |b: &mut ParamBag| { b.i[0] = 8; true };
    assert!(apply_triple_calls(&mut st, &mut p));
    assert_eq!(st.events, vec![TripleCallEvent::First(8), TripleCallEvent::Second, TripleCallEvent::Third]);
}
#[test]
fn r92_fade_conversion() {
    let mut st = AudioState::default();
    let mut p = |b: &mut ParamBag| { b.f[0] = 1.5; true };
    assert!(audio_fade(&mut st, &mut p));
    assert_eq!(st.events, vec![AudioEvent::Call { code: 0x18002003, ms: 1000, third: 6000 }]);
}
#[test]
fn r93_store_one_or_zero() {
    let mut st = ByteStore::default();
    // 正典はフォーム／ポインタ抽出値の非ゼロを判定する。int スロットの値は無関係
    let mut p = |b: &mut ParamBag| { b.i[0] = 0; b.form = 5; true };
    assert!(store_byte_flag(&mut st, &mut p));
    assert_eq!(st.stored, 1);
    let mut st = ByteStore::default();
    let mut p = |b: &mut ParamBag| { b.i[0] = -3; true };
    assert!(store_byte_flag(&mut st, &mut p));
    assert_eq!(st.stored, 0);
}
#[test]
fn r94_prints_value() {
    let mut st = PrintValueState::default();
    let mut p = |b: &mut ParamBag| { b.f[0] = 2.0; true };
    assert!(print_extracted_value(&mut st, &mut p));
    // 書式は正典の固定文字列 "Value = %0.4f"
    assert_eq!(st.prints, vec![("Value = %0.4f".to_string(), 2.0)]);
}
#[test]
fn r102_fadein_zero_sets_flag_and_enables() {
    let mut st = EnableState::default();
    st.this_obj = Some(FormInfo::default());
    let mut p = |b: &mut ParamBag| { b.i[0] = 0; true };
    assert!(enable_form(&mut st, &mut p));
    assert_eq!(st.this_obj.unwrap().flags, 0x8000000);
    assert_eq!(st.events, vec![EnableEvent::Enable(1), EnableEvent::ClearEventFlag]);
}
#[test]
fn r102_parent_reports_and_skips_enable() {
    let mut info = FormInfo { id: 1, flags: 0, ref_id: 0x1234, name: "N".into(), fallback_name: "F".into(), has_name_object: true, has_parent: true, ..Default::default() };
    info.id = 7;
    let mut st = EnableState { this_obj: Some(info), script: Some(ScriptInfo { ref_id: 0x99, name: "S".into() }), ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(enable_form(&mut st, &mut p));
    assert_eq!(st.events.len(), 1);
    match &st.events[0] { EnableEvent::Report { kind, .. } => assert_eq!(*kind, 1), _ => panic!("report expected") }
}
#[test]
fn r102_holder_state9_recomputed() {
    let mut info = FormInfo { id: 7, field_1c: 55, ..Default::default() };
    let mut st = EnableState { this_obj: Some(info), holder: Some(HolderInfo { state: 9 }), state_from_cell: 4, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(enable_form(&mut st, &mut p));
    assert_eq!(st.holder.unwrap().state, 4);
}

// ---- m5 ----
#[test]
fn r108_match_sets_result1() {
    let mut st = FormTypeState { type_names: vec!["Armor".into()], obj_type_index: 0, result: 9.0, ..Default::default() };
    let mut p = |b: &mut ParamBag| { set_text(b, "Armor"); true };
    assert!(is_form_type(&mut st, &mut p));
    assert_eq!(st.result, 1.0);
}
#[test]
fn r108_result_reset_before_parse() {
    let mut st = FormTypeState { result: 9.0, ..Default::default() };
    assert!(!is_form_type(&mut st, &mut fail));
    assert_eq!(st.result, 0.0);
}
#[test]
fn r110_mode_nonzero_true() {
    let mut st = SaveLoadState::default();
    let mut p = |b: &mut ParamBag| { set_text(b, "f"); b.i[0] = 2; true };
    assert!(save_load_a(&mut st, &mut p));
    assert_eq!(st.events, vec![SaveEvent::CallA { text: "f".into(), neg: -1, flag: true }]);
}
#[test]
fn r111_always_true_fourth() {
    let mut st = SaveLoadState::default();
    let mut p = |b: &mut ParamBag| { set_text(b, "f"); true };
    assert!(save_load_b(&mut st, &mut p));
    assert_eq!(st.events, vec![SaveEvent::CallB { text: "f".into(), neg: -1, flag: false, always: true }]);
}
#[test]
fn r114_case_insensitive_match() {
    let mut st = ModeByNameState { manager_present: true, ..Default::default() };
    // 比較文字列は正典の固定文字列 "ms"。大文字小文字は無視される
    let mut p = |b: &mut ParamBag| { set_text(b, "MS"); true };
    assert!(set_mode_by_name(&mut st, &mut p));
    assert_eq!(st.events, vec![ModeNameEvent::SetMode(true)]);
}
#[test]
fn r114_non_match_sets_false() {
    let mut st = ModeByNameState { manager_present: true, ..Default::default() };
    let mut p = |b: &mut ParamBag| { set_text(b, "hardcore"); true };
    assert!(set_mode_by_name(&mut st, &mut p));
    assert_eq!(st.events, vec![ModeNameEvent::SetMode(false)]);
}
#[test]
fn r118_no_params_skips_parse() {
    let mut st = DumpState { params_present: false, ..Default::default() };
    assert!(dump_to_file(&mut st, &mut fail));
    assert_eq!(st.counter, 0);
    assert_eq!(st.events.first(), Some(&DumpEvent::Report1));
}
#[test]
fn r118_counter_balanced_and_order() {
    let mut st = DumpState { params_present: true, controller_present: true, service_present: true, ..Default::default() };
    let mut p = |_: &mut ParamBag| true;
    assert!(dump_to_file(&mut st, &mut p));
    assert_eq!(st.counter, 0);
    assert_eq!(st.events.len(), 7);
}
#[test]
fn r122_returns_seam_result() {
    let mut st = ForwardState { subject: 9, callee_result: true, ..Default::default() };
    // 正典はフォーム値を読み、対象・転送先・結果アドレスまで束縛して呼ぶ
    let mut p = |b: &mut ParamBag| { b.i[0] = 6; b.form = 6; true };
    assert!(forward_value_a(&mut st, &mut p));
    assert_eq!(st.events, vec![ForwardEvent::Call { callee: ForwardCallee::CallA, target: 9, value: ForwardValue::Form(6), zero: 0, result: ForwardResult::Address }]);
}
#[test]
fn r123_forwards_uint_to_this_object() {
    let mut st = ForwardState { subject: 4, callee_result: false, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.u[0] = 7; true };
    assert!(!forward_value_b(&mut st, &mut p));
    assert_eq!(st.events, vec![ForwardEvent::Call { callee: ForwardCallee::CallB, target: 4, value: ForwardValue::UInt(7), zero: 0, result: ForwardResult::Value }]);
}
#[test]
fn r178_forwards_form_to_player() {
    let mut st = ForwardState { player: 11, callee_result: true, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.form = 3; true };
    assert!(forward_form_player(&mut st, &mut p));
    assert_eq!(st.events, vec![ForwardEvent::Call { callee: ForwardCallee::CallPlayerForm, target: 11, value: ForwardValue::Form(3), zero: 0, result: ForwardResult::Value }]);
}
#[test]
fn r131_enabled_value_positive() {
    let mut st = PlayerFlagState::default();
    let mut p = |b: &mut ParamBag| { b.i[0] = 1; true };
    assert!(set_player_enabled(&mut st, &mut p));
    assert!(st.enabled);
}
#[test]
fn r133_copies_when_both_cast() {
    let mut st = NpcState { this_present: true, check064: true, npc_cast: Some(1), other_cast: Some(2), other_field130: 44, other_sub_value: 55, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.form = 9; true };
    assert!(copy_npc_data(&mut st, &mut p));
    assert_eq!(st.events, vec![NpcEvent::CopyA { npc: 1, value: 44 }, NpcEvent::CopyB { npc: 1, value: 55 }, NpcEvent::Finish { npc: 1, arg: 0 }]);
}
#[test]
fn r166_target_flag() {
    let mut st = TargetFlagState::default();
    let mut p = |b: &mut ParamBag| { b.form = 3; b.i[0] = 1; true };
    assert!(set_target_flag(&mut st, &mut p));
    assert_eq!(st.events, vec![TargetEvent::Set { target: 3, value: true }]);
}
#[test]
fn r175_forward_player() {
    let mut st = ForwardState { player: 8, callee_result: false, ..Default::default() };
    let mut p = |b: &mut ParamBag| { b.i[0] = 6; true };
    assert!(!forward_value_player_a(&mut st, &mut p));
    assert_eq!(st.events, vec![ForwardEvent::Call { callee: ForwardCallee::CallPlayerA, target: 8, value: ForwardValue::Int(6), zero: 0, result: ForwardResult::Value }]);
}
