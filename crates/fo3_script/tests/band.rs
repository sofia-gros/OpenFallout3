use reatk_b1_500000b::compiler::*;
use reatk_b1_500000b::eval_a::*;
use reatk_b1_500000b::eval_b::*;
use reatk_b1_500000b::eval_c::*;
use reatk_b1_500000b::eval_d::*;
use reatk_b1_500000b::save_load::*;
use reatk_b1_500000b::world_a::*;
use std::cell::Cell;

// ---------- 0050f840 ----------
struct M50f840(bool, bool);
impl T50f840 for M50f840 {
    fn ready(&self) -> bool { self.0 }
    fn check(&self, _m: u32) -> bool { self.1 }
}
#[test]
fn t_0050f840() {
    let mut log = Vec::new();
    let mut out = 9.0;
    assert!(eval_0050f840(Some(&M50f840(true, true)), false, &mut log, &mut out));
    assert_eq!(out, 1.0);
    eval_0050f840(Some(&M50f840(false, true)), false, &mut log, &mut out);
    assert_eq!(out, 0.0);
    eval_0050f840(None, false, &mut log, &mut out);
    assert_eq!(out, 0.0);
}

// ---------- 00513ce0 ----------
struct V513(bool, bool);
impl Val513ce0 for V513 {
    fn flag1(&self) -> bool { self.0 }
    fn flag2(&self) -> bool { self.1 }
}
struct O513(Option<V513>);
impl T513ce0 for O513 {
    fn value(&self) -> Option<&dyn Val513ce0> {
        self.0.as_ref().map(|v| v as &dyn Val513ce0)
    }
}
#[test]
fn t_00513ce0() {
    let mut log = Vec::new();
    let mut out = 9.0;
    eval_00513ce0(Some(&O513(Some(V513(true, false)))), 2.5, false, &mut log, &mut out);
    assert_eq!(out, 1.0);
    eval_00513ce0(Some(&O513(Some(V513(true, true)))), 2.5, false, &mut log, &mut out);
    assert_eq!(out, 2.5);
    eval_00513ce0(Some(&O513(None)), 2.5, false, &mut log, &mut out);
    assert_eq!(out, 0.0);
}

// ---------- 00510710 / 00512b40 / 00513310 ----------
#[test]
fn t_00510710() {
    let mut log = Vec::new();
    let mut r = 9.0;
    eval_00510710(7, &|| Some(7), false, &mut log, &mut r);
    assert_eq!(r, 1.0);
    eval_00510710(0, &|| Some(0), false, &mut log, &mut r);
    assert_eq!(r, 0.0);
}
#[test]
fn t_00512b40() {
    let mut log = Vec::new();
    let mut r = 9.0;
    eval_00512b40(&|| false, false, &mut log, &mut r);
    assert_eq!(r, 1.0);
    eval_00512b40(&|| true, false, &mut log, &mut r);
    assert_eq!(r, 0.0);
}
struct M513310(bool, f64, bool);
impl T513310 for M513310 {
    fn is_mobile_object(&self) -> bool { self.0 }
    fn emotion(&self) -> f64 { self.1 }
    fn use_emotion(&self) -> bool { self.2 }
}
#[test]
fn t_00513310() {
    let mut log = Vec::new();
    let mut r = 9.0;
    eval_00513310(&M513310(true, 3.5, true), false, &mut log, &mut r);
    assert_eq!(r, 3.5);
    eval_00513310(&M513310(true, 3.5, false), false, &mut log, &mut r);
    assert_eq!(r, -1.0);
    eval_00513310(&M513310(false, 3.5, true), false, &mut log, &mut r);
    assert_eq!(r, 0.0);
}

