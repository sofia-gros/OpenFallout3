//! Batch B: simple condition evaluators + misc. 0x00512f50, 0x0051dd00,
//! 0x0050f130, 0x00501cf0, 0x005135e0, 0x00512570, 0x00514c10, 0x00507b80,
//! 0x00514ca0, 0x00518520, 0x00519fb0, 0x00507ad0, 0x0050d160, 0x00511490,
//! 0x00512890, 0x00510880.
pub type Log = Vec<String>;
fn log_if(on: bool, log: &mut Log, msg: String) { if on { log.push(msg); } }

// 00512f50
pub fn eval_12f50(obj: Option<(bool, bool)>, out: &mut f64) -> bool { *out = 0.0; if let Some((v64, chk)) = obj { if v64 && chk { *out = 1.0; } } true }

// 0051dd00
#[derive(Default, Clone, PartialEq, Debug)]
pub struct ScriptHead { pub last_id: u32, pub num_refs: u32, pub data_len: u32, pub var_count: u32, pub flags: u32, pub name: String, pub text: u32 }
#[derive(Default, Clone, PartialEq, Debug)]
pub struct CompileBuf { pub runtime_mode: u32, pub partial: u32, pub current: Option<ScriptHead>, pub script_name: String, pub script_text: u32, pub refs_copied: bool }
pub fn compile_host_dd00(script: &ScriptHead, refr_script: Option<&ScriptHead>, mode: u32, guard: &mut bool, mode_names: &[String], compile: &mut dyn FnMut(&CompileBuf) -> bool) -> bool {
    let mut buf = CompileBuf { runtime_mode: mode, partial: 1, ..Default::default() };
    if let Some(cs) = refr_script { buf.current = Some(cs.clone()); buf.refs_copied = true; } else { buf.current = Some(script.clone()); }
    let mut have_name = false;
    if mode != 1 && !*guard {
        *guard = true;
        let name = buf.current.as_ref().unwrap().name.clone();
        *guard = false;
        if !name.is_empty() { buf.script_name = name; have_name = true; }
    }
    if !have_name { buf.script_name = mode_names[mode as usize].clone(); }
    buf.script_text = script.text;
    compile(&buf)
}

// 0050f130
pub fn eval_f130(obj: Option<(bool, f64)>, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    let (valid, value) = match obj { Some(v) => v, None => return true };
    if !valid { return true; }
    *out = value;
    log_if(debug, log, format!("GetFatiguePercentage >> {value:.2}"));
    true
}

// 00501cf0
pub fn world_name_01cf0(has_parent: bool, parent_name: Option<&str>, value28: Option<&str>, empty: &str) -> String {
    if has_parent { if let Some(p) = parent_name { return p.to_string(); } }
    // canon: both parent-flag branches yield value28
    value28.unwrap_or(empty).to_string()
}

// 005135e0
pub fn eval_135e0(present_v64: Option<bool>, teammate: bool, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    *out = 0.0;
    if let Some(true) = present_v64 { if teammate { *out = 1.0; } log_if(debug, log, format!("Player teammate  >> {}", *out as i32)); }
    true
}

// 00512570
pub fn eval_12570(is_actor: Option<bool>, check: bool, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    let actor = matches!(is_actor, Some(true));
    if actor && check { *result = 1.0; }
    if debug { log.push(if *result != 0.0 { "yes".into() } else { "no".into() }); }
    true
}

// 00514c10
pub fn eval_14c10(actor: Option<(bool, i32)>, debug: bool, log: &mut Log, name: &str, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((v40, unk_fc)) = actor { if v40 { if unk_fc == 3 { *result = 1.0; } log_if(debug, log, format!("{name} is {}unconscious", if *result != 0.0 { "" } else { "not " })); } }
    true
}

// 00507b80 constructor
#[derive(Default, PartialEq, Debug)]
pub struct Obj7b80 { pub a04: i32, pub d20: f32, pub d18: f32, pub d1c: f32, pub d08: i32, pub d0c: i32, pub d10: i32, pub d14: i32, pub d24: f32, pub d28: f32, pub d2c: f32, pub cleared: Vec<u8>, pub unk68: i32, pub unk74: i32, pub unk75: u8 }
pub fn construct_7b80() -> Obj7b80 {
    let mut o = Obj7b80::default();
    o.a04 = 0x5b; o.d20 = 1.0; o.d18 = 0.0; o.d1c = 0.0; o.d08 = 2; o.d0c = 2; o.d10 = 0; o.d14 = 3; o.d24 = 0.0; o.d28 = 0.0; o.d2c = 0.0;
    o.cleared = vec![0x60, 0x64, 0x6c]; o.unk68 = 0; o.cleared.push(0x70); o.unk74 = -1; o.unk75 = 0; o
}

// 00514ca0
pub fn eval_14ca0(obj: Option<(bool, i32)>, debug: bool, log: &mut Log, name: &str, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((is_actor, life)) = obj { if is_actor { if life == 5 { *result = 1.0; } log_if(debug, log, format!("{name} is {}restrained", if *result != 0.0 { "" } else { "not " })); } }
    true
}

