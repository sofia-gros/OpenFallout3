//! B021 ドラフト: GSK マニフォールドユーティリティ。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// マニフォールドエントリ（台帳 G305:6）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ManifoldEntry {
    /// A 側頂点数
    pub num_a: u8,
    /// B 側頂点数
    pub num_b: u8,
    /// id
    pub id: u16,
    /// 頂点オフセット（16 倍単位で格納）
    pub offs: [u8; 4],
}

/// マニフォールド集合（台帳 G305:6）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ManifoldSet {
    /// A 側頂点総数
    pub num_a: u8,
    /// B 側頂点総数
    pub num_b: u8,
    /// エントリ件数
    pub count: u8,
    /// エントリ列
    pub entries: Vec<ManifoldEntry>,
    /// 末尾ワード列（オフセット 4 以降。エントリ領域の後に頂点 id 列）
    pub tail_words: Vec<u32>,
}

impl ManifoldSet {
    /// 頂点 id 列の先頭（末尾ワード列内の u16 添字）。
    fn vertex_base(&self) -> usize {
        self.count as usize * 4
    }
    /// 頂点 id を読む。
    pub fn vertex_id(&self, index: usize) -> u16 {
        let at = self.vertex_base() + index;
        let word = self.tail_words[at / 2];
        if at % 2 == 0 {
            (word & 0xffff) as u16
        } else {
            (word >> 16) as u16
        }
    }
    /// 頂点 id を書く。
    pub fn set_vertex_id(&mut self, index: usize, value: u16) {
        let at = self.vertex_base() + index;
        let word = &mut self.tail_words[at / 2];
        if at % 2 == 0 {
            *word = (*word & 0xffff_0000) | value as u32;
        } else {
            *word = (*word & 0x0000_ffff) | ((value as u32) << 16);
        }
    }
}

/// 使用頂点の圧縮（台帳 G305:6）。
/// 各エントリが参照する頂点に印を付け、印のない頂点を除いて
/// 詰め直し、オフセットを再マッピングする。
pub fn compact_used_vertices(set: &mut ManifoldSet) {
    let mut used = [false; 16];
    if set.count > 0 {
        for entry in &set.entries {
            let total = entry.num_a as i32 + entry.num_b as i32;
            used[(entry.offs[0] >> 4) as usize] = true;
            used[(entry.offs[1] >> 4) as usize] = true;
            if total >= 3 {
                used[(entry.offs[2] >> 4) as usize] = true;
                if total == 4 {
                    used[(entry.offs[3] >> 4) as usize] = true;
                }
            }
        }
    }
    let total = set.num_a as usize + set.num_b as usize;
    let mut remap = [0u32; 16];
    let mut offset = 0u32;
    let mut count = 0usize;
    for i in 0..total {
        remap[i] = offset;
        if used[i] {
            let v = set.vertex_id(i);
            set.set_vertex_id(count, v);
            count += 1;
            offset += 16;
        }
    }
    let count_a = (remap[set.num_a as usize] >> 4) as u8;
    set.num_a = count_a;
    set.num_b = (count as u8) - count_a;
    for entry in &mut set.entries {
        for k in 0..4 {
            entry.offs[k] = remap[(entry.offs[k] >> 4) as usize] as u8;
        }
    }
}

/// 3 ベクトルのドット積一括計算の結果（台帳 G305:12）。
fn dot3_3vs3(
    a0: [f32; 4],
    a1: [f32; 4],
    a2: [f32; 4],
    b0: [f32; 4],
    b1: [f32; 4],
    b2: [f32; 4],
) -> [f32; 4] {
    let dot = |x: [f32; 4], y: [f32; 4]| x[0] * y[0] + x[1] * y[1] + x[2] * y[2];
    [dot(a0, b0), dot(a1, b1), dot(a2, b2), dot(a0, b2)]
}

