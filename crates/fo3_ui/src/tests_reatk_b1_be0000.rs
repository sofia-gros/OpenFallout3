use crate::g1a::*;
use crate::g1b::*;
use crate::g1c::*;
use crate::g1d::*;
use crate::g1e::*;
use crate::g1f::*;
use crate::g1g::*;
use crate::g1h::*;
use crate::g1i::*;
use crate::g1j::*;

#[test]
fn entry_value_basic() {
    assert_eq!(entry_value(&[10, 20, 30], 1), 20);
}

#[test]
fn bnd_height_null_and_value() {
    let m = compute_layout_metrics(1, &[None], 100, 40, false);
    assert_eq!(m.height, 3);
    assert_eq!(m.positions, [103, 103, 103]);
    let m2 = compute_layout_metrics(1, &[Some(2.5)], 100, 40, true);
    assert_eq!(m2.height, 5);
    assert_eq!(m2.positions, [120, 120, 120]);
}

#[test]
fn bnd_center_odd() {
    let m = compute_layout_metrics(1, &[None], 0, 41, false);
    assert_eq!(m.right, 0x500 - 41);
    assert_eq!(m.left, 41);
    assert_eq!(m.center, ((m.right - 41) >> 1) + 41);
}

#[test]
fn trait_table_count_and_spots() {
    let regs = register_trait_names(true, false);
    assert_eq!(regs.len(), 211);
    assert_eq!(regs[0], RegEvent::Fixed("generic".into(), -1));
    assert_eq!(regs[1], RegEvent::Fixed("false".into(), 0));
    assert_eq!(regs[2], RegEvent::Fixed("true".into(), 1));
    // xenon is the 14th registration (index 13)
    assert_eq!(regs[13], RegEvent::Bool("xenon".into(), true));
    let wide: Vec<_> = regs.iter().filter(|r| matches!(r, RegEvent::Bool(n, _) if n == "widescreen")).collect();
    assert_eq!(wide.len(), 1);
    assert_eq!(wide[0], &RegEvent::Bool("widescreen".into(), false));
}

#[test]
fn convert_shaders_walk() {
    let tree = ConvNode {
        children: vec![
            ConvNode { is_geometry: true, has_shader_prop: true, shader_prop_is_type18: false, has_texturing_prop: true, children: vec![], is_scene_node: false },
            ConvNode { is_geometry: true, has_shader_prop: true, shader_prop_is_type18: true, has_texturing_prop: false, children: vec![], is_scene_node: false },
            ConvNode { is_geometry: false, has_shader_prop: false, shader_prop_is_type18: false, has_texturing_prop: false, is_scene_node: true, children: vec![
                ConvNode { is_geometry: true, has_shader_prop: true, shader_prop_is_type18: false, has_texturing_prop: false, children: vec![], is_scene_node: false },
            ]},
        ],
        ..Default::default()
    };
    let mut events = Vec::new();
    convert_shaders(&tree, &mut events);
    assert_eq!(events, vec![
        ConvEvent::ReplaceShader(0), ConvEvent::CopyTexture(0), ConvEvent::AllocShaderSlot(0),
        ConvEvent::ReplaceShader(3), ConvEvent::AllocShaderSlot(3),
    ]);
}

#[test]
fn atlas_build_counts() {
    let b = build_atlas_geometry(3, "font.dds");
    assert_eq!(b.vertex_count, 12);
    assert_eq!(b.index_bytes, 36);
    assert_eq!(b.tri_count, 6);
    assert!(!b.keep && b.dynamic);
    assert_eq!(b.texture_path, "Data\\Textures\\font.dds");
}

fn box_state() -> BoxState {
    BoxState { has_link: false, width_used: 0, advance: 0, capacity: 100, line_step: 10, counts: [0; 8] }
}

#[test]
fn bnd_index_1_2_3() {
    let node = NewNode { advance: 5, step: 5 };
    let mut s = box_state();
    let (_, off) = append_to_box(&mut s, None, 1, None, node);
    assert_eq!(off, 0);
    let mut s = box_state();
    let (_, off) = append_to_box(&mut s, None, 2, None, node);
    assert_eq!(off, 10);
    let mut s = box_state();
    let (_, off) = append_to_box(&mut s, None, 3, None, node);
    assert_eq!(off, 20);
}

