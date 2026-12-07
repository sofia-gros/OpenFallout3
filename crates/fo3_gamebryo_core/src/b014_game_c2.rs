//! B014 下書き: モデルシーン前段（読み込み・カメラ・アニメ判定・警告）。
//!
//! 状態代入と呼び出しの順序は台帳トレースどおり。シーン本体への作用は
//! 名前つきシームにし、手順はこちらに残す。

/// モデルシーン前段のシーム（読み込み・カメラ・アニメ判定・警告）。
pub trait ModelSceneSeam {
    /// モデル文字列が空でないか。
    fn model_nonempty(&mut self) -> bool;
    /// シーンを読み込む（シーム内部のシーン状態が更新される）。
    fn load_scene(&mut self);
    /// シーンが存在するか。
    fn scene_present(&mut self) -> bool;
    /// 先頭子からカメラを探す（見つかれば真）。
    fn find_camera(&mut self) -> bool;
    /// カメラ欠落の警告。
    fn warn_missing_camera(&mut self);
    /// シーンを空にする。
    fn clear_scene(&mut self);
    /// モデルの解放。
    fn release_model(&mut self);
    /// ビット 5 が立っているか。
    fn bit5(&mut self) -> bool;
    /// 負の時刻での付随呼び出し。
    fn apply_negative_time(&mut self);
    /// 大域時刻でシーンを更新する。
    fn scene_update(&mut self);
    /// アニメ判定: 制御子→補間子列の検査結果で新しいアニメ状態を返す。
    fn detect_animation(&mut self, animated: i32) -> i32;
    /// シーン位置が番兵位置と等しいか。
    fn scene_position_is_sentinel(&mut self) -> bool;
    /// 位置の警告。
    fn warn_position(&mut self);
    /// カメラ錐台の比が閾値未満か。
    fn frustum_ratio_below(&mut self) -> bool;
    /// 錐台の警告。
    fn warn_frustum(&mut self);
}

/// モデルシーン前段の本体。
///
/// モデルが空でなければシーンを読み込む。シーンがあればカメラを探し、
/// 無ければ警告してシーンを空にしモデルを解放する。シーンが残れば
/// ビット 5 の付随呼び出し→更新→アニメ判定（未判定時のみ）→
/// 位置警告→錐台警告の順に進める。
pub fn prepare_model_scene<S: ModelSceneSeam>(seam: &mut S, animated: &mut i32) {
    if seam.model_nonempty() {
        seam.load_scene();
    }
    let camera = if seam.scene_present() { seam.find_camera() } else { false };
    if !camera {
        seam.warn_missing_camera();
        seam.clear_scene();
        seam.release_model();
    }
    if seam.scene_present() {
        if seam.bit5() {
            seam.apply_negative_time();
        }
        seam.scene_update();
        if *animated == -1 {
            *animated = seam.detect_animation(*animated);
        }
        if seam.scene_position_is_sentinel() {
            seam.warn_position();
        }
        if seam.frustum_ratio_below() {
            seam.warn_frustum();
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_scene_front_half_order() {
        #[derive(Default)]
        struct Seam { calls: Vec<&'static str>, scene: bool }
        impl ModelSceneSeam for Seam {
            fn model_nonempty(&mut self) -> bool { true }
            fn load_scene(&mut self) { self.calls.push("load"); self.scene = true; }
            fn scene_present(&mut self) -> bool { self.scene }
            fn find_camera(&mut self) -> bool { self.calls.push("camera"); false }
            fn warn_missing_camera(&mut self) { self.calls.push("warn_cam"); }
            fn clear_scene(&mut self) { self.calls.push("clear"); self.scene = false; }
            fn release_model(&mut self) { self.calls.push("release"); }
            fn bit5(&mut self) -> bool { false }
            fn apply_negative_time(&mut self) { self.calls.push("neg"); }
            fn scene_update(&mut self) { self.calls.push("update"); }
            fn detect_animation(&mut self, _a: i32) -> i32 { 0 }
            fn scene_position_is_sentinel(&mut self) -> bool { false }
            fn warn_position(&mut self) {}
            fn frustum_ratio_below(&mut self) -> bool { false }
            fn warn_frustum(&mut self) {}
        }
        let mut seam = Seam::default();
        let mut animated = -1;
        prepare_model_scene(&mut seam, &mut animated);
        // カメラが無いので警告→クリア→解放で終わり、更新には進まない。
        assert_eq!(seam.calls, vec!["load", "camera", "warn_cam", "clear", "release"]);
    }
}
