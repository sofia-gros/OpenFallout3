//! B092 ドラフト (形状コレクション / 追跡 / シミュレーション系)。
//! 根拠: 台帳 ledger-G028 のトレース (正典 f3blk_00960000_o2.cpp)。

use crate::nw_b092_mass_a::Aabb;
use crate::nw_b092_types::*;

/// VA 00979fb0: 2 オブジェクトと Ni 参照を持つレコードの構築。
/// unk08=0、flag1d=false、unk20/24/28=0 で初期化し a/b を設定、
/// unk10=0、参照シームを a へ、b があれば b へも呼び、Ni が有効なら
/// 参照数を増やす。
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkRecord {
    pub unk08: u32,
    pub a: usize,
    pub b: usize,
    pub unk10: u32,
    pub ni: usize,
    pub flag1c: bool,
    pub flag1d: bool,
    pub unk20: u32,
    pub unk24: u32,
    pub unk28: u32,
}

pub fn link_record_new(
    a: usize,
    b: Option<usize>,
    ni: usize,
    ni_active: bool,
    flag: bool,
    ni_refs: &mut u32,
    mut add_ref: impl FnMut(usize),
) -> LinkRecord {
    let mut rec = LinkRecord {
        unk08: 0,
        a: 0,
        b: 0,
        unk10: 0,
        ni,
        flag1c: flag,
        flag1d: false,
        unk20: 0,
        unk24: 0,
        unk28: 0,
    };
    rec.a = a;
    rec.b = b.unwrap_or(0);
    add_ref(a);
    if let Some(bv) = b {
        add_ref(bv);
    }
    if ni_active {
        *ni_refs += 1;
    }
    rec
}

/// VA 0097a020: バイト値レコードの構築 (w6=1、a8/a10=0、b1c=v、
/// b1d=0、a20/a24/a28=0)。vtable 参照はシーム引数。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ByteRecord {
    pub w6: u16,
    pub vtable: usize,
    pub a8: u32,
    pub a10: u32,
    pub b1c: u8,
    pub b1d: u8,
    pub a20: u32,
    pub a24: u32,
    pub a28: u32,
}

pub fn byte_record_new(v: u8, vtable: usize) -> ByteRecord {
    ByteRecord {
        w6: 1,
        vtable,
        a8: 0,
        a10: 0,
        b1c: v,
        b1d: 0,
        a20: 0,
        a24: 0,
        a28: 0,
    }
}

/// VA 0097a450: 力制御レコードの構築。大域定数はシーム引数
/// (min_force / max_force / tau / table / clamp_value)。
#[derive(Clone, Copy, Debug, Default)]
pub struct ForceRecord {
    pub min_force: f32,
    pub max_force: f32,
    pub count: i32,
    pub kind: i32,
    pub damping: f32,
    pub tau: f32,
    pub velocity_clamp: f32,
    pub table: usize,
}

pub fn force_record_new(
    min_force: f32,
    max_force: f32,
    tau: f32,
    table: usize,
    clamp_value: f32,
) -> ForceRecord {
    ForceRecord {
        min_force,
        max_force,
        count: 1,
        kind: 2,
        damping: 1.0,
        tau,
        velocity_clamp: clamp_value,
        table,
    }
}

/// VA 0097a820: 種別ごとの生成器ファクトリ。生成はシーム
/// (種別 → 生成器 ID、0 はなし)。対象種別は 0,1,2,3,6,7,8,9,10,12,13。
pub fn creator_for_kind(kind: u32, mut create: impl FnMut(u32) -> usize) -> usize {
    match kind {
        0 | 1 | 2 | 3 | 6 | 7 | 8 | 9 | 10 | 12 | 13 => create(kind),
        _ => 0,
    }
}

