//! B062 カプセル境界体積その1：一致判定・コピー・変換・登録。
use crate::vec4::{Mat3, Vec4};

/// 3成分ベクトル。
pub type V3 = Vec4;

/// 線分（始点＋方向）。
#[derive(Clone, Copy, Debug, Default)]
pub struct Segment {
    /// 始点。
    pub p: V3,
    /// 方向ベクトル。
    pub d: V3,
}

/// カプセル境界体積。
#[derive(Clone, Copy, Debug, Default)]
pub struct CapsuleBv {
    /// 中心。
    pub center: V3,
    /// 軸方向。
    pub axis: V3,
    /// 半長。
    pub half_length: f32,
    /// 境界半径。
    pub bound_radius: f32,
    /// 比較用レコードトークン。
    pub record: u32,
    /// 派生値1（中心側）。
    pub derived_a: f32,
    /// 派生値2（軸側）。
    pub derived_b: f32,
    /// 元の中心成分。
    pub src_center: f32,
    /// 元の軸成分。
    pub src_axis: f32,
    /// 参照点成分。
    pub ref_a: f32,
    /// 参照点成分2。
    pub ref_b: f32,
}

/// 派生値を再計算する：差分に係数を掛けた2値を求める。
/// 係数は原典の名前付き定数で、値は後段で確定するシームとして引数で受ける。
pub fn recompute_derived(bv: &mut CapsuleBv, factor: f32) {
    bv.derived_a = bv.src_center - bv.src_axis * (bv.ref_a - bv.ref_b);
    bv.derived_b = (bv.src_axis * (bv.ref_a - bv.ref_b)) * factor;
}

/// 一致判定：種別が2で、比較レコード同士が一致するとき1、それ以外0。
pub fn capsule_matches(kind: i32, other_record: u32, self_record: u32, records_equal: bool) -> i32 {
    if kind == 2 && other_record == self_record && records_equal {
        1
    } else {
        0
    }
}

/// 他のカプセルから4フィールドをコピーし、派生値を再計算する。
pub fn copy_capsule(dst: &mut CapsuleBv, src: &CapsuleBv, factor: f32) {
    dst.center = src.center;
    dst.axis = src.axis;
    dst.half_length = src.half_length;
    dst.bound_radius = src.bound_radius;
    recompute_derived(dst, factor);
}

/// ワールド変換を適用する：中心は拡縮→回転→平行移動、軸は回転のみ、長さは拡縮倍。
pub fn transform_capsule_to_world(dst: &mut CapsuleBv, model: &CapsuleBv, orient: Mat3, scale: f32, translation: V3, factor: f32) {
    dst.center = orient.rotate(model.center).mul(scale).add(translation);
    dst.axis = orient.rotate(model.axis);
    dst.half_length = scale * model.half_length;
    dst.bound_radius = scale * model.bound_radius;
    recompute_derived(dst, factor);
}

/// 一致リストを走査し、述語が真になった要素の位置を記録して真を返す。
pub fn find_match<T: Copy>(entries: &[T], predicate: &mut dyn FnMut(T) -> bool) -> Option<usize> {
    for (i, e) in entries.iter().enumerate() {
        if predicate(*e) {
            return Some(i);
        }
    }
    None
}

/// 求解ラッパーの結果。
#[derive(Clone, Copy, Debug, Default)]
pub struct SolverOutcome {
    /// 成功したかどうか。
    pub ok: bool,
    /// 時刻値。
    pub time: f32,
    /// 交点。
    pub point: V3,
    /// 法線（求めた法線の符号反転）。
    pub normal: V3,
}

/// 求解シームの状態コードから結果を組み立てる：状態3か2のときだけ成功。
pub fn solver_outcome(state: i32, time: f32, point: V3, raw_normal: V3, want_normal: bool) -> SolverOutcome {
    if state != 3 && state != 2 {
        return SolverOutcome { ok: false, ..Default::default() };
    }
    SolverOutcome {
        ok: true,
        time,
        point,
        normal: if want_normal {
            Vec4::new(-raw_normal.x, -raw_normal.y, -raw_normal.z, raw_normal.w)
        } else {
            V3::default()
        },
    }
}

