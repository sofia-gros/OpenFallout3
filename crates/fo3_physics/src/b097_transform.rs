//! 変換形状・リスト形状・生成系。
use crate::b097_vec4::{Transform, V4};

/// VA 009ecf50 の初期化レコード。
#[derive(Clone, Copy, Debug)]
pub struct InitCff50 {
    pub unk10: f32,
    pub unk06: u8,
    pub unk08: i32,
    pub unk0c: i32,
    pub unk14_seam: f32,
    pub has_a2: bool,
}

/// VA 009ecf50 本体: a2+0x10 の float を取り、参照カウンタ相当フィールドを条件付きで増やす対象判定まで。
pub fn f009ecf50(a2_f10: f32, a2_s4: i16, unk14_seam: f32) -> (InitCff50, bool) {
    let init = InitCff50 {
        unk10: a2_f10,
        unk06: 1,
        unk08: 0,
        unk0c: 13,
        unk14_seam,
        has_a2: true,
    };
    (init, a2_s4 != 0)
}

/// VA 009ecff0: 局所方向へ変換し最大射影を取り、世界支持点と方向の内積を返す。
pub fn f009ecff0(
    direction: V4,
    rotation: &Transform,
    max_projection: &dyn Fn(V4) -> f32,
    world: &Transform,
) -> f32 {
    let local_dir = rotation.rotate_inv_dir(direction);
    let proj = max_projection(local_dir);
    let local_support = local_dir.mul_scalar(proj);
    let world_support = world.transform_point(local_support);
    V4::dot3(world_support, direction)
}

/// VA 009ed4f0: 局所方向→局所支持頂点→世界変換の合成。
pub fn f009ed4f0(
    direction: V4,
    transform: &Transform,
    supporting: &dyn Fn(V4) -> V4,
) -> V4 {
    let local_dir = transform.rotate_inv_dir(direction);
    let local_vertex = supporting(local_dir);
    transform.transform_point(local_vertex)
}

/// VA 009ed780: 中心を取得し回転＋平行移動で変換する（w は 0）。
pub fn f009ed780(center: V4, col0: V4, col1: V4, col2: V4, trans: V4) -> V4 {
    V4::new(
        col0.x * center.x + col1.x * center.y + col2.x * center.z + trans.x,
        col0.y * center.x + col1.y * center.y + col2.y * center.z + trans.y,
        col0.z * center.x + col1.z * center.y + col2.z * center.z + trans.z,
        0.0,
    )
}

/// VA 009ed820: 位置取得版（009ed780 と同形）。
pub fn f009ed820(pos: V4, col0: V4, col1: V4, col2: V4, trans: V4) -> V4 {
    f009ed780(pos, col0, col1, col2, trans)
}

/// VA 009edc20: 子境界の和集合から center/halfExtent を作る。子 AABB 取得はシーム。
pub fn f009edc20(
    flag: bool,
    child_boxes: &[[f32; 8]],
    init_min_seam: f32,
    init_max_seam: f32,
) -> Option<(V4, V4)> {
    if !flag {
        return None;
    }
    let mut mn = [init_min_seam; 4];
    let mut mx = [init_max_seam; 4];
    for tmp in child_boxes {
        for j in 0..4 {
            if !(mn[j] < tmp[j]) {
                mn[j] = tmp[j];
            }
            if !(mx[j] > tmp[j + 4]) {
                mx[j] = tmp[j + 4];
            }
        }
    }
    let center = V4::new(
        (mx[0] + mn[0]) * 0.5,
        (mx[1] + mn[1]) * 0.5,
        (mx[2] + mn[2]) * 0.5,
        (mx[3] + mn[3]) * 0.5,
    );
    let half = V4::new(
        (mx[0] - mn[0]) * 0.5,
        (mx[1] - mn[1]) * 0.5,
        (mx[2] - mn[2]) * 0.5,
        (mx[3] - mn[3]) * 0.5,
    );
    Some((center, half))
}

/// VA 009edf50: 容量拡張判定（cap < n なら newcap = max(cap*2, n)）と要素コピー＋参照加算ステップ。
pub fn f009edf50_newcap(cap_flags: u32, n: i32) -> Option<i32> {
    let cap = (cap_flags & 0x3fff_ffff) as i32;
    if cap < n {
        let mut newcap = cap * 2;
        if n >= newcap {
            newcap = n;
        }
        Some(newcap)
    } else {
        None
    }
}

/// VA 009edfc0: キャッシュ利用時は委譲、そうでなければ子 AABB の和集合。
pub fn f009edfc0(use_cached: bool, child_boxes: &[(V4, V4)]) -> Option<(V4, V4)> {
    if use_cached {
        return None; // キャッシュ経路はシーム
    }
    let mut acc = child_boxes.first().copied()?;
    for b in &child_boxes[1..] {
        acc.0 = V4::min_comp(acc.0, b.0);
        acc.1 = V4::max_comp(acc.1, b.1);
    }
    Some(acc)
}

/// VA 009ee3d0 のスカラー初期化値。
pub fn f009ee3d0_scalars() -> (i32, i32, i32, u32, i32) {
    (0, 1, 0x15, 0x8000_0000, 1)
}

/// VA 009eef30: 容量不足時の再確保判定と u32 列コピー。
pub fn f009eef30_copy(cap_flags: u32, src: &[u32]) -> (bool, Vec<u32>, u32) {
    let cap = cap_flags & 0x3fff_ffff;
    let need = src.len() as u32;
    let reallocated = (cap as i32) < src.len() as i32;
    let new_flags = if reallocated {
        (cap_flags & 0x4000_0000) | need
    } else {
        cap_flags
    };
    (reallocated, src.to_vec(), new_flags)
}

/// VA 009ed320: レイの局所化と子への委譲順序の骨格（監視ストリーム書き込みは副作用シームとして記録）。
pub fn f009ed320_log(log: &mut Vec<&'static str>) {
    log.push("timer_begin");
    log.push("inv_from");
    log.push("inv_to");
    log.push("build_world");
    log.push("cast_ray_child");
    log.push("timer_end");
}
