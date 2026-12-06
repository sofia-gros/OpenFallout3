//! a03b: 初期化・プロセス振分・リスナ・フォーム処理・遅延ディスパッチ・螺旋検索・グリッド圧縮の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a03b.rs
#[cfg(test)]
#[path = "a03b_tests.rs"]
mod tests;

// ================= 0x00432e50 =================
/// 初期化対象（13 フィールド）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CtorObj {
    /// [+0x00, +0x04, +0x08, +0x0c, +0x10, +0x14, +0x18, +0x1c,
    ///  +0x20(バイト), +0x24, +0x28, +0x2c, +0x30]。
    pub f: [i32; 13],
}

/// コンストラクタ初期化（0x00432e50）: 大域ベクタ（シーム値）を
/// 2 組書き、残りを 0 にする。
pub fn ctor_init(g: (i32, i32, i32)) -> CtorObj {
    CtorObj { f: [0, 0, g.0, g.1, g.2, g.0, g.1, g.2, 0, 0, 0, 0, 0] }
}

// ================= 0x0043c140 =================
/// プロセス振分（0x0043c140）: 参照と対象が両方あれば、フラグ bit0
/// が無ければ取得（シーム）した処理へ転送し（処理が無ければ何も
/// しない）、あれば参照へ直接転送する。
#[allow(clippy::too_many_arguments)]
pub fn process_dispatch(
    refr: Option<u32>,
    flags: u8,
    target: Option<u32>,
    get_proc: &mut dyn FnMut(u32) -> u32,
    proc_call: &mut dyn FnMut(u32),
    direct_call: &mut dyn FnMut(u32),
) {
    if let (Some(r), Some(_)) = (refr, target) {
        if flags & 1 == 0 {
            let proc = get_proc(r);
            if proc != 0 {
                proc_call(proc);
            }
        } else {
            direct_call(r);
        }
    }
}

// ================= 0x0043b950 =================
/// リスナ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Listener {
    /// id。
    pub id: i32,
    /// 値。
    pub value: f32,
}

/// リスナ生成（0x0043b950）: 基底を (a, b) で初期化し、レジストリが
/// 無ければ生成（シーム）し、自身を登録（シーム）する。登録引数の
/// 自身 id は呼び出し側で結線するため 0 を渡す。
pub fn listener_ctor(
    a: i32,
    b: f32,
    registry: &mut u32,
    create: &mut dyn FnMut() -> u32,
    add: &mut dyn FnMut(u32, u32),
) -> Listener {
    let l = Listener { id: a, value: b };
    if *registry == 0 {
        *registry = create();
    }
    add(*registry, 0);
    l
}

// ================= 0x0043bb00 =================
/// フォーム処理（0x0043bb00）: フラグを先に読み、仮想処理（シーム）
/// の結果を保持する。フラグが無ければバッファのバイト（シーム）を、
/// あれば 1 を設定（シーム）する。バッファの終了述語（シーム）が
/// 真なら 1 で確定（シーム）する。結果を返す。
pub fn form_process(
    flags: u32,
    v20: &mut dyn FnMut() -> bool,
    buf_byte: &mut dyn FnMut() -> u8,
    set: &mut dyn FnMut(u8),
    buf_done: &mut dyn FnMut() -> bool,
    confirm: &mut dyn FnMut(i32),
) -> bool {
    let flag = flags & 1 != 0;
    let result = v20();
    if !flag {
        let b = buf_byte();
        set(b);
    } else {
        set(1);
    }
    if buf_done() {
        confirm(1);
    }
    result
}

// ================= 0x0042f9f0 =================
/// 作業チェック（0x0042f9f0）: 状態が 4 以上で、キューが無いか
/// キューが空（シーム）なら管理者へ委ねる（シーム）。
pub fn work_check(
    state: i32,
    queue: Option<u32>,
    is_empty: &mut dyn FnMut(u32) -> bool,
    manager: &mut dyn FnMut(),
) {
    if state >= 4 {
        if queue.is_none() || is_empty(queue.unwrap()) {
            manager();
        }
    }
}

