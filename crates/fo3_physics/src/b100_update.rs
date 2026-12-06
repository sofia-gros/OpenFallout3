//! B100: 旧形式→新形式のバージョン変換（アップデータ）群。
//! アトム初期化は `b100_atoms` を再利用し、未モデル化 callee はシーム。
//! 下書きであり PASS は自己認証しない。

use crate::b100_atoms;
use crate::b100_math::{set_cross, Transform};
use crate::b100_refl::ReflObj;
use crate::b100_text;

/// VA 00938610: ヒンジの atoms を初期化する。
/// basisB の列1は列2×列0 の外積で作る点が basisA と異なる。
/// minAngle/maxAngle/各 tau は old から読む。atoms サイズキャッシュは呼び出し側保持。
#[allow(clippy::too_many_arguments)]
pub fn init_hinge_atoms(
    old: &ReflObj,
    atoms: &mut ReflObj,
    caches: &mut AtomCaches,
    res: &mut dyn FnMut(&str) -> i32,
) {
    let basis_a = old.sub("basisA").cloned().unwrap_or_default();
    let mut ta = Transform::default();
    ta.cols[0] = basis_a.get_v4("axle");
    ta.cols[1] = basis_a.get_v4("perpToAxle1");
    ta.cols[2] = basis_a.get_v4("perpToAxle2");
    ta.cols[3] = basis_a.get_v4("pivot");
    let basis_b = old.sub("basisB").cloned().unwrap_or_default();
    let mut tb = Transform::default();
    tb.cols[0] = basis_b.get_v4("axle");
    tb.cols[2] = basis_b.get_v4("perp2FreeAxis");
    tb.cols[1] = set_cross(tb.cols[2], tb.cols[0]);
    tb.cols[3] = basis_b.get_v4("pivot");
    {
        let tr = atoms.sub_mut("transforms");
        b100_atoms::init_set_local_transforms(
            tr,
            &mut caches.transforms,
            res,
            crate::b100_math::transform_to_m16(&ta),
            crate::b100_math::transform_to_m16(&tb),
        );
    }
    {
        let m = atoms.sub_mut("angMotor");
        b100_atoms::init_ang_motor(m, &mut caches.ang_motor, res, false, 0, 0x40, 0x44, 0x10, 0.0, 0);
    }
    {
        let f = atoms.sub_mut("angFriction");
        b100_atoms::init_ang_friction(f, &mut caches.ang_friction, res, 1, 0, 1, old.get_f32("maxFrictionTorque"));
    }
    {
        let l = atoms.sub_mut("angLimit");
        b100_atoms::init_ang_limit(
            l,
            &mut caches.ang_limit,
            res,
            1,
            0,
            old.get_f32("minAngle"),
            old.get_f32("maxAngle"),
            old.get_f32("angularLimitsTauFactor"),
        );
    }
    {
        let a = atoms.sub_mut("2dAng");
        b100_atoms::init_2d_ang(a, &mut caches.two_d_ang, res, 0);
    }
    {
        let b = atoms.sub_mut("ballSocket");
        b100_atoms::init_ball_socket(b, &mut caches.ball_socket, res);
    }
}

/// アトム初期化の型IDキャッシュ束（元実装の静的変数群）。
#[derive(Default)]
pub struct AtomCaches {
    /// transforms 用。
    pub transforms: i32,
    /// angMotor 用。
    pub ang_motor: i32,
    /// angFriction 用。
    pub ang_friction: i32,
    /// angLimit 用。
    pub ang_limit: i32,
    /// 2dAng 用。
    pub two_d_ang: i32,
    /// ballSocket 用。
    pub ball_socket: i32,
    /// translations 用。
    pub translations: i32,
    /// rotations 用。
    pub rotations: i32,
}

impl AtomCaches {
    /// 全て -1（未解決）で初期化する。
    pub fn new() -> Self {
        Self {
            transforms: -1,
            ang_motor: -1,
            ang_friction: -1,
            ang_limit: -1,
            two_d_ang: -1,
            ball_socket: -1,
            translations: -1,
            rotations: -1,
        }
    }
}

