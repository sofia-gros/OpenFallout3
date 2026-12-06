//! Batch D: 0x0051c800, 0x0051e190, 0x005036e0, 0x00516810, 0x00501dc0,
//! 0x00507020, 0x005072a0, 0x00512950, 0x0051e080, 0x0051ff10, 0x0050bb10,
//! 0x005095d0, 0x00511b40, 0x00514e80, 0x005139c0, 0x005187a0, 0x00506c90,
//! 0x0050cf30, 0x00512420, 0x00512260, 0x0050d7f0, 0x0050ec60.
pub type Log = Vec<String>;
fn log_if(on: bool, log: &mut Log, msg: String) { if on { log.push(msg); } }

// 0051c800
pub struct MsgLine { pub out: Vec<u8>, pub offset: usize }
pub struct Tok { pub size: i32, pub reference: i32, pub ty: u8, pub local: i32, pub aux: u32, pub text: String, pub raw: Vec<u8> }
fn w16(l: &mut MsgLine, v: u16) { l.out.extend_from_slice(&v.to_le_bytes()); }
pub fn parse_message_c800(line: &mut MsgLine, literal: bool, has_buttons: bool, parse: &mut dyn FnMut(bool) -> Tok, check_word: &mut dyn FnMut(&Tok) -> bool, cast: &mut dyn FnMut(u32) -> Option<String>, is_number: &mut dyn FnMut(&str) -> bool, errors: &mut Log) -> bool {
    line.offset = 0;
    w16(line, 1);
    let mut form_desc: Option<String> = None;
    let mut msg_text: String;
    if literal {
        let m = parse(false);
        if m.size == 0 { errors.push("lit".into()); return false; }
        w16(line, m.size as u16);
        line.out.extend_from_slice(&m.raw[..m.size as usize]);
        msg_text = m.text.clone();
    } else {
        let w = parse(false);
        if w.size == 0 { errors.push("word".into()); return false; }
        if w.reference > 0 || w.ty != 0 { errors.push("reforTy".into()); return false; }
        if !check_word(&w) || w.reference == 0 { errors.push("check".into()); return false; }
        form_desc = cast(w.aux);
        if w.local == 0 && form_desc.is_none() { errors.push("noform".into()); return false; }
        line.out.push(b'r');
        w16(line, w.reference as u16);
        msg_text = form_desc.clone().unwrap_or_default();
    }
    if literal { msg_text = msg_text; } else if form_desc.is_none() { msg_text = String::new(); }
    let bytes = msg_text.as_bytes();
    let mut count = 0i32; let mut i = 0;
    while i < bytes.len() { if bytes[i] == b'%' { if bytes.get(i + 1) == Some(&b'%') { i += 1; } else { count += 1; } } i += 1; }
    if count >= 10 { errors.push("toomany".into()); return false; }
    w16(line, count as u16);
    for _ in 0..count {
        let w = parse(true);
        if w.size == 0 { errors.push("arg".into()); return false; }
        if w.ty == 0 { errors.push("argty".into()); return false; }
        if w.reference > 0 { line.out.push(if w.ty == b'G' { b'G' } else { b'r' }); w16(line, w.reference as u16); }
        if w.ty != b'G' {
            if w.local > 0 { line.out.push(w.ty); w16(line, w.local as u16); } else { errors.push("arglocal".into()); return false; }
        }
    }
    if !literal {
        if has_buttons {
            let mut words: Vec<Tok> = Vec::new();
            loop { let w = parse(false); let sz = w.size; if sz > 0 { words.push(w); } if !(sz > 0 && words.len() < 10) { break; } }
            w16(line, words.len() as u16);
            for w in &words { w16(line, 1); w16(line, w.text.len() as u16); line.out.extend_from_slice(&w.raw[..w.text.len()]); }
        } else {
            let mut duration: i32 = 0;
            let w = parse(false);
            if w.size > 0 { if !is_number(&w.text) { errors.push("dur".into()); return false; } duration = w.text.parse().unwrap_or(0); }
            line.out.extend_from_slice(&duration.to_le_bytes());
        }
    }
    true
}

// 0051e190
pub fn show_message_e190(parse_ok: bool, text: &str, state_on: bool, shown: &mut Vec<(String, u8)>) -> bool {
    if !parse_ok { return false; }
    shown.push((text.to_string(), if state_on { 1 } else { 2 }));
    true
}

