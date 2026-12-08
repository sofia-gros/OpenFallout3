//! 第一群その5: 個別の小関数群（試行連鎖、時計、記録読み取り、振り分け等）。

/// 0x006f6930: フラグありなら試行0→（失敗なら）試行1、なしなら試行2。
/// 試行は「取得→あれば呼ぶ（引数 k, 1）→なければ 0」という原典の小関数を seam として受ける。
pub fn try_variants(flag: bool, attempt: &mut dyn FnMut(i32) -> i32) -> i32 {
    let mut result = 0;
    if flag {
        result = attempt(0);
        if result == 0 {
            result = attempt(1);
        }
    } else {
        result = attempt(2);
    }
    result
}

/// 0x006f07f0: 名前32バイト→（個数が 0xffff なら個数2バイト）→1バイト×2 を書き、
/// 個数を1減らして 0 より大きければ、初期化済み（ゼロ埋め）の次要素で同じ処理を繰り返す。
/// 原典は再帰だが、書き込み列は反復と同一になるため反復で表す。
/// 注: 個数0で呼ばれると減算が巻き戻って大量再帰になる原典の挙動はそのまま反復で再現される。
pub fn write_seen(name: [u8; 0x20], first: u8, second: u8, count: u16, write: &mut dyn FnMut(&[u8])) {
    let mut cur_name = name;
    let mut cur_first = first;
    let mut cur_second = second;
    let mut cur_count = count;
    loop {
        write(&cur_name);
        if cur_count == 0xffff {
            write(&cur_count.to_le_bytes());
        }
        write(&[cur_first]);
        write(&[cur_second]);
        cur_count = cur_count.wrapping_sub(1);
        if cur_count == 0 {
            break;
        }
        cur_name = [0u8; 0x20];
        cur_first = 0;
        cur_second = 0;
    }
}

/// 0x006f92e0: 取得15の値を、対象があれば対象へ格納してフラグ 0x40 を立て、値を返す。
pub fn fetch_store_value(get: &mut dyn FnMut(i32) -> f32, target: Option<&mut (f32, u32)>) -> f32 {
    let value = get(15);
    if let Some(t) = target {
        t.0 = value;
        t.1 |= 0x40;
    }
    value
}

/// 0x006f9af0: リストへ追加してから、フラグ設定 (0x800) を呼ぶ。
pub fn append_and_flag(value: i32, append: &mut dyn FnMut(i32), set_flag: &mut dyn FnMut(u32)) {
    append(value);
    set_flag(0x800);
}

/// 状態コピーの対象フィールド群（0x006e2700）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StateCopy {
    pub f00: f32,
    pub f04: f32,
    pub f08: f32,
    pub f0c: f32,
    pub f10: f32,
    pub f14: f32,
    pub f18: f32,
    pub f1c: f32,
    pub f20: f32,
    pub f24: f32,
    pub f28: f32,
    pub u2c: u32,
    pub u30: u32,
    pub f34: f32,
    pub f38: f32,
    pub b3c: u8,
    pub u40: u32,
}

/// 0x006e2700: 元があれば全フィールドを原典の代入順にコピーする。
pub fn copy_state(dst: &mut StateCopy, src: Option<&StateCopy>) {
    if let Some(s) = src {
        dst.f00 = s.f00;
        dst.f04 = s.f04;
        dst.f08 = s.f08;
        dst.f0c = s.f0c;
        dst.f10 = s.f10;
        dst.f14 = s.f14;
        dst.f18 = s.f18;
        dst.f1c = s.f1c;
        dst.f20 = s.f20;
        dst.f24 = s.f24;
        dst.f28 = s.f28;
        dst.u2c = s.u2c;
        dst.u30 = s.u30;
        dst.f34 = s.f34;
        dst.f38 = s.f38;
        dst.b3c = s.b3c;
        dst.u40 = s.u40;
    }
}

/// 文字格納の状態（0x006f43e0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CharState {
    pub flag_byte: u8,
    pub code: i32,
}

/// 0x006f43e0: 値をバイト欄へ格納し、値が 0 ならコード欄も 0 にする。
/// 原典は入力を無条件に参照する（入力なしは無効参照で一致対象外、記録のみ）。
pub fn store_char(state: &mut CharState, value: u8) {
    state.flag_byte = value;
    if value == 0 {
        state.code = 0;
    }
}

/// 0x006f9540: 対象があれば、その処理関数を呼ぶ。
pub fn forward_guarded(present: bool, call: &mut dyn FnMut()) {
    if present {
        call();
    }
}

/// 0x006e4060: 大域オブジェクトがあればスロットを呼び、常に 0 を返す。
pub fn call_slot_guarded(present: bool, call: &mut dyn FnMut()) -> i32 {
    if present {
        call();
    }
    0
}

/// 時計の状態（0x006e28b0）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClockState {
    pub year: f32,
    pub month: f32,
    pub day: f32,
    pub hour: f32,
    pub days_passed: f32,
    pub time_scale: f32,
    pub counter: i32,
}