/// VA 009378d0: 回転版。basisB から回転を作り（列1は外積）、
/// rotations / angLimit / 2dAng を初期化する。
pub fn init_rotation_atoms(
    old: &ReflObj,
    atoms: &mut ReflObj,
    caches: &mut AtomCaches,
    res: &mut dyn FnMut(&str) -> i32,
) {
    let basis_b = old.sub("basisB").cloned().unwrap_or_default();
    let mut rot_b = [0.0f32; 12];
    let col0 = basis_b.get_v4("axle");
    let col2 = basis_b.get_v4("perp2FreeAxis");
    let col1 = set_cross(col2, col0);
    rot_b[0..4].copy_from_slice(&col0);
    rot_b[4..8].copy_from_slice(&col1);
    rot_b[8..12].copy_from_slice(&col2);
    let rot_a = old.get_m12("basisA");
    {
        let r = atoms.sub_mut("rotations");
        b100_atoms::init_set_local_rotations(r, &mut caches.rotations, res, rot_a, rot_b);
    }
    {
        let l = atoms.sub_mut("angLimit");
        b100_atoms::init_ang_limit(
            l,
            &mut caches.ang_limit,
            res,
            1,
            0,
            old.get_f32("minAngle"),
            old.get_f32("maxAngle"),
            old.get_f32("angularLimitsTauFactor"),
        );
    }
    {
        let a = atoms.sub_mut("2dAng");
        b100_atoms::init_2d_ang(a, &mut caches.two_d_ang, res, 0);
    }
}

/// VA 00938a70: 00938610 の後、angMotor / angFriction / angLimit を旧値で再初期化する。
/// ignoreLimits が真なら min/max はシーム定数で置き換える。
pub fn update_hinge(
    old: &ReflObj,
    atoms: &mut ReflObj,
    caches: &mut AtomCaches,
    res: &mut dyn FnMut(&str) -> i32,
    limit_lo_const: f32,
    limit_hi_const: f32,
    fix_motor: &mut dyn FnMut(&mut ReflObj),
) {
    init_hinge_atoms(old, atoms, caches, res);
    let active = old.get_i8("motorActive") != 0 && old.get_ptr("motor") != 0;
    {
        let m = atoms.sub_mut("angMotor");
        b100_atoms::init_ang_motor(
            m,
            &mut caches.ang_motor,
            res,
            active,
            0,
            0x40,
            0x44,
            0x10,
            old.get_f32("targetAngle"),
            old.get_ptr("motor"),
        );
    }
    if old.get_ptr("motor") != 0 {
        let m = atoms.sub_mut("angMotor");
        fix_motor(m);
    }
    {
        let f = atoms.sub_mut("angFriction");
        b100_atoms::init_ang_friction(
            f,
            &mut caches.ang_friction,
            res,
            if active { 0 } else { 1 },
            0,
            1,
            old.get_f32("maxFrictionTorque"),
        );
    }
    let (lo, hi) = if old.get_i8("ignoreLimits") != 0 {
        (limit_lo_const, limit_hi_const)
    } else {
        (old.get_f32("minAngle"), old.get_f32("maxAngle"))
    };
    {
        let l = atoms.sub_mut("angLimit");
        b100_atoms::init_ang_limit(l, &mut caches.ang_limit, res, 1, 0, lo, hi, old.get_f32("angularLimitsTauFactor"));
    }
}

/// VA 0093bbc0: 運動オブジェクトの変換。type はクラス名から運動種別へ、
/// motionState はコピーシーム、減衰2件を移し、inertiaAndMassInv は
/// 箱系クラスでなければそのまま、そうでなければ対角要素から合成する。
/// 元実装の条件は3つの strcmp が全て非0（=どれでもない）場合に合成側へ行く。
pub fn convert_motion(
    old: &ReflObj,
    new: &mut ReflObj,
    old_class_name: &str,
    copy_state: &mut dyn FnMut(&ReflObj, &mut ReflObj),
    enum_lookup: &mut dyn FnMut(&str) -> i32,
) {
    let type_val = b100_text::motion_type_from_class_name(old_class_name, enum_lookup);
    new.set_i8("type", type_val);
    copy_state(old, new);
    let new_state = new.sub_mut("motionState");
    new_state.set_f32("linearDamping", old.get_f32("linearDamping"));
    new_state.set_f32("angularDamping", old.get_f32("angularDamping"));
    let is_box_family = old_class_name == "hkBoxMotion"
        || old_class_name == "hkStabilizedBoxMotion"
        || old_class_name == "hkThinBoxMotion";
    // トレース条件: 3つの strcmp が全て != 0 のとき合成側（箱系でない場合）
    if !is_box_family {
        let d = old.get_f32("particleMinInertiaDiagInv");
        let w = old.get_f32("massInv");
        new.set_v4("inertiaAndMassInv", [d, d, d, w]);
    } else {
        new.set_v4("inertiaAndMassInv", old.get_v4("inertiaAndMassInv"));
    }
    new.set_v4("linearVelocity", old.get_v4("linearVelocity"));
    new.set_v4("angularVelocity", old.get_v4("angularVelocity"));
}