// ---------- 005100c0 ----------
struct R5100 {
    cell: Option<(usize, String)>,
    calls: Cell<usize>,
}
impl Ref5100c0 for R5100 {
    fn parent_cell(&self) -> Option<(usize, String)> {
        self.calls.set(self.calls.get() + 1);
        self.cell.clone()
    }
}
#[test]
fn t_005100c0() {
    let mut log = Vec::new();
    let robj = R5100 { cell: Some((77, "CellA".to_string())), calls: Cell::new(0) };
    let mut cache = Cache5100c0 { cached_ref: 0, cached_cell: 0, cached_value: 0.0 };
    let mut result = 9.0;
    // First call: names match case-insensitively over the cell name length.
    eval_005100c0(
        &mut cache,
        Some((55, &robj)),
        Some((0x39, 77, "cella".to_string(), 5)),
        None,
        None,
        false,
        &mut log,
        &mut result,
    );
    assert_eq!(result, 1.0);
    assert_eq!(cache.cached_ref, 55);
    assert_eq!(cache.cached_cell, 77);
    assert_eq!(cache.cached_value, 1.0f32);
    assert_eq!(robj.calls.get(), 1);
    // Second call: cache hit, no parent-cell seam call.
    eval_005100c0(
        &mut cache,
        Some((55, &robj)),
        Some((0x39, 77, "cella".to_string(), 5)),
        None,
        None,
        false,
        &mut log,
        &mut result,
    );
    assert_eq!(result, 1.0);
    assert_eq!(robj.calls.get(), 1);
    // Param1 not a cell form type: cell stays null, result 0, cache updated.
    let robj2 = R5100 { cell: Some((77, "CellA".to_string())), calls: Cell::new(0) };
    eval_005100c0(
        &mut cache,
        Some((56, &robj2)),
        Some((0x10, 77, "cella".to_string(), 5)),
        None,
        None,
        false,
        &mut log,
        &mut result,
    );
    assert_eq!(result, 0.0);
    assert_eq!(cache.cached_ref, 56);
    assert_eq!(cache.cached_cell, 0);
}

// ---------- 005103f0 ----------
#[test]
fn t_005103f0() {
    let mut log = Vec::new();
    let mut cache = Cache5103f0 { cached_owner: 0, cached_value: 0 };
    let mut r = 9.0;
    eval_005103f0(&mut cache, Some((11, 0x16, 42, &|| 0)), 42, false, &mut log, &mut r);
    assert_eq!(r, 1.0);
    eval_005103f0(&mut cache, Some((12, 0x2a, 0, &|| 7)), 9, false, &mut log, &mut r);
    assert_eq!(r, 0.0);
    // Cache hit: value 5 stored for owner 12? No: previous call stored 7.
    eval_005103f0(&mut cache, Some((12, 0x16, 999, &|| 0)), 7, false, &mut log, &mut r);
    assert_eq!(r, 1.0);
}

// ---------- 0050ecf0 ----------
#[test]
fn t_0050ecf0() {
    let mut log = Vec::new();
    let rot = Vec3f { x: 0.5, y: 2.0, z: 3.0 };
    let mut r = 9.0;
    eval_0050ecf0(Some(rot), 88, 2.0, false, &mut log, &mut r);
    assert_eq!(r, 1.0);
    let rot = Vec3f { x: 0.5, y: 2.0, z: 3.0 };
    r = 9.0;
    eval_0050ecf0(Some(rot), 65, 2.0, false, &mut log, &mut r);
    assert_eq!(r, 9.0);
    r = 9.0;
    eval_0050ecf0(None, 88, 2.0, false, &mut log, &mut r);
    assert_eq!(r, 9.0);
}