/// カプセルの複製を作る：確保シームが成功したときだけコピーする。
pub fn clone_capsule(src: &CapsuleBv, factor: f32, alloc_ok: bool) -> Option<CapsuleBv> {
    if alloc_ok {
        let mut p = CapsuleBv::default();
        copy_capsule(&mut p, src, factor);
        Some(p)
    } else {
        None
    }
}

/// 既定カプセルを作る：中心・軸は固定ベクトル、2つの長さは1.0。
pub fn create_default_capsule(center: V3, axis: V3, factor: f32, alloc_ok: bool) -> Option<CapsuleBv> {
    if !alloc_ok {
        return None;
    }
    let mut p = CapsuleBv {
        center,
        axis,
        half_length: 1.0,
        bound_radius: 1.0,
        ..Default::default()
    };
    recompute_derived(&mut p, factor);
    Some(p)
}

/// 引数つき生成：生成後に仮想関数シームを1回呼ぶ。
pub fn create_with_arg(arg: i32, init: &mut dyn FnMut(i32) -> i32) -> i32 {
    init(arg)
}

/// 名前登録文字列を作る：名前＋" = CAPSULE_BV"。
pub fn capsule_registration_name(name: &str) -> String {
    format!("{} = CAPSULE_BV", name)
}

/// 登録に必要なバッファ長：名前長＋14。
pub fn capsule_registration_len(name: &str) -> usize {
    name.len() + 14
}

/// 配列への追加位置を決める：要素数が容量以上なら成長量を加えた位置を使う。
pub fn capsule_register_index(size: usize, capacity: usize, grow_by: usize) -> (usize, bool) {
    if size >= capacity {
        (size, true)
    } else {
        let _ = grow_by;
        (size, false)
    }
}

/// バイナリ保存の記録先。
#[derive(Clone, Debug, Default)]
pub struct SaveLog {
    /// 書き込まれた項目名の列。
    pub items: Vec<&'static str>,
}

/// 保存順序：基底→中心→軸→2つのスカラー、の順で書く。
pub fn save_capsule(log: &mut SaveLog) {
    log.items.push("base");
    log.items.push("center");
    log.items.push("axis");
    log.items.push("scalar_a");
    log.items.push("scalar_b");
}

/// 読み込み側の処理順序：2つの部分オブジェクト処理→2回のホルダー書き込み→派生再計算。
pub fn load_capsule_order(log: &mut SaveLog) {
    log.items.push("sub_a");
    log.items.push("sub_b");
    log.items.push("sub_c");
    log.items.push("holder_write_a");
    log.items.push("holder_write_b");
    log.items.push("recompute");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transform_scales_lengths() {
        let model = CapsuleBv { center: Vec4::new(1.0, 0.0, 0.0, 0.0), half_length: 2.0, bound_radius: 3.0, ..Default::default() };
        let mut dst = CapsuleBv::default();
        transform_capsule_to_world(&mut dst, &model, Mat3::default(), 2.0, Vec4::default(), 1.0);
        assert_eq!(dst.half_length, 4.0);
        assert_eq!(dst.bound_radius, 6.0);
    }
    #[test]
    fn solver_states() {
        assert!(!solver_outcome(1, 0.0, V3::default(), V3::default(), false).ok);
        let o = solver_outcome(3, 0.5, V3::default(), Vec4::new(1.0, 2.0, 3.0, 0.0), true);
        assert!(o.ok);
        assert_eq!(o.normal, Vec4::new(-1.0, -2.0, -3.0, 0.0));
    }
    #[test]
    fn registration() {
        assert_eq!(capsule_registration_name("Foo"), "Foo = CAPSULE_BV");
        assert_eq!(capsule_registration_len("Foo"), 17);
        assert_eq!(capsule_matches(2, 5, 5, true), 1);
        assert_eq!(capsule_matches(1, 5, 5, true), 0);
    }
}
