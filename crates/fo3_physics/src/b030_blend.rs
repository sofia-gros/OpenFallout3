//! シーンオブジェクトのブレンド利得計算、形状アタッチ時の値複写、情報出力、
//! イベント配送、ブレンドモード選択の下書き。外部呼出しは名前つきシーム。

/// 動的モーションかどうか（ブレンド利得の初期値決定に使う）。
pub fn is_dyn_motion(motion: i32) -> bool {
    motion == 1 || motion == 4 || motion == 5
}

/// 固定系モーションかどうか。6 未満または 8。
pub fn is_fixed_like_motion(motion: i32) -> bool {
    motion < 6 || motion == 8
}

/// ブレンド層かどうか。フィルタ情報の特定ビットで判定する写し。
pub fn is_blend_layer(filter_info: u32) -> bool {
    (filter_info & 0x8000) != 0
}

/// 層別利得表の 1 行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayerGain {
    /// 継承利得。
    pub heir: f32,
    /// 速度利得。
    pub vel: f32,
}

/// ブレンド利得の計算結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlendGains {
    /// 継承利得。
    pub heir: f32,
    /// 速度利得。
    pub vel: f32,
}

/// ブレンド利得を求める。動的モーションなら初期値は両方 0、そうでなければ
/// 両方 1。対象がブレンド層なら表の値で調整し、上限 1.0 でクランプする。
/// 対象が無い場合は初期値のまま。
pub fn compute_blend_gains(
    motion: i32,
    filter_info: Option<u32>,
    table: &[LayerGain],
) -> BlendGains {
    let mut f_heir = if is_dyn_motion(motion) { 0.0 } else { 1.0 };
    let mut f_vel = f_heir;
    if let Some(info) = filter_info {
        if is_blend_layer(info) {
            let idx = ((info >> 8) & 0x1f) as usize;
            let scale = table[idx].heir;
            if scale > 1.0 {
                f_heir = 1.0;
                f_vel = 1.0;
            } else {
                f_vel = table[idx].vel * f_heir;
                f_heir *= scale;
            }
        }
    }
    BlendGains { heir: f_heir, vel: f_vel }
}

/// 形状アタッチ時の複写元。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttachSource {
    /// スケール 1。
    pub scale_a: f32,
    /// スケール 2。
    pub scale_b: f32,
    /// 値ペア第 1。
    pub value_first: f32,
    /// 値ペア第 2。
    pub value_second: f32,
    /// モード。
    pub mode: i32,
}

/// アタッチ先の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AttachState {
    /// フラグ。
    pub flags: u32,
    /// スケール 1。
    pub scale_a: f32,
    /// スケール 2。
    pub scale_b: f32,
    /// 値ペア第 1。
    pub value_first: f32,
    /// 値ペア第 2。
    pub value_second: f32,
    /// モード。
    pub mode: i32,
}

/// アタッチ時の初期複写。引数が欠けていれば呼び出し側で早期リターンする
/// 前提で、フラグに 0x41 を立て、複写元があればその値を、無ければ
/// スケール 1.0 とモード 6 を入れる。
pub fn apply_attach_copy(state: &mut AttachState, source: Option<&AttachSource>) {
    state.flags |= 0x41;
    if let Some(s) = source {
        state.scale_a = s.scale_a;
        state.scale_b = s.scale_b;
        let t1 = s.value_first;
        state.value_first = t1;
        let t2 = s.value_second;
        state.value_second = t2;
        state.mode = s.mode;
    } else {
        state.scale_a = 1.0;
        state.scale_b = 1.0;
        state.mode = 6;
    }
}

/// アタッチ後、対象剛体のモーションが固定系ならスケールを 0、モードを 1 に
/// する追従処理。
pub fn apply_attach_motion_override(state: &mut AttachState, target_motion: Option<i32>) {
    if let Some(m) = target_motion {
        if is_fixed_like_motion(m) {
            state.scale_a = 0.0;
            state.scale_b = 0.0;
            state.mode = 1;
        }
    }
}

/// 質量構成の写し。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MotionConfig {
    /// 質量。
    pub mass: f32,
    /// 重心。
    pub center_of_mass: [f32; 4],
    /// 線形減衰。
    pub linear_damping: f32,
    /// 角減衰。
    pub angular_damping: f32,
    /// 最大線形速度。
    pub max_linear_velocity: f32,
}

/// モーション情報から構成へ複写する。重心は複写後に再度同じ値を書き込む
/// 原典の二重書込み順序をそのまま再現する。
pub fn copy_motion_config(
    cfg: &mut MotionConfig,
    mass: f32,
    center_of_mass: [f32; 4],
    linear_damping: f32,
    angular_damping: f32,
) {
    cfg.mass = mass;
    cfg.center_of_mass = center_of_mass;
    cfg.linear_damping = linear_damping;
    cfg.angular_damping = angular_damping;
    cfg.center_of_mass = center_of_mass;
}

