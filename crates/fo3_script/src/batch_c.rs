//! Batch C: 0x00518470, 0x00514560, 0x00517360, 0x00519840, 0x00511e90,
//! 0x005157c0, 0x0051a6b0, 0x00510330, 0x00514b70, 0x005174c0, 0x00509ab0,
//! 0x0051cec0, 0x0051e710, 0x0050f020, 0x00511370, 0x0050bee0, 0x0050ed80,
//! 0x0050f0a0, 0x005154e0, 0x00503480.
pub type Log = Vec<String>;
fn log_if(on: bool, log: &mut Log, msg: String) { if on { log.push(msg); } }

// 00518470
pub fn copy_list_18470(dst: &mut Vec<Option<u32>>, dst_exists: bool, src: Option<&[Option<u32>]>, clear: &mut dyn FnMut()) {
    if dst_exists { clear(); dst.clear(); }
    let src = match src { Some(s) => s, None => return };
    if src.is_empty() { return; }
    let first = &src[0];
    if src.len() == 1 && first.is_none() { return; }
    // canon checks (!from->next && !from->item) on head node only
    if src.len() == 1 && first.is_none() { return; }
    for node in src {
        match node { None => break, Some(item) => dst.push(Some(*item)) }
    }
}

// 00514560
pub fn eval_14560(target: Option<(bool, Option<&dyn Fn(u32) -> i32>)>, form: Option<(bool, u32, Vec<u32>)>, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    *out = 0.0;
    let (is_container, changes) = match target { Some(t) => t, None => { log_if(debug, log, "Calling Reference is not a Container Object".into()); return true; } };
    if !is_container { log_if(debug, log, "Calling Reference is not a Container Object".into()); return true; }
    if let (Some(count), Some((is_item, ty, list))) = (changes, &form) {
        if *is_item { *out = (count(0) as f64).abs(); }
        else if *ty == 0x55 { for e in list { *out += (count(*e) as f64).abs(); } }
    }
    log_if(debug, log, format!("GetItemCount >> {out:.2}"));
    true
}

// 00517360: returns true when DIFFERENT (canon semantics)
#[derive(Clone, PartialEq, Debug)]
pub struct ScriptCmp { pub byte_count: u32, pub ref_id: u32, pub compiled: u32, pub bytecode: Vec<u8>, pub source: Option<String>, pub refs: Vec<Option<u32>> }
pub fn script_differs_17360(a: &ScriptCmp, other: Option<&ScriptCmp>) -> bool {
    let o = match other { Some(o) => o, None => return true };
    if a.byte_count != o.byte_count { return true; }
    if a.ref_id != o.ref_id { return true; }
    if a.compiled != o.compiled { return true; }
    let n = a.byte_count as usize;
    for i in 0..n { if a.bytecode[i] != o.bytecode[i] { return true; } }
    match (&a.source, &o.source) {
        (Some(x), Some(y)) => { if x.len() != y.len() || x != y { return true; } }
        (None, None) => {}
        _ => return true,
    }
    let mut i = 0;
    while i < a.refs.len() && i < o.refs.len() {
        if let (Some(r), Some(l)) = (o.refs[i], a.refs[i]) { if r != l { return true; } }
        i += 1;
    }
    false
}

// 00519840
#[derive(Default)]
pub struct Owner9840 { pub ops: Vec<String> }
pub fn set_input_19840(o: &mut Owner9840, input_len: usize, check_ok: bool, set_flag_c: bool) {
    o.ops.push("reset".into());
    if input_len == 0 { o.ops.push("setFirst:true".into()); return; }
    if check_ok {
        o.ops.push("text".into()); o.ops.push("copyFields".into()); o.ops.push("apply".into()); o.ops.push("post1".into()); o.ops.push("post2".into());
        if set_flag_c { o.ops.push("copySecond".into()); o.ops.push("copyFirst".into()); }
        o.ops.push("setFirst:false".into()); o.ops.push("setSecond:true".into());
    }
}

// 00511e90
pub fn eval_11e90(obj: Option<(bool, bool)>, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((vf, unk141)) = obj { if vf && unk141 { *result = 1.0; } }
    log_if(debug, log, format!(">> {result}"));
    true
}

// 005157c0
pub fn eval_157c0(actor: Option<(bool, bool)>, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((valid, extra_nonempty)) = actor { if valid { if extra_nonempty { *result = 1.0; } log_if(debug, log, format!(">> {result}")); } }
    true
}

