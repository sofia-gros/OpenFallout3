//! ワールド・衝突同期まわり（台帳 G023 トレース準拠、重い callee は seam）。
use crate::b095_common::*;

/// VA 008d2120: 衝突ワールド変換の同期判定部。
/// node なし→何もしない。body なし→何もしない。motion type は data がなければ 7。
/// type==7 かつ body の述語 seam が真なら何もしない。data なし→何もしない。
/// 戻り値: "none" / "forced" (フラグ6) / "flagged" の経路ラベルと、変換 seam 呼び出し有無。
pub fn f_008d2120(has_node: bool, has_body: bool, motion_type: Option<i32>, type7_pred: bool, flag6: bool, test_a: bool, test_b_hit: bool) -> &'static str {
    if !has_node {
        return "none";
    }
    if !has_body {
        return "none";
    }
    let ty = motion_type.unwrap_or(7);
    if ty == 7 && type7_pred {
        return "none";
    }
    if motion_type.is_none() {
        return "none";
    }
    if flag6 {
        return "forced";
    }
    if test_a {
        return "alt_transform";
    }
    if test_b_hit {
        return "alt_transform";
    }
    "flagged"
}

/// VA 008d6ba0: 位置差分の適用。delta=target-pos を解き (seam)、pos と両アンカーへ加算し、refresh seam を呼ぶ。
pub struct DeltaOwner {
    pub pos: V4,
    pub anchor_a: V4,
    pub anchor_b: V4,
    pub refresh_calls: u32,
}
pub fn f_008d6ba0(o: &mut DeltaOwner, target: &V4, solve: &mut dyn FnMut(&V4) -> V4) {
    let delta = V4::new(target.x - o.pos.x, target.y - o.pos.y, target.z - o.pos.z, target.w - o.pos.w);
    let out = solve(&delta);
    o.pos.x += out.x;
    o.pos.y += out.y;
    o.pos.z += out.z;
    o.pos.w += out.w;
    o.anchor_a.x += out.x;
    o.anchor_a.y += out.y;
    o.anchor_a.z += out.z;
    o.anchor_a.w += out.w;
    o.anchor_b.x += out.x;
    o.anchor_b.y += out.y;
    o.anchor_b.z += out.z;
    o.anchor_b.w += out.w;
    o.refresh_calls += 1;
}

/// VA 008d9100: 参照リストの毎フレーム更新。v98 seam が偽の要素は除去 (erase+decref seam)、
/// 真の要素は vc0(dt) seam を呼ぶ。リスト走査の next 保持順序を守る。
pub struct RefListItem {
    pub id: usize,
    pub alive_check: bool,
}
pub fn f_008d9100(items: Vec<RefListItem>, dt: f32, stepped: &mut Vec<(usize, f32)>, removed: &mut Vec<usize>) -> Vec<RefListItem> {
    let mut kept = vec![];
    for it in items {
        if !it.alive_check {
            removed.push(it.id);
        } else {
            stepped.push((it.id, dt));
            kept.push(it);
        }
    }
    kept
}

/// VA 008da260 の判定部: 向き変化ビット 2、平行移動変化ビット 1。
/// force フラグがあれば 3。変化なしなら格納しない。
pub fn f_008da260_result(force: bool, orient_near: bool, trans_near: bool) -> i32 {
    if force {
        return 3;
    }
    let mut result = 0;
    if !orient_near {
        result = 2;
    }
    if !trans_near {
        result |= 1;
    }
    result
}

/// VA 008da260: フラグビット3 のとき局所変換を再計算するかどうか。
pub fn f_008da260_recompute_local(flags: u8) -> bool {
    (flags >> 3) & 1 == 1
}

/// VA 008da260: コールバック発火条件（コールバックがあり、フラグビット2 が立つ）。
pub fn f_008da260_callback(has_cb: bool, flags: u8) -> bool {
    has_cb && (flags >> 2) & 1 == 1
}

/// VA 008d6420 (bhkWorld 構築) のバッファ仕様: (count フィールド順に) 確保サイズ列。
pub const WORLD_BUFFER_SIZES: [usize; 5] = [0x2ee0, 0x320, 0x190, 0x320, 0x2ee0];

/// VA 008d6420: ワールド上限の設定値。limit が 1.0 未満なら +limit、そうでなければ 1.0 を上限引数にする。
/// トレース: SetWorldLimit(limit, limit < 1.0 ? +limit : 1.0)。
pub fn f_008d6420_limit(limit: f32) -> (f32, f32) {
    (limit, if limit < 1.0 { limit } else { 1.0 })
}

/// VA 008d6420: support/debug を作るのは world の mode == 3 のときだけ。
pub fn f_008d6420_make_support(mode: i32) -> bool {
    mode == 3
}