/// 3 点差分（台帳 G305:12 の Cross3 相当）。
fn cross3(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

fn sub4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

/// 三角形最近点の前段判定（台帳 G305:12）。
/// 3 点から辺と法線を作り、重心側にあれば補間点を出して 0、
/// そうでなければ 1 を返す。
/// vecs はオフセット指定で 3 点を読むための平坦配列、
/// free_list 値は分離閾値。
pub fn triangle_closest_precheck(
    point_a_offset: usize,
    point_b_offset: usize,
    point_c_offset: usize,
    vecs: &[[f32; 4]],
    vec100: [f32; 4],
    separation: f32,
    out_v0: &mut [f32; 4],
    out_v20: &mut [f32; 4],
    out_v10: &mut [f32; 4],
) -> i32 {
    let pa = vecs[point_a_offset];
    let pb = vecs[point_b_offset];
    let pc = vecs[point_c_offset];
    *out_v0 = pa;
    *out_v20 = vec100;
    let b = pb;
    let c = pc;
    let a = pa;
    let e1 = sub4(c, b);
    let e0 = sub4(c, a);
    let n = cross3(e0, e1);
    let dots = dot3_3vs3(e0, e1, sub4(a, b), e1, n, n);
    let d = dots;
    let sq = [e1[0] * e1[0], e1[1] * e1[1], e1[2] * e1[2], e1[3] * e1[3]];
    let len_sq = sq[2] + (sq[1] + sq[0]);
    if !(d[3] > separation * len_sq) && !(d[0] < 0.0 || d[1] < 0.0) {
        let sum = dots[0] + dots[1];
        let t = dots[0] / sum;
        let mut p = [0.0f32; 4];
        for i in 0..4 {
            p[i] = (1.0 - t) * b[i] + c[i] * t;
        }
        *out_v10 = sub4(a, p);
        return 0;
    }
    1
}

/// 三角形最近点情報（台帳 G305:13）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct TriangleClosestInfo {
    /// 三角形法線
    pub triangle_normal: [f32; 4],
    /// 接触位置
    pub contact_position: [f32; 4],
    /// ヒット法線
    pub hit_normal: [f32; 4],
}

/// 頂点基底データのシーム（台帳 G305:13）。
pub trait VertexBasis {
    /// A 側頂点を得る。
    fn vertex_a(&self, index: i32) -> [f32; 4];
    /// B 側頂点を得る。
    fn vertex_b(&self, index: i32) -> [f32; 4];
    /// 第1基底ベクトル。
    fn first_basis_vector(&self) -> [f32; 4];
    /// 最小衝突分離。
    fn minimum_separation(&self) -> f32;
}

/// 三角形最近点の判定（台帳 G305:13）。
/// 辺と法線からドット積を作り、分離条件に触れれば 1、
/// そうでなければ補間した接触位置と法線を出して 0 を返す。
pub fn triangle_closest_point(
    work: &dyn VertexBasis,
    vert0: i32,
    vert1: i32,
    vert2: i32,
    out: &mut TriangleClosestInfo,
) -> i32 {
    let a0 = work.vertex_a(vert0);
    let a1 = work.vertex_a(vert1);
    let b0 = work.vertex_b(vert2);
    out.triangle_normal = work.first_basis_vector();
    let edge = sub4(a1, a0);
    let d1 = sub4(a1, b0);
    let d0 = sub4(b0, a0);
    let cross = cross3(edge, d1);
    let dots = dot3_3vs3(d1, edge, d0, edge, cross, cross);
    let len_sq = edge[0] * edge[0] + edge[1] * edge[1] + edge[2] * edge[2];
    if dots[3] > work.minimum_separation() * len_sq || dots[0] < 0.0 || dots[1] < 0.0 {
        return 1;
    }
    let t = dots[0] / (dots[0] + dots[1]);
    for i in 0..4 {
        out.contact_position[i] = a1[i] + (a0[i] - a1[i]) * t;
    }
    out.hit_normal = sub4(out.contact_position, b0);
    0
}

/// 5 点のうち最も分散した 4 点の選択（台帳 G305:14）。
/// 距離二乗の最大・最小を起点に貪欲に遠い点を選び、
/// 条件を満たせば重み付きの再評価で差し替え、使われなかった
/// 点の添字を返す。
pub struct SpreadPoint {
    /// 位置
    pub pos: [f32; 4],
    /// 付随値（オフセット 0x1c）
    pub value_at_0x1c: f32,
}

fn length_squared3(v: [f32; 4]) -> f32 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