/// VA 0097a980: 形状種別から生成器を作り、あれば初期化シーム・構築
/// シームを呼び、結果へ参照を取って生成器を破棄シームへ渡し結果を返す。
pub fn build_shape_result(
    shape_kind: u32,
    mut init_shape: impl FnMut(),
    mut build: impl FnMut() -> usize,
    mut add_ref: impl FnMut(usize),
    mut delete_creator: impl FnMut(),
) -> usize {
    let mut result = 0usize;
    let creator = creator_for_kind(shape_kind, |_k| 1);
    if creator != 0 {
        init_shape();
        result = build();
        add_ref(result);
        delete_creator();
    }
    result
}

/// VA 0097aae0 の境界。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    pub min: [f32; 4],
    pub max: [f32; 4],
}

/// VA 0097aae0: 全子形状の境界を合成する。最小は「現値 < 相手」でない
/// 場合に相手へ、最大は「現値 > 相手」でない場合に相手へ更新する
/// 原典形。最後に extents = (max - min) * 0.5、center = (min + max) * 0.5。
pub fn combined_shape_bounds(
    shapes: &[usize],
    mut get_bounds: impl FnMut(usize) -> Bounds,
    extents: &mut [f32; 4],
    center: &mut [f32; 4],
) {
    let mut combined = get_bounds(shapes[0]);
    for i in 1..shapes.len() {
        let other = get_bounds(shapes[i]);
        for k in 0..4 {
            if !(combined.min[k] < other.min[k]) {
                combined.min[k] = other.min[k];
            }
            if !(combined.max[k] > other.max[k]) {
                combined.max[k] = other.max[k];
            }
        }
    }
    for k in 0..4 {
        extents[k] = (combined.max[k] - combined.min[k]) * 0.5;
        center[k] = (combined.min[k] + combined.max[k]) * 0.5;
    }
}

/// VA 0097adb0 の子要素。
#[derive(Clone, Copy, Debug, Default)]
pub struct ChildEntry {
    pub shape: usize,
    pub filter: i32,
    pub count: i32,
    pub zero: i32,
}

/// VA 0097adb0: 子列の容量を倍増規則 (capacity*2、不足なら count) で
/// 確保し、各形状 (非 0 のみ) を filter (列があれば対応位置、なければ
/// 0) と共に登録して参照を取り、最後に境界再計算シームを呼ぶ。
pub fn shape_collection_set_children(
    children: &mut Vec<ChildEntry>,
    capacity: &mut u32,
    shapes: &[usize],
    filters: Option<&[i32]>,
    mut add_ref: impl FnMut(usize),
    mut recompute_bounds: impl FnMut(),
) {
    let count = shapes.len() as i32;
    let cap = *capacity & 0x3fff_ffff;
    if cap < count as u32 {
        let mut increased = cap * 2;
        if count as u32 >= increased {
            increased = count as u32;
        }
        *capacity = (*capacity & 0xc000_0000) | (increased as u32 & 0x3fff_ffff);
    }
    children.clear();
    children.resize(count.max(0) as usize, ChildEntry::default());
    for (i, &shape) in shapes.iter().enumerate() {
        if shape != 0 {
            children[i].shape = shape;
            children[i].filter = filters.map(|f| f[i]).unwrap_or(0);
            add_ref(shape);
            children[i].count = count;
            children[i].zero = 0;
        }
    }
    recompute_bounds();
}

