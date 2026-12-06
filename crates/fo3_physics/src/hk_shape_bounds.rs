//! 形状の境界・三角形取得・フィルタ判定の下書き群 (台帳 G025 行
//! 197〜219)。根拠は各行のトレース。変換はシーム、算術と走査順序は
//! トレースどおりに写す。0090f490 と 00910080 は同型だが精度と
//! 定数が異なる別アドレスであり、統合しない。

use crate::hk_lazy_create::{mul4, set_max4, set_min4};

/// 境界 (min / max)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bounds {
    pub min: [f32; 4],
    pub max: [f32; 4],
}

/// VA 0090f490: キャッシュ判定 (cached.min.x != 3.40282e38 かつ
/// 変換近似一致シーム かつ scale.x == cachedScale) が真なら
/// キャッシュを out へコピーする。そうでなければ min = +FLT_MAX
/// 相当 (w は 0)、max = その負数 (w は 0) で初期化し、全頂点を
/// scale 倍 → 変換シーム の順に通して min/max を更新し、最後に
/// t = radius + extra で min を t 減らし max を t 加える (全成分)。
pub fn va_0090f490_bounds(
    cache_hit: bool,
    cached: Bounds,
    points: &[[f32; 4]],
    scale: [f32; 4],
    radius: f32,
    extra: f32,
    transform_point: impl Fn([f32; 4]) -> [f32; 4],
    out: &mut Bounds,
) {
    if cache_hit {
        *out = cached;
        return;
    }
    out.min = [3.40282e38, 3.40282e38, 3.40282e38, 0.0];
    out.max = [-3.40282e38, -3.40282e38, -3.40282e38, 0.0];
    for p in points.iter() {
        let v = mul4(*p, scale);
        let r = transform_point(v);
        out.min = set_min4(out.min, r);
        out.max = set_max4(out.max, r);
    }
    let t = radius + extra;
    for i in 0..4 {
        out.min[i] -= t;
        out.max[i] += t;
    }
}

/// VA 00910080: 0090f490 と同型だが、初期値は倍精度リテラル
/// 3.40282002e38 由来で、頂点はまず 0.142876729 (float) を掛けて
/// 倍精度化し、次に scale を掛ける。変換・比較は倍精度で行い、
/// 格納時に float へ戻す。モデルでは頂点・scale を倍精度で受け、
/// 変換シームも倍精度とする。
pub fn va_00910080_bounds(
    cache_hit: bool,
    cached: Bounds,
    strips: &[Vec<[i32; 3]>],
    scale: [f64; 4],
    radius: f32,
    extra: f32,
    transform_point: impl Fn([f64; 4]) -> [f64; 4],
    out: &mut Bounds,
) {
    if cache_hit {
        *out = cached;
        return;
    }
    let mut min = [3.40282002e38f64, 3.40282002e38, 3.40282002e38, 0.0];
    let mut max = [-3.40282002e38f64, -3.40282002e38, -3.40282002e38, 0.0];
    for strip in strips.iter() {
        for p in strip.iter() {
            let mut v = [
                p[0] as f64 * 0.142_876_729f64,
                p[1] as f64 * 0.142_876_729,
                p[2] as f64 * 0.142_876_729,
                0.0,
            ];
            v[0] *= scale[0];
            v[1] *= scale[1];
            v[2] *= scale[2];
            v[3] *= scale[3];
            let r = transform_point(v);
            for i in 0..4 {
                if min[i] > r[i] {
                    min[i] = r[i];
                }
                if max[i] < r[i] {
                    max[i] = r[i];
                }
            }
        }
    }
    let t = (radius + extra) as f64;
    for i in 0..4 {
        out.min[i] = (min[i] - t) as f32;
        out.max[i] = (max[i] + t) as f32;
    }
}

