//! B100: リンク・ペア統合・手イベント変換の残り行群。
//! 未モデル化 callee は名前つきシーム。下書きであり PASS は自己認証しない。

use crate::b100_refl::ReflObj;

/// VA 0093bee0: 旧モーションの型引きシームが当たれば、ペア変換シームを呼び、
/// 最後に visitor シームへ (motion, 0, 0) を通知する。
pub fn visit_motion_pair(
    first: &ReflObj,
    second: &ReflObj,
    type_of_motion: &dyn Fn(i64) -> i64,
    convert_pair: &mut dyn FnMut(i64, i64, &ReflObj, &ReflObj),
    visit: &mut dyn FnMut(i64, i32, i32),
) {
    let motion = first.get_ptr("motion");
    let ty = type_of_motion(motion);
    if ty != 0 {
        convert_pair(motion, ty, first, second);
        visit(motion, 0, 0);
    }
}

/// VA 0093cd80: "contactRestingVelocity" が有効な場合のみ、
/// 静止速度定数（シーム定数）を f32 スロットへ書く。
pub fn set_contact_resting_velocity(pair_first: i64, pair_second: i64, obj: &mut ReflObj, resting_velocity: f32) {
    let _ = (pair_first, pair_second);
    if obj.valid("contactRestingVelocity") {
        obj.set_f32("contactRestingVelocity", resting_velocity);
    }
}

/// VA 00934f50 の要素関数: b の件数分、a の int 列と b の int 列を
/// a 側の件数オフセットで fn シームへ渡す。
pub fn merge_subpart_pairs(
    a_counts: (i32, &[i32]),
    b_counts: (i32, &[i32]),
    fn_: &mut dyn FnMut(i32, i32),
) {
    let count = b_counts.0;
    let pa = a_counts.1;
    let eb = b_counts.1;
    let ea_count = a_counts.0;
    for i in 0..count as usize {
        fn_(pa[i], eb[i] + ea_count);
    }
}

/// VA 00934f50: trianglesSubparts へは clear 系 fn、shapesSubparts へは
/// もう一方の fn を使って2回統合する。fn はシーム。
pub fn merge_shape_subparts(
    a: &ReflObj,
    b: &ReflObj,
    fn_triangles: &mut dyn FnMut(i32, i32),
    fn_shapes: &mut dyn FnMut(i32, i32),
) {
    let get = |o: &ReflObj, name: &str| (o.sub(name).map(|s| s.get_i32("count04")).unwrap_or(0), o.sub(name).map(|s| s.get_i32s("data")).unwrap_or_default());
    let (ac, av) = get(a, "trianglesSubparts");
    let (bc, bv) = get(b, "trianglesSubparts");
    merge_subpart_pairs((ac, &av), (bc, &bv), fn_triangles);
    let (ac2, av2) = get(a, "shapesSubparts");
    let (bc2, bv2) = get(b, "shapesSubparts");
    merge_subpart_pairs((ac2, &av2), (bc2, &bv2), fn_shapes);
}

/// VA 0092aac0: リンク処理。ストリームから対象（シーム）を得て、
/// Havok データ（シーム）が両方あれば m_iValue を複写し、最後に基底リンクシームを呼ぶ。
pub fn link_wrapper(
    stream_object: Option<i64>,
    havok_data: Option<&mut ReflObj>,
    value_of: &dyn Fn(i64) -> i32,
    base_link: &mut dyn FnMut(),
) {
    if let (Some(pk_object), Some(pk_data)) = (stream_object, havok_data) {
        let v = value_of(pk_object);
        pk_data.set_i32("m_iValue", v);
    }
    base_link();
}

/// VA 00932840 のフィールド名束（元はアドレス束縛文字列のためシームとして受ける）。
pub struct HandEventNames {
    /// 送信元の第1フィールド。
    pub src_a: &'static str,
    /// 送信先の第1フィールド。
    pub dst_a: &'static str,
    /// 第1フィールドのサブフィールド。
    pub sub_a: &'static str,
    /// i32 複写ペア（送信元名, 送信先名）×2件分＋同名1件。
    pub copy_pairs: [(&'static str, &'static str); 3],
    /// インデックス配列のフィールド名。
    pub indices: &'static str,
    /// 左手サブオブジェクト名。
    pub left_hand: &'static str,
    /// 右手サブオブジェクト名。
    pub right_hand: &'static str,
    /// トラックフィールド名。
    pub track: &'static str,
    /// インデックスフィールド名。
    pub index: &'static str,
    /// アニメーションフィールド名。
    pub anim: &'static str,
    /// ラグドールフィールド名。
    pub rag: &'static str,
    /// 足首フィールド名。
    pub ankle: &'static str,
}

/// VA 00932840: 手イベントのバージョン変換。
/// 第1フィールドはサブ経由で i32 を複写し、続く3ペアを複写、
/// 左右の手へ indices[0] / indices[1] を track と index へ書き、
/// ankle / rag / anim を -1 にする。順序はトレース通り。
pub fn convert_hand_event(source: &ReflObj, dest: &mut ReflObj, names: &HandEventNames) {
    {
        let sub = source.sub(names.src_a).and_then(|a| a.sub(names.sub_a));
        let v = sub.map(|s| s.get_i32("value")).unwrap_or(0);
        dest.sub_mut(names.dst_a).set_i32("value", v);
    }
    for (s_name, d_name) in names.copy_pairs {
        let v = source.get_i32(s_name);
        dest.set_i32(d_name, v);
    }
    let indices = source.get_i16s(names.indices);
    for (hand_name, idx) in [(names.left_hand, 0usize), (names.right_hand, 1usize)] {
        let hand = dest.sub_mut(hand_name);
        let value = indices.get(idx).copied().unwrap_or(0);
        hand.sub_mut(names.track).set_i32("value", value as i32);
        let track_value = hand.sub(names.track).map(|t| t.get_i32("value")).unwrap_or(0);
        hand.sub_mut(names.index).set_i32("value", track_value);
        hand.sub_mut(names.ankle).set_i32("value", -1);
        hand.sub_mut(names.rag).set_i32("value", -1);
        hand.sub_mut(names.anim).set_i32("value", -1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resting_velocity_gate() {
        let mut o = ReflObj::new();
        set_contact_resting_velocity(0, 0, &mut o, 0.25);
        assert!(!o.valid("contactRestingVelocity"));
        o.set_f32("contactRestingVelocity", 9.0);
        set_contact_resting_velocity(0, 0, &mut o, 0.25);
        assert_eq!(o.get_f32("contactRestingVelocity"), 0.25);
    }

    #[test]
    fn merge_pairs_offset() {
        let mut got = Vec::new();
        merge_subpart_pairs((10, &[1, 2]), (2, &[100, 200]), &mut |a, b| got.push((a, b)));
        assert_eq!(got, vec![(1, 110), (2, 210)]);
    }

    #[test]
    fn link_wrapper_copies() {
        let mut data = ReflObj::new();
        let mut base = 0;
        link_wrapper(Some(5), Some(&mut data), &|_| 77, &mut || base += 1);
        assert_eq!(data.get_i32("m_iValue"), 77);
        assert_eq!(base, 1);
        link_wrapper(None, Some(&mut data), &|_| 1, &mut || base += 1);
        assert_eq!(base, 2);
    }
}
