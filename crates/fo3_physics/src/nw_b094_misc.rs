//! 残りの単体関数群の下書き。
use crate::nw_b094_vec::V4;

/// 008e8b80 Params の既定値。
#[derive(Clone, Debug, PartialEq)]
pub struct Params {
    pub f20: f32,
    pub f28: f32,
    pub i54: i32,
    pub f34: f32,
    pub i6c: i32,
    pub f4c: f32,
    pub f50: f32,
    pub f58: f32,
    pub f64: f32,
    pub f68: f32,
    pub flag70: bool,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            f20: 1.0,
            f28: 0.1,
            i54: 4,
            f34: 1.0,
            i6c: 10,
            f4c: 0.05,
            f50: 10.0,
            f58: 10.0,
            f64: 1.5707964,
            f68: 1.0,
            flag70: false,
        }
    }
}

/// 008e8d70 回避箱の生成時連鎖デフォルト（参照カウント増加はシーム側）。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct AvoidBox {
    pub world_unk0c: i32,
    pub world_unk10: i32,
    pub phantom_flag14: bool,
    pub init_value: u32,
}
pub fn avoid_box_new(value: u32) -> AvoidBox {
    AvoidBox { init_value: value, ..Default::default() }
}

/// 008f3130 ブレンドオブジェクトの生成時デフォルト。
#[derive(Clone, Debug, PartialEq)]
pub struct BlendDefaults {
    pub blend: f32,
    pub flags_cleared: u32,
    pub weight: f32,
    pub mode: i32,
}
pub fn blend_defaults(flags: u32) -> BlendDefaults {
    BlendDefaults { blend: 0.0, flags_cleared: flags & 0xfeff, weight: 1.0, mode: 10 }
}

/// 008f33c0: ブレンド衝突オブジェクト生成マーカー（生成はシーム）。
pub fn blend_collision_marker() -> &'static str {
    "blend_collision"
}

/// 008f7b50: 対象とグローバル（シーム）が両方ある時だけ色表から色を選ぶ。
pub fn prop_colour(has_target: bool, has_global: bool, flags: u32, table: &[u32; 32]) -> Option<u32> {
    if has_target && has_global {
        Some(table[(flags & 0x1f) as usize])
    } else {
        None
    }
}

/// 008f8b40 / 008f9b20 共通の付け替え判定:
/// 自分がいて相手がいれば、現在の親（シーム）が相手の親と違う時だけ付け替える。
pub fn reparent_needed(has_self: bool, has_other: bool, current_parent: i32, other_parent: i32) -> bool {
    has_self && has_other && current_parent != other_parent
}
/// 相手がいない場合は外すだけ（付け替えではない）。
pub fn detach_only(has_self: bool, has_other: bool) -> bool {
    has_self && !has_other
}

/// 008f9110: 子が無ければ生成シームで作り、所有者があれば登録して created=true。
pub fn lazy_child<T>(child: &mut Option<T>, has_owner: bool, created: &mut bool, make: impl FnOnce() -> T) -> bool {
    if child.is_none() {
        *child = Some(make());
        if has_owner {
            *created = true;
            return true;
        }
    }
    *created = false;
    true
}

/// 008f9be0: フラグが 0 なら 0x4000 を立て、そうでなければ落とす。
pub fn toggle_filter_bit(filter: u32, flag: u8) -> u32 {
    if flag == 0 {
        filter | 0x4000
    } else {
        filter & !0x4000u32
    }
}

/// 008fdd50: エンディアンが一致しなければ 4 ワードをバイトスワップする。
pub fn swap_dwords_if_needed(words: &mut [u32; 4], same_endian: bool) {
    if !same_endian {
        for w in words.iter_mut() {
            *w = w.swap_bytes();
        }
    }
}

/// 008fec50: ランダム値（シーム）に係数（シーム）を掛ける。
pub fn random_scaled(rand_value: f64, coef: f64) -> f32 {
    (rand_value * coef) as f32
}

/// 008ff4c0 の層変更判定結果。
pub enum LayerChange {
    Applied,
    Rejected,
    NoBody,
}
/// 特殊型なら型を差し替えて適用、現状態と違うなら（種別 6/7 からの遷移条件を満たせば）適用。
pub fn layer_change(
    has_body: bool,
    is_special: bool,
    current: i32,
    layer: i32,
    from_special_ok: bool,
) -> LayerChange {
    if !has_body {
        return LayerChange::NoBody;
    }
    if is_special {
        return LayerChange::Applied;
    }
    if current != layer {
        if (current == 6 || current == 7) && !from_special_ok {
            return LayerChange::Rejected;
        }
        return LayerChange::Applied;
    }
    LayerChange::NoBody
}

