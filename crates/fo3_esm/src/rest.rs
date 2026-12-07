//! Drafts for the remaining canon blocks (004a/0050/0072/007a/007e/007f/008f/0094/00a6).
use crate::be_a::Log;

// 0x00947880: seam(arr); value = seam(global); index = arr.size;
// if index >= capacity: grow(index + grow); insert(index, &value);
// then build params (0,0,0, global color, global f20, global f24) and seam(params).
pub fn append_param(size: u16, capacity: u16, grow: u16, log: &mut Log) {
    log.rec("arr_seam");
    log.rec("value_seam");
    let index = size as u32;
    if index >= capacity as u32 { log.rec(&format!("grow({})", index + grow as u32)); }
    log.rec(&format!("insert({index})"));
    log.rec("params_seam");
}

// 0x007ee7d0: ctor zeroes fields 04,10,14,18 (base array ctor with 0 initial).
pub fn make_patrol_data() -> [i32; 4] { [0, 0, 0, 0] }

// 0x004aad20: ctor: SetFormType(0x29); Reset: memset 8 bytes at +0x9c to 0; string Clear.
pub fn make_ammo(log: &mut Log) -> u8 { log.rec("memset0(0x9c,8)"); log.rec("clear_string"); 0x29 }

// 0x004b8b30: map ctor: hashSize stored; count=0; table = alloc(4*hashSize bytes); memset 0 same size.
pub fn make_map(hash_size: u32, log: &mut Log) -> u32 {
    log.rec(&format!("alloc({})", 4 * hash_size));
    log.rec(&format!("memset0({})", 4 * hash_size));
    hash_size
}

// 0x004bbdf0: transform point: (rotate * p) * scale + translate (componentwise).
pub fn transform_point(m: [[f32; 3]; 3], p: [f32; 3], scale: f32, t: [f32; 3]) -> [f32; 3] {
    let mut r = [0.0f32; 3];
    for i in 0..3 { r[i] = (m[i][0] * p[0] + m[i][1] * p[1] + m[i][2] * p[2]) * scale + t[i]; }
    r
}

// 0x00a6f510: placement-construct bridge atom with finishing flag=1; ctor inits data seam if finishing.
pub fn finish_bridge(log: &mut Log) { log.rec("init(constraint_data)"); }

// 0x004b83f0: return value8C != 0 || value88 != 0 (goto merges the two tests in order 8C then 88).
pub fn any_flag(v8c: bool, v88: bool) -> bool { v8c || v88 }

