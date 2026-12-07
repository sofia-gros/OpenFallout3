// B108 下書き: インベントリ変更まわり（00480250-00488b10）。
// 下書き最大化フェーズのため PASS 主張はしない。大きな本体は先頭計算＋名前つきシームで部分着地。

/// インベントリ変更の共通スカラ状態。
#[derive(Clone, Copy, Default)]
pub struct InvChangesState {
    pub changed: bool,
    pub prev_weight: f32,
    pub total_weight: f32,
}

/// 重量の無効化（多くの本体が先頭で行う: prev=total, total=-1）。
pub fn inv_invalidate_weight(state: &mut InvChangesState) {
    state.prev_weight = state.total_weight;
    state.total_weight = -1.0;
}

/// VA 00480250（部分着地）: 入力があれば先頭要素へ転送、無ければ新規要素を作って転送し
/// リストへ追加する。生成・転送・追加はシーム。
pub fn inv_forward_or_create(
    has_input: bool,
    has_list: bool,
    has_first: bool,
    forward_first: &mut dyn FnMut(),
    create_and_forward: &mut dyn FnMut(),
    add_to_list: &mut dyn FnMut(),
) {
    if has_input {
        if has_list && has_first {
            forward_first();
            return;
        }
        create_and_forward();
        add_to_list();
    }
}

/// VA 00480390（部分着地）: 追加時は要素を作って積み、そうでなければ検索して除去側へ。
/// 詳細はシーム。
pub fn inv_add_or_remove(add: bool, rest: &mut dyn FnMut(bool)) {
    rest(add);
}

