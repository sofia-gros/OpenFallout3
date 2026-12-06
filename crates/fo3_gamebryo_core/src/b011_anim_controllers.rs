//! B011 ドラフト: float/roll コントローラとブレンド補間のディスパッチ。
//!
//! 根拠はステップ1監査台帳の要素トレース。未モデル化の呼び出し先は
//! クロージャとして受け取り、意味を発明しない。

use super::b011_anim_keys::INVALID_TIME;

/// float 補間コントローラの更新 (台帳 G060:405)。
/// 管理制御の場合はコントローラ時刻を無効マーカーへ戻す。
/// そうでなく時刻更新チェックが失敗し、補間器が常時更新でなければ何もしない。
/// 補間器があれば更新し、成功時にターゲットへ値を設定する。
pub struct FloatInterpControllerState {
    /// 管理制御フラグ
    pub manager_controlled: bool,
    /// コントローラ時刻
    pub controller_time: f32,
    /// 補間器が存在するか
    pub has_interpolator: bool,
    /// 補間器が常時更新か
    pub interpolator_always_update: bool,
}

impl FloatInterpControllerState {
    /// 更新処理。`check_time` は時刻チェック、`update_interp` は補間更新、
    /// `set_target_value` はターゲットへの値設定。
    pub fn update<CT: FnMut(f32) -> bool + ?Sized, UI: FnMut(f32) -> Option<f32> + ?Sized, SV: FnMut(f32) + ?Sized>(
        &mut self,
        data_time: f32,
        check_time: &mut CT,
        update_interp: &mut UI,
        set_target_value: &mut SV,
    ) {
        if self.manager_controlled {
            self.controller_time = INVALID_TIME;
        } else if check_time(data_time)
            && (!self.has_interpolator || !self.interpolator_always_update)
        {
            return;
        }
        if self.has_interpolator {
            if let Some(value) = update_interp(self.controller_time) {
                set_target_value(value);
            }
        }
    }
}

/// RTTI チェーン走査による型判定 (台帳 G060:422)。
/// ターゲットとその RTTI が存在しなければ false。親チェーンを辿り、
/// 目的の RTTI ノードに一致したら true、終端まで行けば false。
pub fn rtti_chain_contains(mut node: Option<&RttiNode>, target: &RttiNode) -> bool {
    // 呼び出し側でターゲット null / RTTI null を検査済みの前提を、Option で受ける。
    while let Some(current) = node {
        if std::ptr::eq(current, target) {
            return true;
        }
        node = current.parent;
    }
    false
}

/// RTTI ノード (親ポインタのみをモデル化)。
pub struct RttiNode {
    /// 親ノード
    pub parent: Option<&'static RttiNode>,
}

/// float 補間コントローラ生成の結果 (台帳 G060:408)。
/// 確保サイズ 0x38 バイトのオブジェクト生成を、確保成否としてモデル化する。
pub fn create_float_interp_controller(allocated: bool) -> Option<FloatInterpControllerState> {
    if allocated {
        Some(FloatInterpControllerState {
            manager_controlled: false,
            controller_time: 0.0,
            has_interpolator: false,
            interpolator_always_update: false,
        })
    } else {
        None
    }
}

/// コントローラ設定の複写 (台帳 G061:270)。
/// 型・サイクル・逆再生・周波数・低/高キー時刻・有効フラグの順で複写する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControllerSettings {
    /// アニメーション種別
    pub anim_type: u32,
    /// サイクル種別
    pub cycle_type: u32,
    /// 逆再生フラグ
    pub play_backwards: bool,
    /// 周波数
    pub frequency: f32,
    /// 低キー時刻
    pub lo_key_time: f32,
    /// 高キー時刻
    pub hi_key_time: f32,
    /// 有効フラグ
    pub active: bool,
}