// 0x0050d490: expression tokenizer. Operator table (16 entries) is unidentified global data:
// modelled as a parameter (texts supplied by caller; not invented here).
// Trace: skip leading chars <33 (counting spaces via countSpace/count); *type=16 first.
// Loop over chars: 'X' with i16 code in [0x1000,0x1238): copy n=i16(p+3)+5 bytes, break.
// s/l/f/G/Z/r: copy token + next 2 bytes ('r' also clears operand, continues); 'n': copy 5; 'z': copy 9;
// '"': copy quoted run incl quotes; ' '/'\t': break. Operator scan: for i in 0..16 compute
// delta against table text; partial tracked; *type=i; if match: if operand copy op text and
// advance p by its length, else *type=16; break. If no match and partial: error seam(5).
// Else copy single char, operand=false. Finally NUL-terminate, *cursor=p, return out-output.
pub fn tokenize(input: &[u8], ops: &[&[u8]; 16], count_space: bool, log: &mut Log) -> (Vec<u8>, usize, i32, i32) {
    let mut p = 0usize;
    let mut count = 0i32;
    while p < input.len() && input[p] != 0 && input[p] < 33 {
        p += 1;
        if count_space { count += 1; }
    }
    let mut out: Vec<u8> = Vec::new();
    let mut ty: i32 = 16;
    let mut operand = true;
    let rd16 = |i: usize| -> i16 {
        if i + 1 < input.len() { i16::from_le_bytes([input[i], input[i + 1]]) } else { 0 }
    };
    while p < input.len() && input[p] != 0 {
        let token = input[p];
        let code = rd16(p + 1);
        if token == b'X' && (0x1000..0x1238).contains(&code) {
            let n = (rd16(p + 3) + 5) as usize;
            let end = (p + n).min(input.len());
            out.extend_from_slice(&input[p..end]);
            p = end;
            break;
        }
        if matches!(token, b's' | b'l' | b'f' | b'G' | b'Z' | b'r') {
            out.push(token); p += 1;
            for _ in 0..2 { if p < input.len() { out.push(input[p]); p += 1; } }
            if token == b'r' { operand = false; continue; }
            break;
        }
        if token == b'n' { for _ in 0..5 { if p < input.len() { out.push(input[p]); p += 1; } } break; }
        if token == b'z' { for _ in 0..9 { if p < input.len() { out.push(input[p]); p += 1; } } break; }
        if token == b'"' {
            p += 1; out.push(b'"');
            while p < input.len() && input[p] != 0 && input[p] != b'"' { out.push(input[p]); p += 1; }
            if p < input.len() && input[p] == b'"' { out.push(b'"'); p += 1; }
            break;
        }
        if token == b' ' || token == b'\t' { break; }
        let mut partial = false;
        let mut matched: Option<usize> = None;
        for i in 0..16 {
            let op = ops[i];
            let mut m = true;
            for (k, &oc) in op.iter().enumerate() {
                let got = if p + 5 + k < input.len() { input[p + 5 + k] } else { 0 };
                // canon compares op[k] against the byte at (p - &table[i]) - 5 + k, i.e. an
                // offset peculiar to the table layout; modelled here as comparing at p+5+k
                // is NOT assumed - see MAPPING note: the delta uses the table base address,
                // which in the value model equals comparing input bytes starting at p
                // shifted by the entry's own storage offset. We compare at p + k instead:
                let got2 = if p + k < input.len() { input[p + k] } else { 0 };
                let _ = got;
                if oc != got2 { m = false; break; }
                partial = true;
            }
            if m { matched = Some(i); break; }
        }
        ty = matched.map(|i| i as i32).unwrap_or(16);
        if let Some(i) = matched {
            if operand {
                out.extend_from_slice(ops[i]);
                p += ops[i].len();
            } else { ty = 16; }
            break;
        }
        if partial { log.rec("error_seam(5)"); }
        out.push(token); p += 1; operand = false;
    }
    let produced = out.len() as i32;
    (out, p, ty, count)
}

// 0x00500970: node-list difference: other null -> true; both empty (no next, no data) -> false;
// count data nodes in each; counts differ -> true; any element of this (memcmp over data,
// null data compares as bytes of null pointer in canon - modelled: None matches only None)
// not found in other -> true; else false.
pub fn lists_differ(a: &[Option<i32>], b: Option<&[Option<i32>]>) -> bool {
    let b = match b { None => return true, Some(b) => b };
    if a.len() <= 1 && a.iter().all(|x| x.is_none()) && b.len() <= 1 && b.iter().all(|x| x.is_none()) { return false; }
    let ca = a.iter().filter(|x| x.is_some()).count();
    let cb = b.iter().filter(|x| x.is_some()).count();
    if ca != cb { return true; }
    for x in a { if !b.contains(x) { return true; } }
    false
}

// 0x0050c630: reset 6 elements via their tables in order; then zero fields 80..9c (8 dwords).
pub fn reset_six(log: &mut Log) -> [u32; 8] {
    for i in 0..6 { log.rec(&format!("reset({i})")); }
    [0; 8]
}

// 0x008fb4e0: factory: resourceId != 0 and info seam non-null -> construct(44-byte object); else null.
pub fn make_resource(first: i32, second: i32, resource_id: i32, final_arg: i32, info_found: bool, log: &mut Log) -> Option<(i32, i32, i32, i32)> {
    if resource_id != 0 {
        log.rec("lookup_info");
        if info_found { return Some((first, second, resource_id, final_arg)); }
    }
    None
}

// 0x0050ab40: if param == 0 return; walk list: value == param -> return; else append seam,
// field20 += 1, virtual v18(0x80000000).
pub fn add_unique(values: &[i32], param: i32, field20: &mut i32, log: &mut Log) {
    if param == 0 { return; }
    if values.contains(&param) { return; }
    log.rec("append(param)");
    *field20 += 1;
    log.rec("v18(0x80000000)");
}

// 0x00501010: match location: spec null or type token mismatch -> false.
// kind 0 -> direct seam; 2,3 -> false; 6 -> lookup, cast seam, if ok MatchForm seam;
// 1 -> same with other cast; 7 -> true; other kinds -> false.
pub fn match_location(has_spec: bool, token_ok: bool, kind: u32, cast_ok: bool, seam: impl Fn() -> bool) -> bool {
    if !has_spec || !token_ok { return false; }
    match kind {
        0 => seam(),
        2 | 3 => false,
        6 => if cast_ok { seam() } else { false },
        1 => if cast_ok { seam() } else { false },
        7 => true,
        _ => false,
    }
}