/// VA 004804f0（部分着地）: ブロック読み込み本体。タグ検査以降はシーム。
pub fn inv_load_block(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004807d0（部分着地）: ストリームからフォームと件数を読み、件数分ロードする。
/// 読み取りはシーム。
pub fn inv_load_from_stream(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004808d0（部分着地）: エントリをフォームで検索し、拡張データを辿る本体。シーム。
pub fn inv_apply_entry(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00480a00（部分着地）: hotkey が 7 超またはエントリ無しで即戻る前段だけモデル化。
pub fn inv_hotkey_precheck(entry_present: bool, hotkey: u32) -> bool {
    entry_present && hotkey <= 7
}

/// VA 00480a00 の残部シーム。
pub fn inv_hotkey_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00480c70（部分着地）: 重量無効化と所有者通知の前段をモデル化し、残部はシーム。
pub fn inv_add_item(state: &mut InvChangesState, rest: &mut dyn FnMut()) {
    inv_invalidate_weight(state);
    rest();
}

/// VA 00481940（部分着地）: 変更適用。重量無効化の後、変更が無ければ戻る。
pub fn inv_apply_change(state: &mut InvChangesState, has_change: bool, rest: &mut dyn FnMut()) {
    state.prev_weight = state.total_weight;
    state.total_weight = -1.0;
    if !has_change {
        return;
    }
    rest();
}

/// VA 00481c10（部分着地）: 参照生成の巨大本体。changed=1 と重量無効化の前段のみモデル化。
pub fn inv_create_ref(state: &mut InvChangesState, rest: &mut dyn FnMut()) {
    state.changed = true;
    inv_invalidate_weight(state);
    rest();
}

/// VA 00483b00 の所有者状態（現在値と前回値はいずれも浮動小数）。
#[derive(Clone, Copy, Default)]
pub struct CopyChunksState {
    pub value: f32,
    pub previous: f32,
}

/// VA 00483b00: 先頭で前回値へ現在値を退避し、現在値へ固定値を入れてから
/// バッファ複写ループ（残量が正の間、塊を読み上限で切る）。
/// 固定値は原本バイナリのアドレス 0x00db38b8 から読み取った f32 値 -1.0
/// （バイト列 00 00 80 BF、原本側でも float として宣言されている）。
/// 読み取りシームが塊サイズを返す。塊サイズ 0 以下は原本では無限ループ
/// （未定義動作）となるため、対象外として打ち切る。
pub fn copy_chunks(
    state: &mut CopyChunksState,
    remaining: i32,
    read_chunk: &mut dyn FnMut() -> i32,
    write_chunk: &mut dyn FnMut(i32),
) {
    state.previous = state.value;
    state.value = -1.0;
    let mut remaining = remaining;
    while remaining > 0 {
        let mut count = read_chunk();
        if count > remaining {
            count = remaining;
        }
        write_chunk(count);
        remaining -= count;
        if count <= 0 {
            break;
        }
    }
}

/// VA 00483b80（部分着地）: 最良スコア選択の本体。走査はシーム。
pub fn inv_select_best(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 00483eb0（部分着地）: スロット検索の本体。走査はシーム。
pub fn inv_find_slot(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 004840d0（部分着地）: プレイアブル個数集計の本体。走査はシーム。
pub fn inv_count_playable(rest: &mut dyn FnMut() -> i32) -> i32 {
    rest()
}

/// VA 00484430（部分着地）: インデックス指定でエントリを辿る本体。走査はシーム。
pub fn inv_entry_at(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 00484c30（部分着地）: リンク列を辿り各要素へ 3 引数を配る本体。配布はシーム。
pub fn inv_distribute(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00484d10（部分着地）: 複写本体。source/destination どちらか欠けたら即戻る前段をモデル化。
pub fn inv_copy_precheck(source_present: bool, destination_present: bool) -> bool {
    destination_present && source_present
}

/// VA 00484d10 の残部シーム。
pub fn inv_copy_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004852e0（部分着地）: 情報があれば件数＋オフセットで結果を作る。生成はシーム。
pub fn inv_make_result(
    info_count: Option<i32>,
    offset: i32,
    make: &mut dyn FnMut(i32) -> i32,
) -> Option<i32> {
    match info_count {
        None => None,
        Some(count) => Some(make(count + offset)),
    }
}

/// VA 004854d0（部分着地）: 種別 0x34 以外かつ target ありの要素へ処理する走査。シーム。
pub fn inv_scan_typed(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00485660（部分着地）: 変更フラグ 0x8000000 を立て、要素列を辿る本体。シーム。
pub fn inv_mark_and_scan(mark: &mut dyn FnMut(u32), rest: &mut dyn FnMut()) {
    mark(0x8000000);
    rest();
}

/// VA 00485790（部分着地）: リンク列走査本体。シーム。
pub fn inv_scan_links(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00485e90（部分着地）: 複写本体。シーム。
pub fn inv_copy_inventory(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00486750（部分着地）: 変更列の再構築本体。シーム。
pub fn inv_rebuild_changes(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00486980（部分着地）: ストリーム状態を退避し 0x400 に差し替えて読む前段。
#[derive(Clone, Copy, Default)]
pub struct StreamState {
    pub saved17: u32,
    pub saved2c: i32,
    pub field24: i32,
    pub field17: u32,
    pub field2c: i32,
}

/// VA 00486980 の前段: 現在値を退避し、field24=0, field17=0x400, field2c=0 にする。
pub fn stream_swap_state(cur17: u32, cur2c: i32) -> StreamState {
    StreamState { saved17: cur17, saved2c: cur2c, field24: 0, field17: 0x400, field2c: 0 }
}

/// VA 00486980 の残部シーム。
pub fn inv_load_stream_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00486ad0（部分着地）: コールバック走査で条件に合う件数を数える本体。シーム。
pub fn container_count_matching(rest: &mut dyn FnMut() -> i32) -> i32 {
    rest()
}

/// VA 00486d40（部分着地）: キー 0 または出力先無しで即戻る前段。
pub fn inv_collect_precheck(key: i32, has_out: bool) -> bool {
    key != 0 && has_out
}

/// VA 00486d40 / 00487010 の残部シーム。
pub fn inv_collect_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00486e40（部分着地）: a1==0・list 無し・先頭要素無しで即戻る前段。
pub fn inv_pair_precheck(a1: i32, has_list: bool, has_first: bool) -> bool {
    if a1 == 0 {
        return false;
    }
    has_list && has_first
}

/// VA 00486e40 の残部シーム。
pub fn inv_pair_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00486f50（部分着地）: リスト列の破棄走査本体。シーム。
pub fn inv_destroy_lists(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00487010（部分着地）: キー検索の走査本体。シーム。
pub fn inv_find_by_key(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 00487120（部分着地）: 拡張データ走査本体。シーム。
pub fn inv_scan_extra(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00487210（部分着地）: 追加本体。dirty 化と重量無効化の前段をモデル化。
pub fn inv_add_with_extra(state: &mut InvChangesState, rest: &mut dyn FnMut()) {
    state.changed = true;
    inv_invalidate_weight(state);
    rest();
}

/// VA 004877e0（部分着地）: 最良エントリ選択の走査本体。シーム。
pub fn inv_select_entry(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 00488040（部分着地）: 装備中なら先に装備スロット検索を試す前段。
pub fn inv_select_armor(equipped: bool, find_equipped: &mut dyn FnMut() -> Option<i32>, rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    if equipped {
        if let Some(found) = find_equipped() {
            return Some(found);
        }
    }
    rest()
}

/// VA 00488760（部分着地）: 移動本体。シーム。
pub fn inv_move_items(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00488b10（部分着地）: 基準インベントリ再構築の巨大本体。シーム。
pub fn inv_rebuild_base(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00489d70（部分着地）: 移動量計算の巨大本体。シームが結果量を返す。
pub fn inv_move_amount(rest: &mut dyn FnMut() -> f32) -> f32 {
    rest()
}