#[test]
fn bnd_wrap_eq_and_over() {
    let mut s = box_state();
    s.width_used = 90;
    let (out, _) = append_to_box(&mut s, None, 0, None, NewNode { advance: 5, step: 5 });
    assert_eq!(out, AppendOutcome::Appended); // sum == capacity, not >
    assert_eq!(s.width_used, 100);
    let mut s = box_state();
    s.width_used = 91;
    let (out, _) = append_to_box(&mut s, None, 0, None, NewNode { advance: 5, step: 5 });
    assert_eq!(out, AppendOutcome::Wrapped { new_box_used: 5 });
}

#[test]
fn append_counts_on_text_empty() {
    let mut s = box_state();
    let item = ItemInfo { text_empty: true, kind: 2, font_size: 12.0, glyph_extent: 8.0, glyph_voffset: 3.0 };
    let _ = append_to_box(&mut s, Some(&item), 0, None, NewNode { advance: 5, step: 5 });
    assert_eq!(s.counts[2], 1);
    assert_eq!(s.line_step, 17);
}

#[test]
fn sequence_activation_paths() {
    let base = SeqState { has_node: true, has_parent: true, found: true, found_state: 0, child: None, activate_result: true };
    let (ok, ev) = activate_sequence(&base, Some("seq"));
    assert!(ok);
    assert_eq!(ev, vec![SeqEvent::Activate, SeqEvent::SetBit8]);
    let with_child = SeqState { child: Some(1), found_state: 2, ..base };
    let (ok, ev) = activate_sequence(&with_child, Some("seq"));
    assert!(ok);
    assert_eq!(ev, vec![SeqEvent::AnimUpdate(1.0, true), SeqEvent::DeactivateChild, SeqEvent::DeactivateFound, SeqEvent::Activate, SeqEvent::SetBit8]);
    let (ok, _) = activate_sequence(&base, None);
    assert!(!ok);
}

#[test]
fn bnd_anim_value() {
    let mk = || AnimState {
        current_name: None, name_trait: None, activate_by_name_ok: true,
        has_node: true, has_manager: true, flag_fa3: true, has_sequence: true,
        seq_time: 1.0, seq_duration: 4.0, delta_time: 0.5, finished: false,
    };
    let mut s = mk();
    let mut ev = Vec::new();
    assert!(update_animation(&mut s, -1.0, false, &mut ev));
    assert_eq!(ev, vec![AnimEvent::Tick, AnimEvent::Update(1.5)]);
    let mut s = mk();
    let mut ev = Vec::new();
    assert!(update_animation(&mut s, 1.0, false, &mut ev));
    assert_eq!(ev, vec![AnimEvent::Update(1.0)]);
    let mut s = mk();
    let mut ev = Vec::new();
    assert!(update_animation(&mut s, 2.0, false, &mut ev));
    assert_eq!(ev, vec![AnimEvent::Update(4.0)]); // min(dur, max(0, dur*2)) = 4
    let mut s = mk();
    s.seq_time = TIME_SENTINEL;
    let mut ev = Vec::new();
    assert!(update_animation(&mut s, 0.5, false, &mut ev));
    assert_eq!(ev, vec![AnimEvent::Update(0.0)]);
}

#[test]
fn anim_loop_wrap() {
    let mut s = AnimState {
        current_name: None, name_trait: None, activate_by_name_ok: true,
        has_node: true, has_manager: true, flag_fa3: true, has_sequence: true,
        seq_time: 3.5, seq_duration: 2.0, delta_time: 1.0, finished: false,
    };
    let mut ev = Vec::new();
    assert!(update_animation(&mut s, -1.0, false, &mut ev));
    assert_eq!(ev, vec![AnimEvent::Tick, AnimEvent::Update(0.5)]);
}

#[test]
fn load_model_paths() {
    let mut flags = 0x40u32;
    let mut ev = Vec::new();
    assert!(load_model(Some("mesh.nif"), "Data", true, false, false, true, &mut flags, &mut ev));
    assert_eq!(flags, 0);
    assert!(matches!(ev[0], LoadEvent::SetFilename(ref p) if p == "Data\\\\mesh.nif"));
    let mut ev = Vec::new();
    assert!(load_model(Some("x\\Data\\y.nif"), "Data", true, false, false, true, &mut flags, &mut ev));
    assert!(matches!(ev[0], LoadEvent::SetFilename(ref p) if p == "x\\Data\\y.nif"));
    let mut ev = Vec::new();
    assert!(!load_model(None, "Data", true, false, false, true, &mut flags, &mut ev));
    assert!(ev.is_empty());
}