/// イベントの配送シーム。
pub trait EventListener {
    /// イベントを受け取る。
    fn on_event(&mut self, source: u64, pair: u64);
}

/// ペアイベントを配送する。発生元とペアをイベントに詰め、対象ワールドの
/// リスナへ渡す。
pub fn dispatch_pair_event(listener: &mut dyn EventListener, source: u64, pair: u64) {
    listener.on_event(source, pair);
}

/// 水離脱コライダブルのモデル。
pub struct WaterLeaveCollidable {
    /// ブロードフェーズ種別。
    pub broad_phase_type: u8,
    /// 所有者のユーザーデータ。有れば bit3 クリア対象。
    pub owner_user_data: Option<u32>,
}

/// 水離脱イベント。イベントを構築してリスナへ渡し（ワールドがある場合）、
/// 種別 1 のコライダブルでは所有者ユーザーデータの bit3 を落とす。
pub fn dispatch_water_leave(
    listener: Option<&mut dyn EventListener>,
    arg: u64,
    collidable: &mut WaterLeaveCollidable,
    self_id: u64,
) {
    if let Some(l) = listener {
        l.on_event(arg, self_id);
    }
    if collidable.broad_phase_type == 1 {
        if let Some(ud) = collidable.owner_user_data.as_mut() {
            *ud &= !8u32;
        }
    }
}

/// ブレンドモード選択の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlendModeChoice {
    /// 選択モード。
    pub mode: i32,
    /// 希望モーション種別。
    pub desired_motion: i32,
    /// 状態 1 のため早期終了するかどうか。
    pub early_exit: bool,
}

/// 継承利得と速度利得、強制フラグ、現在のブレンド状態からモードを選ぶ。
/// 継承 0 のとき: 状態 1 なら早期終了、それ以外は速度 0 または強制で
/// モード 1、そうでなければ 0。継承 1 のとき: 状態 2 ならモード 1、
/// そうでなければ 2 で希望モーションは 4。それ以外: 状態 2 なら 1、
/// そうでなければ 0。
pub fn choose_blend_mode(
    heir_gain: f32,
    vel_gain: f32,
    forced: bool,
    blend_state: i32,
) -> BlendModeChoice {
    let mut desired = 1;
    if heir_gain == 0.0 {
        if blend_state == 1 {
            return BlendModeChoice { mode: 0, desired_motion: desired, early_exit: true };
        }
        let mode = if vel_gain == 0.0 || forced { 1 } else { 0 };
        BlendModeChoice { mode, desired_motion: desired, early_exit: false }
    } else if heir_gain == 1.0 {
        let mode = if blend_state == 2 { 1 } else { 2 };
        desired = 4;
        BlendModeChoice { mode, desired_motion: desired, early_exit: false }
    } else {
        let mode = if blend_state == 2 { 1 } else { 0 };
        BlendModeChoice { mode, desired_motion: desired, early_exit: false }
    }
}

/// 通知種別 8 のシーン走査で対象種別かどうか。7、2、または（内部種別が
/// 7 か 2 の）13 が対象。
pub fn scene_kind_is_target(kind: i32, inner_kind: Option<i32>) -> bool {
    match kind {
        7 | 2 => true,
        13 => matches!(inner_kind, Some(7) | Some(2)),
        _ => false,
    }
}

/// シーン通知の入口判定。所有者があり通知が 8 のときだけ処理する。
pub fn scene_notification_applies(has_owner: bool, notification: i32) -> bool {
    has_owner && notification == 8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gains_clamp_and_scale() {
        let table = [LayerGain { heir: 0.5, vel: 0.25 }; 32];
        let g = compute_blend_gains(2, Some(0x8000), &table);
        assert_eq!(g.heir, 0.5);
        assert_eq!(g.vel, 0.25);
        let g2 = compute_blend_gains(1, None, &table);
        assert_eq!(g2, BlendGains { heir: 0.0, vel: 0.0 });
    }

    #[test]
    fn blend_mode_table() {
        assert!(choose_blend_mode(0.0, 1.0, false, 1).early_exit);
        assert_eq!(choose_blend_mode(0.0, 0.0, false, 0).mode, 1);
        assert_eq!(choose_blend_mode(1.0, 0.0, false, 0).desired_motion, 4);
        assert_eq!(choose_blend_mode(0.5, 0.0, false, 2).mode, 1);
    }

    #[test]
    fn water_leave_clears_bit() {
        let mut c = WaterLeaveCollidable { broad_phase_type: 1, owner_user_data: Some(0xff) };
        dispatch_water_leave(None, 0, &mut c, 0);
        assert_eq!(c.owner_user_data, Some(0xf7));
    }
}
