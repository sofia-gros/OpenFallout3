// B108 下書き: 0049a-0049f 範囲（部分着地中心）。
// 下書き最大化フェーズのため PASS 主張はしない。未モデル化 callee は名前つきシームで分離。

/// VA 0049a1c0（部分着地）: デストラクタ本体。シーム。
pub fn task_destroy(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049a570（部分着地）: 大域が無ければ false の前段。
pub fn water_mgr_precheck(has_global: bool) -> bool {
    has_global
}

/// VA 0049a570 の残部シーム。
pub fn water_mgr_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0049aa30（部分着地）: 水面オブジェクト生成本体。シーム。
pub fn water_obj_create(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 0049b050: 参照の変換取得を 2 回呼び、位置は 1 回目から、回転は
/// 2 回目から取り、参照ごと適用シームへ渡す。
pub fn apply_xform(
    reference: i32,
    get_xform: &mut dyn FnMut() -> ([f32; 3], [f32; 9]),
    apply: &mut dyn FnMut(i32, &[f32; 3], &[f32; 9]),
) {
    let (pos, _first_rot) = get_xform();
    let (_second_pos, rot) = get_xform();
    apply(reference, &pos, &rot);
}

/// VA 0049b0c0（部分着地）: トークン受付の後、コンテナ走査へ進む前段。
pub fn accept_token(accept: &mut dyn FnMut()) {
    accept();
}

/// VA 0049b0c0 の残部シーム。
pub fn accept_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049b1d0: 節点取得を 2 回呼び、位置は 1 回目から、回転は 2 回目から
/// 取り、オブジェクトごと適用シームへ渡す（0049b050 と同型）。
pub fn apply_node_xform(
    object: i32,
    get_node: &mut dyn FnMut() -> ([f32; 3], [f32; 9]),
    apply: &mut dyn FnMut(i32, &[f32; 3], &[f32; 9]),
) {
    let (pos, _first_rot) = get_node();
    let (_second_pos, rot) = get_node();
    apply(object, &pos, &rot);
}

/// VA 0049b240（部分着地）: 四角形メッシュ生成本体。確保失敗で 0 の前段はシーム側。
pub fn quad_mesh_create(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 0049b7b0（部分着地）: 生成本体。シーム。
pub fn created_obj_create(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 0049ba60（部分着地）: 大域 2 つが無ければ戻る前段。
pub fn render_height_precheck(a: bool, b: bool) -> bool {
    a && b
}

/// VA 0049ba60 の残部シーム。
pub fn render_height_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049bd30（部分着地）: プレイヤー条件で即戻る前段。
pub fn water_tick_precheck(has_player: bool, player_flag2: bool) -> bool {
    !(has_player && !player_flag2)
}

/// VA 0049bd30 の残部シーム。
pub fn water_tick_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049bf80（部分着地）: 水面更新本体。シーム。
pub fn water_update(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c3a0（部分着地）: 状態取得が成功したときだけ値 1.0 を書き選択適用へ進む前段。
pub fn state_apply_precheck(has_state: bool, set_value: &mut dyn FnMut(f32)) -> bool {
    if has_state {
        set_value(1.0);
        return true;
    }
    false
}

/// VA 0049c3a0 の残部シーム。
pub fn state_apply_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c490（部分着地）: デストラクタ本体。シーム。
pub fn obj_destroy_c490(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c570（部分着地）: 8 バイト確保とゼロ初期化の前段。
pub fn alloc_pair_zero(alloc: &mut dyn FnMut() -> Option<[i32; 2]>) -> Option<[i32; 2]> {
    alloc()
}

/// VA 0049c570 の残部シーム。
pub fn alloc_pair_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c660（部分着地）: 情報と係数の前段検査。
pub fn info_precheck(has_info: bool, factor: f32) -> bool {
    has_info && factor != 0.0
}

/// VA 0049c660 の残部シーム。
pub fn info_apply_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c740（部分着地）: 大域リスト走査本体。シーム。
pub fn global_walk(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c7a0（部分着地）: 基底 0 初期化＋初期化呼び出し＋大域リストへの挿入判定の前段。
pub fn registry_precheck(has_global: bool) -> bool {
    has_global
}

/// VA 0049c7a0 の残部シーム。
pub fn registry_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c870（部分着地）: フラグ格納と初期化の前段。
pub fn param_init_flag(flag_slot: &mut u8, flag: u8) {
    *flag_slot = flag;
}

/// VA 0049c870 の残部シーム。
pub fn param_init_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049c950: キュー積みの後、対象の仮想呼び出しで得た値を通知シームへ渡す。
/// 通知の第 2 引数は原本では未初期化の局所変数（未定義動作）につき再現しない。
pub fn queue_and_notify(
    push: &mut dyn FnMut(),
    virtual_value: &mut dyn FnMut() -> i32,
    notify: &mut dyn FnMut(i32),
) {
    push();
    let value = virtual_value();
    notify(value);
}

/// VA 0049c9f0（部分着地）: 無引数生成。シーム。
pub fn object_create<T>(make: &mut dyn FnMut() -> T) -> T {
    make()
}

/// VA 0049caf0（部分着地）: テーブル走査でポインタ一致を探す本体。シーム。
pub fn table_lookup(rest: &mut dyn FnMut() -> Option<(u32, u8)>) -> Option<(u32, u8)> {
    rest()
}

/// VA 0049cbb0（部分着地）: 時刻加算と書き出し列の前段。
pub fn anim_time_accumulate(acc: f32, delta: f32) -> f32 {
    acc + delta
}

/// VA 0049cbb0 の残部シーム。
pub fn anim_write_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049cc40（部分着地）: 書き出し本体。シーム。
pub fn anim_write_b(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049cd00（部分着地）: 時刻加算値を最初に書く前段。
pub fn anim_save_first(time: f32, delta: f32) -> f32 {
    time + delta
}

/// VA 0049cd00 の残部シーム。
pub fn anim_save_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049cd70（部分着地）: 読み値から基準を引いて格納する前段。
pub fn anim_load_first(read_value: f32, base: f32) -> f32 {
    read_value - base
}

/// VA 0049cd70 の残部シーム。
pub fn anim_load_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049cea0（部分着地）: ホルダ無しで即戻る前段。
pub fn device_precheck(has_holder: bool) -> bool {
    has_holder
}

/// VA 0049cea0 の残部シーム。
pub fn device_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049cfb0（部分着地）: 0049cea0 と同型の前段＋残部。
pub fn device_precheck_b(has_holder: bool) -> bool {
    has_holder
}

/// VA 0049cfb0 の残部シーム。
pub fn device_rest_b(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049d080（部分着地）: 状態 1 のときだけ時刻比較へ進む前段。
pub fn sequence_precheck(has_seq: bool, state: i32) -> bool {
    has_seq && state == 1
}

/// VA 0049d080 の残部シーム。
pub fn sequence_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 0049d750（部分着地）: フィールド有無の前段検査。
pub fn seq_field_precheck(has_field: bool) -> bool {
    has_field
}

/// VA 0049d750 の残部シーム。
pub fn seq_field_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049d7c0（部分着地）: コピーコンストラクタのスカラ写し部。
#[derive(Clone, Copy)]
pub struct GroupCopy {
    pub unk60: i32,
    pub unk5c: i32,
}

/// VA 0049d7c0 のスカラ部: source の 60/5c を順に写す。
pub fn group_copy_scalars(source: &GroupCopy) -> GroupCopy {
    let value = source.unk60;
    GroupCopy { unk60: value, unk5c: source.unk5c }
}

/// VA 0049d7c0 の残部シーム。
pub fn group_copy_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 0049d910（部分着地）: 取得シームの結果で新規要素を作り対象へ格納する。
pub fn make_from_lookup<T>(
    lookup: &mut dyn FnMut() -> i32,
    make: &mut dyn FnMut(i32) -> T,
) -> T {
    let value = lookup();
    make(value)
}

/// VA 0049db10（部分着地）: 非アクティブまたは件数 0 で即戻る前段。
pub fn sequence_update_precheck(active: bool, count: u32) -> bool {
    active && count != 0
}

/// VA 0049db10 の残部シーム。
pub fn sequence_update_rest(rest: &mut dyn FnMut()) {
    rest();
}
