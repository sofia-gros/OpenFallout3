//! m08: メインループのフレーム処理（0x006ed560）。

/// メインループの大域状態（写し）。
#[derive(Clone, Debug, Default)]
pub struct MainLoopState {
    pub pending_flag: bool,
    pub rendered_flag: bool,
    pub counter: i32,
    pub accum: f32,
    pub render_target: usize,
    pub capture_on: bool,
    pub capture_counter_field: i32,
    pub capture_count: i32,
    pub capture_value: usize,
    pub field_81c: usize,
    pub field_820: usize,
    /// 時刻除算子の seam 値（未同定の大域定数）。
    pub time_divisor: f32,
    /// カウンタ大域値（> 1 で追加更新）。
    pub counter_global: i32,
    /// 比較カウンタ（>= 2 で分岐）。
    pub counter_604: i32,
}

/// 0x006ed560 の seam 群。
pub trait MainLoopFx {
    fn player_node(&mut self, second: bool) -> usize;
    fn node_is_active(&mut self, node: usize) -> bool;
    fn node_set_active(&mut self, node: usize, value: bool);
    fn end_frame_render(&mut self);
    fn tick_global(&mut self);
    fn enter_critical(&mut self);
    fn leave_critical(&mut self);
    fn profiler_reset(&mut self);
    fn pending_work(&mut self) -> bool;
    fn flush_pending(&mut self);
    fn interface_check(&mut self, id: i32) -> bool;
    fn interface_clear(&mut self, id: i32, mode: i32);
    fn menu_reset(&mut self, a: i32, b: i32);
    fn world_reset(&mut self);
    fn delta_time(&mut self) -> f32;
    fn self_reset(&mut self);
    fn ui_present(&mut self) -> bool;
    fn ui_flag_set(&mut self, bit: u32) -> bool;
    fn player_node_present(&mut self) -> bool;
    fn interface_check_b(&mut self, id: i32) -> bool;
    fn menu_field(&mut self) -> bool;
    /// 状態チェーン: 能動な内部状態があればそのアクション識別子。
    fn active_action(&mut self) -> Option<usize>;
    fn action_flag_global(&mut self) -> bool;
    fn action_trigger(&mut self, action: usize);
    fn self_render_pass(&mut self, target: usize, flag: bool, mode: i32);
    fn check_bcc0(&mut self) -> bool;
    fn check_9160(&mut self) -> bool;
    fn query_flag(&mut self, id: i32, mode: i32) -> bool;
    fn marker_a(&mut self, a: i32, channel: i32);
    fn marker_b(&mut self, a: i32, channel: i32);
    fn self_finalize(&mut self);
    fn self_present(&mut self, mode: i32);
    fn render_target_present(&mut self) -> bool;
    fn self_render_scene(&mut self, global: usize, renderer: usize, flag: bool, mode: i32);
    fn renderer_id(&mut self) -> usize;
    fn scene_global(&mut self) -> usize;
    fn post_tick_a(&mut self);
    fn post_tick_b(&mut self);
    fn post_tick_c(&mut self, mode: i32, value: usize);
    fn profiler_flush(&mut self);
    fn target_release(&mut self, target: usize);
    fn target_decref(&mut self, target: usize);
    fn input_check(&mut self, code: i32, mode: i32) -> bool;
    fn format_dir_name(&mut self, count: i32) -> usize;
    fn create_dir(&mut self, name: usize);
    fn set_capture(&mut self, value: usize);
    fn write_barrier(&mut self);
    fn reset_capture(&mut self, mode: i32);
    fn tick_global_b(&mut self);
    fn renderer_field(&mut self) -> bool;
    fn renderer_query_a(&mut self, mode: i32) -> usize;
    fn renderer_query_b(&mut self, mode: i32) -> usize;
    fn device_submit_pair(&mut self, a: usize, b: usize);
    fn device_scalar(&mut self) -> f32;
    fn init_device(&mut self);
    fn device_cmd_a(&mut self, a: i32, b: i32);
    fn back_cmd_a(&mut self, a: i32, b: i32);
    fn back_cmd_b(&mut self, a: i32, b: i32);
    fn device_cmd_b(&mut self, a: i32);
    fn device_cmd_c(&mut self, a: i32);
    fn device_cmd_d(&mut self, value: f32);
    fn state_cmd(&mut self, index: i32, args: &[i64]);
    fn present_frame(&mut self);
    fn scene_finalize(&mut self);
    fn extra_update(&mut self, mode: i32);
}