// 0051a6b0
pub struct VarEntry { pub name: String, pub unk10: bool, pub unk00: u32 }
// canon character-class predicate (address in MAPPING.md) is unidentified -> seam parameter is_special
#[allow(clippy::too_many_arguments)]
pub fn resolve_token_a6b0(text: &str, form: Option<(bool, u32, Option<u32>, u32)>, reference_present: bool, vars: &[VarEntry], fallback: Option<u32>, global_ok: bool, is_special: &dyn Fn(u8) -> bool, local: &mut u32, ty: &mut u8) -> bool {
    // form: (is_ref, form_ty, lookup_present, lookup_type_result)
    if let Some((is_ref, form_ty, lookup, lookup_ty)) = form {
        if !is_ref && form_ty != 0x47 { *local = 0; return false; }
        if lookup.is_none() { *local = 0; return false; }
        *ty = lookup_ty as u8;
        if *ty != 0 { return true; }
        *local = 0; return false;
    }
    if reference_present { *local = 0; *ty = 0; return false; }
    let len = text.len();
    *local = 0;
    for var in vars {
        if var.name.len() >= len && var.name[..len].eq_ignore_ascii_case(text) {
            let c = var.name.as_bytes().get(len).copied().unwrap_or(0);
            if !is_special(c) && c != b'-' && c != b'_' {
                *ty = if var.unk10 { b's' } else { b'f' };
                *local = var.unk00;
                return true;
            }
        }
    }
    if let Some(ft) = fallback { *ty = ft as u8; if *ty != 0 { return true; } }
    if global_ok { *ty = b'G'; *local = 0; return true; }
    *ty = 0; *local = 0; false
}

// 00510330
pub fn eval_10330(obj: Option<Option<i32>>, gender: i32, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some(Some(g)) = obj { if g == gender { *result = 1.0; } }
    log_if(debug, log, format!(">> {result:.2}"));
    true
}

// 00514b70
pub fn eval_14b70(present: Option<(bool, u32, &[u32])>, player: u32, debug: bool, log: &mut Log, name: Option<&str>, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((is_player_ref, ty, list)) = present {
        if is_player_ref { *result = 1.0; } // canon also requires player seam == ref; caller folds that into is_player_ref
        else if ty == 0x55 { for v in list { if *v == player { *result = 1.0; break; } } }
    }
    log_if(debug, log, format!("GetIsUsedItem '{}' >> {result:.2}", name.unwrap_or("UNKNOWN")));
    true
}

// 005174c0
pub fn map_lookup_174c0(entries: &[Option<(u32, u32)>], key: u32, log: &mut Log) -> Option<u32> {
    for e in entries {
        match e { None => break, Some((k, v)) => { if *k == key { return Some(*v); } } }
    }
    log.push(format!("missing:{key}"));
    None
}

// 00509ab0
pub fn resolve_impacts_9ab0(deleted: bool, slots: &mut [u32; 12], resolve: &mut dyn FnMut(&mut u32), lookup: &mut dyn FnMut(u32) -> Option<u32>, log: &mut Log, marks: &mut Vec<i32>) {
    if deleted { return; }
    for i in 0..12 {
        let mut id = slots[i];
        if id != 0 { resolve(&mut id); match lookup(id) { Some(v) => slots[i] = v, None => { slots[i] = 0; log.push(format!("missing:{id:08x}")); } } }
    }
    marks.push(1);
}

// 0051cec0
pub struct CompileState { pub offset: usize, pub line: u32, pub error: i32, pub name: String }
pub struct WordInfo { pub reference: u32, pub ty: u8, pub opcode: u32, pub text: String, pub cursor: usize }
pub fn compile_line_cec0(st: &mut CompileState, input_len: usize, compiler: i32, read_line: &mut dyn FnMut(&mut i32) -> i32, parse: &mut dyn FnMut(bool, bool) -> Option<WordInfo>, parse_name: &mut dyn FnMut() -> Option<WordInfo>, push: &mut dyn FnMut(u32), errors: &mut Log) -> u32 {
    if st.offset >= input_len { return 65535; }
    let mut line_error: i32 = 0;
    let number = st.line + 1;
    let consumed = read_line(&mut line_error);
    if consumed == 0 { st.error = line_error; return 65535; }
    st.offset += consumed as usize;
    let word = match parse(true, true) { Some(w) => w, None => { errors.push("parse".into()); return 65535; } };
    let reference = word.reference;
    let mut valid = word.ty == b'X';
    if valid {
        if word.opcode >= 256 && word.opcode < 460 && compiler != 1 { valid = false; errors.push("console-only".into()); }
    } else { st.line += 1; errors.push("notfound".into()); st.error = 13; }
    if valid {
        let code = word.opcode;
        let _ = reference;
        st.line = number;
        if code == 29 {
            match parse_name() { Some(n) => st.name = n.text, None => { errors.push("noname".into()); st.error = 1; return 65535; } }
        }
        if (code == 22 || code == 24) && word.cursor >= word.text.len() { errors.push("nocond".into()); st.error = 6; return 65535; }
        push(code);
        return code;
    }
    65535
}