/// VA 0090fe50: 全メッシュの全頂点について、座標へ
/// 0.1428767293691635 (倍精度リテラル) を掛け、vScale で mul4 し、
/// 変換シームを通して cached min/max を更新する。
/// min の初期値は (FLT_MAX, FLT_MAX, FLT_MAX)、max はその負数
/// (set は w を 0 にする)。
pub fn va_0090fe50_bounds(
    meshes: &[Vec<[f32; 3]>],
    v_scale: [f32; 4],
    transform_point: impl Fn([f32; 4]) -> [f32; 4],
) -> ([f32; 4], [f32; 4]) {
    let mut cmin = [3.40282e38, 3.40282e38, 3.40282e38, 0.0];
    let mut cmax = [-3.40282e38, -3.40282e38, -3.40282e38, 0.0];
    for mesh in meshes.iter() {
        for p in mesh.iter() {
            let mut pt = [
                (p[0] as f64 * 0.142_876_729_369_163_5) as f32,
                (p[1] as f64 * 0.142_876_729_369_163_5) as f32,
                (p[2] as f64 * 0.142_876_729_369_163_5) as f32,
                0.0,
            ];
            pt = mul4(pt, v_scale);
            let r = transform_point(pt);
            cmin = set_min4(cmin, r);
            cmax = set_max4(cmax, r);
        }
    }
    (cmin, cmax)
}

/// VA 0090f950 で作る三角形形状のモデル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriShape {
    pub a: [f32; 4],
    pub b: [f32; 4],
    pub c: [f32; 4],
    pub welding_info: i32,
    pub welding_type: i32,
    pub ext: [f32; 4],
    pub is_extruded: i32,
}

/// VA 0090f950: key &= 0xffffff し、key >= count なら 0 (None)。
/// そうでなければ tri = tris[key] とし、形状を radius で初期化
/// (weldingInfo = 0、weldingType = 6、ext = 0、isExtruded = 0)
/// して a/b/c へ tri の 3 頂点を頂点表から写し、scale.x != 1.0
/// なら 3 頂点すべてに mul4(scale) を適用する。
/// 頂点の写しは xyz のみ (w は元の値のまま: モデルでは 0)。
pub fn va_0090f950_get_tri(
    key: u32,
    tris: &[[u32; 3]],
    verts: &[[f32; 4]],
    scale: [f32; 4],
    radius: f32,
    _radius_unused: (),
) -> Option<(TriShape, f32)> {
    let key = key & 0x00ff_ffff;
    if (key as usize) >= tris.len() {
        return None;
    }
    let tri = tris[key as usize];
    let set_pt = |i: u32| -> [f32; 4] {
        let p = verts[i as usize];
        [p[0], p[1], p[2], 0.0]
    };
    let mut shape = TriShape {
        a: set_pt(tri[0]),
        b: set_pt(tri[1]),
        c: set_pt(tri[2]),
        welding_info: 0,
        welding_type: 6,
        ext: [0.0; 4],
        is_extruded: 0,
    };
    if scale[0] != 1.0 {
        shape.a = mul4(shape.a, scale);
        shape.b = mul4(shape.b, scale);
        shape.c = mul4(shape.c, scale);
    }
    Some((shape, radius))
}

/// VA 009107f0 の走査要素: ストリップ長列から対象三角形の
/// (開始添字, ストリップ内オフセット) を決める。
/// t = key & 0xfffff で始 (chunk は key >> 20 で選ぶ側の責務)、
/// 各ストリップについて t < lengths[s] - 2 なら止まり、そうで
/// なければ t -= lengths[s] - 2、idx += lengths[s] とする。
/// 戻り値は (idx, t)。idx の初期値はチャンク側シーム値。
pub fn va_009107f0_locate(lengths: &[i32], key: u32, idx0: usize) -> (usize, usize) {
    let mut idx = idx0;
    let mut t = (key & 0xf_ffff) as i64;
    for &len in lengths.iter() {
        if t < (len as i64 - 2) {
            break;
        }
        t -= len as i64 - 2;
        idx += len as usize;
    }
    (idx, t as usize)
}