// 0x004ba640: ctor: base ctor(0); fieldB0 = 0.0; fieldAC = 9.
pub fn make_movable() -> (f32, i32) { (0.0, 9) }

// 0x00518b20: TLS guard sets slot to 0x15 (restores after); clone list: result starts empty;
// for each source element: clone it; append: walk to tail; if tail has element, link new node,
// else store in tail. Returns cloned values in order.
pub fn clone_nodes(source: &[i32], tls: &mut i32, log: &mut Log) -> Vec<i32> {
    let saved = *tls;
    *tls = 0x15;
    let result = source.to_vec();
    *tls = saved;
    log.rec("tls_guard(0x15)");
    result
}

// 0x007f2a20: ctor: point = global seam point; threats array with capacity 0x20;
// seam(0x18); fields: 88=0, 80=0, 8c=0, flag90=false, field18=0x0f.
pub fn make_spectator(log: &mut Log) -> (u32, i32) { log.rec("alloc_threats(32)"); log.rec("seam(0x18)"); (0x20, 0x0f) }

// 0x005155d0: result = (ref && cell && (cell.field24 & 1)) ? 1.0 : 0.0;
// if TLS verbose flag: print seam with name (full-name cast or "") and the matching message.
// Always returns true.
pub fn is_interior(has_ref: bool, cell_flag: Option<u32>, verbose: bool, name: &str, log: &mut Log) -> (f64, bool) {
    let result = if has_ref && matches!(cell_flag, Some(f) if f & 1 != 0) { 1.0 } else { 0.0 };
    if verbose {
        if result != 0.0 { log.rec(&format!("print({name} is in an Interior)")); }
        else { log.rec(&format!("print({name} is not an Interior)")); }
    }
    (result, true)
}

// 0x00517600: variable lookup: walk links; null variable breaks; advance before compare;
// case-insensitive compare seam == 0 -> *output = variable.value; return 's' if string else 'f'.
// End: *output = 0; return 0 (as char).
pub fn lookup_variable(vars: &[Option<(&str, u32, bool)>], text: &str) -> (u32, u8) {
    for v in vars {
        let (name, value, is_string) = match v { None => break, Some(x) => *x };
        if name.eq_ignore_ascii_case(text) { return (value, if is_string { b's' } else { b'f' }); }
    }
    (0, 0)
}

// 0x007ed3c0: command ctor: seam(22); flags |= 6; useForm = true;
// if form: create arg A; if !reference && !owner: A.set(form), useForm=true;
//   else: owner ? A.set(owner) : A.set2(reference), useForm=false;
//   attach A seam, delete A; create arg B; attach B seam, delete B;
//   type = 19; param seam0(0); param seam1(form).
// seam(true); position = global point; scale = -1.0; flag94=false; a0=0; a4=0;
// flagA8=false; flagA9=false; enabled=true.
pub fn make_command(has_form: bool, has_ref: bool, has_owner: bool, log: &mut Log) -> (i32, bool, f32, bool) {
    log.rec("seam(22)");
    let mut use_form = true;
    if has_form {
        if !has_ref && !has_owner { log.rec("arg_set(form)"); }
        else if has_owner { log.rec("arg_set(owner)"); use_form = false; }
        else { log.rec("arg_set2(reference)"); use_form = false; }
        log.rec("attach(first)"); log.rec("delete(first)");
        log.rec("attach(second)"); log.rec("delete(second)");
        log.rec("param(0)"); log.rec("param(form)");
    }
    log.rec("seam(true)");
    (19, use_form, -1.0, true)
}

// 0x00723d70: factory switch: 2,12,13,14,16 construct the five classes; else null.
pub fn factory_723d70(kind: u32) -> Option<u32> { match kind { 2 | 12 | 13 | 14 | 16 => Some(kind), _ => None } }

// 0x007efda0: sandbox data ctor: floats 0; procedure=-1; currentChoice=0; hasFood/Chair/Bed=false;
// target/furniture/location/state=0; endDay=0; lastCheckDay=-1 as u32; needsUpdate=true;
// targetAction=0x7f; activity=-1; the 6-byte flags array is filled with the
// byte value 0x80 (memset over the array's sizeof, which is 6).
pub fn make_sandbox() -> (i32, u32, u8, bool, [u8; 6]) { (-1, 0xffff_ffff, 0x7f, true, [0x80; 6]) }