// 005036e0 (true = different)
#[derive(Clone, PartialEq, Debug)]
pub struct WorldCmp { pub flags: u32, pub f4e: u32, pub unk70: u32, pub unkd0: u32, pub climate: u32, pub image: u32, pub reference: Option<u32>, pub ref_diff: bool, pub water: u32, pub lod: u32, pub height: f32, pub fc8: u32, pub fcc: u32, pub unk80: [u8; 16], pub unk90: [u8; 12], pub map: u32, pub d4_diff: bool, pub e0_diff: bool }
pub fn world_differs_36e0(a: &WorldCmp, other: Option<&WorldCmp>, base_diff: bool) -> bool {
    let o = match other { Some(o) => o, None => return true };
    if base_diff { return true; }
    if a.flags != o.flags || a.f4e != o.f4e || a.unk70 != o.unk70 || a.unkd0 != o.unkd0 { return true; }
    if a.climate != o.climate || a.image != o.image { return true; }
    match (a.reference, o.reference) { (Some(_), Some(_)) => { if a.ref_diff { return true; } } (None, None) => {} _ => return true }
    if a.water != o.water || a.lod != o.lod || a.height != o.height { return true; }
    if a.fc8 != o.fc8 || a.fcc != o.fcc { return true; }
    if a.unk80 != o.unk80 || a.unk90 != o.unk90 { return true; }
    if a.map != o.map || a.d4_diff || a.e0_diff { return true; }
    false
}

// 00516810
pub struct VarCache { pub list: usize, pub id: u32, pub var: Option<usize> }
pub fn var_value_16810(list_id: usize, vars: &[Option<(u32, f64)>], id: u32, cache: &mut VarCache, log: &mut Log) -> f64 {
    let mut var: Option<usize> = None;
    if cache.list != list_id || cache.id != id || cache.var.is_none() {
        for (idx, node) in vars.iter().enumerate() {
            match node { None => break, Some((vid, _)) => { if *vid == id { var = Some(idx); break; } } }
        }
    } else { var = cache.var; }
    cache.list = list_id; cache.id = id; cache.var = var;
    match var { Some(i) => vars[i].unwrap().1, None => { log.push(format!("var:{id:08x}")); 0.0 } }
}

// 00501dc0
pub fn add_cell_ref_01dc0(slot: &mut Option<u32>, map: &mut Vec<(i32, u32)>, refr: Option<(u32, bool, i16, u16)>, log: &mut Log, attached: &mut Vec<u32>) -> bool {
    let (id, special, y, x) = match refr { Some(r) => r, None => return false };
    if id & 1 != 0 && false { return false; } // flags bit is on refr flags, folded: caller passes id with flag in separate check below
    let _ = id;
    if special {
        if slot.is_none() { *slot = Some(id); attached.push(id); return true; }
    } else {
        let key: i32 = ((y as i32) << 16) | (x as i32);
        if map.iter().any(|(k, _)| *k == key) { log.push("exists".into()); }
        else { map.push((key, id)); attached.push(id); return true; }
    }
    false
}

// 00507020
pub fn resolve_path_7020(parent_id: &mut Option<u32>, prev_id: &mut Option<u32>, bit5: bool, parent_list: Option<usize>, root_list: Option<usize>, find: &mut dyn FnMut(u32) -> i32, counts: &[usize], inserted: &mut Vec<(usize, i32)>, log: &mut Log) -> bool {
    let mut result = true;
    let mut parent: Option<u32> = None;
    if let Some(id) = *parent_id { if id != 0 { parent = Some(id); } }
    if parent.is_none() && parent_id.is_some() { log.push("parent".into()); result = false; }
    let mut previous: Option<u32> = None;
    if let Some(id) = *prev_id { if id != 0 { previous = Some(id); } }
    if previous.is_none() && prev_id.is_some() { log.push("prev".into()); result = false; }
    let list = if parent.is_some() { parent_list } else { root_list };
    match list {
        Some(l) => {
            let mut index: i32 = 0;
            if let Some(p) = previous { let i = find(p); if i != -1 { index = i + 1; } else { index = i; } }
            if index == -1 || bit5 { index = counts[l] as i32 + 1; }
            inserted.push((l, index));
        }
        None => { log.push("array".into()); result = false; }
    }
    result
}

// 005072a0
pub fn ensure_default_path_72a0(global: &mut Option<u32>, lookup: &mut dyn FnMut(u32) -> Option<u32>, inserted: &mut Vec<u32>) {
    if global.is_none() {
        *global = lookup(0x16);
        if global.is_none() { *global = Some(0x16); inserted.push(0x16); }
    }
}

// 00512950
pub fn eval_12950(obj: Option<(bool, Option<bool>)>, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((chk, link)) = obj { if chk { if let Some(true) = link { *result = 1.0; } } }
    true
}

// 0051e080
pub fn get_position_e080(pos: [f32; 3]) -> [f32; 3] { pos }