// 00518520
#[derive(Default)]
pub struct WriteBuf { pub ops: Vec<String>, pub patched: Option<(i32, i32)> }
pub fn save_18520(vals: &[(u32, f64)], owner_forms: &[u32], extra: Option<f64>, flag_check: bool, buf: &mut WriteBuf) {
    let mut count: i32 = 0; let pos: i32 = 0;
    for (id, value) in vals {
        if *value == 0.0 { continue; }
        if owner_forms.contains(id) {
            buf.ops.push(format!("u32:{:08x}", id | 0x8000_0000));
            buf.ops.push(format!("i32:{}", (*value).to_bits() as u32 as i32));
        } else {
            buf.ops.push(format!("u32:{id:08x}"));
            buf.ops.push(format!("f64:{value}"));
        }
        count += 1;
    }
    buf.patched = Some((count, pos));
    buf.ops.push(format!("bool:{}", extra.is_some()));
    if let Some(e) = extra { buf.ops.push(format!("f64:{e}")); }
    buf.ops.push(format!("bool:{flag_check}"));
}

// 00519fb0
pub struct LineBuf { pub line: Vec<u8>, pub size: usize, pub value_before: u32, pub trailing: u32 }
pub fn read_line_9fb0(input: &[u8], buf: &mut LineBuf, error: &mut dyn FnMut()) -> i32 {
    let mut offset: i32 = 0; let mut skip = true;
    let get = |i: i32| -> u8 { input.get(i as usize).copied().unwrap_or(0) };
    // canon end-of-line block (cases ';' fallthrough, '\r' fallthrough, 0):
    // returns Some(ret) when canon returns, None to continue scanning.
    macro_rules! eol { ($c:expr) => {{
        let c: u8 = $c;
        if !skip {
            while buf.size > 0 && (buf.line[buf.size - 1] == b' ' || buf.line[buf.size - 1] == b'\t') { buf.size -= 1; }
            if buf.size > 0 { buf.line.truncate(buf.size); return offset; }
        } else if c == 0 { return 0; }
        buf.value_before += 1; buf.size = 0; buf.line.clear();
    }}}
    loop {
        let mut c = get(offset); offset += 1;
        match c {
            b';' => { while c != 0 && c != b'\n' { c = get(offset); offset += 1; }
                if c != 0 && get(offset) == b'\n' { offset += 1; }
                eol!(c);
            }
            b'\r' => { if get(offset) == b'\n' { offset += 1; } eol!(c); }
            0 => { eol!(c); }
            _ => {
                if buf.size + 1 >= 0x200 { error(); buf.trailing = 0x10; return 0; }
                if c.is_ascii_alphanumeric() || c == b'"' { skip = false; }
                if !skip { if buf.line.len() <= buf.size { buf.line.resize(buf.size + 1, 0); } buf.line[buf.size] = c; buf.size += 1; }
            }
        }
    }
}

// 00507ad0
pub fn tick_07ad0(blocked: bool, value: &mut f32, seam_a: f32, seam_b: f32, log: &mut Log, name: &str, marks: &mut Vec<i32>) {
    if !blocked {
        if *value < seam_a { log.push(name.to_string()); *value = seam_b; }
        marks.push(1);
    }
}

// 0050d160
pub fn clone_texture_set(paths: &[Option<String>], prefix: &str) -> Vec<Option<String>> {
    let mut out: Vec<Option<String>> = vec![None; 6];
    for i in 0..6 { if let Some(p) = &paths[i] { if !p.is_empty() { out[i] = Some(format!("{prefix}{p}")); } } }
    out
}

// 00511490
pub fn eval_11490(a: Option<(bool, bool)>, target_check: Option<bool>, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    *out = 0.0;
    let mut talking = false;
    match a { Some((v64, chk)) if v64 => talking = chk, _ => { if let Some(t) = target_check { talking = t; } } }
    if talking { *out = 1.0; }
    log_if(debug, log, format!("Talking >> {out:.2}"));
    true
}

// 00512890
pub fn eval_12890(actor: Option<(bool, bool, u32)>, tls_val: u32, tls_on: bool, log: &mut Log, name: &str, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((v100, v218, unk1c)) = actor { if v100 && v218 { if unk1c != 0 && unk1c == tls_val { *result = 1.0; } log_if(tls_on, log, format!("{name}:{}", *result != 0.0)); } }
    true
}

// 00510880
pub fn eval_10880(script: Option<(bool, i32)>, form_ty: Option<u32>, is_global: bool, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = -1.0;
    let (v64, calc) = match script { Some(s) => s, None => return true };
    if !v64 { return true; }
    if form_ty == Some(8) { *result = calc as f64; let _ = is_global; }
    log_if(debug, log, format!("GetFactionRank >> {result:.2}"));
    true
}

// 00511c30
pub fn eval_11c30(present: Option<(bool, Option<u32>, Option<u32>)>, form: Option<u32>, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    // present: (v100, package_form, sub_override); canon: p = ref.package(); if p && p.check() { sub = ref+0x40; if sub.get() { p = sub.get() } }
    *result = 0.0;
    let valid_ref = present;
    let valid_form = match form { Some(f) if f == 0x49 => Some(f), _ => None };
    if let (Some((v100, pkg, sub)), Some(vf)) = (valid_ref, valid_form) {
        if v100 {
            let mut p = pkg;
            if let Some(pp) = pkg { let _ = pp; if sub.is_some() { p = sub; } }
            if p == Some(vf) { *result = 1.0; }
        }
    }
    log_if(debug, log, format!("GetIsCurrentPackage >> {result:.2}"));
    true
}

// 00513b90
pub fn eval_13b90(actor: Option<(bool, bool)>, global_present: bool, debug: bool, log: &mut Log, name: &str, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((test_ok, has_effect)) = actor {
        if test_ok && global_present {
            if has_effect { *result = 1.0; }
            log_if(debug, log, format!("{name}:{result}"));
        }
    }
    true
}