// ---------- 00510d00 ----------
struct M510d00(bool, (f32, f32, f32), f32);
impl T510d00 for M510d00 {
    fn is_mobile_object(&self) -> bool { self.0 }
    fn pos(&self) -> (f32, f32, f32) { self.1 }
    fn current_target_distance(&self, _a: bool) -> f32 { self.2 }
}
#[test]
fn t_00510d00() {
    let mut log = Vec::new();
    let mob = M510d00(true, (0.0, 0.0, 0.0), 0.2);
    let tgt = M510d00(false, (1.0, 0.0, 0.0), 0.0);
    let mut r = 9.0;
    eval_00510d00(Some(&mob), Some(&tgt), &|_, _, _| 0.5, false, &mut log, &mut r);
    let expected = ((0.5f32 - 0.2f32) as f64) * 57.2957763671875;
    assert!((r - expected).abs() < 1e-9, "{} vs {}", r, expected);
    let mob2 = M510d00(true, (0.0, 0.0, 0.0), 0.0);
    eval_00510d00(Some(&mob2), Some(&tgt), &|_, _, _| 4.0, false, &mut log, &mut r);
    let expected2 = (4.0f64 - 6.2831855f32 as f64) * 57.2957763671875;
    assert!((r - expected2).abs() < 1e-6, "{} vs {}", r, expected2);
    let nmob = M510d00(false, (0.0, 0.0, 0.0), 0.0);
    eval_00510d00(Some(&nmob), Some(&tgt), &|_, _, _| 0.5, false, &mut log, &mut r);
    assert_eq!(r, 0.0);
}

// ---------- 0050e650 ----------
struct R50e650;
impl Ref50e650 for R50e650 {
    fn set_contains(&self, _k: usize) -> bool { false }
    fn vtbl_unk10c(&self, _f: usize) -> bool { false }
}
fn target50() -> Target50e650 {
    Target50e650 {
        unk00: 100, unk04: true, unk06: false, unk07: false, unk10: 200,
        unk0c_form: None, unk0c_field1c: None, inner30: Some(300),
        inner30_field_f4: 0, inner50: None, flag58_2: false, flag58_4: false,
        flag58_5: false, flag58_6: false, flag58_7: false,
    }
}
#[test]
fn t_0050e650() {
    let mut log = Vec::new();
    let mut r = 9.0;
    let ok = eval_0050e650(4, &|| Some(target50()), &|| None, 7, None, &|_| 0.0, false, &mut log, &mut r);
    assert!(ok);
    assert_eq!(r, 1.0);
    let ok = eval_0050e650(4, &|| Some(target50()), &|| None, 18, None, &|_| 0.0, false, &mut log, &mut r);
    assert!(!ok);
    assert_eq!(r, 0.0);
    let ok = eval_0050e650(1, &|| Some(target50()), &|| None, 7, None, &|_| 0.0, false, &mut log, &mut r);
    assert!(!ok);
    let ok = eval_0050e650(4, &|| Some(target50()), &|| None, 0, Some((300, &R50e650)), &|_| 0.0, false, &mut log, &mut r);
    assert!(ok);
    assert_eq!(r, 1.0);
    let ok = eval_0050e650(4, &|| Some(target50()), &|| None, 5, Some((999, &R50e650)), &|_| 0.0, false, &mut log, &mut r);
    assert!(ok);
    assert_eq!(r, 0.0);
}

// ---------- 0051f680 / 00516580 / 00517510 ----------
#[test]
fn t_0051f680() {
    let mut state = false;
    let mut applied: Vec<bool> = Vec::new();
    let mut log = Vec::new();
    cmd_0051f680(&mut state, &mut |v| applied.push(v), false, &mut log);
    assert!(state);
    assert_eq!(applied, vec![true]);
}
#[test]
fn t_00516580() {
    let mut tls = Tls516580 { context: 9, index: 3, owner: 7 };
    reset_00516580(&mut tls);
    assert_eq!((tls.context, tls.index, tls.owner), (0, u32::MAX, 0));
}
#[test]
fn t_00517510() {
    use reatk_b1_500000b::world_b::*;
    let mut owner = Owner517510 {
        token: 1,
        count: 3,
        items: vec![
            Item517510 { id: 0, resolved: 0 },
            Item517510 { id: 0, resolved: 0 },
            Item517510 { id: 0, resolved: 0 },
        ],
        cache: Cache517510 { owner: 0, index: 0, context: 0, item: 0 },
    };
    assert_eq!(resolve_00517510(&mut owner, 0, 5, &|_| None, &|_, _| 0.0, &|_| 0), None);
    assert_eq!(resolve_00517510(&mut owner, 5, 5, &|_| None, &|_, _| 0.0, &|_| 0), None);
    let got = resolve_00517510(&mut owner, 2, 5, &|i| Some((i - 1) as usize), &|_, _| 0.0, &|_| 0);
    assert_eq!(got, Some(1));
    assert_eq!(owner.cache.index, 2);
}

