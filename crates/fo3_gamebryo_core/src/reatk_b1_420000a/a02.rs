//! a02: フラグ振分・ベクタ初期化・グリッド充填・スコープハンドル・
//! 予約・正規化・リンク配列・通知・TLS転送・地面問い合わせの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a02.rs

#[cfg(test)]
#[path = "a02_tests.rs"]
mod tests;

// ================= 0x004374e0 =================
/// フラグ振分（0x004374e0）: アイテムがあれば flags bit0 で 2 つの処理
/// （シーム）のどちらかを呼ぶ。
pub fn flag_dispatch(item_flags: Option<u8>, call_a: &mut dyn FnMut(), call_b: &mut dyn FnMut()) {
    if let Some(flags) = item_flags {
        if flags & 1 != 0 {
            call_a();
        } else {
            call_b();
        }
    }
}

// ================= 0x004320f0 =================
/// 生ベクタの見え方。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RawVec {
    /// 開始ポインタ id。
    pub first: u32,
    /// 終端ポインタ id。
    pub last: u32,
    /// 容量終端ポインタ id。
    pub cap: u32,
    /// +0x10。
    pub f10: i32,
    /// +0x14。
    pub f14: i32,
}

/// 生ベクタの破棄初期化（0x004320f0）: 5 フィールドを順に 0 にし、
/// 空範囲の消去（シーム）を呼ぶ。
pub fn raw_vec_reset(v: &mut RawVec, erase: &mut dyn FnMut()) {
    v.first = 0;
    v.last = 0;
    v.cap = 0;
    v.f10 = 0;
    v.f14 = 0;
    erase();
}

// ================= 0x004384b0 =================
/// グリッド充填（0x004384b0）: モードが 5 のときだけ、size×size の
/// 全セルへ型表の値を順に設定（シーム）する。
pub fn grid_fill(mode: i32, size: u32, types: &[Vec<u8>], set: &mut dyn FnMut(u32, u32, u8)) {
    if mode == 5 {
        for row in 0..size {
            for col in 0..size {
                set(row, col, types[row as usize][col as usize]);
            }
        }
    }
}

// ================= 0x0042cc90 / 0x0042cc00 =================
/// スコープハンドルの共通トレース: 取得（シーム）したオブジェクトを
/// 保持し、スコープ終了時に参照数を減らし（シーム）、0 なら破棄する。
fn scoped_handle_impl(
    obj: u32,
    dec: &mut dyn FnMut(u32) -> i32,
    delete: &mut dyn FnMut(u32),
) {
    if obj != 0 && dec(obj) == 0 {
        delete(obj);
    }
}

/// 4 引数版スコープハンドル経由の呼び出し（0x0042cc90）。
pub fn scoped_handle4(
    args: (i32, i32, i32, i32),
    fill: &mut dyn FnMut((i32, i32, i32, i32)) -> u32,
    dec: &mut dyn FnMut(u32) -> i32,
    delete: &mut dyn FnMut(u32),
) {
    let obj = fill(args);
    scoped_handle_impl(obj, dec, delete);
}

/// 5 引数版スコープハンドル経由の呼び出し（0x0042cc00）。
pub fn scoped_handle5(
    args: (i32, i32, i32, i32, i32),
    fill: &mut dyn FnMut((i32, i32, i32, i32, i32)) -> u32,
    dec: &mut dyn FnMut(u32) -> i32,
    delete: &mut dyn FnMut(u32),
) {
    let obj = fill(args);
    scoped_handle_impl(obj, dec, delete);
}

// ================= 0x004315d0 =================
/// 予約状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ReserveState {
    /// 開始ポインタ id。
    pub begin: u32,
    /// 現在ポインタ id。
    pub current: u32,
    /// 終端ポインタ id（要素あたり 4 バイト）。
    pub end: u32,
}

/// 容量予約（0x004315d0）: 3 ポインタを 0 にし、n が 0 なら false。
/// n が 0x3fffffff を超えたら失敗（シーム、戻らない）。確保（シーム、
/// ヒントは 0 にした開始ポインタ）し、開始／現在へ結果、終端へ
/// 結果+4n を書いて true。
pub fn reserve(
    s: &mut ReserveState,
    n: u32,
    alloc: &mut dyn FnMut(u32, u32) -> u32,
    fail: &mut dyn FnMut(),
) -> bool {
    s.begin = 0;
    s.current = 0;
    s.end = 0;
    if n == s.begin {
        return false;
    }
    if n > 0x3fff_ffff {
        fail();
        panic!("noreturn seam returned");
    }
    let hint = s.begin;
    let p = alloc(n, hint);
    s.begin = p;
    s.current = p;
    s.end = p + n * 4;
    true
}