/// 設定複写。セッター経由の項目と直接代入の項目の順序を原典通りに保つ。
pub fn copy_controller_settings(src: &ControllerSettings, dest: &mut ControllerSettings) {
    dest.anim_type = src.anim_type;
    dest.cycle_type = src.cycle_type;
    dest.play_backwards = src.play_backwards;
    dest.frequency = src.frequency;
    dest.lo_key_time = src.lo_key_time;
    dest.hi_key_time = src.hi_key_time;
    dest.active = src.active;
}

/// ロールコントローラの更新 (台帳 G062:174)。
/// ターゲットが無いか時刻チェックが失敗すれば何もしない。
/// float キーを取得し補間したロール角で Z 回転を作り、現在の回転へ右から掛ける。
pub struct RollControllerState {
    /// ターゲットが存在するか
    pub has_target: bool,
    /// コントローラ時刻
    pub controller_time: f32,
    /// 前回キーインデックス
    pub last_key_index: u32,
}

/// Z 回転を表す最小クォータニオン (x,y,z,w)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuatValue {
    /// x
    pub x: f32,
    /// y
    pub y: f32,
    /// z
    pub z: f32,
    /// w
    pub w: f32,
}

impl QuatValue {
    /// Z 軸まわり回転 (角度はラジアン、符号は原典の SetZRotation に従う)。
    pub fn set_z_rotation(angle: f32) -> Self {
        let half = angle * 0.5;
        Self { x: 0.0, y: 0.0, z: half.sin(), w: half.cos() }
    }
    /// クォータニオン積 (self * other)。
    pub fn multiply(&self, other: &QuatValue) -> QuatValue {
        QuatValue {
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
        }
    }
}

/// ロール更新。`interpolate_key` はキー補間、`target_rotation` は対象の現在回転。
#[allow(clippy::too_many_arguments)]
pub fn roll_controller_update<CT: FnMut(f32) -> bool + ?Sized, IK: FnMut(f32, u32) -> f32 + ?Sized>(
    state: &RollControllerState,
    data_time: f32,
    check_time: &mut CT,
    interpolate_key: &mut IK,
    target_rotation: &mut QuatValue,
) {
    if !state.has_target || check_time(data_time) {
        return;
    }
    let roll = interpolate_key(state.controller_time, state.last_key_index);
    let current = *target_rotation;
    let roll_rot = QuatValue::set_z_rotation(-roll);
    *target_rotation = current.multiply(&roll_rot);
}

/// ロールコントローラの複製 (台帳 G062:175)。
/// 新規オブジェクトを作り、メンバデータを複写して返す。
pub fn roll_controller_clone<T: Clone>(source: &T) -> T {
    source.clone()
}

/// ロールコントローラ生成 (台帳 G062:176)。
/// 0x3c バイト確保に成功した場合のみ、末尾2フィールドを 0 にした状態を返す。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RollControllerStorage {
    /// オフセット0x34
    pub field34: i32,
    /// オフセット0x38
    pub field38: i32,
}

/// 生成処理。確保失敗時は None。
pub fn create_roll_controller(allocated: bool) -> Option<RollControllerStorage> {
    if allocated {
        Some(RollControllerStorage { field34: 0, field38: 0 })
    } else {
        None
    }
}

/// 旧アニメーション変換の対象確保 (台帳 G061:269)。
/// 第2引数が正で対象が無ければ、0x18 バイトのオブジェクトを生成・初期化し、
/// 取り付けて引数で初期化し、カウンタを 0 にする。
/// 第2引数が正でなければ、対象がある場合に限り (0,0,0) で初期化する。
/// (要素記録の分岐入れ子は曖昧なため、この読みを STATUS に明記する。)
pub struct OldConverterState {
    /// 対象が存在するか
    pub has_target: bool,
    /// カウンタ
    pub counter: u32,
}

impl OldConverterState {
    /// 確保/初期化処理。
    pub fn ensure_target(
        &mut self,
        arg1: u32,
        arg2: u32,
        arg3: u32,
        spawn: &mut dyn FnMut() -> bool,
        init_target: &mut dyn FnMut(u32, u32, u32),
    ) {
        if arg2 > 0 {
            if !self.has_target {
                let created = spawn();
                self.has_target = created;
                init_target(arg1, arg2, arg3);
                self.counter = 0;
            }
        } else if self.has_target {
            init_target(0, 0, 0);
        }
    }
}