/// 0x006ed560: 保留フラグが立っていれば両ノードの能動状態を保存して
/// 全て有効化し、フレーム終了描画を呼んで復元する。全体ティックと
/// クリティカル区間に入りプロファイラをリセットし、保留条件があれば
/// フラッシュする。インターフェース確認が両方偽ならカウンタと蓄積を
/// 0 にし、そうでなければカウンタ初回にリセット群を行い、カウンタを
/// 増やして蓄積へ ⊿/除算子 を加え、蓄積 >= 1.0 かつカウンタ >= 10 で
/// インターフェースを消して自身をリセットする。描画分岐は3通り:
/// (a) 未描画で UI 条件と所有者ノードとインターフェース条件が合えば
/// 状態チェーンを確認して描画パス (0, false)、(b) チェック条件が
/// 合えば所有者ノードがあるときだけ描画パス (0, チェック値)、
/// (c) それ以外はチャンネル 1..23 にマーカーを打ち終了処理をし、
/// フラグ群が立てば提示、なければ描画対象があればシーン描画する。
/// 後処理群・プロファイラフラッシュ・描画対象の解放と参照減算、
/// 入力によるキャプチャ切替（カウンタ増加・ディレクトリ作成・
/// キャプチャ設定／解除とバリア／リセット）、全体ティック、
/// レンダラ条件でのデバイス初期化コマンド列、シーン終了処理、
/// 区間退出、カウンタ大域値 > 1 での追加更新を順に行う。
pub fn run_main_loop_frame(state: &mut MainLoopState, fx: &mut dyn MainLoopFx) {
    if state.pending_flag {
        state.pending_flag = false;
        let n1 = fx.player_node(true);
        let first = fx.node_is_active(n1);
        let n0 = fx.player_node(false);
        let second = fx.node_is_active(n0);
        let n1 = fx.player_node(true);
        fx.node_set_active(n1, true);
        let n0 = fx.player_node(false);
        fx.node_set_active(n0, true);
        fx.end_frame_render();
        let n1 = fx.player_node(true);
        fx.node_set_active(n1, first);
        let n0 = fx.player_node(false);
        fx.node_set_active(n0, second);
    }
    fx.tick_global();
    fx.enter_critical();
    fx.profiler_reset();
    if fx.pending_work() {
        fx.flush_pending();
    }
    if !fx.interface_check(1) && !fx.interface_check(2) {
        state.counter = 0;
        state.accum = 0.0;
    } else {
        if state.counter == 0 {
            fx.menu_reset(0, 0);
            fx.world_reset();
        }
        state.counter += 1;
        let delta = fx.delta_time() / state.time_divisor;
        state.accum += delta;
        if state.accum >= 1.0 && state.counter >= 10 {
            fx.interface_clear(1, 0);
            fx.interface_clear(2, 0);
            fx.self_reset();
        }
    }
    let branch_a = !state.rendered_flag
        && (!fx.ui_present() || fx.ui_flag_set(1))
        && fx.player_node_present()
        && !fx.interface_check_b(1);
    if branch_a {
        if !fx.menu_field() {
            if let Some(action) = fx.active_action() {
                if fx.action_flag_global() {
                    fx.action_trigger(action);
                }
            }
        }
        fx.self_render_pass(0, false, 0);
    } else if (fx.check_bcc0() || !fx.check_9160()) && !fx.query_flag(0x3f5, 0) {
        if fx.player_node_present() {
            let value = fx.check_bcc0();
            fx.self_render_pass(0, value, 0);
        }
    } else {
        for stage in 1..23 {
            fx.marker_a(0, stage);
            fx.marker_b(1, stage);
        }
        fx.self_finalize();
        if fx.query_flag(0x41e, 0) || fx.query_flag(0x3f6, 0) || fx.query_flag(0x424, 0) {
            fx.self_present(0);
        } else if fx.render_target_present() {
            let global = fx.scene_global();
            let renderer = fx.renderer_id();
            fx.self_render_scene(global, renderer, state.counter_604 >= 2, 0);
        }
    }
    fx.post_tick_a();
    fx.post_tick_b();
    fx.post_tick_c(0, state.render_target);
    fx.profiler_flush();
    if state.render_target != 0 {
        fx.target_release(state.render_target);
        if state.render_target != 0 {
            fx.target_decref(state.render_target);
            state.render_target = 0;
        }
    }
    if fx.input_check(0x1e, 1) {
        if fx.input_check(0x9d, 0) || state.capture_on {
            state.capture_on = !state.capture_on;
            if state.capture_on {
                state.capture_counter_field = 0;
                state.capture_count += 1;
                let name = fx.format_dir_name(state.capture_count);
                fx.create_dir(name);
                let value = state.capture_value;
                fx.set_capture(value);
            } else {
                fx.set_capture(0);
                fx.write_barrier();
            }
        } else {
            fx.reset_capture(0);
        }
    }
    fx.tick_global_b();
    if fx.renderer_field() {
        if state.field_81c != 0 && state.field_820 != 0 {
            let qa = fx.renderer_query_a(0);
            let qb = fx.renderer_query_b(0);
            fx.device_submit_pair(qa, qb);
            let scalar = fx.device_scalar();
            fx.init_device();
            fx.device_cmd_a(0x1b, 0);
            fx.back_cmd_a(0, 0);
            fx.back_cmd_b(0, 0);
            fx.device_cmd_b(0);
            fx.device_cmd_c(0);
            fx.device_cmd_d(scalar);
            fx.state_cmd(1, &[1, 0]);
            fx.state_cmd(2, &[1, 0]);
            fx.state_cmd(3, &[3, 0]);
            fx.state_cmd(4, &[0, 0]);
            fx.state_cmd(5, &[0, 0, 0]);
            fx.state_cmd(6, &[0, 0]);
            fx.state_cmd(7, &[0, 1, 0]);
            fx.state_cmd(8, &[7, 0]);
            fx.state_cmd(9, &[0, 0]);
            fx.state_cmd(10, &[0, 0, 0, 0]);
            fx.state_cmd(11, &[0, 0, 0xff, 0]);
            fx.state_cmd(12, &[0xff, 0]);
            fx.state_cmd(13, &[0, 0]);
            fx.state_cmd(14, &[0, 0, 0, 0, 0, 0, 0]);
            fx.state_cmd(15, &[0, 0]);
            fx.state_cmd(16, &[0, 0]);
            fx.state_cmd(17, &[0, 0]);
        }
        fx.present_frame();
    }
    fx.scene_finalize();
    fx.leave_critical();
    if state.counter_global > 1 {
        fx.extra_update(0);
    }
}