/// VA 008d7d80 の中核述語: 要素の AABB が min/max とも零箱から 0.001f 以内なら「空」。
pub fn f_008d7d80_element_empty(aabb_min: &V4, aabb_max: &V4) -> bool {
    let dmin = V4::new((aabb_min.x - 0.0).abs(), (aabb_min.y - 0.0).abs(), (aabb_min.z - 0.0).abs(), (aabb_min.w - 0.0).abs());
    if !near_zero_0001(&dmin) {
        return false;
    }
    let dmax = V4::new((aabb_max.x - 0.0).abs(), (aabb_max.y - 0.0).abs(), (aabb_max.z - 0.0).abs(), (aabb_max.w - 0.0).abs());
    near_zero_0001(&dmax)
}

/// VA 008d5bb0 の中核: スケール条件付きのファントム位置ずらし判定。
/// 戻り値: (早期終了するか, スケール適用後のベクトル)。
/// sc_f18 < 1 のとき: f18 == 0 なら早期終了、scaled の絶対値が全て 0.001 以下でも早期終了。
pub fn f_008d5bb0(sc: Option<(f32, f32)>, v: V4) -> (bool, V4) {
    let mut v = v;
    if let Some((f18, f1c)) = sc {
        if f18 < 1.0 {
            if f18 == 0.0 {
                return (true, v);
            }
            v.x *= f1c;
            v.y *= f1c;
            v.z *= f1c;
            v.w *= f1c;
            let d = V4::new(v.x.abs(), v.y.abs(), v.z.abs(), v.w.abs());
            let m: u32 = (if d.x <= 0.001 { 8 } else { 0 })
                | (if d.y <= 0.001 { 4 } else { 0 })
                | (if d.z <= 0.001 { 2 } else { 0 })
                | (if d.w <= 0.001 { 1 } else { 0 });
            if (m & 0xe) == 0xe {
                return (true, v);
            }
        }
    }
    (false, v)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_paths() {
        assert_eq!(f_008d2120(false, true, Some(1), false, false, false, false), "none");
        assert_eq!(f_008d2120(true, true, None, false, false, false, false), "none");
        assert_eq!(f_008d2120(true, true, Some(7), true, false, false, false), "none");
        assert_eq!(f_008d2120(true, true, Some(1), false, true, false, false), "forced");
        assert_eq!(f_008d2120(true, true, Some(1), false, false, true, false), "alt_transform");
        assert_eq!(f_008d2120(true, true, Some(1), false, false, false, false), "flagged");
    }
    #[test]
    fn delta_apply() {
        let mut o = DeltaOwner { pos: V4::new(1.0, 1.0, 1.0, 1.0), anchor_a: ZERO4, anchor_b: ZERO4, refresh_calls: 0 };
        f_008d6ba0(&mut o, &V4::new(4.0, 5.0, 6.0, 7.0), &mut |d| *d);
        assert_eq!(o.pos, V4::new(4.0, 5.0, 6.0, 7.0));
        assert_eq!(o.anchor_a, V4::new(3.0, 4.0, 5.0, 6.0));
        assert_eq!(o.anchor_b, V4::new(3.0, 4.0, 5.0, 6.0));
        assert_eq!(o.refresh_calls, 1);
    }
    #[test]
    fn ref_list_update() {
        let items = vec![RefListItem { id: 1, alive_check: true }, RefListItem { id: 2, alive_check: false }, RefListItem { id: 3, alive_check: true }];
        let mut stepped = vec![];
        let mut removed = vec![];
        let kept = f_008d9100(items, 0.016, &mut stepped, &mut removed);
        assert_eq!(removed, vec![2]);
        assert_eq!(stepped, vec![(1, 0.016), (3, 0.016)]);
        assert_eq!(kept.len(), 2);
    }
    #[test]
    fn world_ctor_bits() {
        assert_eq!(WORLD_BUFFER_SIZES, [0x2ee0, 0x320, 0x190, 0x320, 0x2ee0]);
        assert_eq!(f_008d6420_limit(0.5), (0.5, 0.5));
        assert_eq!(f_008d6420_limit(2.0), (2.0, 1.0));
        assert!(f_008d6420_make_support(3));
        assert!(!f_008d6420_make_support(2));
        assert_eq!(f_008da260_result(true, true, true), 3);
        assert_eq!(f_008da260_result(false, false, true), 2);
        assert_eq!(f_008da260_result(false, true, false), 1);
        assert_eq!(f_008da260_result(false, true, true), 0);
    }
    #[test]
    fn phantom_nudge() {
        let (early, _) = f_008d5bb0(Some((0.0, 2.0)), V4::new(1.0, 0.0, 0.0, 0.0));
        assert!(early);
        let (early2, v) = f_008d5bb0(Some((0.5, 2.0)), V4::new(1.0, 0.0, 0.0, 0.0));
        assert!(!early2);
        assert_eq!(v.x, 2.0);
        let (early3, _) = f_008d5bb0(None, V4::new(1.0, 0.0, 0.0, 0.0));
        assert!(!early3);
    }
    #[test]
    fn empty_shape() {
        assert!(f_008d7d80_element_empty(&ZERO4, &ZERO4));
        assert!(!f_008d7d80_element_empty(&V4::new(1.0, 0.0, 0.0, 0.0), &ZERO4));
    }
}