/// VA 009107f0 本体: 添字列から i0, i1, i2 を連続して読み、
/// いずれかが重なれば 0 (None)。そうでなければ頂点表から
/// 3 頂点を取り、定数シーム値 k を掛けて scale で mul4 し、
/// 三角形 (out があればそこへ、無ければ None のまま値だけ返す)
/// を返す。頂点は i * 3 の位置から 3 成分を読む。
pub fn va_009107f0_get_tri(
    lengths: &[i32],
    key: u32,
    idx0: usize,
    indices: &[u32],
    verts: &[f32],
    scale: [f32; 4],
    k: f32,
    has_out: bool,
) -> Option<[[f32; 4]; 3]> {
    let (idx, t) = va_009107f0_locate(lengths, key, idx0);
    let p = idx + t;
    let i0 = indices[p];
    let i1 = indices[p + 1];
    let i2 = indices[p + 2];
    if i0 == i1 || i0 == i2 || i1 == i2 {
        return None;
    }
    if !has_out {
        return None;
    }
    let read = |i: u32| -> [f32; 4] {
        let base = (i * 3) as usize;
        let mut v = [verts[base] * k, verts[base + 1] * k, verts[base + 2] * k, 0.0];
        v = mul4(v, scale);
        v
    };
    Some([read(i0), read(i1), read(i2)])
}

/// VA 00910e70: 引数を volatile 経由で保存し直し、その保存値で
/// 2 つのシームを順に呼び、最後に表引きシームの結果があれば
/// result->unk04 = 0 を格納する。
pub fn va_00910e70_process(
    arg: u64,
    call1: impl Fn(u64),
    call2: impl Fn(u64),
    lookup: impl Fn(u64) -> Option<u64>,
    clear_field: impl Fn(u64),
) {
    let saved = arg;
    call1(saved);
    call2(saved);
    if let Some(result) = lookup(arg) {
        clear_field(result);
    }
}

/// VA 00910f80: active なら保持者の ref を IncRefCount、
/// そうでなければ DecRefCount し (どちらも保持者と ref がある
/// 場合のみ)、最後に基底処理シーム (active) を呼ぶ。
pub fn va_00910f80_set_active(
    active: bool,
    holder_ref: Option<u64>,
    inc_ref: impl Fn(u64),
    dec_ref: impl Fn(u64),
    base: impl Fn(bool),
) {
    if active {
        if let Some(r) = holder_ref {
            inc_ref(r);
        }
    } else {
        if let Some(r) = holder_ref {
            dec_ref(r);
        }
    }
    base(active);
}

/// VA 009111f0: まず前処理シーム (dest) を呼び、this があり
/// data があれば data のコピーシーム (dest) を呼び、そうで
/// なければ dest へ (1, 1, 1, 1, 0) を格納する。
pub fn va_009111f0_copy(
    has_data: bool,
    pre: impl Fn(),
    copy_data: impl Fn(),
    dest: &mut [f32; 5],
) {
    pre();
    if has_data {
        copy_data();
    } else {
        *dest = [1.0, 1.0, 1.0, 1.0, 0.0];
    }
}

/// VA 00911480 の Reset 要素とコンストラクタ: 旧ポインタがあれば
/// 参照数を減らし 0 なら Delete シームを呼び、ポインタを 0 に
/// する。その後 m_r = m_g = m_b = m_a = 1.0 を格納する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorClass {
    pub ptr: u64,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// VA 00911480 本体。dec_ref は旧ポインタの参照数を減らした結果