// ================= 0x00433910 =================
/// 真偽大域の切替転送（0x00433910）: 大域を反転して保持し、モードが
/// あればモードへ、無ければ子へ新しい値を渡す。
pub fn toggle_bool_dispatch(
    global: &mut bool,
    mode: u32,
    mode_call: &mut dyn FnMut(bool),
    child_call: &mut dyn FnMut(bool),
) {
    let flag = !*global;
    *global = flag;
    if mode != 0 {
        mode_call(flag);
    } else {
        child_call(flag);
    }
}

// ================= 0x00433950 =================
/// バイトガード対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ByteGuard {
    /// +0x60 のバイト。
    pub value: u8,
    /// +0x34。
    pub field34: i32,
}

/// バイト設定（0x00433950）: 値が変わるときだけ書き、大域フラグがあり
/// +0x34 が 0 のときだけ通知（シーム）する。
pub fn set_byte_guarded(o: &mut ByteGuard, v: u8, global_flag: bool, notify: &mut dyn FnMut(u8)) {
    if o.value != v {
        o.value = v;
        if global_flag && o.field34 == 0 {
            notify(v);
        }
    }
}

// ================= 0x00437500 =================
/// パス転送（0x00437500）: パスが無ければ戻る。対象解決（管理オブジェ
/// クトのフラグ bit0 で子対象、他は既定対象）を行い、対象が無ければ
/// 戻る。パスへ ".hkx" を連結して対象へ渡す。
pub fn path_dispatch(
    path: Option<&str>,
    manager: Option<(u8, u32)>,
    default_target: u32,
    call: &mut dyn FnMut(&str),
) {
    let path = match path {
        Some(p) => p,
        None => return,
    };
    let target = match manager {
        Some((flags, sub)) if flags & 1 != 0 => sub,
        _ => default_target,
    };
    if target == 0 {
        return;
    }
    let mut buf = String::with_capacity(0x104);
    buf.push_str(path);
    buf.push_str(".hkx");
    call(&buf);
}

// ================= 0x00432c00 =================
/// ベクタ正規化（0x00432c00）: 二乗和の平方根（f64 経由）を長さとし、
/// 1e-6 より大きければ逆数で割って長さを返し、そうでなければ全成分
/// を 0 にして 0.0 を返す。
pub fn normalize(v: &mut [f32; 3]) -> f32 {
    let dot = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let len = (dot as f64).sqrt() as f32;
    if len > 1e-6 {
        let inv = 1.0f32 / len;
        v[0] *= inv;
        v[1] *= inv;
        v[2] *= inv;
        return len;
    }
    v[0] = 0.0;
    v[1] = 0.0;
    v[2] = 0.0;
    0.0
}

// ================= 0x0043c1d0 =================
/// リンク配列。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkArray {
    /// データ。
    pub data: Vec<u32>,
    /// 論理サイズ。
    pub size: u32,
    /// 非ゼロ要素数。
    pub count: u32,
}

/// リンク配列への設定（0x0043c1d0）: 範囲外なら size を伸ばし値が
/// 非ゼロなら count を増やす。範囲内なら遷移に応じて count を増減
/// させる。最後に値を書く。
pub fn link_array_set(a: &mut LinkArray, index: u32, value: u32) {
    let i = index as usize;
    if index >= a.size {
        a.size = index + 1;
        if a.data.len() <= i {
            a.data.resize(i + 1, 0);
        }
        if value != 0 {
            a.count += 1;
        }
    } else if value != 0 {
        if a.data[i] == 0 {
            a.count += 1;
        }
    } else if a.data[i] != 0 {
        a.count -= 1;
    }
    a.data[i] = value;
}

// ================= 0x0042e2f0 =================
/// 付属スロット通知（0x0042e2f0）: 付属があればスロット 7,8 の子に
/// ついて、子のペイロードと (flags>>16) のバイトで管理者へ通知
/// （シーム）する。その後、自身を除去（シーム）する。
pub fn notify_attachments(
    slots: Option<&[u32; 9]>,
    flags: i64,
    notify: &mut dyn FnMut(u32, u8),
    remove: &mut dyn FnMut(),
) {
    if let Some(slots) = slots {
        for i in 7..9usize {
            let child = slots[i];
            if child != 0 {
                notify(child, (flags >> 16) as u8);
            }
        }
    }
    remove();
}

// ================= 0x00434590 / 0x004345e0 =================
/// スマートポインタ代入の共通トレース: 対象が変わるときだけ、旧対象
/// の参照を減らし（シーム）、新対象を保持して参照を増やす（シーム）。
pub fn smart_assign(
    current: &mut u32,
    new: u32,
    dec: &mut dyn FnMut(u32),
    inc: &mut dyn FnMut(u32),
) {
    if *current != new {
        if *current != 0 {
            dec(*current);
        }
        *current = new;
        if *current != 0 {
            inc(*current);
        }
    }
}

