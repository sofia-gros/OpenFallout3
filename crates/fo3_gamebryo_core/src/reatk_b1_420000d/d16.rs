//! d16: 組み込みフォーム生成の下書き。
//! 根拠: 原典本体 0x0043ede0 の計算トレース。
//! 文字列内容と浮動小数定数はアドレスで指すシームであり、値は発明しない。
use std::collections::HashMap;

/// フォームレコードモデル。
#[derive(Default)]
pub struct FormRec {
    /// 生成型タグ（生成関数のアドレス）。
    pub ctor: u32,
    pub editor: String,
    pub name: Option<String>,
    pub texture: Option<String>,
    pub changed: bool,
    pub flag: Option<u8>,
    pub value: Option<f32>,
}

/// 0x0043ede0 の世界モデル。
#[derive(Default)]
pub struct BuiltinWorld {
    /// スロットアドレス -> フォーム id。
    pub slots: HashMap<u32, u32>,
    /// フォーム id -> レコード（本関数が生成したもの）。
    pub forms: HashMap<u32, FormRec>,
    /// 特殊リスト (0x00c) の現在要素。
    pub list00c_item: u32,
    pub events: Vec<String>,
}

/// 0x0043ede0 のシーム。
pub struct BuiltinSeams {
    /// キャスト付き引きシーム。既存フォーム id を返す。
    pub lookup_cast: Box<dyn FnMut(u32) -> Option<u32>>,
    /// 素の引きシーム。
    pub lookup_plain: Box<dyn FnMut(u32) -> Option<u32>>,
    /// 文字列内容シーム（アドレス指定）。
    pub string_at: Box<dyn FnMut(u32) -> String>,
    /// 浮動小数定数シーム（アドレス指定）。
    pub value_at: Box<dyn FnMut(u32) -> f32>,
}

#[derive(Clone, Copy, PartialEq)]
enum Sink {
    Registry,
    List(&'static str),
}

struct SlotSpec {
    slot: u32,
    id: u32,
    ctor: u32,
    editor: u32,
    name: Option<u32>,
    texture: Option<u32>,
    sink: Sink,
    extras: &'static [&'static str],
}

const fn spec(
    slot: u32,
    id: u32,
    ctor: u32,
    editor: u32,
    name: Option<u32>,
    texture: Option<u32>,
    sink: Sink,
) -> SlotSpec {
    SlotSpec {
        slot,
        id,
        ctor,
        editor,
        name,
        texture,
        sink,
        extras: &[],
    }
}

/// スロット付きフォーム群（原典の並び順、0x3c の直前まで）。
const SPECS_A: &[SlotSpec] = &[
    spec(0x0107_16a0, 0x1f5, 0x4a55a0, 0xdba018, Some(0xdba008), None, Sink::List("104")),
    spec(0x0107_16a4, 0x1f6, 0x4bf540, 0xdb9ff8, Some(0xdb9ff8), None, Sink::Registry),
    spec(0x0107_2138, 0x1a, 0x551230, 0xdb9fe8, Some(0xdb9fd8), None, Sink::List("054")),
    spec(0x0107_1698, 0x1b, 0x4b3f30, 0xdb9fc8, Some(0xdb9fbc), None, Sink::Registry),
    spec(0x0107_169c, 0x22, 0x4b3f30, 0xdb9fac, Some(0xdb9fa0), None, Sink::Registry),
    spec(0x0107_1fe4, 0x2d, 0x54a210, 0xdb9f90, None, None, Sink::List("0b4")),
    spec(0x0107_1fe8, 0x2e, 0x54a210, 0xdb9f7c, None, None, Sink::List("0b4")),
    spec(0x0107_1858, 0x18, 0x4ff260, 0xdb9f6c, None, None, Sink::List("0ec")),
    spec(0x0107_1688, 0x12, 0x4ba100, 0xdb9f60, None, Some(0xdb9f4c), Sink::Registry),
    spec(0x0107_1684, 0xa, 0x4b9fa0, 0xdb9f40, None, None, Sink::Registry),
    spec(0x0107_1644, 0x1, 0x4ba100, 0xdb9f34, None, Some(0xdb9f20), Sink::Registry),
];

