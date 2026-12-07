//! B062 Havok系その1：木探索・凸包検証・スイープ描画・拘束ピボット。
use crate::vec4::{Mat3, Vec4};

/// 子要素の並び（木探索用）。
#[derive(Clone, Debug, Default)]
pub struct ChildList {
    /// （形状, キー, 形状があるか）の列。
    pub entries: Vec<(i32, i32, bool)>,
    /// 解放されたかどうか。
    pub released: bool,
}

/// 木を再帰探索し、訪問者が真を返すか子取得が真なら1、最後まで無ければ0を返す。
pub fn visit_shape_tree(
    shape: i32,
    key: i32,
    collect: &mut dyn FnMut(i32, i32) -> (ChildList, bool),
    visit: &mut dyn FnMut(i32, i32, &ChildList) -> bool,
) -> i32 {
    let (mut children, collected) = collect(shape, key);
    if collected || visit(shape, key, &children) {
        children.released = true;
        return 1;
    }
    for i in 0..children.entries.len() {
        let (cshape, ckey, has_shape) = children.entries[i];
        if has_shape {
            if visit_shape_tree(cshape, ckey, collect, visit) == 1 {
                children.released = true;
                return 1;
            }
        }
    }
    children.released = true;
    0
}

/// 凸包の面（頂点インデックス3つと平面）。
#[derive(Clone, Copy, Debug, Default)]
pub struct HullFace {
    /// 頂点A。
    pub a: u32,
    /// 頂点B。
    pub b: u32,
    /// 頂点C。
    pub c: u32,
    /// 平面。
    pub plane: Vec4,
}

/// 4成分が許容誤差内にあるか。
pub fn all_near4(a: Vec4, b: Vec4, eps: Vec4) -> bool {
    (a.x - b.x).abs() <= eps.x
        && (a.y - b.y).abs() <= eps.y
        && (a.z - b.z).abs() <= eps.z
        && (a.w - b.w).abs() <= eps.w
}

/// 凸包全体の妥当性を検証する（内部検証と面ペア検証はシーム）。
#[allow(clippy::too_many_arguments)]
pub fn validate_hull(
    vertex_count: i32,
    edge_count: i32,
    faces: &[HullFace],
    inner_ok: bool,
    pair_ok: &mut dyn FnMut(&HullFace, &HullFace, &mut bool, &mut bool, &mut bool) -> bool,
) -> bool {
    let mut result = true;
    result = result && inner_ok;
    for i in 0..faces.len() {
        let eps = Vec4::splat(0.001);
        result = result && faces[i].a != faces[i].b && faces[i].b != faces[i].c;
        let (mut f0, mut f1, mut f2) = (false, false, false);
        for j in 0..faces.len() {
            if j == i {
                continue;
            }
            result = result
                && (faces[i].a != faces[j].a
                    || faces[i].b != faces[j].b
                    || faces[i].c != faces[j].c
                    || !all_near4(faces[i].plane, faces[j].plane, eps));
            result = result && pair_ok(&faces[i], &faces[j], &mut f0, &mut f1, &mut f2);
        }
        result = result && f0 && f1 && f2;
    }
    if vertex_count > 2 {
        result = result && (faces.len() as i32 - edge_count / 2 + vertex_count - 2 == 0);
    }
    result
}

/// 変換付き照会の振り分け結果。
#[derive(Clone, Debug, Default)]
pub struct QueryDispatch {
    /// 出力値。
    pub output: bool,
    /// 変換の巻き戻しが行われた回数。
    pub restores: i32,
    /// 蓄積された点の数。
    pub point_count: i32,
}

/// 点群を蓄積し、構築シームの選択フラグで2つの検証経路へ振り分ける。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_hull_query(
    tolerance: f32,
    has_transform: bool,
    input: &[Vec4],
    build: &mut dyn FnMut(&[Vec4]) -> bool,
    path_a: &mut dyn FnMut(f32) -> bool,
    path_b: &mut dyn FnMut(f32) -> bool,
) -> QueryDispatch {
    let mut points: Vec<Vec4> = Vec::new();
    for p in input {
        points.push(*p);
    }
    let mut out = QueryDispatch {
        output: true,
        restores: 0,
        point_count: points.len() as i32,
    };
    let choose = build(&points);
    out.output = if choose { path_a(tolerance) } else { path_b(tolerance) };
    if has_transform {
        out.restores = 2;
    }
    out
}