// 0051e710
pub fn run_parsed_e710(parse_ok: bool, a: i32, b: i32, ctx: Option<&mut Vec<[i32; 10]>>) -> bool {
    if !parse_ok { return false; }
    if let Some(c) = ctx { c.push([a, 0, b, 0, 1, 0, 0, 0, 1, 0]); }
    true
}

// 0050f020 (canon does not zero result first)
pub fn eval_f020(present_actor: Option<f64>, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    if let Some(v) = present_actor { *result = v; log_if(debug, log, format!(">> {v:.2}")); }
    true
}

// 00511370
pub fn eval_11370(a: Option<bool>, b_ty: Option<u32>, mode: i32, check: &mut dyn FnMut(i32) -> bool, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    *out = 0.0;
    let p = matches!(b_ty, Some(t) if (0x3a..=0x40).contains(&t));
    if let Some(true) = a { if p { let m = if (-1..5).contains(&mode) && mode > -1 { mode } else { -1 }; if check(m) { *out = 1.0; } } }
    log_if(debug, log, format!(">> {out:.2}"));
    true
}

// 0050bee0
pub fn init_music_bee0(initialized: bool, sound: &str, list_count: usize, rng: &mut dyn FnMut(usize) -> usize, out_sound: &mut String, selected: &mut usize, marks: &mut Vec<bool>) {
    if initialized { return; }
    if sound.len() > 2 {
        if sound.ends_with('\\') { *out_sound = format!("DIR:{sound}"); } else { *out_sound = format!("FULL:{sound}"); }
    }
    *selected = if list_count == 0 { 0 } else { rng(list_count - 1) };
    marks.push(true);
}

// 0050ed80 / 0050ee00 (ee00 multiplies by seam constant)
pub fn eval_pos_ed80(node: Option<[f32; 3]>, axis: u8, scale: f32, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    if let Some(v) = node {
        match axis { b'X' => *out = (v[0] * scale) as f64, b'Y' => *out = (v[1] * scale) as f64, b'Z' => *out = (v[2] * scale) as f64, _ => {} }
        log_if(debug, log, format!("{} >> {out:.2}", axis as char));
    }
    true
}

// 0050f0a0
pub fn eval_f0a0(present_actor: Option<(u32, f64, f64)>, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    // tuple: (word08, inline_value, owner_value); bit11 selects owner value
    if let Some((word08, inline, owner)) = present_actor {
        let bit = (word08 >> 11) & 1;
        *out = if bit == 0 { inline } else { owner };
        log_if(debug, log, format!(">> {out:.2}"));
    }
    true
}

// 005154e0
pub fn eval_154e0(present: Option<(bool, bool, u32)>, player: u32, combat_result: f64, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    let mut found: Option<u32> = None;
    if let Some((v64, unk_f8, id)) = present { if v64 { found = Some(id); if unk_f8 { *result = 1.0; } } }
    if found == Some(player) { *result = combat_result; }
    log_if(debug, log, format!("combat:{result}"));
    true
}

// 00503480
#[derive(Clone, Default, PartialEq, Debug)]
pub struct WorldCopy { pub flags: u32, pub parent_flags: u32, pub parent: u32, pub zone: u32, pub climate: u32, pub image: u32, pub data: Option<Vec<u8>>, pub water: u32, pub lod_water: u32, pub height: f32, pub land_height: f32, pub water_height: f32, pub unk: [u32; 7], pub music: u32, pub cells: Vec<(u32, u32)>, pub arr_d4: Vec<u8>, pub arr_e0: Vec<u8> }
pub fn copy_world_3480(dst: &mut WorldCopy, src: Option<&WorldCopy>, base: &mut dyn FnMut()) {
    let s = match src { Some(s) => s, None => return };
    base();
    dst.flags = s.flags; dst.parent_flags = s.parent_flags; dst.parent = s.parent; dst.zone = s.zone;
    dst.climate = s.climate; dst.image = s.image;
    match (&s.data, &dst.data) { (Some(d), _) => dst.data = Some(d.clone()), (None, _) => dst.data = None }
    dst.water = s.water; dst.lod_water = s.lod_water;
    dst.height = s.height; dst.land_height = s.land_height; dst.water_height = s.water_height;
    dst.unk = s.unk; dst.music = s.music;
    dst.cells = s.cells.clone(); dst.arr_d4 = s.arr_d4.clone(); dst.arr_e0 = s.arr_e0.clone();
}
