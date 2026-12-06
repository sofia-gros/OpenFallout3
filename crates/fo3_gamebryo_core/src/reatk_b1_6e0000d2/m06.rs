//! m06: 影の更新（0x006e8da0）。

/// アクタ情報（影候補）。
#[derive(Clone, Copy, Debug)]
pub struct ShadowActor {
    pub node: usize,
    pub has_3d: bool,
    pub bound_present: bool,
    pub casts: bool,
    pub state: i32,
    pub hidden_check: bool,
    /// 寸法。None = 追加情報なし（大域既定値を使う）。
    pub dimensions: Option<[f32; 3]>,
    /// 閾値半径。None = 閾値なし（大域既定値を使う）。
    pub radius: Option<f32>,
}

/// 影マップ1件の情報。
#[derive(Clone, Copy, Debug)]
pub struct ShadowEntry {
    pub id: usize,
    pub output: usize,
    pub object: usize,
    pub fading: bool,
    pub index: i32,
    pub light: f32,
    pub object_pos: [f32; 3],
}

/// 0x006e8da0 の seam 群。
pub trait ShadowFx {
    fn shadow_enabled(&mut self) -> bool;
    fn set_shadow(&mut self, value: bool);
    fn system_reset_a(&mut self);
    fn system_reset_b(&mut self);
    fn system_finish(&mut self);
    fn renderer_set_limit(&mut self, limit: i32);
    fn limit(&mut self) -> i32;
    fn shadow_pass_begin(&mut self);
    fn player_first_person(&mut self) -> bool;
    fn player_extra_check(&mut self) -> bool;
    fn player_hidden_check(&mut self) -> bool;
    fn player_node(&mut self, second: bool) -> usize;
    fn system_add(&mut self, node: usize) -> usize;
    fn system_set_player_shadow(&mut self, shadow: usize);
    fn list_lock(&mut self);
    fn list_unlock(&mut self);
    fn actor_list(&mut self) -> Vec<ShadowActor>;
    fn scene_camera(&mut self) -> usize;
    fn view_of_scene(&mut self) -> usize;
    fn view_set_camera(&mut self, view: usize, camera: usize);
    fn view_copy_state(&mut self, view: usize, camera: usize);
    fn system_restore_view(&mut self, view: usize);
    fn node_hidden(&mut self, node: usize) -> bool;
    fn node_set_hidden(&mut self, node: usize, value: bool);
    fn node_update(&mut self, node: usize);
    fn special_node(&mut self) -> usize;
    fn gate_flag(&mut self) -> bool;
    fn set_special_flag(&mut self, value: bool);
    fn first_shadow(&mut self) -> Option<ShadowEntry>;
    fn next_shadow(&mut self) -> Option<ShadowEntry>;
    fn shadow_fade(&mut self, entry: usize, value: f32, flag: bool);
    fn shadow_render_a(&mut self, entry: usize, mode: i32, pos: [f32; 3]);
    fn shadow_render_b(&mut self, entry: usize, view: usize);
    fn shadow_render_c(&mut self, entry: usize, view: usize, slot: i32);
    fn shadow_render_d(&mut self, entry: usize);
    fn shadow_render_e(&mut self, entry: usize, object: usize);
    fn shadow_render_f(&mut self, entry: usize);
    fn system_register(&mut self, entry: usize);
    fn global_flag_value(&mut self) -> bool;
    fn marker_a(&mut self, a: i32, channel: i32);
    fn marker_b(&mut self, a: i32, channel: i32);
    fn finalize(&mut self);
}

/// 影の大域状態（写し）。
#[derive(Clone, Debug, Default)]
pub struct ShadowGlobals {
    pub flag_f2: bool,
    pub saved_enabled: bool,
    pub flag_f9f8: bool,
    pub default_dimensions: [f32; 3],
    pub default_radius: f32,
}