/// 0x006e28b0: ゲーム時計を進める。刻み = 倍率×経過 / 3600。
/// 時が 24 を超えたら日を繰り上げ（do-while で24ずつ引く）、月の日数を超えたら月・年を繰り上げる。
/// 月の日数は呼び先 seam（引数は (char)(int)月 の値）。
pub fn clock_advance(state: &mut ClockState, delta: f32, days_in_month: impl Fn(i32) -> u16) {
    // Binary (0x6e28bf..): the product of the two floats is divided by the
    // double constant 3600.0 (at 0xdb3e18, .rdata offset 0x9b2818, LE
    // 000000000020ac40) and stored as float; h and days_passed likewise use
    // double literals (24.0 at 0xdd2740, offset 0x9d1140 = f64 24.0).
    // h itself is stored as float after the initial addition (fstp DWORD
    // at 0x6e28d4) and after each subtraction in the loop (fstp DWORD at
    // 0x6e2944), so h is held as f32 and every operation on it rounds
    // through that store before the comparison against 24.0.
    let step = (state.time_scale as f64 * delta as f64 / 3600.0) as f32;
    let mut h = (state.hour as f64 + step as f64) as f32;
    if h > 24.0 {
        let mut d = state.day;
        let mut m = state.month;
        let mut y = state.year;
        let days = days_in_month((m as i32) as i8 as i32);
        loop {
            h = (h as f64 - 24.0) as f32;
            d += 1.0;
            if h <= 24.0 {
                break;
            }
        }
        if d > days as f32 {
            d -= days as f32;
            m += 1.0;
            if m >= 12.0 {
                m -= 12.0;
                y += 1.0;
                state.year = y;
            }
            state.month = m;
        }
        state.day = d;
        state.counter += 1;
    }
    state.days_passed = (state.days_passed as f64 + step as f64 / 24.0) as f32;
    state.hour = h;
}

/// 0x006f6540: キューを取得し、引数の順序を入れ替えて (所有者, b, a) で呼ぶ。
/// 原典は取得結果を無条件に使う（取得が空なら無効参照で一致対象外、記録のみ）。
pub fn queue_forward_swapped(owner: u32, a: i32, b: i32, fetch: &mut dyn FnMut() -> u32, call: &mut dyn FnMut(u32, u32, i32, i32)) {
    let queue = fetch();
    call(queue, owner, b, a);
}

/// 0x006e1a20: 記録を読み、ヘッダ＋符号化部＋本体のバッファを組み立てて返す。
/// 先頭2バイトは [フラグ, 種別]、符号化は seam、残りは読み取り seam が埋める。
pub fn read_record(
    read: &mut dyn FnMut(&mut [u8]),
    width_of: &mut dyn FnMut(u32, &mut u32) -> u32,
    encode: &mut dyn FnMut(&mut [u8], u32, u32),
) -> Vec<u8> {
    let mut header = [0u8; 9];
    read(&mut header);
    let flags = header[7];
    let kind = header[8];
    let ty = (flags >> 6) as u32;
    let mut size: u32 = 0;
    let width = width_of(ty, &mut size);
    let total = (width + size + 2) as usize;
    let mut buf = vec![0u8; total];
    buf[1] = kind;
    buf[0] = flags;
    encode(&mut buf[2..], size, ty);
    if size != 0 {
        let start = 2 + width as usize;
        let end = start + size as usize;
        read(&mut buf[start..end]);
    }
    buf
}

/// 0x006f8bf0: ノードの種別で振り分けて転送し、自身のフラグが立っていれば対象フラグを落とす。
/// ノードなしなら自身の欄＋取得値、種別 0x39 なら第1欄へノード、0x41 なら第2欄へノード。
pub fn node_forward(
    node: Option<(u8, u32)>,
    self_field: u32,
    fetch: &mut dyn FnMut() -> u32,
    forward: &mut dyn FnMut(Option<u32>, Option<u32>),
    self_flag: bool,
    target_flag: &mut bool,
) {
    let mut v1: Option<u32> = None;
    let mut v2: Option<u32> = None;
    match node {
        None => {
            v1 = Some(self_field);
            v2 = Some(fetch());
        }
        Some((0x39, id)) => {
            v1 = Some(id);
        }
        Some((0x41, id)) => {
            v2 = Some(id);
        }
        Some(_) => {}
    }
    forward(v1, v2);
    if self_flag {
        *target_flag = false;
    }
}

/// 0x006f4f00: 対象があれば対象の値取得（対象欄の値, 引数, 外側識別子）、なければ自身の値取得。
pub fn actor_value_dispatch(
    target_field: Option<i32>,
    arg: i32,
    outer: u32,
    via_target: &mut dyn FnMut(i32, i32, u32) -> i32,
    via_self: &mut dyn FnMut(i32) -> i32,
) -> i32 {
    match target_field {
        Some(field) => via_target(field, arg, outer),
        None => via_self(arg),
    }
}