#[test]
fn bnd_router_fallthrough() {
    let r = Router { tile_type: 0x386, float_of: &|_| 0.0, string_of: &|_| false, children: &[], depth_controller: false };
    let mut ev = Vec::new();
    let (ret, flags) = route_trait_change(&r, 0xfa4, 0.0, &mut ev);
    assert!(!ret && flags == 0);
    let (ret, flags) = route_trait_change(&r, 0xfa3, 0.0, &mut ev);
    assert!(ret && flags == 4);
    let (ret, flags) = route_trait_change(&r, 0xfaa, 3.0, &mut ev);
    assert!(!ret && flags == 0); // 0xfaa falls through to the end without controller
    let (ret, flags) = route_trait_change(&r, 0xffa, 0.0, &mut ev);
    assert!(ret && flags == 1);
}

#[test]
fn router_type_gates() {
    let r = Router { tile_type: 0x387, float_of: &|_| 0.0, string_of: &|_| true, children: &[7, 8], depth_controller: false };
    let mut ev = Vec::new();
    let (ret, flags) = route_trait_change(&r, 0xfba, 0.0, &mut ev);
    assert!(ret && flags == 2);
    let (ret, flags) = route_trait_change(&r, 0xfae, 0.0, &mut ev);
    assert!(ret && flags == 0x100);
    assert_eq!(ev.iter().filter(|e| e.starts_with("child-set")).count(), 2);
}

fn value_state() -> ValueState {
    ValueState { id: 1, value: 10.0, text: None, tile_flags: 0, has_tile: true, tile_flag14: false, tile_flag13: false, stack: vec![] }
}

fn act(op: i32, operand: f32) -> Action {
    Action { operation: op, operand, ref_trait: None, ref_text: None, lookup: None, resolved: None }
}

#[test]
fn interpreter_ops() {
    let mut st = value_state();
    let mut ev = Vec::new();
    run_actions(&mut st, &[act(2001, 5.0), act(2003, 2.0), act(2002, 3.0)], false, &|v| v.round(), &|a, b| a.powf(b), &mut ev);
    assert_eq!(st.value, 27.0);
}