/// 正典の Normalize3：長さの逆数を掛ける（長さ0なら逆数0で全成分0になる）。
fn normalize3_exact(v: Vec4) -> Vec4 {
    let l2 = v.length_squared3();
    let inv = if l2 != 0.0 { 1.0 / l2.sqrt() } else { 0.0 };
    v.mul(inv)
}

/// 軸周りに点を回転させるシーム付きスイープ：区間を等分して連続点をコールバックへ渡す。
pub fn sweep_arc(
    center: Vec4,
    axis: Vec4,
    direction: Vec4,
    start: f32,
    end: f32,
    radius: f32,
    count: i32,
    rotate: &mut dyn FnMut(Vec4, Vec4, f32) -> Vec4,
    callback: &mut dyn FnMut(Vec4, Vec4),
) {
    let step = (end - start) / count as f32;
    let direction = normalize3_exact(direction);
    let axis = normalize3_exact(axis);
    let mut point = rotate(direction.mul(radius), axis, start).add(center);
    if count > 0 {
        let mut remaining = count;
        loop {
            let next = rotate(point.sub(center), axis, step).add(center);
            callback(point, next);
            point = next;
            remaining -= 1;
            if remaining == 0 {
                break;
            }
        }
    }
    let _ = direction;
}

/// 描画線分の記録先。
pub trait LineSink {
    /// 線分を1本描く。
    fn line(&mut self, a: Vec4, b: Vec4, color: i32, tag: i32);
}

/// 中心から3軸方向へ±sizeの十字線を描く。
pub fn draw_cross(sink: &mut dyn LineSink, center: Vec4, rotation: Mat3, size: f32, color: i32, tag: i32) {
    for col in [rotation.col0, rotation.col1, rotation.col2] {
        let tmp = col.mul(size);
        let p0 = center.sub(tmp);
        let tmp = col.mul(-size);
        let p1 = center.sub(tmp);
        sink.line(p0, p1, color, tag);
    }
}

/// 矢印を描く：軸線と、45度回転→-90度回転で得る2本の頭部線。
pub fn draw_arrow(
    sink: &mut dyn LineSink,
    start: Vec4,
    dir: Vec4,
    perp: Vec4,
    color: i32,
    scale: f32,
    tag: i32,
    rotate_about: &mut dyn FnMut(Vec4, Vec4, f32) -> Vec4,
) {
    let end = start.add(dir.mul(scale));
    sink.line(start, end, color, tag);
    let mut head = rotate_about(dir, perp, std::f32::consts::PI / 4.0);
    let temp = end.add(head.mul(-scale * 0.333));
    sink.line(end, temp, color, tag);
    head = rotate_about(head, perp, -std::f32::consts::PI / 2.0);
    let temp = end.add(head.mul(-scale * 0.333));
    sink.line(end, temp, color, tag);
}

/// 円錐を描く：周上の点を生成し、頂点線と周線を描く。
#[allow(clippy::too_many_arguments)]
pub fn draw_cone(
    sink: &mut dyn LineSink,
    cone_angle: f32,
    start: Vec4,
    axis: Vec4,
    perp: Vec4,
    segments: i32,
    color: i32,
    cone_size: f32,
    tag: i32,
    rotate_about: &mut dyn FnMut(Vec4, Vec4, f32) -> Vec4,
) {
    let segment_length = cone_size / cone_angle;
    let mut offset = rotate_about(axis, perp, cone_angle);
    let mut points: Vec<Vec4> = Vec::new();
    for _ in 0..segments {
        points.push(start.add(offset.mul(segment_length)));
        offset = rotate_about(offset, axis, 2.0 * std::f32::consts::PI / segments as f32);
    }
    for i in 0..segments as usize {
        sink.line(start, points[i], color, tag);
        sink.line(points[i], points[(i + 1) % segments as usize], color, tag);
    }
}

/// 拘束種別ごとのピボット対（種別0/1/2/7が有効、それ以外は未対応で1）。
pub fn constraint_pivots(kind: i32, slots: &[(Vec4, Vec4); 4]) -> (i32, Option<(Vec4, Vec4)>) {
    match kind {
        0 => (0, Some(slots[0])),
        1 | 2 | 7 => (0, Some(slots[1])),
        _ => (1, None),
    }
}