/// VA 00935040: アニメーション種別の分類。クラス名の完全一致で4分岐。
pub fn classify_animation_type(class_name: &str, resolve: &dyn Fn(&str) -> i32) -> i32 {
    if class_name == "hkInterleavedSkeletalAnimation" {
        resolve("HK_INTERLEAVED_ANIMATION")
    } else if class_name == "hkDeltaCompressedSkeletalAnimation" {
        resolve("HK_DELTA_COMPRESSED_ANIMATION")
    } else if class_name == "hkWaveletSkeletalAnimation" {
        resolve("HK_WAVELET_COMPRESSED_ANIMATION")
    } else {
        resolve("HK_UNKNOWN_ANIMATION")
    }
}

/// VA 009339a0: バリアント配列の型付け替え。3つの名前（シーム定数）と一致したら
/// 対応する型ハンドル（シーム）へ差し替える。
pub fn remap_variant_types(
    items: &mut [(String, i64)],
    names: [&str; 3],
    types: [i64; 3],
) {
    for item in items.iter_mut() {
        for k in 0..3 {
            if item.0 == names[k] {
                item.1 = types[k];
            }
        }
    }
}

/// VA 00938560 の書き込み部: 種別名を解決して type バイトへ書く。
pub fn write_motor_type(
    src_class_is: &dyn Fn(&str) -> bool,
    dst: &mut ReflObj,
    resolve: &dyn Fn(&str) -> i32,
) {
    let name = crate::b100_convert::motor_type_name(src_class_is);
    let id = resolve(name);
    dst.set_i8("type", id as i8);
}

/// VA 00935160: 種別引きで得た型がスキップ対象（シーム判定）なら何もせず、
/// そうでなければ対象メンバーの flag バイトへ 255 を書く。
/// 型引き自体が無い場合も何もしない。
pub fn convert_flag_255(
    kind: i32,
    type_of: &dyn Fn(i32) -> Option<i64>,
    is_skip_type: &dyn Fn(i64) -> bool,
    dst_member: &mut ReflObj,
) {
    if let Some(ty) = type_of(kind) {
        if is_skip_type(ty) {
            return;
        }
        dst_member.set_i8("flag", -1); // 255 を i8 として書く
    }
}

/// VA 00933760: className を引き表（シーム）で引き、当たれば名前を sink へ追加し
/// 対象の className へ書く。両側が有効でない場合は何もしない。
pub fn transfer_class_name(
    from: &ReflObj,
    to: &mut ReflObj,
    lookup: &dyn Fn(&str) -> Option<String>,
    sink: &mut dyn FnMut(&str),
) {
    if from.valid("className") && to.valid("className") {
        let key = from.get_text("className");
        if let Some(name) = lookup(&key) {
            sink(&name);
            to.set_text("className", &name);
        }
    }
}

/// VA 0093c520: variant と className が両方有効な場合、variant の型名を
/// sink へ追加して className へ書く。
pub fn transfer_variant_class_name(
    variant_source: &ReflObj,
    class_source: &mut ReflObj,
    variant_type_name: &dyn Fn(&ReflObj) -> String,
    sink: &mut dyn FnMut(&str),
) {
    if class_source.valid("className") && variant_source.valid("variant") {
        let name = variant_type_name(variant_source);
        sink(&name);
        class_source.set_text("className", &name);
    }
}

/// VA 0093d310: bones の initialTransform（オフセットはシーム）を
/// referencePose へ 12要素ずつ複写する。割当と listener 登録はシーム。
pub fn copy_reference_pose(
    src_data: &[Vec<f32>],
    offset_floats: usize,
    dst: &mut Vec<[f32; 12]>,
    add_listener: &mut dyn FnMut(usize),
) {
    let n = src_data.len();
    dst.clear();
    dst.resize(n, [0.0; 12]);
    add_listener(n * 12);
    for i in 0..n {
        let s = &src_data[i];
        let mut d = [0.0f32; 12];
        d.copy_from_slice(&s[offset_floats..offset_floats + 12]);
        dst[i] = d;
    }
}

/// VA 0093d260: 両フィールドが有効な場合のみ、8バイト確保シームでペアを作り
/// 対象へ渡し、第一の値をコピーして第二へ (ptr, count=1) を書く。
pub fn link_pair_alloc(
    first: &ReflObj,
    second: &mut ReflObj,
    alloc_pair: &mut dyn FnMut() -> i64,
    target_set: &mut dyn FnMut(i64),
    allocated_pair: &mut [f32; 2],
) -> bool {
    if !first.valid("pair") || !second.valid("pair") {
        return false;
    }
    let p = alloc_pair();
    target_set(p);
    let src = first.get_v4("pair");
    *allocated_pair = [src[0], src[1]];
    second.set_ptr("pairPtr", p);
    second.set_i32("pairCount", 1);
    true
}

