//! ガード付き呼び出し・ディスパッチ系の下書き。未モデル化 callee はクロージャシーム。

// 行2: 基底呼び出し→2 つのグローバル所有者への登録 (存在時のみ) →フラグ OR。
pub struct Obj553b0 { pub unk08: u32 }
pub fn va_004553b0(
    o: &mut Obj553b0,
    base: &mut dyn FnMut(),
    reg_a: Option<&mut dyn FnMut(i32)>,
    reg_b: Option<&mut dyn FnMut()>,
) {
    base();
    if let Some(f) = reg_a { f(0); }
    if let Some(f) = reg_b { f(); }
    o.unk08 |= 0x4000;
}

// 行6: シングルトンが有効なときだけ転送する。
pub struct Singleton570 { pub enabled: bool }
pub fn va_00619570(singleton: Option<&Singleton570>, object: i32, forward: &mut dyn FnMut(i32)) {
    // トレース: 第2引数 iValue は転送先呼び出しには現れない。
    let _ = object;
    if let Some(s) = singleton {
        if s.enabled { forward(object); }
    }
}

// 行8: テーブル照合に失敗したら current を 0 にする。
pub fn va_007985d0(current: &mut Option<usize>, table: &[usize], key_of: &mut dyn FnMut(usize) -> usize) {
    if let Some(c) = *current {
        if table[key_of(c)] != c { *current = None; }
    }
}

// 行10: 非 null のとき u16 フィールドへ 1、vtable シームを先頭へ書く。
pub fn va_009afce0(obj: Option<&mut [u8; 8]>, vtable_seam: usize) {
    if let Some(b) = obj {
        b[6..8].copy_from_slice(&1u16.to_le_bytes());
        b[0..4].copy_from_slice(&(vtable_seam as u32).to_le_bytes());
    }
}

// 行422: 非 null のときだけ転送する。
pub fn va_00de81a0(obj: Option<i32>, arg: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, arg); }
}
// 行452: 対象と添字がともに非ゼロのとき、保持フィールドを引数に呼び出す。
pub struct Obj8570 { pub field08: i32 }
pub fn va_00de8570(target: Option<&Obj8570>, index: i32, call: &mut dyn FnMut(i32)) {
    if let Some(t) = target {
        if index != 0 { call(t.field08); }
    }
}
// 行508 / 行613: ハンドラが非 null のとき Handle(value)。
pub fn va_00df6440(handler: Option<i32>, value: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(h) = handler { call(h, value); }
}
pub fn va_00dfc770(handler: Option<i32>, value: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(h) = handler { call(h, value); }
}
// 行534: 非 null のとき転送する。
pub fn va_00dfb290(obj: Option<i32>, a: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, a); }
}
// 行538 / 行539 / 行554 / 行558 / 行615: 同型のガード付き転送。
pub fn va_00dfb3d0(obj: Option<i32>, a: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, a); }
}
pub fn va_00dfb430(obj: Option<i32>, a: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, a); }
}
pub fn va_00dfb950(obj: Option<i32>, a: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, a); }
}
pub fn va_00dfba50(obj: Option<i32>, a: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, a); }
}
pub fn va_00dfc810(obj: Option<i32>, a: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, a); }
}
// 行564: 非 null のときヘルパ呼び出し。
pub fn va_00dfbbf0(obj: Option<i32>, a: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(o) = obj { call(o, a); }
}
// 行567: 非 null のときヘルパへディスパッチ。
pub fn dispatch_to_helper(helper: Option<i32>, value: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(h) = helper { call(h, value); }
}
// 行537: ヘルパ先頭と +4 の両方へ同じ値を渡す。
pub fn call_method_on_both_helpers(helper: Option<i32>, value: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(h) = helper {
        call(h, value);
        call(h + 4, value);
    }
}
// 行565: +4 ずらしたヘルパへだけ渡す (引数はポインタを int 化したものとしてモデル化)。
pub fn va_00dfbc30(target: Option<i32>, b: i32, call: &mut dyn FnMut(i32, i32)) {
    if let Some(t) = target { call(t + 4, b); }
}
// 行540: +4 の部分オブジェクトを先に、次に本体を処理する (順序がトレースどおり)。
pub fn va_00dfb490(self_id: i32, call: &mut dyn FnMut(i32)) {
    call(self_id + 4);
    call(self_id);
}
// 行566: +4 の部分オブジェクトだけを処理する。
pub fn va_00dfbc70(self_id: i32, call: &mut dyn FnMut(i32)) {
    call(self_id + 4);
}
// 行589: 無条件に Run を呼ぶ。
pub fn va_00dfc3b0(target: i32, call: &mut dyn FnMut(i32)) { call(target); }

// 行556: 参照があれば removeReference してから 0 を書く。
pub fn va_00dfb9d0(slot: &mut Option<i32>, remove_ref: &mut dyn FnMut(i32)) {
    if let Some(p) = *slot {
        remove_ref(p);
        *slot = None;
    }
}