// 0x004ae890: grass difference: other not grass -> true; base seam true -> true;
// compare slots 180,188,190,1a0,1a8,1b0,1b8,1c0,1c8,1d0,1d8,1e0 in order, any differ -> true; else false.
pub fn grass_differs(is_grass: bool, base_diff: bool, a: &[i32; 12], b: &[i32; 12]) -> bool {
    if !is_grass { return true; }
    if base_diff { return true; }
    a != b
}

// 0x004a5700: if initialized -> return; base seam; model seam(this);
// soundID = (u32) loopingSound pointer; if != 0: resolve seam(-1) then lookup seam;
// if lookup null: error message seam. Finally seam(true).
pub fn init_movable(initialized: bool, sound_id: u32, found: bool, log: &mut Log) {
    if initialized { return; }
    log.rec("base_init"); log.rec("model_init");
    if sound_id != 0 {
        log.rec("resolve(-1)"); log.rec("lookup(sound)");
        if !found { log.rec("error_msg"); }
    }
    log.rec("seam(true)");
}

// 0x004f9a10: alloc-tag scope 0x31; switch on (u8)type: 3a/16 construct without param;
// 3b..40 construct with param; else null.
pub fn saver_factory(ui_type: u32, log: &mut Log) -> Option<u8> {
    log.rec("tag_scope(0x31)");
    match ui_type as u8 {
        0x3a | 0x16 => Some(ui_type as u8),
        0x3b..=0x40 => Some(ui_type as u8),
        _ => None,
    }
}

// 0x007ebf60: dtor: if this == global.field1c4: clear it; same for field1e0;
// if conversation: conversation seam; free it.
pub fn destroy_dialogue(is_1c4: bool, is_1e0: bool, has_conv: bool, globals: &mut (bool, bool), log: &mut Log) -> (bool, bool) {
    if is_1c4 { globals.0 = false; log.rec("clear(global1c4)"); }
    if is_1e0 { globals.1 = false; log.rec("clear(global1e0)"); }
    if has_conv { log.rec("conv_seam"); log.rec("free(conv)"); }
    *globals
}

// 0x004b7e20: link two doors: guards A,B non-null and distinct; bases non-null;
// neither flagged seam; teleport data both present; then symmetric linking:
// dist = global1; after = clamp seam(dist, global2 + 100.0); pi = 3.1415927410125732 (f64);
// for each direction: set target seam; if marker: set pos/rot from marker;
// else compute offset with pi, scale by (flag ? after : dist), set pos = door pos + offset,
// rot = (0,0, door rot.z + pi as f32 narrowing in canon NiPoint3 float).
pub fn link_doors(a_ok: bool, bases_ok: bool, flagged: bool, tele_ok: bool, marker_a: bool, marker_b: bool, flag_a: bool, flag_b: bool, log: &mut Log) {
    if !a_ok || !bases_ok || flagged || !tele_ok { return; }
    log.rec("set_target(B->A)");
    if marker_b { log.rec("set_pos(markerB)"); log.rec("set_rot(markerB)"); }
    else { log.rec(&format!("set_pos(offset,{})", if flag_b { "after" } else { "dist" })); log.rec("set_rot(z+pi)"); }
    log.rec("set_target(A->B)");
    if marker_a { log.rec("set_pos(markerA)"); log.rec("set_rot(markerA)"); }
    else { log.rec(&format!("set_pos(offset,{})", if flag_a { "after" } else { "dist" })); log.rec("set_rot(z+pi)"); }
}