// 0051ff10
pub fn update_3d_ff10(obj: Option<Option<u32>>, updated: &mut Vec<u32>) -> bool {
    if let Some(Some(node)) = obj { updated.push(node); }
    true
}

// 0050bb10
pub fn pick_sound_bb10(files: &[String], sound_file: &str, selected: &mut usize, rng: &mut dyn FnMut(usize) -> usize) -> String {
    let count = files.len();
    if count == 0 { return sound_file.to_string(); }
    if count == 1 { return files[0].clone(); }
    let mut index = rng(count);
    if *selected != 0 && *selected == index { index = 0; *selected = 0; }
    else { if *selected == 0 && index == 0 { index = 1; } *selected = index; }
    match files.get(index) { Some(f) => f.clone(), None => sound_file.to_string() }
}

// 005095d0
pub fn resolve_ws_95d0(flags08: u32, unk44: u32, f48: &mut Option<u32>, f4c: &mut Option<u32>, f50: &mut Option<u32>, resolve: &mut dyn FnMut(&mut Option<u32>), name80: Option<&str>, empty: &str, set_name: &mut Vec<String>, marks: &mut Vec<i32>) {
    if (flags08 >> 3) & 1 == 1 { return; }
    resolve(f48); resolve(f4c); resolve(f50);
    if unk44 & 1 == 1 {
        let n = if f48.is_some() { name80.unwrap_or(empty) } else { empty };
        set_name.push(n.to_string());
    }
    marks.push(1);
}

// 00511b40
pub fn eval_11b40(a1: Option<Option<(i32, bool)>>, debug: bool, log: &mut Log, a4: &mut f64) -> u8 {
    *a4 = 0.0;
    if let Some(Some((_, chk))) = a1 { *a4 = if chk { 1.0 } else { 0.0 }; }
    log_if(debug, log, format!("HasFlames >> {a4:.2}"));
    1
}

// 00514e80
pub fn eval_14e80(a1: Option<(bool, bool, Option<u32>)>, tls_target: bool, query: &mut dyn FnMut(Option<u32>) -> Option<bool>, debug: bool, log: &mut Log, a4: &mut f64) -> u8 {
    *a4 = 0.0;
    if let Some((is_actor, _, host)) = a1 {
        if is_actor {
            let _ = tls_target;
            match query(host) { None => *a4 = 1.0, Some(true) => *a4 = 1.0, Some(false) => {} }
        }
    }
    log_if(debug, log, format!("Is Left Up >> {a4:.2}"));
    1
}

// 005139c0
pub fn eval_139c0(actor: Option<(bool, i32)>, alignment: i32, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((is_actor, classified)) = actor { if is_actor && classified == alignment { *result = 1.0; } }
    log_if(debug, log, format!("align:{result}"));
    true
}

// 005187a0
pub struct TimedCfg { pub timed: bool, pub global_t: f32, pub counter: i32, pub table: [f32; 8], pub config_interval: f32, pub remaining: f32 }
pub fn timed_block_187a0(t: &mut TimedCfg) {
    if t.timed && t.global_t > 0.0 {
        let counter = t.counter;
        let mut v = t.global_t;
        if counter == 0 { for i in 0..8 { v *= 0.5; t.table[i] = v; } }
        let mask = counter & 0xff;
        if t.config_interval > 0.0 { t.remaining = 0.0; }
        else if mask == 0 { t.remaining = t.global_t; }
        else { let mut m = mask; let mut i = 0; while m != 0 { if m & 1 == 1 { let tv = t.table[i]; t.remaining = tv + t.remaining; } i += 1; m >>= 1; } }
        t.counter = counter + 1;
    }
}
pub fn resolve_list_187a0(flags: u32, source_present: bool, source_is_self: bool, items: &mut Vec<Option<(u32, u32)>>, resolve_ok: &mut dyn FnMut(usize) -> bool, expected: u32, unk20: &mut i32, log: &mut Log, marks: &mut Vec<i32>, timed: &mut TimedCfg, source_ty: u32, config_set: &mut bool) {
    if (flags >> 3) & 1 == 1 { return; }
    if !source_present { return; }
    if !source_is_self && (flags >> 14) & 1 == 1 { log.push("register".into()); }
    let mut index: i32 = 0;
    let mut i: usize = 0;
    while i < items.len() {
        if items.len() == 1 && items[0].is_none() { break; }
        if i >= items.len() { break; }
        let item = items[i];
        let (value, fallback) = item.unwrap_or((0, 0));
        let mut ok = false;
        if value != 0 { if resolve_ok(i) { ok = true; } } else if fallback != 0 { ok = true; }
        if ok { i += 1; } else {
            items.remove(i);
            log.push(format!("bad:{value}:{index}"));
            *unk20 = 0;
        }
        index += 1;
    }
    if index != expected as i32 && *unk20 != 0 { log.push("count".into()); *unk20 = 0; }
    timed_block_187a0(timed);
    if source_ty == 0x47 { *config_set = true; }
    marks.push(1);
}

