// B108 下書き: 00493-00496 範囲（部分着地中心）。
// 下書き最大化フェーズのため PASS 主張はしない。未モデル化 callee は名前つきシームで分離。

/// VA 00493d50（部分着地）: 参照のスロットが無ければ 0 を返す前段。
pub fn entry_precheck(has_ref: bool, has_slot: bool) -> bool {
    has_ref && has_slot
}

/// VA 00493d50 の残部シーム。
pub fn entry_build_rest(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 00493f10（部分着地）: 連鎖の同一性検査の前段。シームが最終判定を返す。
pub fn chain_identity_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 00493f80（部分着地）: グループ列のフラグ一括変更本体。シーム。
pub fn group_flags_apply(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00494020（部分着地）: 実行中フラグを立て、条件が揃わなければ false を返す前段。
pub fn update_precheck(running: &mut bool, already: bool, has_global: bool) -> bool {
    *running = true;
    if already || !has_global {
        return false;
    }
    true
}

/// VA 00494020 の残部シーム。
pub fn update_groups_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004940a0（部分着地）: スコープ確保の上で生成する。生成はシーム。
pub fn shape_from_data<T>(make: &mut dyn FnMut() -> T) -> T {
    make()
}

/// VA 004941a0（部分着地）: 参照と 3D が無ければ 0。あればカウンタを増やす前段。
pub fn geometry_precheck(has_ref: bool, has_3d: bool, counter: &mut i32) -> bool {
    if !has_ref || !has_3d {
        return false;
    }
    *counter += 1;
    true
}

/// VA 004941a0 の残部シーム。
pub fn geometry_rest(rest: &mut dyn FnMut() -> Option<i32>) -> Option<i32> {
    rest()
}

/// VA 00494270: 近傍アクタ走査。プレイヤー本人なら true、状態検査を通過した
/// アクタが居ればその判定へ進む走査部をモデル化（判定はシーム）。
pub fn nearby_actor_scan(
    actors: &[i32],
    player: i32,
    state_ok: &mut dyn FnMut(i32) -> bool,
    judge: &mut dyn FnMut(i32) -> bool,
) -> bool {
    for &actor in actors {
        if actor == player {
            return true;
        }
        if !state_ok(actor) {
            return judge(actor);
        }
    }
    false
}

/// VA 00494380（部分着地）: 大域条件があれば走査して述語を試す本体。シーム。
pub fn any_node_match(active: bool, rest: &mut dyn FnMut() -> bool) -> bool {
    if !active {
        return false;
    }
    rest()
}

/// VA 004943c0（部分着地）: カメラ範囲計算本体。シーム。
pub fn camera_range_calc(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004947e0（部分着地）: 大域とソースが無ければ戻る前段。
pub fn camera_precheck(has_global: bool, has_source: bool) -> bool {
    has_global && has_source
}

/// VA 004947e0 の残部シーム。
pub fn camera_apply_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00495010（部分着地）: ジオメトリ取得からの水面登録本体。シーム。
pub fn water_register(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00495410（部分着地）: シェーダ更新の走査本体。シーム。
pub fn shader_update_scan(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00495960（部分着地）: 引数リスト走査本体。シーム。
pub fn arg_list_scan(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00495a70（部分着地）: データ無しで即戻る前段。
pub fn queue_remove_precheck(has_data: bool) -> bool {
    has_data
}

/// VA 00495a70 の残部シーム。
pub fn queue_remove_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00495b90（部分着地）: 実行フラグ 2 つを 0 にする前段。
pub fn water_release_flags(a: &mut bool, b: &mut bool) {
    *a = false;
    *b = false;
}

/// VA 00495b90 の残部シーム。
pub fn water_release_rest(rest: &mut dyn FnMut() -> bool) -> bool {
    rest()
}

/// VA 00496010（部分着地）: 文脈確保の後、大域と引数フィールドが無ければ戻る前段。
pub fn water_precheck(has_global: bool, has_field: bool) -> bool {
    has_global && has_field
}

/// VA 00496010 の残部シーム。
pub fn water_apply_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004962b0（部分着地）: 00496010 と同型の前段＋残部。
pub fn water_precheck_b(has_global: bool, has_field: bool) -> bool {
    has_global && has_field
}

/// VA 004962b0 の残部シーム。
pub fn water_apply_rest_b(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 004965a0（部分着地）: 大域または深度カメラが無ければ戻る前段。
pub fn water_group_precheck(has_global: bool, has_depth_camera: bool) -> bool {
    has_global && has_depth_camera
}

/// VA 004965a0 の残部シーム。
pub fn water_group_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00496ad0（部分着地）: デストラクタ本体（初期化対と大域解放列）。シーム。
pub fn cleanup_globals(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00496d50: 先頭節点から辿り、各値を処理シームへ渡す走査。
pub fn walk_values(values: &[i32], visit: &mut dyn FnMut(i32)) {
    for &v in values {
        visit(v);
    }
}

/// VA 00496d90（部分着地）: キー無し且つ参照フィールド無しで即戻る前段。
pub fn entry_remove_precheck(has_key: bool, ref_field: i32) -> bool {
    !(!has_key && ref_field == 0)
}

/// VA 00496d90 の残部シーム。
pub fn entry_remove_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00496e90（部分着地）: 特別リストか通常リストかを選んで検索する本体。シーム。
pub fn form_remove(is_special: bool, rest: &mut dyn FnMut(bool)) {
    rest(is_special);
}

/// VA 00496f80（部分着地）: キー列を取り出して走査する本体。シーム。
pub fn form_remove_all(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00497160（部分着地）: 水面有効かつ入力ありの前段検査。
pub fn water_state_precheck(enabled: bool, has_input: bool) -> bool {
    enabled && has_input
}

/// VA 00497160 の残部シーム。
pub fn water_state_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00497910（部分着地）: 大域または入力が無ければ戻る前段。
pub fn render_precheck(has_global: bool, has_input: bool) -> bool {
    has_global && has_input
}

/// VA 00497910 の残部シーム。
pub fn render_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00497d30（部分着地）: 大域と対象があれば法線 (0,0,1) を用意する前段。
pub fn splash_precheck(has_global: bool, has_target: bool) -> Option<[f32; 3]> {
    if has_global && has_target {
        return Some([0.0, 0.0, 1.0]);
    }
    None
}

/// VA 00497d30 の残部シーム。
pub fn splash_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00497f50（部分着地）: 大域 2 つが無ければ戻る前段。
pub fn viewport_precheck(a: bool, b: bool) -> bool {
    a && b
}

/// VA 00497f50 の残部シーム。
pub fn viewport_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00498350（部分着地）: 水面有効かつ入力ありの前段（00497160 と同型）。
pub fn water_cam_precheck(enabled: bool, has_input: bool) -> bool {
    enabled && has_input
}

/// VA 00498350 の残部シーム。
pub fn water_cam_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00498980（部分着地）: 4 つの 37 初期化とスカラ初期値を持つコンストラクタのスカラ部。
#[derive(Clone, Copy)]
pub struct Quad37Init {
    pub f24: f32,
}

/// VA 00498980 のスカラ部。
pub fn quad37_init_scalars() -> Quad37Init {
    Quad37Init { f24: 0.0 }
}

/// VA 00498980 の残部シーム。
pub fn quad37_init_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00498cf0（部分着地）: カメラ更新の走査本体。シーム。
pub fn camera_update_scan(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00499970（部分着地）: フィールド無しで即戻り、内部セル警告の前段。
pub fn water_lod_precheck(has_field: bool, in_interior_with_lod: bool, warn: &mut dyn FnMut()) -> bool {
    if !has_field {
        return false;
    }
    if in_interior_with_lod {
        warn();
        return false;
    }
    true
}

/// VA 00499970 の残部シーム。
pub fn water_lod_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00499af0（部分着地）: 引数条件を満たすときだけ取得＋登録へ進む前段。
pub fn form_attach_precheck(p1: i32, p2_field: Option<i32>) -> bool {
    p1 != 0 || matches!(p2_field, Some(f) if f != 0)
}

/// VA 00499af0 の残部シーム。
pub fn form_attach_rest(rest: &mut dyn FnMut()) {
    rest();
}

/// VA 00499b30（部分着地）: 閾値 10.0 未満のときだけ進む前段。
pub fn idle_precheck(value: f32) -> bool {
    value < 10.0
}

/// VA 00499b30 の残部シーム。
pub fn idle_rest(rest: &mut dyn FnMut()) {
    rest();
}
