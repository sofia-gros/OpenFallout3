//! a02b: スレッド生成・子生成・中央対象・境界・名前報告・カメラ・地面問い合わせの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000a/a02b.rs
#[cfg(test)]
#[path = "a02b_tests.rs"]
mod tests;

// ================= 0x0042c320 =================
/// スレッドコンストラクタの結果。
#[derive(Clone, Debug, PartialEq)]
pub struct ThreadCtor {
    /// 基底の優先度。
    pub priority: i32,
    /// 基底の名前。
    pub name: &'static str,
    /// +0x24 のフラグ。
    pub flag24: bool,
    /// +0x28 のポインタ id。
    pub ptr28: u32,
}

/// スレッド生成（0x0042c320）: 基底を (3, "BackgroundCloneThread") で
/// 初期化し、フラグを false、ポインタを 0 とし、キューを (a, 8) で
/// 生成（シーム）する。
pub fn thread_ctor(a: i32, create_queue: &mut dyn FnMut(i32, i32)) -> ThreadCtor {
    let t = ThreadCtor { priority: 3, name: "BackgroundCloneThread", flag24: false, ptr28: 0 };
    create_queue(a, 8);
    t
}

// ================= 0x00433ff0 =================
/// 子の取得または生成（0x00433ff0）: 子が無く、プレイヤーがいてその
/// フラグが立っていないときだけ生成（シーム）する。
pub fn get_or_create_child(child: &mut u32, player_flag: Option<bool>, create: &mut dyn FnMut() -> u32) -> u32 {
    if *child == 0 {
        if let Some(flag) = player_flag {
            if !flag {
                *child = create();
            }
        }
    }
    *child
}

// ================= 0x0043b770 =================
/// 中央対象の取得（0x0043b770）: キャッシュが無ければ寸法の半分同士
/// の座標で検索（シーム）して対象を得る。対象があれば値で呼び出し
/// （シーム）、無ければ 0。
pub fn center_target(
    cached: u32,
    dimension: u32,
    lookup: &mut dyn FnMut(u32, u32) -> u32,
    call: &mut dyn FnMut(u32, u32) -> u32,
    value: u32,
) -> u32 {
    let mut target = cached;
    if target == 0 {
        let center = dimension >> 1;
        target = lookup(center, center);
    }
    if target != 0 {
        return call(target, value);
    }
    0
}

// ================= 0x00433030 =================
/// 境界オブジェクト（6 フィールド分）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoundsObj {
    /// [+0x24, +0x28, +0x2c, +0x30, +0x48, +0x4c]。
    pub f: [i32; 6],
}

/// 境界リセット（0x00433030）: 6 フィールドへ順に 0x7fffffff を書く。
pub fn reset_bounds(o: &mut BoundsObj) {
    for v in o.f.iter_mut() {
        *v = 0x7fff_ffff;
    }
}

// ================= 0x00434630 =================
/// ヒープ文脈つき生成（0x00434630）: TLS スロットへ 0x1d を保存して
/// から生成（シーム）し、終了時に元の値へ戻す。
pub fn heap_ctx_create(tls: &mut i32, create: &mut dyn FnMut() -> u32) -> u32 {
    let saved = *tls;
    *tls = 0x1d;
    let elem = create();
    *tls = saved;
    elem
}

// ================= 0x00436770 =================
/// 名前群の報告（0x00436770）: スコープタスク 7 の下で（呼び出し側の
/// 文脈シーム前提）、先頭 5 名前は空でなければ報告（シーム、引数
/// 5,0,0,1,1,0）し、6 番目が空でなければパスを整形（シーム）して
/// 読み込む（シーム）。
pub fn report_names(
    names: [&str; 6],
    report: &mut dyn FnMut(&str),
    load: &mut dyn FnMut(&str),
    format_path: &mut dyn FnMut(&str) -> String,
) {
    for name in &names[..5] {
        if !name.is_empty() {
            report(name);
        }
    }
    if !names[5].is_empty() {
        let path = format_path(names[5]);
        load(&path);
    }
}

// ================= 0x00437150 =================
/// カメラベクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraVec {
    /// +0x00 の 4 成分。
    pub base: [f32; 4],
    /// +0x10 の 4 成分。
    pub mid: [f32; 4],
    /// +0x90 の 4 成分。
    pub hi: [f32; 4],
}