/// スロット付きフォーム群（0x3c の後、0x13 まで）。
const SPECS_B: &[SlotSpec] = &[
    spec(0x0107_164c, 0x15, 0x4ba100, 0xdb75d8, None, Some(0xdb3438), Sink::Registry),
    spec(0x0107_1650, 0x17, 0x4ba100, 0xdb9f08, None, Some(0xdb3438), Sink::Registry),
    spec(0x0107_1654, 0x1f, 0x4ba100, 0xdb9efc, None, Some(0xdb3438), Sink::Registry),
    spec(0x0107_1658, 0x20, 0x4ba100, 0xdb9eec, None, Some(0xdb3438), Sink::Registry),
    spec(0x0107_165c, 0x21, 0x4ba100, 0xdb9edc, None, Some(0xdb3438), Sink::Registry),
    spec(0x0107_1660, 0x3b, 0x4ba100, 0xdb9ed4, None, Some(0xdb9ec8), Sink::Registry),
    spec(0x0107_1664, 0x34, 0x4ba100, 0xdb9eb8, None, Some(0xdb9ea4), Sink::Registry),
    spec(0x0107_1668, 0x32, 0x4ba100, 0xdb9e90, None, Some(0xdb9e78), Sink::Registry),
    spec(0x0107_1648, 0x10, 0x4ba100, 0xdb9e6c, None, Some(0xdb9e5c), Sink::Registry),
    spec(0x0107_166c, 0x2, 0x4ba100, 0xdb9e4c, None, Some(0xdb9e38), Sink::Registry),
    spec(0x0107_1670, 0x3, 0x4ba100, 0xdb9e2c, None, Some(0xdb9e18), Sink::Registry),
    spec(0x0107_1674, 0x4, 0x4b90c0, 0xdb9e08, None, Some(0xdb9df4), Sink::Registry),
    spec(0x0107_1678, 0x6, 0x4ba100, 0xdb9de4, None, Some(0xdb9dd0), Sink::Registry),
    spec(0x0107_167c, 0x5, 0x4ba100, 0xdb9dc0, None, Some(0xdb9dac), Sink::Registry),
    spec(0x0107_1680, 0x33, 0x4ba100, 0xdb9d98, None, Some(0xdb9d80), Sink::Registry),
    SlotSpec {
        slot: 0x0107_20cc,
        id: 0x13,
        ctor: 0x551cc0,
        editor: 0xdb9d70,
        name: None,
        texture: None,
        sink: Sink::List("084"),
        extras: &["container_init:100", "call:00551c00", "set_54240:true"],
    },
];

fn create_form(
    w: &mut BuiltinWorld,
    seams: &mut BuiltinSeams,
    id: u32,
    ctor: u32,
    editor_addr: u32,
    name_addr: Option<u32>,
    texture_addr: Option<u32>,
) {
    let editor = (seams.string_at)(editor_addr);
    let name = name_addr.map(|a| (seams.string_at)(a));
    let texture = texture_addr.map(|a| (seams.string_at)(a));
    w.events.push(format!("create:{id}"));
    w.events.push(format!("set_editor:{editor}"));
    if let Some(n) = &name {
        w.events.push(format!("set_name:{n}"));
    }
    if let Some(t) = &texture {
        w.events.push(format!("set_texture:{t}"));
    }
    w.forms.insert(
        id,
        FormRec {
            ctor,
            editor,
            name,
            texture,
            changed: false,
            flag: None,
            value: None,
        },
    );
}

fn sink_event(w: &mut BuiltinWorld, sink: Sink, id: u32) {
    match sink {
        Sink::Registry => w.events.push(format!("register:{id}")),
        Sink::List(l) => w.events.push(format!("list_add:{l}:{id}")),
    }
}

fn set_changed(w: &mut BuiltinWorld, id: u32) {
    if let Some(f) = w.forms.get_mut(&id) {
        f.changed = false;
    }
    w.events.push("set_changed:false".to_string());
}

fn ensure_slot(w: &mut BuiltinWorld, seams: &mut BuiltinSeams, s: &SlotSpec) {
    if let Some(found) = (seams.lookup_cast)(s.id) {
        w.slots.insert(s.slot, found);
        return;
    }
    create_form(w, seams, s.id, s.ctor, s.editor, s.name, s.texture);
    sink_event(w, s.sink, s.id);
    for e in s.extras {
        w.events.push(e.to_string());
    }
    set_changed(w, s.id);
    w.slots.insert(s.slot, s.id);
}

fn ensure_plain(
    w: &mut BuiltinWorld,
    seams: &mut BuiltinSeams,
    id: u32,
    ctor: u32,
    editor_addr: u32,
    list: &str,
    extra_call: Option<&str>,
) {
    if (seams.lookup_plain)(id).is_some() {
        return;
    }
    create_form(w, seams, id, ctor, editor_addr, None, None);
    if let Some(c) = extra_call {
        w.events.push(c.to_string());
    }
    w.events.push(format!("prepend:{list}:{id}"));
}