/// 埋め込みレコードの有効エントリを取り出す（種別バイトが1のときだけオフセット適用）。
pub fn embedded_entry(base: &[u8], record_offset: usize) -> Option<usize> {
    let p = record_offset;
    if base.get(p + 0x18) == Some(&1) {
        let off = base[p + 0x10] as i8;
        Some((p as i32 + off as i32) as usize)
    } else {
        None
    }
}

/// 埋め込みレコード対の処理本体：末尾レコードと相手レコードから有効エントリを取り出し、
/// 2つの点を構築し、相対姿勢を作って引数4〜6を設定し、呼び出し先へ渡し、最後に所有者を解放する。
/// 構築・姿勢・呼び出し・解放はシーム。エントリが無効な場合はオフセット0として扱う。
#[allow(clippy::too_many_arguments)]
pub fn process_embedded_pair(
    base: &[u8],
    last_record: usize,
    other_record: usize,
    make_point: &mut dyn FnMut(usize) -> i32,
    combine_orientation: &mut dyn FnMut(usize, usize) -> i32,
    callee: &mut dyn FnMut(i32, i32, i32, i32, i32, i32, i32, i32, i32),
    release: &mut dyn FnMut(usize),
    arg4: i32,
    arg5: i32,
    arg6: i32,
) {
    let e1 = embedded_entry(base, last_record).unwrap_or(0);
    let e2 = embedded_entry(base, other_record).unwrap_or(0);
    let first = make_point(e1 + 0xe0);
    let second = make_point(e2 + 0xe0);
    let orientation = combine_orientation(e2 + 0x150, e1 + 0x150);
    callee(first, second, orientation, arg4, arg5, arg6, arg4, arg5, arg6);
    release(other_record);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hull_euler_check() {
        // 四面体: 面4・辺6・頂点4 → 4-3+4-2=3 ≠ 0 なので偽、辺12なら 4-6+4-2=0 で真。
        let f = HullFace { a: 0, b: 1, c: 2, plane: Vec4::splat(0.0) };
        let faces = vec![f, f, f, f];
        let mut pair = |_: &HullFace, _: &HullFace, a: &mut bool, b: &mut bool, c: &mut bool| {
            *a = true;
            *b = true;
            *c = true;
            true
        };
        // 同一面同士は平面近接で偽になるため、相異なる平面を使う。
        let faces2: Vec<HullFace> = (0..4)
            .map(|i| HullFace { a: i, b: i + 1, c: i + 2, plane: Vec4::new(i as f32 * 10.0, 0.0, 0.0, 0.0) })
            .collect();
        assert!(validate_hull(4, 12, &faces2, true, &mut pair));
        let _ = faces;
    }
    #[test]
    fn pivots_by_kind() {
        let s = [(Vec4::splat(1.0), Vec4::splat(2.0)); 4];
        assert_eq!(constraint_pivots(0, &s).0, 0);
        assert_eq!(constraint_pivots(7, &s).0, 0);
        assert_eq!(constraint_pivots(3, &s).0, 1);
    }
    #[test]
    fn embedded_pair_order() {
        // レコード0（有効・オフセット4）とレコード32（無効）で順序と引数を固定する。
        let mut buf = vec![0u8; 96];
        buf[0x18] = 1;
        buf[0x10] = 4;
        let log = std::cell::RefCell::new(Vec::new());
        process_embedded_pair(
            &buf,
            0,
            32,
            &mut |off| {
                log.borrow_mut().push(format!("point:{off}"));
                off as i32
            },
            &mut |a, b| {
                log.borrow_mut().push(format!("ori:{a},{b}"));
                7
            },
            &mut |f, s, o, a4, a5, a6, d4, d5, d6| {
                log.borrow_mut().push(format!("call:{f},{s},{o},{a4},{a5},{a6},{d4},{d5},{d6}"));
            },
            &mut |r| log.borrow_mut().push(format!("rel:{r}")),
            10,
            11,
            12,
        );
        assert_eq!(
            *log.borrow(),
            vec![
                "point:228",  // (0+4)+0xe0
                "point:224",  // 無効側は0+0xe0
                "ori:336,340", // e2+0x150, e1+0x150 の順
                "call:228,224,7,10,11,12,10,11,12",
                "rel:32",
            ]
        );
    }
    #[test]
    fn embedded_entry_gate() {
        let mut buf = vec![0u8; 64];
        buf[0x18] = 1;
        buf[0x10] = 4;
        assert_eq!(embedded_entry(&buf, 0), Some(4));
        buf[0x18] = 0;
        assert_eq!(embedded_entry(&buf, 0), None);
    }
}