/// VA 00932b50: hands 配列の要素ごとに handIndex → handIkTrackIndex を複写する。
/// 要素ストライド差はモデル上は要素単位アクセスで吸収する。
pub fn copy_hands_indices(src_hands: &[ReflObj], dst_hands: &mut [ReflObj]) {
    let count = src_hands.len();
    for i in 0..count {
        let v = src_hands[i].get_i32("handIndex");
        dst_hands[i].set_i32("handIkTrackIndex", v);
    }
}

/// VA 00933e20 の手レコード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HandRecord {
    /// 肘軸。
    pub elbow_axis: [f32; 4],
    /// 手の背面法線。
    pub back_hand: [f32; 4],
    /// 最大肘角の余弦。
    pub cos_max: f32,
    /// 最小肘角の余弦。
    pub cos_min: f32,
    /// インデックス。
    pub idx: i32,
}

/// VA 00933e20: hands 配列を2件で再構築し、2要素分の値を振り分ける。
pub fn build_hands(obj: &ReflObj, out_hands: &mut Vec<HandRecord>) {
    out_hands.clear();
    out_hands.resize(2, HandRecord::default());
    for i in 0..2 {
        out_hands[i].elbow_axis = obj.get_v4_at("elbowAxisLS", i);
        out_hands[i].back_hand = obj.get_v4_at("backHandNormalInHandSpace", i);
        out_hands[i].cos_max = obj.get_f32_at("cosineMaxElbowAngle", i);
        out_hands[i].cos_min = obj.get_f32_at("cosineMinElbowAngle", i);
        out_hands[i].idx = i as i32;
    }
}

/// VA 00935ab0: childInfo 配列から形状だけを取り出して childShapes を作り、
/// 先頭形状の radius を new 側 radius へ複写する。
pub fn convert_child_shapes(
    old_info: &[i64],
    new_shapes: &mut Vec<i64>,
    radius_of_first: &dyn Fn(i64) -> f32,
    new_obj: &mut ReflObj,
) {
    new_shapes.clear();
    new_shapes.extend_from_slice(old_info);
    if !old_info.is_empty() {
        let r = radius_of_first(old_info[0]);
        new_obj.set_f32("radius", r);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify() {
        let resolve = |n: &str| n.len() as i32;
        assert_eq!(
            classify_animation_type("hkDeltaCompressedSkeletalAnimation", &resolve),
            "HK_DELTA_COMPRESSED_ANIMATION".len() as i32
        );
        assert_eq!(
            classify_animation_type("other", &resolve),
            "HK_UNKNOWN_ANIMATION".len() as i32
        );
    }

    #[test]
    fn motion_convert_box_branch() {
        let mut old = ReflObj::new();
        old.set_f32("particleMinInertiaDiagInv", 2.0);
        old.set_f32("massInv", 0.5);
        old.set_v4("inertiaAndMassInv", [9.0; 4]);
        let mut new = ReflObj::new();
        convert_motion(&old, &mut new, "hkSphereMotion", &mut |_, _| {}, &mut |_| 4);
        // 箱系でない → 合成側
        assert_eq!(new.get_v4("inertiaAndMassInv"), [2.0, 2.0, 2.0, 0.5]);
        let mut new2 = ReflObj::new();
        convert_motion(&old, &mut new2, "hkBoxMotion", &mut |_, _| {}, &mut |_| 4);
        assert_eq!(new2.get_v4("inertiaAndMassInv"), [9.0; 4]);
    }

    #[test]
    fn reference_pose_copy() {
        let src = vec![vec![0.0f32; 20], vec![1.0f32; 20]];
        let mut dst = Vec::new();
        let mut added = 0;
        copy_reference_pose(&src, 4, &mut dst, &mut |n| added = n);
        assert_eq!(added, 24);
        assert_eq!(dst.len(), 2);
        assert_eq!(dst[1], [1.0f32; 12]);
    }

    #[test]
    fn hands_indices() {
        let mut a = ReflObj::new();
        a.set_i32("handIndex", 7);
        let b = ReflObj::new();
        copy_hands_indices(&[a], &mut [b.clone()]);
        let mut dst = vec![ReflObj::new()];
        let mut a2 = ReflObj::new();
        a2.set_i32("handIndex", 7);
        copy_hands_indices(&[a2], &mut dst);
        assert_eq!(dst[0].get_i32("handIkTrackIndex"), 7);
        let _ = b;
    }
}