// ================= 0x0042fa50 =================
/// 遅延ディスパッチ（0x0042fa50）: +0x1c が 0 で +0x0c が 6 でない
/// ときだけ管理者へ登録（シーム）し、常に対象のスロット処理
/// （シーム）の結果を返す。
pub fn lazy_dispatch(
    field1c: u32,
    field0c: u32,
    register: &mut dyn FnMut(),
    slot: &mut dyn FnMut() -> i32,
) -> i32 {
    if field1c == 0 && field0c != 6 {
        register();
    }
    slot()
}

// ================= 0x004331b0 =================
/// 螺旋検索（0x004331b0）: 中心から輪を広げながらセルスロット
/// （シーム）を探し、述語（シーム）を満たす最初のスロットを返す。
/// 各輪では上辺・下辺を左から右へ、次に左辺・右辺を内側だけ走査する。
pub fn spiral_search(
    dimension: u32,
    lookup: &mut dyn FnMut(u32, u32) -> u32,
    ok: &mut dyn FnMut(u32) -> bool,
) -> u32 {
    let mut result = 0u32;
    let half = dimension >> 1;
    let mut r = 0u32;
    while r < half {
        if r == 0 {
            let s = lookup(half, half);
            if ok(s) {
                result = s;
            }
        } else {
            let hi = half + r;
            let lo = half - r;
            let mut i = lo;
            while i <= hi {
                let s = lookup(i, hi);
                if ok(s) {
                    result = s;
                    break;
                }
                let s = lookup(i, lo);
                if ok(s) {
                    result = s;
                    break;
                }
                i += 1;
            }
            if result == 0 {
                let mut i = lo + 1;
                while i < hi {
                    let s = lookup(lo, i);
                    if ok(s) {
                        result = s;
                        break;
                    }
                    let s = lookup(hi, i);
                    if ok(s) {
                        result = s;
                        break;
                    }
                    i += 1;
                }
            }
        }
        if result != 0 {
            break;
        }
        r += 1;
    }
    result
}

// ================= 0x004336d0 =================
/// グリッド圧縮（0x004336d0）: 現在位置と目標が同じなら戻る。
/// n*n から走査し、目標中心の範囲内に入るセルがあれば直前の外れ
/// 位置へ詰め（memmove 相当を実データで実行）、走査を続ける。
#[allow(clippy::too_many_arguments)]
pub fn grid_compact(
    cells: &mut Vec<u32>,
    cell_count: u32,
    dimension: u32,
    cur_x: i32,
    target_x: i32,
    target_y: i32,
    coords: &mut dyn FnMut(u32) -> (i32, i32),
) {
    if cur_x == target_x {
        return;
    }
    let n = dimension;
    let half = (n >> 1) as i32;
    let mut last = 0u32;
    let mut i = n * n;
    loop {
        let c = if i < cell_count.saturating_sub(1) {
            cells[i as usize]
        } else {
            0
        };
        if c == 0 {
            break;
        }
        let (x, y) = coords(c);
        let dx = target_x - x;
        let dy = target_y - y;
        if dx >= -half && dx <= half && dy >= -half && dy <= half && last != 0 {
            let (from, to, len) = (last as usize, (last + 1) as usize, (i - last) as usize);
            cells.copy_within(from..from + len, to);
            cells[last as usize] = c;
            i = last + 1;
            last = 0;
        } else {
            last = i;
        }
        i += 1;
    }
}

// ================= 0x0043b8a0 =================
/// リスナ 2（種類バイトと値の順序が 0x0043b950 と異なる）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Listener2 {
    /// +0x04 の種類。
    pub kind: u8,
    /// +0x08 の値。
    pub value: i32,
}

/// リスナ生成 2（0x0043b8a0）: 基底を (値, 種類) で初期化し、管理者
/// が無ければ生成（シーム）し、自身を登録（シーム）する。
pub fn listener_ctor2(
    value: i32,
    kind: u8,
    manager: &mut u32,
    create: &mut dyn FnMut() -> u32,
    add: &mut dyn FnMut(u32, u32),
) -> Listener2 {
    let l = Listener2 { kind, value };
    if *manager == 0 {
        *manager = create();
    }
    add(*manager, 0);
    l
}