/// (0 になったかどうか) を返すシーム。
pub fn va_00911480_ctor(old_ptr: u64, dec_ref: impl Fn(u64) -> bool, delete: impl Fn(u64)) -> ColorClass {
    let mut c = ColorClass { ptr: old_ptr, r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
    if c.ptr != 0 {
        if dec_ref(c.ptr) {
            delete(c.ptr);
        }
        c.ptr = 0;
    }
    c.r = 1.0;
    c.g = 1.0;
    c.b = 1.0;
    c.a = 1.0;
    c
}

/// VA 009115a0: object が無ければ生成シームで作って object へ
/// 格納し、attached なら適用シーム (result) を呼び *created = true、
/// そうでなければ *created = false。object があれば
/// *created = false。どちらも object を返す。
/// 0090e3a0 と同型だが生成方法が異なる別アドレス。
pub fn va_009115a0_get_or_create(
    object: &mut Option<u64>,
    attached: bool,
    create: impl Fn() -> u64,
    apply: impl Fn(u64),
    created: &mut bool,
) -> u64 {
    if object.is_none() {
        let result = create();
        *object = Some(result);
        if attached {
            apply(result);
            *created = true;
        } else {
            *created = false;
        }
    } else {
        *created = false;
    }
    object.unwrap()
}

/// VA 00911400: 仮想シームで t を取り、t があれば
/// t->unk04 = p の値取得シーム結果 を格納し、後処理シーム (p)
/// を呼ぶ。t が無ければ何もしない。
pub fn va_00911400_store(
    target: Option<u64>,
    value_of: impl Fn() -> i32,
    store: impl Fn(u64, i32),
    after: impl Fn(),
    has_p: bool,
) {
    if let Some(t) = target {
        let v = value_of();
        store(t, v);
        if has_p {
            after();
        }
    }
}

/// VA 009117d0: data を取り、index = key >> 24 とし、
/// key == 0xffff_ffff か index >= entries.count なら
/// (filterInfo & mask) != 0 を返し、そうでなければ
/// entries[index].filterInfo と mask の判定を返す。
/// data が無い場合は GetData が 0 を返す前提のため、正典でも
/// 成立しない。モデルでは data 無しを自オブジェクト側の判定に倒す。
pub fn va_009117d0_test(
    self_filter_info: u32,
    entries: Option<&[u32]>,
    key: u32,
    mask: u32,
) -> bool {
    let index = (key >> 24) as usize;
    match entries {
        Some(list) => {
            if key == 0xffff_ffff || index >= list.len() {
                (self_filter_info & mask) != 0
            } else {
                (list[index] & mask) != 0
            }
        }
        None => (self_filter_info & mask) != 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn f490_cache_and_recompute() {
        let cached = Bounds { min: [1.0; 4], max: [2.0; 4] };
        let mut out = Bounds::default();
        va_0090f490_bounds(true, cached, &[], [1.0; 4], 0.5, 0.5, |p| p, &mut out);
        assert_eq!(out, cached);
        let pts = [[0.0, 0.0, 0.0, 0.0], [2.0, 2.0, 2.0, 0.0]];
        va_0090f490_bounds(false, cached, &pts, [1.0; 4], 0.25, 0.25, |p| p, &mut out);
        assert_eq!(out.min, [-0.5, -0.5, -0.5, -0.5]);
        assert_eq!(out.max, [2.5, 2.5, 2.5, 0.5]);
    }

    #[test]
    fn f950_tri() {
        let tris = [[0, 1, 2]];
        let verts = [[1.0, 2.0, 3.0, 9.0], [4.0, 5.0, 6.0, 9.0], [7.0, 8.0, 9.0, 9.0]];
        let (shape, r) = va_0090f950_get_tri(0, &tris, &verts, [1.0; 4], 0.75, ()).unwrap();
        assert_eq!(r, 0.75);
        assert_eq!(shape.a, [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(shape.welding_type, 6);
        // key のマスクと範囲外。
        assert!(va_0090f950_get_tri(0xff00_0000, &tris, &verts, [1.0; 4], 0.0, ()).is_some());
        assert!(va_0090f950_get_tri(5, &tris, &verts, [1.0; 4], 0.0, ()).is_none());
        // scale.x != 1 で拡縮。
        let (shape2, _) = va_0090f950_get_tri(0, &tris, &verts, [2.0, 1.0, 1.0, 1.0], 0.0, ()).unwrap();
        assert_eq!(shape2.a, [2.0, 2.0, 3.0, 0.0]);
    }

    #[test]
    fn f07f0_locate_and_tri() {
        // lengths [5, 4]: key t=2 → 2 < 3 で停止 (idx 不変)。
        assert_eq!(va_009107f0_locate(&[5, 4], 2, 10), (10, 2));
        // t=3 → 3 !< 3 なので t=0, idx += 5 → 次で 0 < 2 停止。
        assert_eq!(va_009107f0_locate(&[5, 4], 3, 10), (15, 0));
        let indices = [0, 1, 2, 0, 1, 2];
        let verts = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let tri = va_009107f0_get_tri(&[5], 0, 0, &indices, &verts, [1.0; 4], 2.0, true).unwrap();
        assert_eq!(tri[0], [2.0, 0.0, 0.0, 0.0]);
        assert_eq!(tri[2], [0.0, 0.0, 2.0, 0.0]);
        // 重なる添字は None。
        let indices2 = [0, 0, 2];
        assert!(va_009107f0_get_tri(&[5], 0, 0, &indices2, &verts, [1.0; 4], 1.0, true).is_none());
        // out が無ければ None。
        assert!(va_009107f0_get_tri(&[5], 0, 0, &indices, &verts, [1.0; 4], 1.0, false).is_none());
    }

    #[test]
    fn fe50_bounds() {
        let meshes = vec![vec![[7.0, 0.0, 0.0], [0.0, 7.0, 0.0]]];
        let (min, max) = va_0090fe50_bounds(&meshes, [1.0; 4], |p| p);
        // 7 * 0.1428767293691635 ≒ 1.000137...
        let expect = (7.0f64 * 0.142_876_729_369_163_5) as f32;
        assert_eq!(max[0], expect);
        assert_eq!(max[1], expect);
        assert_eq!(min[0], 0.0);
        assert_eq!(min[2], 0.0);
    }

    #[test]
    fn f10080_double_path() {
        let strips = vec![vec![[7, 0, 0]]];
        let mut out = Bounds::default();
        va_00910080_bounds(false, Bounds::default(), &strips, [1.0; 4], 0.0, 0.0, |p| p, &mut out);
        // 7 * 0.142876729 = 1.000137103 → float 化。
        assert_eq!(out.max[0], (7.0f64 * 0.142_876_729f64) as f32);
        // 頂点は 1 つだけなので min も同じ値になる。
        assert_eq!(out.min[0], (7.0f64 * 0.142_876_729f64) as f32);
        assert_eq!(out.min[1], 0.0);
    }

    #[test]
    fn misc_small() {
        // 009117d0
        assert!(va_009117d0_test(0b100, Some(&[0b010]), 0x0000_0000, 0b010));
        assert!(!va_009117d0_test(0b100, Some(&[0b010]), 0x0000_0000, 0b001));
        assert!(va_009117d0_test(0b100, Some(&[0b010]), 0xffff_ffff, 0b100));
        assert!(va_009117d0_test(0b100, Some(&[0b010]), 0x0500_0000, 0b100));
        // 009111f0
        let mut dest = [0.0; 5];
        let log = RefCell::new(0);
        va_009111f0_copy(false, || *log.borrow_mut() += 1, || {}, &mut dest);
        assert_eq!(dest, [1.0, 1.0, 1.0, 1.0, 0.0]);
        assert_eq!(*log.borrow(), 1);
        // 00911480
        let c = va_00911480_ctor(55, |_| true, |_| {});
        assert_eq!(c, ColorClass { ptr: 0, r: 1.0, g: 1.0, b: 1.0, a: 1.0 });
        let c2 = va_00911480_ctor(0, |_| unreachable!(), |_| unreachable!());
        assert_eq!(c2.ptr, 0);
        // 009115a0
        let mut obj = None;
        let mut created = false;
        let r = va_009115a0_get_or_create(&mut obj, true, || 42, |_| {}, &mut created);
        assert_eq!(r, 42);
        assert!(created);
        let mut created2 = true;
        let r2 = va_009115a0_get_or_create(&mut obj, true, || 99, |_| {}, &mut created2);
        assert_eq!(r2, 42);
        assert!(!created2);
        // 00910f80
        let log = RefCell::new(Vec::new());
        va_00910f80_set_active(true, Some(7), |r| log.borrow_mut().push(format!("inc{}", r)), |_| {}, |a| {
            log.borrow_mut().push(format!("base{}", a))
        });
        assert_eq!(*log.borrow(), vec!["inc7", "basetrue"]);
    }
}