/// VA 0097afd0: 子形状群の AABB。範囲マスクが全成分小さい (0xf) なら
/// 境界再計算シームを呼び、low = 1.70141001e+38 の全成分、high = -low
/// から開始して各子の AABB で最小・最大を更新する。閾値はシーム引数。
pub fn list_shape_aabb(
    extent: V4,
    thresholds: V4,
    children: &[usize],
    mut recompute_bounds: impl FnMut(),
    mut child_aabb: impl FnMut(usize) -> Aabb,
    out: &mut Aabb,
) {
    let m = ((extent.x <= thresholds.x) as u32 * 8)
        | ((extent.y <= thresholds.y) as u32 * 4)
        | ((extent.z <= thresholds.z) as u32 * 2)
        | ((extent.w <= thresholds.w) as u32);
    if m == 0xf {
        recompute_bounds();
    }
    let big = 1.70141001e+38f32;
    out.minimum = V4::new(big, big, big, big);
    out.maximum = V4::new(-big, -big, -big, -big);
    for &child in children {
        let a = child_aabb(child);
        out.minimum = V4::new(
            out.minimum.x.min(a.minimum.x),
            out.minimum.y.min(a.minimum.y),
            out.minimum.z.min(a.minimum.z),
            out.minimum.w.min(a.minimum.w),
        );
        out.maximum = V4::new(
            out.maximum.x.max(a.maximum.x),
            out.maximum.y.max(a.maximum.y),
            out.maximum.z.max(a.maximum.z),
            out.maximum.w.max(a.maximum.w),
        );
    }
}

/// VA 0097e130: 変換形状のレイキャスト仲介。計測開始シーム、入力の
/// 局所化シーム (from/to)、ワールド合成シーム、子ボディ構築、キャスト
/// シーム、計測終了シームの順。計測名はシームへ文字列で渡す。
pub fn transform_shape_cast_ray(
    mut monitor: impl FnMut(&str),
    mut localize: impl FnMut() -> (V4, V4),
    mut compose_world: impl FnMut(),
    mut cast: impl FnMut(V4, V4),
) {
    monitor("begin");
    let (from, to) = localize();
    compose_world();
    cast(from, to);
    monitor("end");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combined_bounds_and_children() {
        let bounds = [
            Bounds {
                min: [0.0, 0.0, 0.0, 0.0],
                max: [2.0, 2.0, 2.0, 2.0],
            },
            Bounds {
                min: [-1.0, 1.0, 0.0, 0.0],
                max: [1.0, 3.0, 2.0, 2.0],
            },
        ];
        let mut extents = [0.0; 4];
        let mut center = [0.0; 4];
        combined_shape_bounds(&[0, 1], |i| bounds[i], &mut extents, &mut center);
        assert_eq!(extents, [1.5, 1.5, 1.0, 1.0]);
        assert_eq!(center, [0.5, 1.5, 1.0, 1.0]);
        let mut children = Vec::new();
        let mut cap = 1u32;
        shape_collection_set_children(
            &mut children,
            &mut cap,
            &[10, 0, 12],
            Some(&[5, 6, 7]),
            |_| {},
            || {},
        );
        assert_eq!(cap & 0x3fff_ffff, 3);
        assert_eq!(children[0].filter, 5);
        assert_eq!(children[1].shape, 0);
        assert_eq!(children[2].count, 3);
    }

    #[test]
    fn list_aabb_and_records() {
        let mut out = Aabb::default();
        list_shape_aabb(
            V4::new(0.0, 0.0, 0.0, 0.0),
            V4::new(1.0, 1.0, 1.0, 1.0),
            &[1],
            || {},
            |_id| Aabb {
                minimum: V4::new(-1.0, -2.0, -3.0, 0.0),
                maximum: V4::new(1.0, 2.0, 3.0, 0.0),
            },
            &mut out,
        );
        assert_eq!(out.minimum, V4::new(-1.0, -2.0, -3.0, 0.0));
        assert_eq!(out.maximum, V4::new(1.0, 2.0, 3.0, 0.0));
        assert_eq!(byte_record_new(9, 123).b1c, 9);
        assert_eq!(byte_record_new(9, 123).w6, 1);
        let force = force_record_new(0.1, 0.2, 0.3, 55, 0.4);
        assert_eq!(force.count, 1);
        assert_eq!(force.kind, 2);
        assert_eq!(force.damping, 1.0);
        assert_eq!(creator_for_kind(4, |_| 9), 0);
        assert_eq!(creator_for_kind(13, |k| k as usize + 100), 113);
    }
}