// ---------- 00502290 ----------
#[test]
fn t_00502290() {
    let mut visited: Vec<usize> = Vec::new();
    world_00502290(
        (0.0, 0.0), 10.0, (0.0, 0.0), 10.0, 0, -1.0, None,
        &|x, y| if (x, y) == (0, 0) { Some(1) } else { None },
        &|_, _| 0.0,
        &mut |c| { visited.push(c); true },
    );
    assert!(visited.is_empty());
    let mut visited2: Vec<usize> = Vec::new();
    world_00502290(
        (0.0, 0.0), 10.0, (0.0, 0.0), 10.0, 1, -1.0, None,
        &|x, y| if (x, y) == (0, 0) { Some(1) } else { None },
        &|_, _| 0.0,
        &mut |c| { visited2.push(c); false },
    );
    assert_eq!(visited2, vec![1]);
}

// ---------- 0051a890 ----------
struct TS {
    errors: Vec<String>,
}
impl TokenizeSeams for TS {
    fn skip_spaces(&mut self, line: &[u8], offset: &mut usize) {
        while line.get(*offset) == Some(&b' ') { *offset += 1; }
    }
    fn has_balanced_quotes(&self, line: &[u8], offset: usize) -> bool {
        line[offset..].iter().filter(|&&c| c == b'"').count() % 2 == 0
    }
    fn error(&mut self, msg: &str, _w: Option<&str>) { self.errors.push(msg.to_string()); }
    fn resolve_ref(&mut self, _w: &mut Word518890, _f: bool) -> bool { true }
    fn check_ref(&mut self, _w: &Word518890) -> bool { false }
    fn parse_ref(&mut self, _w: &mut Word518890) -> bool { true }
    fn entry_form(&self, _r: u32) -> u32 { 0 }
    fn cast_b(&self, _f: u32) -> bool { false }
    fn cast_a(&self, _f: u32) -> bool { false }
    fn form_name(&self, _f: u32) -> String { String::new() }
}
fn msgs() -> TokenizeMsgs {
    TokenizeMsgs {
        unbalanced_quotes: "unbalanced".into(), ref_not_allowed: "noref".into(),
        already_ref: "already".into(), unknown_ref: "unknown".into(),
        not_a_ref: "notref".into(), bad_form_kind: "badkind".into(), type_x: "typex".into(),
    }
}
#[test]
fn t_0051a890() {
    let mut ts = TS { errors: Vec::new() };
    let m = msgs();
    let mut w = Word518890 { text: String::new(), reference: 0, type_byte: 0 };
    let mut off = 0usize;
    let n = tokenize_0051a890(&mut ts, &m, &mut w, b"abc", &mut off, false, false);
    assert_eq!(n, 3);
    assert_eq!(w.text, "abc");
    assert_eq!(off, 3);
    let mut w2 = Word518890 { text: String::new(), reference: 0, type_byte: 0 };
    let mut off2 = 0usize;
    let n2 = tokenize_0051a890(&mut ts, &m, &mut w2, b"\"ab\"x", &mut off2, false, false);
    assert_eq!(n2, 2);
    assert_eq!(w2.text, "ab");
    assert_eq!(off2, 4);
    let mut w3 = Word518890 { text: String::new(), reference: 0, type_byte: 0 };
    let mut off3 = 0usize;
    let n3 = tokenize_0051a890(&mut ts, &m, &mut w3, b"\"ab", &mut off3, false, false);
    assert_eq!(n3, 0);
    assert_eq!(ts.errors.len(), 1);
}