/// 0x006e8da0: 影が有効でフラグ f2 が立っていれば現在値を保存して
/// 影を切りシステムをリセットし上限 0 を設定する。保存値があり
/// f2 が落ちていれば保存値を落として影を戻し上限を設定する。
/// 影が有効でフラグ f9f8 が立っていれば影パスを開始し、上限 0 なら
/// 終了処理のみ、上限があればプレイヤ影とアクタ影を上限まで集め
/// （寸法の最大値 * 3.0 が半径を超えるものだけ）、プレイヤノードを
/// 隠して影マップを走査し各影を描画／隠蔽し、不足分はマーカーで
/// 埋め、特殊ノードとプレイヤノードの隠蔽を復元する。
/// そうでなければチャンネル 17..21 にマーカー a/b を打つ。
/// 最後に必ず終了処理を行う。
pub fn update_shadows(globals: &mut ShadowGlobals, fx: &mut dyn ShadowFx) {
    if fx.shadow_enabled() && globals.flag_f2 {
        globals.saved_enabled = fx.shadow_enabled();
        fx.set_shadow(false);
        fx.system_reset_a();
        fx.renderer_set_limit(0);
    } else if globals.saved_enabled && !globals.flag_f2 {
        globals.saved_enabled = false;
        fx.set_shadow(true);
        let limit = fx.limit();
        fx.renderer_set_limit(limit);
    }
    if fx.shadow_enabled() && globals.flag_f9f8 {
        fx.shadow_pass_begin();
        fx.system_reset_b();
        let limit = fx.limit();
        fx.renderer_set_limit(limit);
        if limit == 0 {
            fx.system_finish();
        } else {
            let mut player_shadow = 0usize;
            let mut count = 0i32;
            if (fx.player_first_person() || fx.player_extra_check())
                && !fx.player_hidden_check()
            {
                let node = fx.player_node(false);
                player_shadow = fx.system_add(node);
                count += 1;
            }
            fx.list_lock();
            let actors = fx.actor_list();
            for actor in &actors {
                if count >= limit {
                    break;
                }
                if actor.has_3d
                    && actor.bound_present
                    && actor.casts
                    && actor.state != 4
                    && !actor.hidden_check
                {
                    let dims = actor.dimensions.unwrap_or(globals.default_dimensions);
                    let maximum = dims[0].max(dims[1]).max(dims[2]);
                    let radius = actor.radius.unwrap_or(globals.default_radius);
                    if maximum * 3.0 > radius {
                        fx.system_add(actor.node);
                        count += 1;
                    }
                }
            }
            fx.list_unlock();
            fx.system_set_player_shadow(player_shadow);
            let player_node = fx.player_node(true);
            if player_node != 0 {
                let camera = fx.scene_camera();
                let view = fx.view_of_scene();
                fx.view_set_camera(view, camera);
                fx.view_copy_state(view, camera);
                let player_hidden = fx.node_hidden(player_node);
                fx.node_set_hidden(player_node, true);
                let special = fx.special_node();
                fx.set_special_flag(false);
                let mut special_hidden = false;
                if special != 0 {
                    special_hidden = fx.node_hidden(special);
                    if !fx.gate_flag() {
                        fx.node_set_hidden(special, true);
                    }
                }
                let mut entry = fx.first_shadow();
                let mut rendered = 0i32;
                while let Some(e) = entry {
                    if e.output != 0 && e.object != 0 {
                        if !e.fading && fx.node_hidden(e.output) {
                            if fx.node_hidden(e.object) {
                                fx.shadow_fade(e.id, 0.0, true);
                            } else {
                                if rendered < limit {
                                    fx.node_set_hidden(e.output, false);
                                }
                                fx.shadow_fade(e.id, 0.0, false);
                            }
                        }
                        if rendered < limit
                            && !fx.node_hidden(e.output)
                            && !fx.node_hidden(e.object)
                        {
                            fx.shadow_render_a(e.id, 0, e.object_pos);
                            fx.shadow_render_b(e.id, view);
                            if e.index != 255 && e.light >= 0.05 {
                                rendered += 1;
                                fx.node_update(e.output);
                                fx.shadow_render_c(e.id, view, rendered - 1);
                                fx.shadow_render_d(e.id);
                                fx.system_register(e.id);
                                if fx.global_flag_value() {
                                    fx.shadow_render_e(e.id, e.object);
                                }
                                fx.shadow_render_f(e.id);
                            } else {
                                fx.node_set_hidden(e.output, true);
                            }
                        } else {
                            fx.node_set_hidden(e.output, true);
                        }
                    }
                    entry = fx.next_shadow();
                }
                while rendered + 17 < 21 {
                    fx.marker_a(0, rendered + 17);
                    rendered += 1;
                }
                if special != 0 {
                    fx.node_set_hidden(special, special_hidden);
                }
                fx.set_special_flag(true);
                fx.system_restore_view(view);
                fx.node_set_hidden(player_node, player_hidden);
            }
        }
    } else {
        for i in 17..21 {
            fx.marker_a(0, i);
            fx.marker_b(1, i);
        }
    }
    fx.finalize();
}