#[test]
fn bnd_div_zero() {
    let mut st = value_state();
    let mut ev = Vec::new();
    run_actions(&mut st, &[act(2004, 0.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.value, 10.0);
    let mut st = value_state();
    run_actions(&mut st, &[act(2004, 2.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.value, 5.0);
}

#[test]
fn interpreter_compare_and_logic() {
    let mut st = value_state();
    let mut ev = Vec::new();
    run_actions(&mut st, &[act(2012, 5.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.value, 1.0);
    let mut st = value_state();
    st.value = 0.0;
    run_actions(&mut st, &[act(2019, 0.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.value, 0.0);
    let mut st = value_state();
    st.value = 0.0;
    run_actions(&mut st, &[act(2020, 0.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.value, 1.0);
}

#[test]
fn interpreter_push_pop() {
    let mut st = value_state();
    let mut ev = Vec::new();
    // push (2024), then set 3 (2000), then pop-restore as op 2001 via 2025 with operand float 2001
    let pop = Action { operation: 2025, operand: 2001.0, ref_trait: None, ref_text: None, lookup: None, resolved: None };
    run_actions(&mut st, &[act(2024, 0.0), act(2000, 3.0), pop], false, &|v| v, &|a, _| a, &mut ev);
    // after push: value 0; set 3; pop: saved=10, operand=value=3, value=10, then op 2001: value += 3
    assert_eq!(st.value, 13.0);
    assert!(st.stack.is_empty());
}

#[test]
fn bnd_id_4036_digits() {
    let mut st = value_state();
    st.id = 4036;
    st.value = 0.0;
    let mut ev = Vec::new();
    run_actions(&mut st, &[act(2001, -42.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.text.as_deref(), Some("-42"));
    let mut st = value_state();
    st.id = 4035;
    st.value = 0.0;
    let mut ev = Vec::new();
    run_actions(&mut st, &[act(2001, -42.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.text, None);
}

#[test]
fn bnd_id_4004_guard() {
    let mut st = value_state();
    st.tile_flags = 0x10000;
    st.id = 4003;
    let mut ev = Vec::new();
    run_actions(&mut st, &[act(2001, 5.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.value, 10.0);
    st.id = 4004;
    run_actions(&mut st, &[act(2001, 5.0)], false, &|v| v, &|a, _| a, &mut ev);
    assert_eq!(st.value, 15.0);
}

#[test]
fn action_list_dispatch() {
    let e = |trait_id: i32| ActEntry {
        trait_id, fvalue: 0.0, m10: 0, text: String::new(), text_len_marker: 0,
        target_flags: 0, target_type: 0, child_traits: vec![], next_target: None,
    };
    let mut ev = Vec::new();
    run_action_list(&[e(9)], &mut ev);
    assert_eq!(ev, vec![ActEvent::Error(9)]);
    let mut ev = Vec::new();
    let mut set_aa = e(4);
    set_aa.fvalue = 7.0;
    run_action_list(&[set_aa, e(9)], &mut ev);
    assert_eq!(ev, vec![ActEvent::SetFloatById(7, 0, 0.0)]);
    let mut ev = Vec::new();
    let mut cur = e(6);
    cur.child_traits = vec![4004, 12];
    run_action_list(&[cur, e(7)], &mut ev);
    assert_eq!(ev, vec![ActEvent::SetCurrent, ActEvent::UpdateChildren(vec![12]), ActEvent::AdvanceCurrent]);
}

#[test]
fn bnd_kind_ranges() {
    let consts = ClassifyConsts { template_value: 1.0e30, range_lo: 1.0e30, range_hi: -1.0e30, pair_lo: 0.0, pair_hi_a: 0.0, pair_hi_b: 0.0 };
    let mk = |val: f32| ClassifyInput { parsed_value: val, lookup_value: 0.0, scanned_float: val, template_exists: false, template_from_text: false, tail: vec![] };
    for (v, kind) in [(4000.0, 0), (4001.0, 4), (4125.0, 4), (4126.0, 0), (10000.0, 4), (2000.0, 2), (2025.0, 2), (2026.0, 0), (1999.0, 0)] {
        let mut ev = Vec::new();
        let tok = classify_token(999, "x", false, &mk(v), &consts, &mut ev);
        assert_eq!(tok.kind, kind, "value {v}");
    }
}

#[test]
fn classify_template_branch() {
    let consts = ClassifyConsts { template_value: 5.0, range_lo: 1.0e30, range_hi: -1.0e30, pair_lo: 0.0, pair_hi_a: 0.0, pair_hi_b: 0.0 };
    let input = ClassifyInput {
        parsed_value: 0.0, lookup_value: 0.0, scanned_float: 0.0,
        template_exists: false, template_from_text: false,
        tail: vec![Token { kind: 0, value: 5.0, integer: 5, text: String::new() }],
    };
    let mut ev = Vec::new();
    let _ = classify_token(3002, "name", false, &input, &consts, &mut ev);
    assert_eq!(ev, vec![TokEvent::Create, TokEvent::SetTemplateFromText, TokEvent::SetTemplateFallback, TokEvent::DeleteTail, TokEvent::DeleteCreated]);
}

#[test]
fn bnd_numeric_reparse() {
    let consts = ClassifyConsts { template_value: 1.0e30, range_lo: 1.0e30, range_hi: -1.0e30, pair_lo: 0.0, pair_hi_a: 0.0, pair_hi_b: 0.0 };
    let input = ClassifyInput { parsed_value: VALUE_SENTINEL, lookup_value: 0.0, scanned_float: 3.5, template_exists: false, template_from_text: false, tail: vec![] };
    let mut ev = Vec::new();
    let tok = classify_token(999, "3.5", false, &input, &consts, &mut ev);
    assert_eq!(tok.value, 3.5);
    assert_eq!(tok.integer, 3);
    assert_eq!(tok.text, "");
}

fn shape_input() -> TextShapeInput {
    TextShapeInput {
        text: vec!['a' as u32, 'b' as u32],
        has_data: true, space_extent: 10.0, line_height: 4.0, tab_width: 75.0,
        measure: Box::new(|_| 20.0),
        char_at_ok: Box::new(|_| true),
    }
}

#[test]
fn text_shape_basic_and_empty() {
    let input = shape_input();
    let out = build_text_shape(&input, 1.0, 2.0, 3.0, 0, false).unwrap();
    assert_eq!(out.glyphs, vec!['a' as u32, 'b' as u32]);
    assert_eq!(out.position, [1.0, 3.0, 2.0]);
    let mut empty = shape_input();
    empty.text = vec![];
    assert!(build_text_shape(&empty, 0.0, 0.0, 0.0, 0, false).is_none());
}

#[test]
fn bnd_glyph_range_and_quotes() {
    let mut input = shape_input();
    input.text = vec![0x91, 0x101, 0x100];
    let out = build_text_shape(&input, 0.0, 0.0, 0.0, 0, false).unwrap();
    assert_eq!(out.glyphs, vec![0x27, 0, 0x100]);
}

#[test]
fn image_quad_arrays() {
    let q = build_image_quad(true, false);
    assert_eq!(q.triangles, [0, 1, 2, 2, 1, 3]);
    assert_eq!(q.vertices[3], [1.0, 0.0, -1.0]);
    assert!(q.wide);
    assert!(q.events.contains(&"mark:100".to_string()));
    let q2 = build_image_quad(false, true);
    assert!(!q2.events.contains(&"mark:100".to_string()));
}

#[test]
fn floating_text_refresh_and_create() {
    let mut ev = Vec::new();
    assert!(add_floating_text(true, 20.0, Some((10, true)), true, 5, 2.0, &mut ev));
    assert_eq!(ev, vec![FloatEvent::RefreshLine(2.0)]);
    let mut ev = Vec::new();
    assert!(add_floating_text(true, 20.0, None, true, 5, 2.0, &mut ev));
    assert!(ev.contains(&FloatEvent::AppendLine));
    let mut ev = Vec::new();
    assert!(!add_floating_text(false, 20.0, None, true, 5, 2.0, &mut ev));
    assert_eq!(zprop_flags(0xffff), 0xdfff | 1);
}

fn slots() -> [Slot; 200] {
    std::array::from_fn(|_| Slot::default())
}

#[test]
fn bnd_slot_full() {
    let mut s = slots();
    for slot in s.iter_mut() {
        slot.justify = 1;
        slot.x = -1.0;
    }
    let req = PrintRequest { kind: 1, slot: 0, font: 1, line: 0, text: "hi".into(), x: 5.0, y: 5.0, justify: 9, duration: 1.0, color: 0 };
    let seams = FlushSeams { has_root: true, default_font: 1, wide_screen: false, create_ok: true };
    assert!(!flush_prints(&mut s, &[req], &seams, &|_, _, _| {}));
}

#[test]
fn flush_kind1_creates() {
    let mut s = slots();
    let req = PrintRequest { kind: 1, slot: 0, font: 1, line: 0, text: "hi".into(), x: 5.0, y: 6.0, justify: 9, duration: 2.0, color: 3 };
    let seams = FlushSeams { has_root: true, default_font: 1, wide_screen: false, create_ok: true };
    assert!(flush_prints(&mut s, &[req], &seams, &|_, _, _| {}));
    assert!(s[0].node);
    assert_eq!(s[0].justify, 9);
    assert_eq!(s[0].text, "hi");
}

#[test]
fn bnd_line_skip() {
    let mut s = slots();
    let req = PrintRequest { kind: 1, slot: 0, font: 1, line: 2, text: "one\ntwo\nthree".into(), x: 5.0, y: 6.0, justify: 9, duration: 2.0, color: 3 };
    let seams = FlushSeams { has_root: true, default_font: 1, wide_screen: false, create_ok: true };
    assert!(flush_prints(&mut s, &[req], &seams, &|_, _, _| {}));
    assert_eq!(s[0].text, "two");
    // line beyond the text -> canon returns without clearing the queue
    let mut s = slots();
    let req2 = PrintRequest { kind: 1, slot: 0, font: 1, line: 9, text: "one\ntwo".into(), x: 5.0, y: 6.0, justify: 9, duration: 2.0, color: 3 };
    assert!(!flush_prints(&mut s, &[req2], &seams, &|_, _, _| {}));
}

#[test]
fn font_stats_and_tex_count() {
    let mut glyphs = [GlyphStat { spacing: 0.0, width: 0.0 }; 256];
    glyphs[0] = GlyphStat { spacing: 2.0, width: 10.0 };
    glyphs[1] = GlyphStat { spacing: 12.0, width: 4.0 };
    let stats = compute_font_stats(5.0, &glyphs, 2, &[true, true]).unwrap();
    assert_eq!(stats.height, 13.0);
    assert_eq!(stats.max_width, 10.0);
    assert_eq!(stats.drop, -8.0);
    assert_eq!(stats.f085c, 2.0);
    assert_eq!(compute_font_stats(5.0, &glyphs, 9, &[true; 9]), Err(LoadError::TooManyTextures(9)));
    assert!(compute_font_stats(5.0, &glyphs, 8, &[true; 8]).is_ok());
}

fn wrap_seams<'a>(glyph: &'a dyn Fn(u8) -> GlyphMetric, entity: &'a dyn Fn(&str, bool) -> Option<Vec<u8>>) -> WrapSeams<'a> {
    WrapSeams { glyph, line_height: 10.0, padding: 2.0, entity, icon_widths: &[] }
}

fn glyph_uniform(_c: u8) -> GlyphMetric {
    GlyphMetric { spacing: 0.0, width: 10.0, height: 7.0 }
}

#[test]
fn bnd_tab_stops() {
    let entity = |_: &str, _: bool| None;
    let mut info = WrapInfo { width: 10000, height: 0, last_line: 0, first_line: 0, newline: b'\n', length: 0, line_widths: vec![], text: vec![] };
    layout_text(Some(b"a\tb"), &mut info, &wrap_seams(&glyph_uniform, &entity));
    // 'a' width 10, tab -> (10/75+1)*75 = 75, 'b' -> 85
    assert_eq!(info.line_widths.last().copied(), Some(85));
}

#[test]
fn bnd_wrap_text_eq_over() {
    let entity = |_: &str, _: bool| None;
    let mut info = WrapInfo { width: 30, height: 0, last_line: 0, first_line: 0, newline: b'\n', length: 0, line_widths: vec![], text: vec![] };
    layout_text(Some(b"aa bb"), &mut info, &wrap_seams(&glyph_uniform, &entity));
    // widths: a=10,a=20,space=30 (not >30, no break), b=40>30 -> break at space
    assert_eq!(info.last_line, 2);
    assert_eq!(info.line_widths[0], 20);
}

#[test]
fn wrap_empty_becomes_space() {
    let entity = |_: &str, _: bool| None;
    let mut info = WrapInfo { width: 100, height: 0, last_line: 0, first_line: 0, newline: b'\n', length: 0, line_widths: vec![], text: vec![] };
    layout_text(Some(b""), &mut info, &wrap_seams(&glyph_uniform, &entity));
    assert_eq!(info.text, vec![b' ']);
    assert_eq!(info.height, 7);
    assert_eq!(info.last_line, 1);
}

#[test]
fn bnd_enum_result() {
    assert_eq!(remap_query_result(0), 0);
    assert_eq!(remap_query_result(-5), -5);
    assert!(remap_query_result(1) < 0);
}

#[test]
fn scan_records_groups() {
    let mut ev = Vec::new();
    let records = scan_resources(
        0, 0, 1,
        &[vec!["file_a".to_string(), "1/2/2003/3/4/5".to_string(), "7".to_string()]],
        &[vec![]],
        &|_| "root".to_string(),
        "txt",
        &mut ev,
    );
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].time_parts, [1, 2, 2003, 3, 4, 5]);
    assert_eq!(records[0].flags, 7);
}

#[test]
fn bnd_hr_remap() {
    assert_eq!(remap_mouse_hr(0x80070057u32 as i32), 1);
    assert_eq!(remap_mouse_hr(0x80070015u32 as i32), 1);
    assert_eq!(remap_mouse_hr(0), 0);
    assert_eq!(remap_mouse_hr(42), 42);
}

#[test]
fn input_init_flags() {
    let seams = InputSeams {
        flag_enabled: false, flag_coop: true, flag_mouse_extra: true,
        create_keyboard_ok: true, create_mouse_ok: true, mouse_hr: 0,
        registry_sensitivity: Some("11".into()), swap_result: 1, double_click: 500,
    };
    let st = init_input_devices(&seams);
    assert_eq!(st.flags, 4 | 2 | 8);
    assert_eq!(st.coop_keyboard, 0x16);
    assert_eq!(st.coop_mouse, 6);
    assert_eq!(st.sensitivity, 11);
    assert_eq!(st.prop_data, 0x20);
}

#[test]
fn bnd_atlas_cache() {
    let cache = vec![AtlasEntry { definition: "d1".into(), image: "im.png".into(), texture: "t.dds".into(), rect: [1.0, 2.0, 11.0, 22.0] }];
    let out = atlas_lookup(Some("d1"), Some("path\\im.png"), true, true, &cache, None);
    assert_eq!(out.texture.as_deref(), Some("t.dds"));
    assert_eq!(out.bounds, Some([1.0, 11.0, 2.0, 22.0]));
    // definition-only hit: no file parse
    let out2 = atlas_lookup(Some("d1"), Some("other.png"), true, true, &cache, None);
    assert_eq!(out2.texture, None);
    assert!(out2.parsed_entries.is_empty());
}

#[test]
fn atlas_file_parse() {
    let lines = vec!["im.png tex.dds x x 1 2 x 10 20".to_string()];
    let out = atlas_lookup(Some("dir\\def.txt"), Some("im.png"), true, true, &[], Some(&lines));
    assert_eq!(out.parsed_entries.len(), 1);
    let e = &out.parsed_entries[0];
    assert_eq!(e.texture, "dir\\tex.dds");
    assert_eq!(e.rect, [1.0, 2.0, 11.0, 22.0]);
    assert_eq!(out.bounds, Some([1.0, 11.0, 2.0, 22.0]));
}

#[test]
fn bnd_color_len() {
    assert_eq!(parse_hex_color("FF8000"), Some((255, 128, 0)));
    assert_eq!(parse_hex_color("FF800"), None);
    assert_eq!(parse_hex_color("FF80000"), None);
    assert_eq!(hex_channel('G', '0'), 255); // (16<<4)+0 = 256 clamped to 255
}

#[test]
fn text_tile_params_defaults() {
    let p = text_tile_params(&|id| match id { 0xfa2 => 5.0, 0xfb9 => 3.0, 0xfbe => 1.0, 0xfa9 => 255.0, _ => 0.0 }, &|v| v, 1920);
    assert_eq!(p.k_pos, -5.0);
    assert_eq!(p.max_x, 1920);
    assert_eq!(p.max_lines, i32::MAX);
    assert_eq!(p.entry, 2);
    assert_eq!(p.color, 1.0);
    assert_eq!(multibyte_extent(0), i32::MAX);
    assert_eq!(multibyte_extent(7), 7);
}

#[test]
fn bnd_percent() {
    assert_eq!(percent_size(0.0, 200.0, 100.0, 2.0, false, 999.0), Some((200.0, 100.0)));
    assert_eq!(percent_size(50.0, 200.0, 100.0, 2.0, true, 999.0), Some((50.0, 25.0)));
    assert_eq!(percent_size(-1.0, 200.0, 100.0, 2.0, false, 999.0), None);
    assert_eq!(percent_size(999.0, 200.0, 100.0, 2.0, true, 999.0), Some((100.0, 50.0)));
}

#[test]
fn uv_math() {
    let uv = compute_uvs(50.0, 25.0, 10.0, 5.0, 200.0, 100.0);
    assert_eq!(uv[0], [0.05, 0.05]);
    assert_eq!(uv[3], [0.3, 0.3]);
    assert_eq!(apply_atlas_uv(0.5, 0.5, [10.0, 20.0, 110.0, 220.0]), Some((60.0, 120.0, 100.0, 200.0)));
    assert_eq!(apply_atlas_uv(0.5, 0.5, [10.0, 20.0, 10.0, 220.0]), None);
}

#[test]
fn refresh_section_order() {
    assert_eq!(refresh_sections(0), Vec::<u32>::new());
    assert_eq!(refresh_sections(0x3ff), vec![2, 4, 0, 0x20, 0x10, 0x40, 1, 0x200, 0x80, 0x100, 8]);
    assert_eq!(refresh_end(true, 0x3ff), "finalize");
    assert_eq!(refresh_end(true, 0), "counter-increment");
    assert_eq!(refresh_end(false, 0x3ff), "counter-increment");
}