fn ensure_value(
    w: &mut BuiltinWorld,
    seams: &mut BuiltinSeams,
    id: u32,
    editor_addr: u32,
    value: f32,
) {
    if (seams.lookup_plain)(id).is_some() {
        return;
    }
    create_form(w, seams, id, 0x515da0, editor_addr, None, None);
    if let Some(f) = w.forms.get_mut(&id) {
        f.value = Some(value);
    }
    w.events.push(format!("set_value:{value}"));
    w.events.push(format!("prepend:0ac:{id}"));
    let editor = w.forms.get(&id).unwrap().editor.clone();
    w.events.push(format!("map_add:{editor}:{id}"));
}

/// 0x0043ede0: 組み込みフォーム群を生成する。
pub fn create_builtin_forms(w: &mut BuiltinWorld, seams: &mut BuiltinSeams) {
    const ZERO_SLOTS: &[u32] = &[
        0x0107_1644, 0x0107_164c, 0x0107_1660, 0x0107_1664, 0x0107_1648, 0x0107_1670,
        0x0107_1674, 0x0107_1678, 0x0107_167c, 0x0107_166c, 0x0107_20cc, 0x0107_1684,
        0x0107_1688, 0x0107_1858, 0x0107_23f0, 0x0107_2138, 0x0107_1694, 0x0107_1fe4,
        0x0107_1fe8, 0x0107_1698, 0x0107_169c, 0x0107_16a0, 0x0107_16a4,
    ];
    for slot in ZERO_SLOTS {
        w.slots.remove(slot);
        w.events.push(format!("zero:{slot:x}"));
    }
    w.events.push("call:005a3000".to_string());
    w.events.push("call:005072a0".to_string());
    for s in SPECS_A {
        ensure_slot(w, seams, s);
    }
    // 0x3c: 特殊処理（変更フラグがリスト追加より先、名前マップ追加あり）。
    match (seams.lookup_cast)(0x3c) {
        None => {
            create_form(w, seams, 0x3c, 0x505a30, 0xdb9f14, None, None);
            set_changed(w, 0x3c);
            w.events.push("list_add:00c:60".to_string());
            w.list00c_item = 0x3c;
            let editor = w.forms.get(&0x3c).unwrap().editor.clone();
            w.events.push(format!("map_add:{editor}:60"));
        }
        Some(found) => {
            if w.list00c_item != found {
                w.events.push("list_remove:00c".to_string());
                w.events.push("list_add:00c:60".to_string());
                w.list00c_item = found;
            }
        }
    }
    for s in SPECS_B {
        ensure_slot(w, seams, s);
    }
    // 0xf: スロット無し。
    if (seams.lookup_plain)(0xf).is_none() {
        create_form(w, seams, 0xf, 0x4b9fa0, 0xdb9d68, None, None);
        sink_event(w, Sink::Registry, 0xf);
        set_changed(w, 0xf);
    }
    // 0xe: 素の引き。テクスチャは空なら設定する（生成時は空）。
    match (seams.lookup_plain)(0xe) {
        Some(found) => {
            w.slots.insert(0x0106_cde0, found);
        }
        None => {
            create_form(w, seams, 0xe, 0x4b7ae0, 0xdb9d60, None, Some(0xdb9d4c));
            sink_event(w, Sink::Registry, 0xe);
            set_changed(w, 0xe);
            w.slots.insert(0x0106_cde0, 0xe);
        }
    }
    // 0x1f4: 素の引き、フラグ 0 の追加設定あり。
    match (seams.lookup_plain)(0x1f4) {
        Some(found) => {
            w.slots.insert(0x0107_1694, found);
        }
        None => {
            create_form(w, seams, 0x1f4, 0x4bf540, 0xdb9d44, None, None);
            if let Some(f) = w.forms.get_mut(&0x1f4) {
                f.flag = Some(0);
            }
            w.events.push("set_flag:0".to_string());
            sink_event(w, Sink::Registry, 0x1f4);
            set_changed(w, 0x1f4);
            w.slots.insert(0x0107_1694, 0x1f4);
        }
    }
    // id 100..139 の表（エディタ文字列は 0xdb9d30 から 0x14 刻みで降順）。
    for i in 0..40u32 {
        let id = 100 + i;
        if (seams.lookup_plain)(id).is_none() {
            create_form(w, seams, id, 0x4ba100, 0xdb9d30 - i * 0x14, None, None);
            sink_event(w, Sink::Registry, id);
            set_changed(w, id);
        }
    }
    w.events.push("call:00565360".to_string());
    // 値フォーム群。
    for (id, editor, value_addr) in [
        (0x35u32, 0xdb9a18u32, Some(0xdb9a14u32)),
        (0x36, 0xdb9a08, Some(0xdb9a04)),
        (0x37, 0xdb99fc, Some(0xdb99f8)),
        (0x38, 0xdb99ec, Some(0xdb99e8)),
        (0x39, 0xdb99d8, None),
        (0x3a, 0xdb99cc, Some(0xdb99c8)),
    ] {
        let value = match value_addr {
            Some(a) => (seams.value_at)(a),
            None => 1.0,
        };
        ensure_value(w, seams, id, editor, value);
    }
    // 7: キャスト引き。
    if (seams.lookup_cast)(7).is_none() {
        create_form(w, seams, 7, 0x55a180, 0xdb99c0, None, None);
        sink_event(w, Sink::Registry, 7);
        set_changed(w, 7);
    }
    ensure_plain(w, seams, 0x15e, 0x500680, 0xdb99b0, "02c", Some("call:005004b0"));
    ensure_plain(w, seams, 0x15f, 0x4c3190, 0xdb99a0, "014", Some("call:004c3240"));
    w.events.push("call:0043c230".to_string());
    w.events.push("call:0057e3b0".to_string());
    ensure_plain(w, seams, 0x163, 0x50a8c0, 0xdb9990, "134", None);
    ensure_plain(w, seams, 0x165, 0x50a8c0, 0xdb9980, "134", None);
    // 後段名前表: 非空の箇所だけ無条件に生成する。
    const LATER_NAMES: &[Option<u32>] = &[
        None, None, None, None, None, Some(0xdb9970), Some(0xdb995c), None, None, None,
        None, None, None, None, Some(0xdb9944), Some(0xdb9934), Some(0xdb9924),
        Some(0xdb9914), None, Some(0xdb9908), Some(0xdb98f4), Some(0xdb98e8),
        Some(0xdb98d8), Some(0xdb98cc), Some(0xdb98bc), Some(0xdb98ac), Some(0xdb989c),
        Some(0xdb988c), Some(0xdb9878), None, None, None,
    ];
    for (i, name_addr) in LATER_NAMES.iter().enumerate() {
        if let Some(addr) = name_addr {
            let id = i as u32 + 0x168;
            create_form(w, seams, id, 0x50b700, *addr, None, None);
            w.events.push(format!("prepend:14c:{id}"));
        }
    }
    // 0x160 のガードは 0x161 も一緒に生成する。
    if (seams.lookup_plain)(0x160).is_none() {
        create_form(w, seams, 0x160, 0x4c3740, 0xdb985c, None, None);
        w.events.push("call:004c3670".to_string());
        w.events.push("prepend:01c:352".to_string());
        create_form(w, seams, 0x161, 0x4c3740, 0xdb9840, None, None);
        w.events.push("call:004c3670".to_string());
        w.events.push("prepend:01c:353".to_string());
    }
    ensure_plain(w, seams, 0x162, 0x4c8ad0, 0xdb9838, "024", Some("call:004c4bb0"));
    ensure_plain(w, seams, 0x166, 0x4c8ad0, 0xdb9828, "024", Some("call:004c4bb0"));
    ensure_plain(w, seams, 0x164, 0x4c8ad0, 0xdb9810, "024", Some("call:004c4bb0"));
    w.events.push("call:00407c30".to_string());
    // 0x14a: 名前付き、登録先は専用呼び出し。
    if (seams.lookup_plain)(0x14a).is_none() {
        create_form(w, seams, 0x14a, 0x404f20, 0xdb449c, Some(0xdb44ac), None);
        w.events.push("call:00405220:330".to_string());
    }
    for e in ["call:006c4eb0", "call:0050a140", "call:0044d020", "call:00543270", "call:0050cf30", "call:004bfd80"] {
        w.events.push(e.to_string());
    }
    ensure_plain(w, seams, 0x3d, 0x4ab3d0, 0xdb97fc, "0dc", None);
    // 0x63: スロット代入が引きと同時。
    match (seams.lookup_plain)(0x63) {
        Some(found) => {
            w.slots.insert(0x0106_cddc, found);
        }
        None => {
            create_form(w, seams, 0x63, 0x515da0, 0xdb97f0, None, None);
            if let Some(f) = w.forms.get_mut(&0x63) {
                f.value = Some(0.0);
            }
            w.events.push("set_value:0".to_string());
            w.events.push("prepend:0ac:99".to_string());
            let editor = w.forms.get(&0x63).unwrap().editor.clone();
            w.events.push(format!("map_add:{editor}:99"));
            w.slots.insert(0x0106_cddc, 0x63);
        }
    }
    w.events.push("call_v14".to_string());
}

#[cfg(test)]
#[path = "d16_tests.rs"]
mod tests;
