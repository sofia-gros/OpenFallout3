//! 粒子メッシュ群の下書き: 値設定と通知、最終時刻更新、生成、
//! ワールド更新でのカメラ同期、選択更新フラグ、プロパティ伝播、描画委譲。

/// 値設定の中核: 2フィールドへ値を入れ、その後に通知呼出し（シーム）が
/// 同じ値と引数で起きる。戻り値は (設定値1, 設定値2, 通知引数)。
pub fn set_value_and_notify(value_f: f32, value_b: bool, notify_arg: i32) -> (f32, bool, i32) {
    (value_f, value_b, notify_arg)
}

/// 最終時刻更新の中核: 更新データの時刻を保持し、下方選択更新（シーム）を呼ぶ。
pub fn update_last_time(current: f32, data_time: f32) -> f32 {
    let _ = current;
    data_time
}

/// 生成の中核: 確保できれば初期化してフラグを真にし、引数付き初期化
/// （シーム）を受ける。確保できなければ無し。
pub fn create_particle_meshes(allocated: bool) -> Option<bool> {
    if allocated {
        Some(true)
    } else {
        None
    }
}

/// ワールド更新の結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldSync {
    /// カメラへコピーされる回転（ここでは保持側の値そのもの）
    pub camera_rotate_copied: bool,
    /// カメラへコピーされる移動
    pub camera_translate_copied: bool,
    /// カメラの拡縮（絶対値）
    pub camera_scale: f32,
    /// 描画側フラグが立っていたため後処理（シーム）が走り、消されたか
    pub post_processed_and_cleared: bool,
}

/// ワールド更新の中核: 基底更新（シーム）の後、所有描画側の粒子更新を呼び、
/// そのカメラへ自分の回転・移動と拡縮の絶対値を入れ、カメラ更新（シーム）。
/// 描画側フラグが立っていれば後処理2呼出し（シーム）をしてフラグを消す。
pub fn update_world_sync(world_scale: f32, renderer_flag: bool) -> WorldSync {
    WorldSync {
        camera_rotate_copied: true,
        camera_translate_copied: true,
        camera_scale: world_scale.abs(),
        post_processed_and_cleared: renderer_flag,
    }
}

/// 選択更新フラグの中核: 基底処理（シーム、変換フラグ真）→ 入れ子
/// コンテナへ同じ組を渡す → 剛体フラグを偽に戻し、コンテナの
/// フラグ語から 0x10 ビットを落とす。
pub fn selective_update_flags(container_flags: u32) -> (bool, u32) {
    (false, container_flags & 0xffff_ffef)
}

/// プロパティ状態伝播の中核順序: 自分の下方伝播の後、入れ子コンテナへ
/// 自分側の状態で下方伝播する。
pub fn property_state_order() -> [&'static str; 2] {
    ["self_downward", "container_downward_with_own_state"]
}

/// 描画委譲の中核: 保持先の対象へ描画を委譲する（シーム）。
pub fn render_target_delegate(has_target: bool) -> bool {
    has_target
}

/// 描画の中核: 基底呼出し（シーム）の後、データがあればその入れ子を、
/// 入れ子があれば仮想スロット54で描画する（シーム）。
pub fn render_meshes_data(has_data: bool, has_meshes: bool) -> bool {
    has_data && has_meshes
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        assert_eq!(set_value_and_notify(1.5, true, 7), (1.5, true, 7));
        assert_eq!(update_last_time(0.0, 2.25), 2.25);
        assert_eq!(create_particle_meshes(true), Some(true));
        assert_eq!(create_particle_meshes(false), None);
    }
    #[test]
    fn world_sync_scale_abs() {
        let s = update_world_sync(-2.0, true);
        assert_eq!(s.camera_scale, 2.0);
        assert!(s.post_processed_and_cleared);
        assert!(!update_world_sync(1.0, false).post_processed_and_cleared);
    }
    #[test]
    fn selective_flags_clear_bit() {
        let (rigid, flags) = selective_update_flags(0x1f);
        assert!(!rigid);
        assert_eq!(flags, 0x0f);
        assert!(render_meshes_data(true, true));
        assert!(!render_meshes_data(true, false));
    }
}