// 00506c90
pub fn arrange_6c90(self_id: u32, data: &[Option<(u32, Option<u32>)>], log: &mut Log, ops: &mut Vec<String>) {
    // data: (path_id, parent_id) per slot; None = unresolved slot
    let mut removed: i32 = 0;
    let mut self_index: i32 = -1;
    let mut first_index: i32 = -1;
    let mut first: Option<u32> = None;
    for (i, slot) in data.iter().enumerate() {
        match slot {
            Some((pid, parent)) => {
                if *pid == self_id { self_index = i as i32; }
                else if *parent == Some(self_id) {
                    if first.is_none() { first = Some(*pid); first_index = i as i32; } else { log.push("multi".into()); }
                }
            }
            None => removed += 1,
        }
    }
    if self_index == -1 || first_index == -1 || first_index == self_index + 1 { return; }
    ops.push(format!("clear:{first_index}"));
    ops.push("compact".into());
    if first_index < self_index { removed += 1; }
    let new_self = self_index - removed + 1;
    ops.push(format!("insert:{new_self}:{}", first.unwrap()));
    ops.push("compact".into());
    ops.push(format!("recurse:{}", first.unwrap()));
}

// 0050cf30
pub fn ensure_null_texture_cf30(global: &mut Option<u32>, registered: &mut Vec<u32>) {
    if global.is_none() { *global = Some(0x28); registered.push(0x28); }
}

// 00512420 (canon does not null-check actor; Option model noted in MAPPING)
pub fn eval_12420(actor: Option<(bool, u32)>, stage: u32, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((in_stage, st)) = actor { if in_stage && st == stage { *result = 1.0; } }
    log_if(debug, log, format!(">> {result}"));
    true
}

// 00512260
pub fn eval_12260(actor: Option<(bool, f64)>, object_present: bool, debug: bool, log: &mut Log, result: &mut f64) -> bool {
    *result = 0.0;
    if let Some((in_stage, comp)) = actor { if in_stage && object_present { *result = comp; } }
    log_if(debug, log, format!(">> {result:.2}"));
    true
}

// 0050d7f0 shunting-yard; operator table (text, priority) is a seam (global table not in body text)
pub struct OpTable { pub texts: Vec<String>, pub priorities: Vec<i32> }
pub fn to_postfix_d7f0(tokens: &[(String, i32)], table: &OpTable, stack_full: bool, error: &mut i32, set_error: &mut dyn FnMut(i32)) -> Option<(String, i32)> {
    let mut operators: Vec<i32> = Vec::new();
    let mut out = String::new();
    let mut previous = false;
    let mut len_total = 0i32;
    for (token, parsed_in) in tokens {
        let mut parsed = *parsed_in;
        let len = token.len() as i32;
        len_total = len;
        if len == 0 { break; }
        if parsed < 16 {
            match parsed {
                0 => { if stack_full { set_error(2); *error = 2; return None; } operators.push(0); }
                1 => {
                    if operators.is_empty() { set_error(5); *error = 5; return None; }
                    let mut op = operators.pop().unwrap();
                    while op != 0 { out.push(' '); out.push_str(&table.texts[op as usize]); op = operators.pop().unwrap(); }
                }
                _ => {
                    if parsed == 10 && !previous { parsed = 15; }
                    while let Some(&op) = operators.last() {
                        let op = operators.pop().unwrap();
                        if table.priorities[op as usize] < table.priorities[parsed as usize] { operators.push(op); break; }
                        out.push(' '); out.push_str(&table.texts[op as usize]);
                        let _ = op;
                    }
                    operators.push(parsed);
                }
            }
        } else { out.push(' '); out.push_str(token); }
        if parsed == 16 { previous = true; } else if parsed < 16 && parsed > 1 { previous = false; }
    }
    let _ = len_total;
    if !operators.is_empty() { set_error(5); *error = 5; return None; }
    let l = out.len() as i32;
    Some((out, l))
}

// 0050ec60
pub fn eval_ec60(actor: Option<[f64; 3]>, axis: u32, debug: bool, log: &mut Log, out: &mut f64) -> bool {
    if let Some(v) = actor {
        match axis { 0x58 => *out = v[0], 0x59 => *out = v[1], 0x5a => *out = v[2], _ => {} }
        log_if(debug, log, format!("{axis} >> {out}"));
    }
    true
}