// ---------- 00516af0 ----------
#[test]
fn t_00516af0() {
    let mut sink = SaveSink::new();
    let mut log = Vec::new();
    let vars: [Option<(u32, f64)>; 2] = [Some((0x10, 0.0)), Some((0x20, 2.0))];
    save_00516af0(&mut sink, true, false, &vars, Some(&[0x20]), None, None, &mut log);
    let expected: Vec<u8> = vec![
        0x4B, 0x4F, 0x4C, 0x42, // 'BLOK' tag value 0x424C4F4B LE
        0x0D, 0x00, // size patched: end(17) - sizePos(4) = 13
        0x01, 0x00, // count patched: 1
        0x20, 0x00, 0x00, 0x80, // id | 0x80000000
        0x00, 0x00, 0x00, 0x00, // low 32 bits of 2.0f64
        0x00, // hasExtra = false
    ];
    assert_eq!(sink.buf, expected);
}

// ---------- 00516d00 ----------
struct FakeLoad {
    data: Vec<u8>,
    pos: usize,
}
impl LoadSource for FakeLoad {
    fn debug_mode(&self) -> bool { true }
    fn read(&mut self, n: usize) -> Vec<u8> {
        let v = self.data[self.pos..self.pos + n].to_vec();
        self.pos += n;
        v
    }
    fn read_ref(&mut self, n: usize) -> Vec<u8> { self.read(n) }
    fn version(&self) -> u32 { 0x75 }
    fn buffer_position(&self) -> u32 { self.pos as u32 }
    fn current_form_info(&mut self) -> Option<FormInfo516d00> { None }
}
#[test]
fn t_00516d00() {
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(&0x424C4F4Bu32.to_le_bytes()); // marker
    bytes.extend_from_slice(&20u16.to_le_bytes()); // usLength
    bytes.extend_from_slice(&1u16.to_le_bytes()); // usNum
    bytes.extend_from_slice(&0x80000005u32.to_le_bytes()); // varID flagged
    bytes.extend_from_slice(&0x3FF00000u32.to_le_bytes()); // refID
    bytes.push(0); // hasData
    let mut src = FakeLoad { data: bytes, pos: 0 };
    let mut recorded: Vec<(u32, f64)> = Vec::new();
    let mut extra: Option<[u8; 8]> = None;
    let mut log = Vec::new();
    load_00516d00(&mut src, &mut |id, v| recorded.push((id, v)), &mut extra, &mut log);
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].0, 5);
    assert_eq!(recorded[0].1.to_bits(), 0x3FF00000);
    assert!(extra.is_none());
    // dwStart=4, expect=24, dwEnd=17 -> underrun 7 logged.
    assert!(log.iter().any(|l| l.contains("underrun 7")), "{:?}", log);
}

// ---------- 00505730 ----------
#[test]
fn t_00505730() {
    let cell = CellInfo505730 {
        token: 42,
        kind: 7,
        extent: (4096.0, 0.0, 0.0),
        pos: (0.0, 0.0, 0.0),
    };
    let mut map: Option<GridMap> = None;
    world_00505730(Some(cell), 7, 8, &|v| v as i32, &|_, x, y| (x, y) == (1, 0), &mut map);
    let m = map.expect("map created");
    assert_eq!(m.lists.len(), 1);
    assert_eq!(m.lists[0].0, 0x0001_0000);
    assert_eq!(m.lists[0].1, vec![42]);
    // Kind mismatch: no inserts.
    let cell2 = CellInfo505730 { token: 43, kind: 9, extent: (4096.0, 0.0, 0.0), pos: (0.0, 0.0, 0.0) };
    let mut map2: Option<GridMap> = None;
    world_00505730(Some(cell2), 7, 8, &|v| v as i32, &|_, _, _| true, &mut map2);
    assert!(map2.is_none());
}