/// カメラベクタ（0x00437150）: チェック（引数）が真なら mid へ
/// hi+base を書く。その後 mid の先頭 3 成分へ大域倍率（f64 定数
/// シーム）を掛けて返す。
pub fn camera_vector(c: &mut CameraVec, check: bool, scale: f64) -> [f32; 3] {
    if check {
        for i in 0..4 {
            c.mid[i] = c.hi[i] + c.base[i];
        }
    }
    [
        (c.mid[0] as f64 * scale) as f32,
        (c.mid[1] as f64 * scale) as f32,
        (c.mid[2] as f64 * scale) as f32,
    ]
}

// ================= 0x00430f70 =================
/// TLS データ転送（0x00430f70）: データを取得（無ければ生成）し、
/// 4 引数で転送（シーム）する。tls_dispatch と異なり戻り値はない。
pub fn tls_forward(
    get: &mut dyn FnMut() -> u32,
    create: &mut dyn FnMut() -> u32,
    call: &mut dyn FnMut(u32, i32, i32, i32, i32),
    args: (i32, i32, i32, i32),
) {
    let mut data = get();
    if data == 0 {
        data = create();
    }
    call(data, args.0, args.1, args.2, args.3);
}

// ================= 0x004334a0 =================
/// コントローラ更新（0x004334a0）: 述語（引数）が真なら時刻は
/// g1*g2、偽なら g3。コントローラへ時刻を渡し、ノードへ g4 を時刻
/// とする更新データを渡す（どちらもシーム）。
#[allow(clippy::too_many_arguments)]
pub fn update_controller(
    pred: bool,
    g1: f32,
    g2: f32,
    g3: f32,
    g4: f32,
    controller: &mut dyn FnMut(f32),
    node: &mut dyn FnMut(f32),
) {
    let time = if pred { g1 * g2 } else { g3 };
    controller(time);
    node(g4);
}

// ================= 0x004302c0 =================
/// 生成時にスロットへ格納するシングルトン取得（0x004302c0）。
pub fn singleton_store(slot: &mut u32, create: &mut dyn FnMut() -> u32) -> u32 {
    if *slot == 0 {
        *slot = create();
    }
    *slot
}

// ================= 0x00433510 =================
/// +0x34 があればそちらへ、無ければ +0x08 へ転送（0x00433510）。
pub fn dispatch34_or08(obj34: u32, call34: &mut dyn FnMut(u32), call08: &mut dyn FnMut()) {
    if obj34 != 0 {
        call34(obj34);
    } else {
        call08();
    }
}

// ================= 地面問い合わせ共通 (0x00435950 / 0x00435a50) =================
/// 座標からセル座標への変換と境界調整（両関数の共通トレース）。
fn cell_coords(x: f32, y: f32) -> (i32, i32) {
    let mut cx = x as i32;
    let mut cy = y as i32;
    if cx % 4096 == 0 && (x as f64) < cx as f64 {
        cx -= 1;
    }
    if cy % 4096 == 0 && (y as f64) < cy as f64 {
        cy -= 1;
    }
    (cx >> 12, cy >> 12)
}

/// 地面問い合わせ（0x00435950）: 法線へ既定値（シーム）を入れ z を
/// 1.0 にし、セルがあり状態が 2..=6 なら地面へ問い合わせる。
pub fn land_query(
    position: [f32; 3],
    normal: &mut [f32; 3],
    out: &mut [f32; 3],
    default_normal: [f32; 3],
    get_cell: &mut dyn FnMut(i32, i32) -> Option<u8>,
    query: &mut dyn FnMut(&[f32; 3], &mut [f32; 3], &mut [f32; 3]) -> bool,
) -> bool {
    let (cx, cy) = cell_coords(position[0], position[1]);
    *normal = default_normal;
    normal[2] = 1.0;
    if let Some(state) = get_cell(cx, cy) {
        if (2..=6).contains(&state) {
            return query(&position, normal, out);
        }
    }
    false
}

/// 地面問い合わせ 2（0x00435a50）: 法線なし版。状態ゲートは同じ。
pub fn land_query2(
    position: [f32; 3],
    out: &mut [f32; 4],
    get_cell: &mut dyn FnMut(i32, i32) -> Option<u8>,
    query: &mut dyn FnMut(&[f32; 3], &mut [f32; 4]) -> bool,
) -> bool {
    let (cx, cy) = cell_coords(position[0], position[1]);
    if let Some(state) = get_cell(cx, cy) {
        if (2..=6).contains(&state) {
            return query(&position, out);
        }
    }
    false
}