/// 008fbce0: ファイル版が 6 未満なら警告対象。
pub fn version_warns(file_version: i32) -> bool {
    file_version < 6
}
/// 警告文のユーザー名選択: 先頭が 0 でなければそのまま、そうでなければ既定文字列シーム。
pub fn warn_user<'a>(user: &'a str, default_user: &'a str) -> &'a str {
    if user.is_empty() {
        default_user
    } else {
        user
    }
}

/// 008ea6d0 の隅計算: near = depth*0.5 - width、far = -near。
/// 種別が 10 でなければ z は -width*0.5。
pub fn corner_params(depth: f64, width: f32, type_is_10: bool) -> (f32, f32, f32) {
    let near = (depth * 0.5 - width as f64) as f32;
    let far = -near;
    let z = if type_is_10 { width } else { -width * 0.5 };
    (near, far, z)
}

/// 008ff5a0 の線形速度クランプと重力補正の核。
pub fn target_velocity(
    desired: V4,
    max_lin: f32,
    gravity_z: Option<f32>,
    blend: f32,
    inv_dt: f32,
    current_lin: V4,
    current_ang: V4,
    desired_ang: V4,
    max_ang: f32,
) -> (V4, V4) {
    let mut lin = desired;
    let lin_len = lin.len3();
    if lin_len > max_lin {
        lin = lin.mul4(max_lin / lin_len);
    }
    let mut ang = desired_ang;
    let ang_len = ang.len3();
    if ang_len > max_ang {
        ang = ang.mul4(max_ang / ang_len);
    }
    if let Some(g) = gravity_z {
        lin.z -= g * blend / inv_dt;
    }
    let new_lin = V4::new(
        current_lin.x + (lin.x - current_lin.x) * blend,
        current_lin.y + (lin.y - current_lin.y) * blend,
        current_lin.z + (lin.z - current_lin.z) * blend,
        current_lin.w + (lin.w - current_lin.w) * blend,
    );
    let new_ang = V4::new(
        current_ang.x + (ang.x - current_ang.x) * blend,
        current_ang.y + (ang.y - current_ang.y) * blend,
        current_ang.z + (ang.z - current_ang.z) * blend,
        current_ang.w + (ang.w - current_ang.w) * blend,
    );
    (new_lin, new_ang)
}

/// 008fb8f0 の比較: obj8 側値（無ければ 0）と q 側値（無ければ 0）が等しいか。
pub fn values_equal(a: Option<i32>, b: Option<i32>) -> bool {
    a.unwrap_or(0) == b.unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn params_defaults() {
        let p = Params::default();
        assert_eq!(p.f20, 1.0);
        assert_eq!(p.f28, 0.1);
        assert_eq!(p.i54, 4);
        assert_eq!(p.f64, 1.5707964);
    }
    #[test]
    fn blend_and_filter() {
        assert_eq!(blend_defaults(0xffff).flags_cleared, 0xfeff);
        assert_eq!(toggle_filter_bit(0, 0), 0x4000);
        assert_eq!(toggle_filter_bit(0x4000, 1), 0);
    }
    #[test]
    fn swap_words() {
        let mut w = [0x01020304, 0, 0, 0];
        swap_dwords_if_needed(&mut w, false);
        assert_eq!(w[0], 0x04030201);
        swap_dwords_if_needed(&mut w, true);
        assert_eq!(w[0], 0x04030201);
    }
    #[test]
    fn corner_values() {
        let (n, f, z) = corner_params(10.0, 2.0, false);
        assert_eq!((n, f, z), (3.0, -3.0, -1.0));
    }
    #[test]
    fn layer_change_cases() {
        assert!(matches!(layer_change(false, false, 0, 1, true), LayerChange::NoBody));
        assert!(matches!(layer_change(true, true, 0, 1, true), LayerChange::Applied));
    }
    #[test]
    fn target_velocity_clamps() {
        let (lin, _) = target_velocity(V4::new(10.0, 0.0, 0.0, 0.0), 5.0, None, 1.0, 1.0, V4::default(), V4::default(), V4::default(), 5.0);
        assert_eq!(lin.x, 5.0);
    }
}
