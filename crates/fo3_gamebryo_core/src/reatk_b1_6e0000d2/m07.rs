//! m07: フレーム終了描画（0x006ecc50）。

/// フレーム終了の大域状態（写し）。
#[derive(Clone, Debug, Default)]
pub struct EndFrameState {
    pub end_of_frame: bool,
    pub busy: bool,
    pub flag_f1: bool,
    pub render_target: usize,
    pub flag_f216: bool,
    /// ビューポート大域値（識別子）。
    pub viewport_global: u32,
}

/// 0x006ecc50 の seam 群。
pub trait EndFrameFx {
    fn modifier_begin(&mut self, kind: i32, flag: bool, line: i32);
    fn player_field_present(&mut self) -> bool;
    fn player_node_present(&mut self) -> bool;
    fn enter_critical(&mut self);
    fn leave_critical(&mut self);
    fn profiler_reset(&mut self);
    fn renderer_release_target(&mut self, target: usize);
    fn renderer_get_target(&mut self, mode: i32, a: i32, b: i32, c: i32) -> usize;
    fn default_width(&mut self) -> i32;
    fn default_height(&mut self) -> i32;
    fn target_width(&mut self) -> i32;
    fn target_height(&mut self) -> i32;
    /// (値, 下限) のクランプ（未同定ヘルパの seam）。
    fn clamp_floor(&mut self, value: f32, floor: f32) -> f32;
    fn scene_camera(&mut self) -> usize;
    fn camera_set_viewport_inline(&mut self, camera: usize, rect: [f32; 4]);
    fn camera_set_viewport(&mut self, camera: usize, viewport: u32);
    fn modifier_fetch(&mut self) -> usize;
    fn current_setting(&mut self) -> usize;
    fn apply_setting(&mut self, setting: usize);
    fn apply_modifier(&mut self, modifier: usize, scale: f32, mode: i32);
    fn reset_sky(&mut self, mode: i32);
    fn render_check(&mut self) -> bool;
    fn query_flag(&mut self, id: i32, mode: i32) -> bool;
    fn render_pass(&mut self, target: usize, mode: i32, old: bool);
    fn ui_present(&mut self) -> bool;
    fn ui_flags(&mut self) -> u32;
    fn current_camera(&mut self) -> usize;
    fn current_root(&mut self) -> usize;
    fn accumulator(&mut self) -> usize;
    fn accumulator_prepare(&mut self, accumulator: usize, global: usize);
    fn cull_set_camera(&mut self, camera: usize);
    fn cull_set_accumulator(&mut self, accumulator: usize);
    fn cull_render_a(&mut self, camera: usize, root: usize);
    fn cull_render_b(&mut self, camera: usize, accumulator: usize, mode: i32);
    fn marker_a(&mut self, a: i32, channel: i32);
    fn marker_b(&mut self, a: i32, channel: i32);
    fn profiler_flush(&mut self);
}

/// 0x006ecc50: 修飾ガードを取り、所有者のフィールドとノードが
/// 無ければ即帰る。終了フラグを保存して立て、クリティカル区間に
/// 入り、プロファイラをリセットし、旧描画対象を解放して新しい
/// 対象 (6,0,0,0) を取得する。既定寸法が対象寸法と異なれば比率を
/// 下限 1.0 でクランプしてインライン・ビューポートを設定し、
/// 等しくてフラグが立っていれば大域ビューポートを設定する。
/// 修飾子を取得して現在設定を適用し、修飾子があれば適用と
/// スカイリセットを行う。描画チェック値を読み、フラグ 0x3f5 が
/// 立っていれば偽へ落として描画パスを実行する。フラグ 0x40c と
/// UI フラグ 1 が立てばカリング描画を行う。修飾子があれば設定を
/// 再適用し、マーカー (0,0x17)/(1,0x17) とフラッシュ、完了フラグ、
/// 全面ビューポート設定、区間退出、状態復元を順に行う。
/// 原典の修飾ガードはソースパス文字列定数を持つ（コメント参照）。
pub fn render_end_frame(
    state: &mut EndFrameState,
    cull_global: usize,
    fx: &mut dyn EndFrameFx,
) {
    // AutoMemHelper(13, true, "D:\\_Fallout3\\Platforms\\Common\\Code\\Fallout\\Misc\\Main.cpp", 7193)
    fx.modifier_begin(13, true, 7193);
    if !fx.player_field_present() || !fx.player_node_present() {
        return;
    }
    let old_end = state.end_of_frame;
    state.end_of_frame = true;
    state.busy = true;
    fx.enter_critical();
    fx.profiler_reset();
    if state.render_target != 0 {
        fx.renderer_release_target(state.render_target);
    }
    state.render_target = fx.renderer_get_target(6, 0, 0, 0);
    let mismatch = fx.default_width() != fx.target_width()
        || fx.default_height() != fx.target_height();
    if mismatch {
        let ratio_x = fx.default_width() as f32 / fx.target_width() as f32;
        let x = fx.clamp_floor(ratio_x, 1.0);
        let ratio_y = fx.default_height() as f32 / fx.target_height() as f32;
        let y = fx.clamp_floor(ratio_y, 1.0);
        let camera = fx.scene_camera();
        fx.camera_set_viewport_inline(camera, [0.0, x, y, 0.0]);
    } else if state.flag_f216 {
        let camera = fx.scene_camera();
        fx.camera_set_viewport(camera, state.viewport_global);
    }
    let mem = fx.modifier_fetch();
    let setting = fx.current_setting();
    fx.apply_setting(setting);
    if mem != 0 {
        fx.apply_modifier(mem, 1.0, 0);
        fx.reset_sky(0);
    }
    let mut old = fx.render_check();
    if fx.query_flag(0x3f5, 0) {
        old = false;
    }
    fx.render_pass(state.render_target, 0, old);
    if fx.query_flag(0x40c, 0) && fx.ui_present() && (fx.ui_flags() & 1) != 0 {
        let camera = fx.current_camera();
        fx.cull_set_camera(camera);
        let acc = fx.accumulator();
        fx.cull_set_accumulator(acc);
        fx.accumulator_prepare(acc, cull_global);
        let root = fx.current_root();
        fx.cull_render_a(camera, root);
        fx.cull_render_b(camera, acc, 0);
    }
    if mem != 0 {
        fx.apply_setting(mem);
        fx.reset_sky(0);
    }
    fx.marker_a(0, 0x17);
    fx.marker_b(1, 0x17);
    fx.profiler_flush();
    state.flag_f1 = true;
    let camera = fx.scene_camera();
    fx.camera_set_viewport_inline(camera, [0.0, 1.0, 1.0, 0.0]);
    fx.leave_critical();
    state.busy = false;
    state.end_of_frame = old_end;
}