/// ブレンド補間器の Update ディスパッチ (台帳 G060:178)。
/// 補間数が1なら累積変換の更新、1より多ければ重み正規化後に単一補間更新を行う。
/// 最後に最終時刻を記録し、成否を返す。
pub struct BlendInterpolatorDispatch {
    /// 補間数
    pub interp_count: u8,
    /// 最終時刻
    pub last_time: f32,
}

impl BlendInterpolatorDispatch {
    /// ディスパッチ更新。
    pub fn update<UA: FnMut(f32) -> bool + ?Sized, NW: FnMut() + ?Sized, US: FnMut(f32) -> bool + ?Sized>(
        &mut self,
        time: f32,
        update_accumulated: &mut UA,
        normalize_weights: &mut NW,
        update_single: &mut US,
    ) -> bool {
        let success = if self.interp_count == 1 {
            update_accumulated(time)
        } else if self.interp_count > 0 {
            normalize_weights();
            update_single(time)
        } else {
            false
        };
        self.last_time = time;
        success
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn float_controller_manager_controlled_sets_invalid_time() {
        let mut s = FloatInterpControllerState {
            manager_controlled: true,
            controller_time: 3.0,
            has_interpolator: false,
            interpolator_always_update: false,
        };
        s.update(1.0, &mut |_| false, &mut |_| None, &mut |_| {});
        assert_eq!(s.controller_time, INVALID_TIME);
    }

    #[test]
    fn copy_settings_copies_all_fields() {
        let src = ControllerSettings {
            anim_type: 2,
            cycle_type: 1,
            play_backwards: true,
            frequency: 1.5,
            lo_key_time: 0.25,
            hi_key_time: 4.0,
            active: true,
        };
        let mut dest = ControllerSettings {
            anim_type: 0,
            cycle_type: 0,
            play_backwards: false,
            frequency: 0.0,
            lo_key_time: 0.0,
            hi_key_time: 0.0,
            active: false,
        };
        copy_controller_settings(&src, &mut dest);
        assert_eq!(dest, src);
    }

    #[test]
    fn roll_update_multiplies_z_rotation_of_negative_roll() {
        // 独立リテラル: ロール角 0 のとき回転は恒等のまま。
        let state = RollControllerState { has_target: true, controller_time: 0.0, last_key_index: 0 };
        let mut rot = QuatValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        roll_controller_update(&state, 0.0, &mut |_| false, &mut |_, _| 0.0, &mut rot);
        assert_eq!(rot, QuatValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 });
    }

    #[test]
    fn blend_dispatch_single_uses_accumulated_path() {
        let mut d = BlendInterpolatorDispatch { interp_count: 1, last_time: 0.0 };
        let used = std::cell::RefCell::new(String::new());
        let ok = d.update(
            2.5,
            &mut |_| {
                used.borrow_mut().push('a');
                true
            },
            &mut || used.borrow_mut().push('n'),
            &mut |_| {
                used.borrow_mut().push('s');
                true
            },
        );
        assert!(ok);
        assert_eq!(*used.borrow(), "a");
        assert_eq!(d.last_time, 2.5);
    }

    #[test]
    fn blend_dispatch_multi_normalizes_then_single() {
        let mut d = BlendInterpolatorDispatch { interp_count: 3, last_time: 0.0 };
        let used = std::cell::RefCell::new(String::new());
        let ok = d.update(
            1.0,
            &mut |_| {
                used.borrow_mut().push('a');
                true
            },
            &mut || used.borrow_mut().push('n'),
            &mut |_| {
                used.borrow_mut().push('s');
                true
            },
        );
        assert!(ok);
        assert_eq!(*used.borrow(), "ns");
    }
}
