//! a06: キューモデル読み込み・ランナー・キューチェック・ワールド
//! 退避・行列ポインタ・セル取得・管理者生成・所有者登録の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a06.rs

#[cfg(test)]
#[path = "a06_tests.rs"]
mod tests;

// ================= 0x00427bc0 =================
/// モデル読み込みの状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelState {
    /// モデル id。
    pub model: u32,
    /// フラグ。
    pub flags: u8,
}

/// キューモデル読み込み（0x00427bc0）: 文脈ガード（呼び出し側シーム
/// 前提）の下で、名前が空なら何もしない。読み込み（シーム）でモデル
/// が得られればフラグへ 8 を立てて終わる。ファイルを開き（シーム）、
/// 開通（シーム）するかフラグ bit4 があれば生成（シーム）し、他は
/// エラー（シーム、見つからない/読み込めないの別はファイル有無）。
#[allow(clippy::too_many_arguments)]
pub fn model_load(
    st: &mut ModelState,
    name: &str,
    load_model: &mut dyn FnMut(&str) -> u32,
    open_file: &mut dyn FnMut(i32, i32) -> u32,
    stream_open: &mut dyn FnMut(&str, u32) -> bool,
    create: &mut dyn FnMut(&str, bool, bool) -> u32,
    error: &mut dyn FnMut(bool, &str),
) {
    if name.is_empty() {
        return;
    }
    st.model = load_model(name);
    if st.model != 0 {
        st.flags |= 8;
        return;
    }
    let file = open_file(0, 1);
    if (file != 0 && stream_open(name, file)) || (st.flags & 0x10) != 0 {
        st.model = create(name, (st.flags & 1) != 0, ((st.flags >> 5) & 1) != 0);
    } else {
        error(file != 0, name);
    }
}

// ================= 0x0042c1b0 =================
/// ランナー（0x0042c1b0）: タグガード（呼び出し側シーム前提）の下で
/// スクリプト文（シーム）を得て、無ければ、または空なら戻る。
/// 第 1 生成（シーム）の結果が 0 なら第 2 生成（シーム）を行い、
/// リスナがあれば通知（シーム）する。戻り値は (第1結果, 第2結果)。
#[allow(clippy::too_many_arguments)]
pub fn runner(
    a: u32,
    byte: u8,
    script_text: &mut dyn FnMut() -> Option<String>,
    create1: &mut dyn FnMut(u32, u8) -> u32,
    create2: &mut dyn FnMut(&str) -> u32,
    find_listener: &mut dyn FnMut(u32) -> Option<u32>,
    notify: &mut dyn FnMut(u32, u8),
) -> (u32, u32) {
    let text = match script_text() {
        Some(t) => t,
        None => return (0, 0),
    };
    if text.is_empty() {
        return (0, 0);
    }
    let first = create1(a, byte);
    let mut second = 0u32;
    if first == 0 {
        second = create2(&text);
    }
    if find_listener(a).is_some() {
        notify(a, byte);
    }
    (first, second)
}

// ================= 0x0042fc80 =================
/// キューチェック（0x0042fc80）: スコープ文脈（呼び出し側シーム
/// 前提）の下で、情報（シーム）が X 種ならフラグを落とす。確認
/// （シーム）が偽なら生成（シーム）、真なら適用（シーム）する。
/// その後 2 つの大域処理と後処理（シーム）を順に行う。
#[allow(clippy::too_many_arguments)]
pub fn queued_check(
    obj: u32,
    mgr: u32,
    flags: i64,
    info_is_x: &mut dyn FnMut(u32) -> Option<bool>,
    check: &mut dyn FnMut(u32, u32) -> bool,
    create: &mut dyn FnMut(u32),
    apply: &mut dyn FnMut(bool),
    global1: &mut dyn FnMut(u32, u8),
    global2: &mut dyn FnMut(u32, u8),
    finish: &mut dyn FnMut(),
) {
    let byte = (flags >> 16) as u8;
    let mut flag = true;
    if let Some(is_x) = info_is_x(obj) {
        if is_x {
            flag = false;
        }
    }
    if !check(mgr, obj) {
        create(obj);
    } else {
        apply(flag);
    }
    global1(mgr, byte);
    global2(mgr, byte);
    finish();
}

// ================= 0x00433f00 / 0x00433f70 =================
/// ワールド退避の共通トレース: 大域があれば、キャッシュセルが
/// 型 6 なら呼び、全セルを走査して型 6 のセルへ呼ぶ。
#[allow(clippy::too_many_arguments)]
fn world_unload_impl(
    global: u32,
    cached: Option<u32>,
    dimension: u32,
    type_of: &mut dyn FnMut(u32) -> u8,
    cell_at: &mut dyn FnMut(u32, u32) -> Option<(u32, u8)>,
    call: &mut dyn FnMut(u32),
) {
    if global != 0 {
        if let Some(cell) = cached {
            if type_of(cell) == 6 {
                call(cell);
            }
        }
        for x in 0..dimension {
            for y in 0..dimension {
                if let Some((c, t)) = cell_at(x, y) {
                    if t == 6 {
                        call(c);
                    }
                }
            }
        }
    }
}

