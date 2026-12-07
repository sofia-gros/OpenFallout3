// B108 下書き: 0048a-00492 範囲の残部（部分着地中心）。
// 下書き最大化フェーズのため PASS 主張はしない。未モデル化 callee は名前つきシームで分離。

/// VA 0048ad70（部分着地）: 走査で条件に合う要素があるか。走査はシーム。
pub fn inv_any_matching(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0048af80（部分着地）: ブロック読み込み本体。シーム。
pub fn load_block_b(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0048b290（部分着地）: モード別書式化文字列生成。前方で静的バッファを解放する前段をモデル化。
pub fn stat_string_reset(buffer_present: &mut bool) {
    if *buffer_present {
        *buffer_present = false;
    }
}

/// VA 0048b290 の残部シーム。
pub fn stat_string_rest(rest: &mut dyn FnMut() -> String) -> String {
    rest()
}

/// VA 0048b4f0（部分着地）: 参照追加。changed=true と重量無効化の前段をモデル化。
pub fn inv_add_ref(state: &mut crate::nw_b108_inv::InvChangesState, rest: &mut dyn FnMut()) {
    state.changed = true;
    crate::nw_b108_inv::inv_invalidate_weight(state);
    rest();
}

/// VA 0048ba20（部分着地）: テーブル確保。count と値を格納し、行列をゼロ初期化する前段。
pub fn table_alloc(n: u32, value: i32) -> (u32, i32, Vec<f32>) {
    let count = n;
    let block = vec![0.0f32; (count as usize) * 0x110];
    (count, value, block)
}

/// VA 0048bb10（部分着地）: 範囲外は 0.0。範囲内は 16 列の重み付き最大探索（シーム）。
pub fn table_weighted_max(
    index: i32,
    base: i32,
    count: u32,
    rest: &mut dyn FnMut(i32) -> f32,
) -> f32 {
    let idx = index - base;
    if idx < 0 || (idx as u32) >= count {
        return 0.0;
    }
    rest(idx)
}

/// VA 0048bd00（部分着地）: オブジェクト無しは false。負値を 1/30 倍し 0.2 で頭打ちにする前段。
pub fn affect_amount(has_obj: bool, val04: f32) -> Option<f32> {
    if !has_obj {
        return None;
    }
    let a = if val04 < 0.0 { -val04 * (1.0f32 / 30.0f32) } else { 0.0 };
    Some(if a > 0.2 { 0.2 } else { a })
}

/// VA 0048bd00 の残部シーム。
pub fn affect_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0048be50: 状態 1 を用意し、コールバック結果を count へ加算する。
pub fn count_via_callback(
    count: &mut i32,
    this_id: i32,
    first: u32,
    second: u32,
    callback: &mut dyn FnMut(i32, u32, u32, &mut i32, i32) -> i32,
) {
    let mut state = 1i32;
    *count += callback(this_id, first, second, &mut state, 1);
}

/// VA 0048be80（部分着地）: バッファ検証。null・size<4・count>1000000・size<8 で 0。
pub fn buffer_validate(data: Option<&[u32]>, size: u32) -> bool {
    let data = match data {
        None => return false,
        Some(d) => d,
    };
    if size < 4 {
        return false;
    }
    let count = data[0];
    if count > 1_000_000 || size < 8 {
        return false;
    }
    true
}

/// VA 0048be80 の残部シーム。
pub fn buffer_parse_rest(rest: &mut dyn FnMut() -> i32) -> i32 {
    rest()
}

/// VA 0048c130（部分着地）: ストリーム読み込み本体。シーム。
pub fn stream_read_c130(rest: &mut dyn FnMut() -> i32) -> i32 {
    rest()
}

/// VA 0048c280（部分着地）: ゲート検査を通った場合だけ変換シームへ進む前段。
pub fn gated_convert(has_obj: bool, gate_ok: bool, convert: &mut dyn FnMut() -> i32) -> i32 {
    if has_obj && gate_ok {
        return convert();
    }
    0
}

/// VA 0048c5c0（部分着地）: 26 要素の破棄走査と後始末。本体はシーム。
pub fn stat_destroy_all(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0048c610（部分着地）: 書式化テキスト確保と要素生成。生成はシーム。
pub fn small_item_new(state: u32, make: &mut dyn FnMut(u32) -> i32) -> i32 {
    make(state)
}

/// VA 0048c7c0（部分着地）: sel による分岐。0 と 1 は無条件に 1 を返す前段。
pub fn select_code(sel: i32, rest: &mut dyn FnMut(i32) -> i32) -> i32 {
    match sel {
        0 | 1 => 1,
        _ => rest(sel),
    }
}

/// VA 0048ece0（部分着地）: 件数を読み、要素配列を確保して読み込む。読み取りはシーム。
pub fn array_load(count: &mut u32, read: &mut dyn FnMut(&mut u32)) {
    read(count);
}

/// VA 0048ed40（部分着地）: フラグがあれば要素列を Swap して書き、再度 Swap する本体。シーム。
pub fn entries_swap_write(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0048ee70（部分着地）: 種別 0x44475258 のときだけ読む前段。
pub fn file_kind_ok(kind: u32) -> bool {
    kind == 0x44475258
}

/// VA 0048ee70 の残部シーム。
pub fn file_load_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0048f070（部分着地）: 節点と範囲の前段検査。
pub fn node_index_ok(has_node: bool, index: u32, count: u32) -> bool {
    has_node && index < count
}

/// VA 0048f070 の残部シーム。
pub fn node_store_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0048f1c0（部分着地）: 0048f070 と同型の前段検査＋残部シーム。
pub fn node_index_ok_b(has_node: bool, index: u32, count: u32) -> bool {
    has_node && index < count
}

/// VA 0048f1c0 の残部シーム。
pub fn node_store_rest_b(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0048f350: 子の数を数える。extra が条件を満たせば 1、子要素は再帰的に加算（シームで再帰）。
pub fn count_children(extra_ok: bool, size: u32, child_count: &mut dyn FnMut(u32) -> u32) -> u32 {
    let mut count = if extra_ok { 1 } else { 0 };
    for i in 0..size {
        count += child_count(i);
    }
    count
}

/// VA 0048f3c0（部分着地）: 角度一致・参照無し・未ロード・ルート無し等で早期に戻る前段。
pub fn angle_precheck(angle: f32, sentinel: f32, has_ref: bool, loaded: bool, has_root: bool) -> bool {
    if angle == sentinel {
        return false;
    }
    has_ref && loaded && has_root
}

/// VA 0048f3c0 の残部シーム。
pub fn angle_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0048f4c0（部分着地）: 引数と仮想呼び出しの連鎖検査の前段。シーム。
pub fn chain_precheck(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0048f530（部分着地）: 参照と件数の前段検査。
pub fn query_precheck(has_ref: bool, has_context: bool, count: u32) -> bool {
    has_ref && has_context && count != 0
}

/// VA 0048f530 の残部シーム。
pub fn query_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0048f6d0（部分着地）: 件数を 0 にして旧データを解放し、引数無しで戻る前段。
pub fn array_reset(count: &mut u32, free: &mut dyn FnMut()) {
    *count = 0;
    free();
}

/// VA 0048f6d0 の残部シーム。
pub fn array_fill_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0048f770（部分着地）: 対象の前段検査と残部。シーム。
pub fn obj_precheck_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 00491840: 先頭で大域を渡す副作用呼び出しを行い、その後
/// 4 つ組ソースから各フィールドを順にコピーするコンストラクタ部。
pub fn four_copy(source: [i32; 4], prepare: &mut dyn FnMut()) -> [i32; 4] {
    prepare();
    [source[0], source[1], source[2], source[3]]
}

/// VA 004918f0（部分着地）: 状態が無ければ即戻る前段。
pub fn tick_precheck(active: bool) -> bool {
    active
}

/// VA 004918f0 の残部シーム。
pub fn tick_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00491a90（部分着地）: 初期化本体。シーム。
pub fn init_scene(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00491ee0（部分着地）: 節点と頂点配列の生成本体。シーム。
pub fn make_node(rest: &mut dyn FnMut() -> i32) -> i32 {
    rest()
}

/// VA 00492e70（部分着地）: 状態があれば空き容量で件数を頭打ちにする前段。
pub fn spawn_count(active: bool, count: u32, capacity_total: u32, used: u32) -> u32 {
    if !active {
        return 0;
    }
    let avail = capacity_total.wrapping_sub(used);
    if count >= avail {
        return avail;
    }
    count
}

/// VA 00492e70 の残部シーム。
pub fn spawn_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004932e0（部分着地）: 水面サウンド更新本体。シーム。
pub fn water_sound_update(rest: &mut dyn FnMut()) {
    rest();
}