// 行551: vtable シームを書き、更新フラグがあれば update を呼ぶ。
pub struct VObj { pub vptr: usize }
pub fn reset_vtable(obj: Option<&mut VObj>, update: i32, vtable_seam: usize, call: &mut dyn FnMut()) {
    if let Some(o) = obj {
        o.vptr = vtable_seam;
        if update != 0 { call(); }
    }
}
// 行563: vtable シームを書き、a が非ゼロなら後処理を呼ぶ。
pub fn va_00dfbb50(obj: Option<&mut VObj>, a: i32, vtable_seam: usize, call: &mut dyn FnMut()) {
    if let Some(o) = obj {
        o.vptr = vtable_seam;
        if a != 0 { call(); }
    }
}
// 行557: 先頭へ vtable シーム、その後 +2 ワードのヘルパへ値を渡す。
pub fn va_00dfb9f0(target: Option<&mut [i32; 4]>, value: i32, vtable_seam: i32, call: &mut dyn FnMut(i32)) {
    if let Some(t) = target {
        t[0] = vtable_seam;
        call(value);
    }
}
// 行571: vtable A を書き、+0x14 のヘルパを呼び、最後に vtable B を書く。
pub fn va_00dfbdf0(p: Option<&mut [i32; 6]>, a: i32, vt_a: i32, vt_b: i32, call: &mut dyn FnMut(i32)) {
    if let Some(b) = p {
        b[0] = vt_a;
        call(a);
        b[0] = vt_b;
    }
}
// 行592: 先頭へ vtable シームを書き、+8 ワードの部分オブジェクトへ転送する。
pub fn va_00dfc3e0(obj: Option<&mut [usize; 9]>, a2: i32, vtable_seam: usize, call: &mut dyn FnMut(i32)) {
    if let Some(o) = obj {
        o[0] = vtable_seam;
        call(a2);
    }
}
// 行622: vptr を書き、flag かつ unk9a があればフラグ付き呼び出しを行う。
pub struct ObjC970 { pub vptr: usize, pub unk9a: u8 }
pub fn va_00dfc970(obj: Option<&mut ObjC970>, flag: i32, vtable_seam: usize, call: &mut dyn FnMut(i32)) {
    if let Some(o) = obj {
        o.vptr = vtable_seam;
        if flag != 0 && o.unk9a != 0 { call(1); }
    }
}
// 行569: vtable 群の初期化。二重書き・フラグ値 0→2 の順序をトレースどおりに再現する。
#[derive(Default)]
pub struct ObjBcf0 { pub vptr00: usize, pub flag09: u8, pub vptr24: usize, pub vptr1c: usize }
pub fn init_vtable(o: Option<&mut ObjBcf0>, flag: i32, seams: [usize; 5]) {
    if let Some(s) = o {
        s.vptr00 = seams[0];
        if flag != 0 { s.flag09 = 0; }
        s.vptr00 = seams[1];
        s.vptr24 = seams[2];
        s.vptr1c = seams[3];
        s.vptr24 = seams[4];
        if flag != 0 { s.flag09 = 2; }
    }
}
// 行510: p と b がともに真のとき各オフセットを順にゼロ化し、先頭へ 1 を書く。
pub fn va_00df64d0(p: Option<&mut [u8; 0x2c]>, b: i32) {
    if let Some(buf) = p {
        if b != 0 {
            buf[0x20..0x22].copy_from_slice(&0u16.to_le_bytes());
            buf[0x22..0x24].copy_from_slice(&0u16.to_le_bytes());
            buf[0x24..0x28].copy_from_slice(&0i32.to_le_bytes());
            buf[0x28..0x2c].copy_from_slice(&0i32.to_le_bytes());
            buf[0..4].copy_from_slice(&1i32.to_le_bytes());
            buf[0x10..0x14].copy_from_slice(&0i32.to_le_bytes());
        }
    }
}
// 行511 / 行547 / 行625: 配置コンストラクタ呼び出し (シーム)。625 のみ null ガード付き。
pub fn va_00df6500(p: i32, finishing: i32, construct: &mut dyn FnMut(i32, i32)) { construct(p, finishing); }
pub fn va_00dfb570(p: i32, finishing: i32, construct: &mut dyn FnMut(i32, i32)) { construct(p, finishing); }
pub fn va_00dfca00(p: Option<i32>, finishing: i32, construct: &mut dyn FnMut(i32, i32)) {
    if let Some(x) = p { construct(x, finishing); }
}
// 行520: フィールドコピー。トレースのオフセット順そのままでコピーする。
pub fn copy_fields(src: &[u8], dst: &mut [u8]) {
    for off in [0x14usize, 0x1c, 0x10, 0x20, 0x24, 0x38, 0x28, 0x2c, 0x30, 0x3c, 0x34, 0x40] {
        dst[off..off + 4].copy_from_slice(&src[off..off + 4]);
    }
}
// 行525: 2 つのメンバへ順に参照加算系の呼び出しを行う (各々存在時のみ)。
pub struct Obj9840 { pub member18: Option<i32>, pub member10: Option<i32> }
pub fn va_00df9840(o: &Obj9840, add_ref: &mut dyn FnMut(i32, i32), notify: &mut dyn FnMut(i32, i32)) {
    if let Some(m) = o.member18 { add_ref(m, 1); }
    if let Some(m) = o.member10 { notify(m, 1); }
}
// 行517: 型 0..=5 のいずれでも、参照カウントを減らし 0 になれば破棄シームを呼ぶ。常時 1 を返す。
pub fn va_00df7a90(ty: u8, counter: &mut i32, destroy: &mut dyn FnMut()) -> i32 {
    match ty {
        0 | 1 | 2 | 3 | 4 | 5 => {
            *counter -= 1;
            if *counter == 0 { destroy(); }
        }
        _ => {}
    }
    1
}
