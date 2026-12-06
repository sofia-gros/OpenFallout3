//! m05: カメラ更新（0x006e65f0）。

/// カメラ関連の大域状態（写し）。
#[derive(Clone, Debug)]
pub struct CameraGlobals {
    pub flag_f216: bool,
    pub sync_flag: bool,
    /// ビューポート大域値（識別子）。
    pub viewport_global: u32,
    /// 中心座標の大域値。
    pub center_global: [f32; 3],
    /// 描画リソース（識別子）。
    pub resource: usize,
}

/// カメラ／ノードの読み書き seam。
pub trait CameraFx {
    fn guard_enter(&mut self);
    fn scene_camera(&mut self) -> usize;
    fn camera_far_near(&mut self, camera: usize) -> f32;
    fn camera_viewport(&mut self, camera: usize) -> u32;
    fn camera_translation(&mut self, camera: usize) -> [f32; 3];
    fn camera_rotation(&mut self, camera: usize) -> [f32; 9];
    fn camera_set_far_near(&mut self, camera: usize, value: f32);
    fn camera_copy_frustum(&mut self, dest: usize, source: usize);
    fn camera_set_viewport(&mut self, camera: usize, viewport: u32);
    fn camera_set_translation(&mut self, camera: usize, value: [f32; 3]);
    fn camera_set_rotation(&mut self, camera: usize, value: [f32; 9]);
    /// 大域所有者のノード。引数は第2ノード要求かどうか。
    fn player_node(&mut self, second: bool) -> usize;
    fn player_alternate_angle(&mut self) -> f32;
    fn player_has_active(&mut self) -> bool;
    fn node_flags(&mut self, node: usize) -> u32;
    fn node_clear_flag(&mut self, node: usize, mask: u32);
    fn node_translation(&mut self, node: usize) -> [f32; 3];
    fn node_center(&mut self, node: usize) -> [f32; 3];
    fn node_set_center(&mut self, node: usize, value: [f32; 3]);
    fn node_update(&mut self, node: usize);
    fn node_set_radius(&mut self, node: usize, value: f32);
    fn node_sub_translation(&mut self, node: usize, offset: [f32; 3]);
    fn target_cc(&mut self) -> bool;
    fn same_targets(&mut self) -> bool;
    fn scene_set_camera_viewport(&mut self, viewport: u32);
    fn scene_update(&mut self, angle: f32, a: bool, b: bool, c: i32);
    fn manager_paused(&mut self) -> bool;
    fn anchor_translation(&mut self) -> [f32; 3];
    fn current_root_node(&mut self) -> usize;
    /// 現在ルート取得。None = なし（原典では条件式の中で最大2回呼ばれる）。
    fn current_root(&mut self) -> Option<usize>;
    /// 描画ルートの単例（識別子）。
    fn root_singleton(&mut self) -> usize;
    fn set_sync_flag(&mut self, value: bool);
    fn set_global_camera_pos(&mut self, value: [f32; 3]);
    fn set_global_origin(&mut self, value: [f32; 3]);
    #[allow(clippy::too_many_arguments)]
    fn render_submit(
        &mut self,
        camera: usize,
        a: i32,
        node: usize,
        b: i32,
        c: i32,
        resource: usize,
        d: i32,
        channel: i32,
        e: i32,
    );
    fn render_marker(&mut self, flag: bool, channel: i32);
}

/// 0x006e65f0: ガードを取り、シーンカメラと第2ノードを取得して
/// ノードのフラグ 1 を落とす。条件が合えばシーンカメラへ大域
/// ビューポートを写す。シーンを更新した後、第1ノードと第2ノードの
/// フラグ 1 がちょうど一方だけ立っていて管理者が停止中でなければ、
/// オフセット（ノード平行移動の符号反転）を使って予備カメラへ
/// 視錐台・ビューポート・位置・回転を写し、ノード中心を差し替えて
/// 更新し、能動ノードがあればその平行移動からオフセットを引いて、
/// カメラ位置と原点を大域へ記録する。そうでなければ同期フラグを
/// 偽にする。最後に現在ルートが無いか現在の描画ルートと一致すれば
/// 描画を提出し、マーカー (false, 22) を打つ。
pub fn update_camera(
    globals: &mut CameraGlobals,
    self_camera: usize,
    fx: &mut dyn CameraFx,
) {
    fx.guard_enter();
    let source = fx.scene_camera();
    let node = fx.player_node(true);
    fx.node_clear_flag(node, 1);
    if globals.flag_f216 && (!fx.target_cc() || fx.same_targets()) {
        fx.scene_set_camera_viewport(globals.viewport_global);
    }
    let angle = fx.player_alternate_angle();
    fx.scene_update(angle, false, false, 0);
    // 短絡順序を原典どおりに保つ: (false→true の順で2回取得) || (同順で2回取得)
    let mut branch = false;
    let f1 = fx.player_node(false);
    if (fx.node_flags(f1) & 1) == 0 {
        let t1 = fx.player_node(true);
        if (fx.node_flags(t1) & 1) != 0 {
            branch = true;
        }
    }
    if !branch {
        let f2 = fx.player_node(false);
        if (fx.node_flags(f2) & 1) != 0 {
            let t2 = fx.player_node(true);
            if (fx.node_flags(t2) & 1) == 0 {
                branch = true;
            }
        }
    }
    if branch && !fx.manager_paused() {
        let nt = fx.node_translation(node);
        let offset = [-nt[0], -nt[1], -nt[2]];
        globals.sync_flag = true;
        fx.set_sync_flag(true);
        let ratio = fx.camera_far_near(source);
        fx.camera_set_far_near(self_camera, ratio);
        fx.camera_copy_frustum(self_camera, source);
        let viewport = fx.camera_viewport(source);
        fx.camera_set_viewport(self_camera, viewport);
        let anchor = fx.anchor_translation();
        let position = [
            anchor[0] + offset[0],
            anchor[1] + offset[1],
            anchor[2] + offset[2],
        ];
        let rotation = fx.camera_rotation(source);
        fx.camera_set_translation(self_camera, position);
        fx.camera_set_rotation(self_camera, rotation);
        let saved_center = fx.node_center(node);
        fx.node_set_center(node, globals.center_global);
        fx.node_update(node);
        fx.node_set_center(node, saved_center);
        let active = if fx.player_has_active() {
            fx.current_root_node()
        } else {
            0
        };
        fx.node_set_radius(node, 1.0);
        if active != 0 {
            fx.node_sub_translation(active, offset);
        }
        let camera_position = fx.camera_translation(self_camera);
        fx.set_global_camera_pos(camera_position);
        fx.set_global_origin(offset);
    } else {
        globals.sync_flag = false;
        fx.set_sync_flag(false);
    }
    // short-circuit order preserved: !current() || current() == singleton
    let submit = match fx.current_root() {
        None => true,
        Some(_) => fx.current_root() == Some(fx.root_singleton()),
    };
    if submit {
        fx.render_submit(self_camera, 0, node, 0, 0, globals.resource, 0, 22, 0);
    }
    fx.render_marker(false, 22);
}