/// 5 点からの選択（台帳 G305:14）。最大距離の初期上限は原典定数。
pub fn select_spread_point(points: &[SpreadPoint; 5]) -> i32 {
    let mut max_dist = 0.0f32;
    let mut min_dist = f32::MAX;
    let mut dists = [0.0f32; 5];
    let mut used = [false; 5];
    let mut far_idx = 0usize;
    let mut near_idx = 0usize;
    for i in 0..4 {
        let diff = sub4(points[4].pos, points[i].pos);
        let d = length_squared3(diff);
        dists[i] = d;
        if max_dist < d {
            max_dist = d;
            far_idx = i;
        }
        if d < min_dist {
            min_dist = d;
            near_idx = i;
        }
    }
    let dr = points[4].value_at_0x1c - points[near_idx].value_at_0x1c;
    used[far_idx] = true;
    let mut idx2 = 4usize;
    let far_pos = points[far_idx].pos;
    max_dist *= 1.05;
    for i in 0..5 {
        if !used[i] {
            let diff = sub4(points[far_idx].pos, points[i].pos);
            let d = length_squared3(diff);
            if d > max_dist {
                max_dist = d;
                idx2 = i;
            }
        }
    }
    used[idx2] = true;
    let mut idx3 = 0usize;
    let edge = sub4(far_pos, points[idx2].pos);
    let mut max_dist3 = 0.0f32;
    for i in 0..5 {
        if !used[i] {
            let diff = sub4(points[i].pos, far_pos);
            let cross = cross3(diff, edge);
            let d = length_squared3(cross);
            if d > max_dist3 {
                max_dist3 = d;
                idx3 = i;
            }
        }
    }
    used[idx3] = true;
    let mut idx4 = 0usize;
    let third_pos = points[idx3].pos;
    max_dist3 = 0.0;
    for i in 0..5 {
        if !used[i] {
            let diff = sub4(third_pos, points[i].pos);
            let d = length_squared3(diff);
            if d > max_dist3 {
                max_dist3 = d;
                idx4 = i;
            }
        }
    }
    used[idx4] = true;
    if !used[4] && dr < 0.0 && min_dist < 526.0 * dr * dr {
        let mut best = 0.030461745f32;
        let mut result = 4i32;
        let base = points[4].value_at_0x1c;
        for i in 0..4 {
            let gap = points[i].value_at_0x1c - base;
            let sq = gap * gap;
            let denom = sq + 1e-9;
            if denom > dists[i] * best {
                best = denom / (dists[i] + 1e-9);
                result = i as i32;
            }
        }
        return result;
    }
    for i in 0..5 {
        if !used[i] {
            return i as i32;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_remaps_offsets() {
        let mut set = ManifoldSet {
            num_a: 2,
            num_b: 1,
            count: 1,
            entries: vec![ManifoldEntry {
                num_a: 2,
                num_b: 1,
                id: 0,
                offs: [0x00, 0x20, 0x10, 0],
            }],
            tail_words: vec![0, 0, 10 | (11 << 16), 12],
        };
        compact_used_vertices(&mut set);
        // 使用は頂点 0, 2, 1 の全て → 順序不変
        assert_eq!(set.vertex_id(0), 10);
        assert_eq!(set.vertex_id(1), 11);
        assert_eq!(set.vertex_id(2), 12);
        assert_eq!(set.num_a, 2);
        assert_eq!(set.num_b, 1);
    }

    #[test]
    fn compact_drops_unused() {
        let mut set = ManifoldSet {
            num_a: 2,
            num_b: 1,
            count: 1,
            entries: vec![ManifoldEntry {
                num_a: 1,
                num_b: 1,
                id: 0,
                offs: [0x20, 0x20, 0, 0],
            }],
            tail_words: vec![0, 0, 10 | (11 << 16), 12],
        };
        compact_used_vertices(&mut set);
        assert_eq!(set.vertex_id(0), 12);
        assert_eq!(set.num_a, 0);
        assert_eq!(set.num_b, 1);
        assert_eq!(set.entries[0].offs[0], 0);
    }

    #[test]
    fn spread_selects_unused() {
        let mk = |x: f32, v: f32| SpreadPoint { pos: [x, 0.0, 0.0, 0.0], value_at_0x1c: v };
        let points = [mk(0.0, 0.0), mk(1.0, 0.0), mk(2.0, 0.0), mk(3.0, 0.0), mk(10.0, 0.0)];
        let r = select_spread_point(&points);
        assert!((0..5).contains(&r));
    }
}