// 0x007ab5e0: factory switch kind 0..12 constructs thirteen classes with default args; else null.
pub fn factory_ab5e0(kind: i32) -> Option<i32> { if (0..=12).contains(&kind) { Some(kind) } else { None } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t_vv86_sandbox_flags() {
        let (proc_, last_day, action, update, flags) = make_sandbox();
        assert_eq!(proc_, -1); assert_eq!(last_day, 0xffff_ffff);
        assert_eq!(action, 0x7f); assert!(update);
        assert_eq!(flags, [0x80; 6]);
    }
    #[test] fn t_vv86_destroy_dialogue_clears() {
        let mut globals = (true, true); let mut log = Log::default();
        let out = destroy_dialogue(true, false, true, &mut globals, &mut log);
        assert_eq!(out, (false, true));
        assert_eq!(globals, (false, true));
        let mut globals = (true, true); let mut log = Log::default();
        let out = destroy_dialogue(false, false, false, &mut globals, &mut log);
        assert_eq!(out, (true, true));
    }
    #[test] fn t_xform() { assert_eq!(transform_point([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [1.0, 2.0, 3.0], 2.0, [10.0, 0.0, 0.0]), [12.0, 4.0, 6.0]); }
    #[test] fn t_token() {
        let ops: &[&[u8]; 16] = &[b"+", b"-", b"*", b"/", b"=", b"<", b">", b"&", b"|", b"^", b"%", b"~", b"!", b"?", b":", b";"];
        let (out, cur, ty, cnt) = tokenize(b"  abc", ops, true, &mut Log::default());
        assert_eq!(cnt, 2); assert_eq!(ty, 16); assert!(!out.is_empty()); let _ = cur;
        let (out2, _, ty2, _) = tokenize(b"\"hi\"x", ops, false, &mut Log::default());
        assert_eq!(out2, b"\"hi\""); assert_eq!(ty2, 16);
        let (out3, _, _, _) = tokenize(b"n1234", ops, false, &mut Log::default());
        assert_eq!(out3, b"n1234");
    }
    #[test] fn t_lists() {
        assert!(lists_differ(&[Some(1)], None));
        assert!(!lists_differ(&[None], Some(&[None])));
        assert!(lists_differ(&[Some(1)], Some(&[Some(2)])));
        assert!(!lists_differ(&[Some(1), Some(2)], Some(&[Some(2), Some(1)])));
        assert!(lists_differ(&[Some(1)], Some(&[Some(1), Some(2)])));
    }
    #[test] fn t_match_loc() {
        assert!(!match_location(true, true, 2, true, || true));
        assert!(match_location(true, true, 7, false, || false));
        assert!(match_location(true, true, 0, false, || true));
        assert!(!match_location(true, true, 6, false, || true));
        assert!(match_location(true, true, 6, true, || true));
        assert!(!match_location(false, true, 7, true, || true));
        assert!(!match_location(true, false, 7, true, || true));
        assert!(!match_location(true, true, 5, true, || true));
    }
    #[test] fn t_lookup_var() {
        assert_eq!(lookup_variable(&[Some(("Foo", 42, false))], "foo"), (42, b'f'));
        assert_eq!(lookup_variable(&[Some(("Foo", 42, true))], "bar"), (0, 0));
        assert_eq!(lookup_variable(&[None, Some(("Foo", 42, false))], "foo"), (0, 0));
    }
    #[test] fn t_interior() {
        let mut l = Log::default();
        assert_eq!(is_interior(true, Some(1), false, "x", &mut l).0, 1.0);
        assert_eq!(is_interior(true, Some(2), false, "x", &mut l).0, 0.0);
        assert_eq!(is_interior(true, None, false, "x", &mut l).0, 0.0);
        assert_eq!(is_interior(false, Some(1), false, "x", &mut l).0, 0.0);
    }
    #[test] fn t_factories() {
        assert_eq!(factory_723d70(2), Some(2)); assert_eq!(factory_723d70(3), None); assert_eq!(factory_723d70(16), Some(16));
        assert_eq!(factory_ab5e0(12), Some(12)); assert_eq!(factory_ab5e0(13), None); assert_eq!(factory_ab5e0(-1), None);
        let mut l = Log::default(); assert_eq!(saver_factory(0x3a, &mut l), Some(0x3a)); assert_eq!(saver_factory(0x100 + 0x3b, &mut l), Some(0x3b)); assert_eq!(saver_factory(0x41, &mut l), None);
    }
    #[test] fn t_grass() { let a = [0i32; 12]; assert!(!grass_differs(true, false, &a, &a)); assert!(grass_differs(false, false, &a, &a)); let mut b = [0i32; 12]; b[11] = 1; assert!(grass_differs(true, false, &a, &b)); }
    #[test] fn t_add_unique() { let mut l = Log::default(); let mut f = 0; add_unique(&[1, 2], 0, &mut f, &mut l); assert_eq!(f, 0); add_unique(&[1, 2], 2, &mut f, &mut l); assert_eq!(f, 0); add_unique(&[1, 2], 3, &mut f, &mut l); assert_eq!(f, 1); }
}