/// ワールド退避 A（0x00433f00）: 呼び出しは引数 0 つき。
#[allow(clippy::too_many_arguments)]
pub fn world_unload(
    global: u32,
    cached: Option<u32>,
    dimension: u32,
    type_of: &mut dyn FnMut(u32) -> u8,
    cell_at: &mut dyn FnMut(u32, u32) -> Option<(u32, u8)>,
    call: &mut dyn FnMut(u32, i32),
) {
    world_unload_impl(global, cached, dimension, type_of, cell_at, &mut |c| call(c, 0));
}

/// ワールド退避 B（0x00433f70）: 呼び出しは引数なし。
#[allow(clippy::too_many_arguments)]
pub fn world_unload2(
    global: u32,
    cached: Option<u32>,
    dimension: u32,
    type_of: &mut dyn FnMut(u32) -> u8,
    cell_at: &mut dyn FnMut(u32, u32) -> Option<(u32, u8)>,
    call: &mut dyn FnMut(u32),
) {
    world_unload_impl(global, cached, dimension, type_of, cell_at, call);
}

// ================= 0x00434430 =================
/// 行列オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MatrixObj {
    /// +0x00 の 4 成分。
    pub base: [f32; 4],
    /// +0x10 の 4 成分。
    pub mid: [f32; 4],
    /// +0x90 の 4 成分。
    pub hi: [f32; 4],
}

/// 行列ポインタ（0x00434430）: 述語（引数）が真なら mid へ hi+base
/// を書く。mid の 4 成分を返す（原典は &unk10 を返す）。
pub fn matrix_ptr(o: &mut MatrixObj, pred: bool) -> [f32; 4] {
    if pred {
        for i in 0..4 {
            o.mid[i] = o.hi[i] + o.base[i];
        }
    }
    o.mid
}

// ================= 0x00434810 =================
/// セル取得（0x00434810）: 寸法の半分と原点から添字を求め、範囲内
/// なら配列から取得（シーム）する。得られずワールドがあれば
/// ハンドラ（シーム）へ委ねる。
#[allow(clippy::too_many_arguments)]
pub fn cell_get(
    x: i32,
    y: i32,
    origin_x: i32,
    origin_y: i32,
    dimension: u32,
    world: Option<u32>,
    lookup: &mut dyn FnMut(i32, i32) -> Option<u32>,
    handler: &mut dyn FnMut(i32, i32, u32) -> u32,
) -> u32 {
    let half = (dimension >> 1) as i32;
    let ix = half - origin_x + x;
    let iy = half - origin_y + y;
    let mut result = 0u32;
    if (ix as u32) < dimension && (iy as u32) < dimension && ix >= 0 && iy >= 0 {
        result = lookup(ix, iy).unwrap_or(0);
    }
    if result == 0 {
        if let Some(w) = world {
            result = handler(x, y, w);
        }
    }
    result
}

// ================= 0x00429220 =================
/// 管理者生成（0x00429220）: 値ディスパッチ（シーム）でノードを得て、
/// 数（シーム）を得る。ホルダがあれば確認（シーム）し、偽なら
/// その仮想確認（シーム）を行い、真なら数を 6 にする。生成
/// （シーム）の結果を出力へ代入（シーム）する。
#[allow(clippy::too_many_arguments)]
pub fn manager_create(
    a: u32,
    holder: Option<u32>,
    flag: i32,
    dispatch: &mut dyn FnMut(u32, u32) -> i32,
    count: &mut dyn FnMut(u32) -> i32,
    check_obj: &mut dyn FnMut(u32) -> bool,
    holder_vt: &mut dyn FnMut(u32) -> Option<u32>,
    vt_check: &mut dyn FnMut(u32) -> bool,
    create: &mut dyn FnMut(i32, i32, i32) -> u32,
    assign: &mut dyn FnMut(u32),
) {
    let node = dispatch(a, holder.unwrap_or(0));
    let mut n = count(a);
    if let Some(h) = holder {
        let mut b = check_obj(h);
        if !b {
            if let Some(v) = holder_vt(h) {
                b = vt_check(v);
            }
        }
        if b {
            n = 6;
        }
    }
    let tmp = create(node, flag, n);
    assign(tmp);
}

// ================= 0x0042bdf0 =================
/// 所有者登録（0x0042bdf0）: ハンドルがあれば登録（シーム）の成否で
/// フラグ bit2 を立て／消す。TLS フラグがあれば bit1 を立てる。
/// 最後にキューへ追加（シーム）する。
pub fn register_owner(
    flags: &mut u8,
    handle: Option<u32>,
    tls_flag: bool,
    register: &mut dyn FnMut(u32) -> bool,
    add: &mut dyn FnMut(),
) {
    if let Some(h) = handle {
        if register(h) {
            *flags |= 4;
        } else {
            *flags &= !4;
        }
    }
    if tls_flag {
        *flags |= 2;
    }
    add();
}
