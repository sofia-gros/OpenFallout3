//! 凸形状まわりの下書き（複写、法線方向決定、点群の重複除去、
//! 平面群の再帰構築、最良ペア探索）。
//!
//! 未モデル化の呼び出し先は名前つきシーム（クロージャ引数）として
//! 明示し、呼び出し順序は原典の計算トレースどおりに保つ。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 複写対象のモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CopyBlock {
    /// オフセット 0x00（ベクトル）。
    pub unk00: Vec4,
    /// オフセット 0x10。
    pub unk10: f32,
    /// オフセット 0x14。
    pub unk14: f32,
    /// オフセット 0x18。
    pub unk18: f32,
    /// オフセット 0x1c。
    pub unk1c: f32,
}

impl CopyBlock {
    /// 他方からフィールド順に複写する。
    pub fn copy_from(&mut self, other: &CopyBlock) {
        self.unk00 = other.unk00;
        self.unk10 = other.unk10;
        self.unk14 = other.unk14;
        self.unk18 = other.unk18;
        self.unk1c = other.unk1c;
    }
}

/// シャッフル（同一レジスタ、imm8 の下位ビットで成分を選ぶ）。
fn shuffle_same(v: Vec4, imm: u32) -> Vec4 {
    [
        v[(imm & 3) as usize],
        v[((imm >> 2) & 3) as usize],
        v[((imm >> 4) & 3) as usize],
        v[((imm >> 6) & 3) as usize],
    ]
}
/// 成分ごとの乗算。
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}
/// 成分ごとの減算。
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}
/// 成分ごとの XOR。
fn xor_ps(a: Vec4, b: Vec4) -> Vec4 {
    [
        f32::from_bits(a[0].to_bits() ^ b[0].to_bits()),
        f32::from_bits(a[1].to_bits() ^ b[1].to_bits()),
        f32::from_bits(a[2].to_bits() ^ b[2].to_bits()),
        f32::from_bits(a[3].to_bits() ^ b[3].to_bits()),
    ]
}

/// 法線の向きを決める。
///
/// x = 配列[b]、y = 配列[a] として外積をシャッフル式で計算し、
/// 配列[c] との内積（成分 2, 1, 0 の順に加算）が正なら、外積へ
/// 符号マスク（シーム引数）を XOR したものを出力へ書く。負以下
/// なら出力は変更しない。
pub fn orient_normal(vectors: &[Vec4], a: usize, b: usize, c: usize, sign_mask: Vec4, out: &mut Vec4) {
    let x = vectors[b];
    let y = vectors[a];
    let cross = sub_ps(
        mul_ps(shuffle_same(x, 0xd2), shuffle_same(y, 0xc9)),
        mul_ps(shuffle_same(x, 0xc9), shuffle_same(y, 0xd2)),
    );
    let product = mul_ps(vectors[c], cross);
    let dot = (product[2] + product[1]) + product[0];
    if dot > 0.0 {
        *out = xor_ps(cross, sign_mask);
    }
}

/// 3 成分の二乗距離。
fn distance_squared(a: Vec4, b: Vec4) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    dx * dx + dy * dy + dz * dz
}

/// 点群から重複を除去する。
///
/// 先頭から順に、書き込み位置より前の確定済み点群を後ろから
/// たどり、x 成分が 0.01 以上小さい点で打ち切る。許容差未満の
/// 距離の点があれば重複として読み飛ばし（続く点も同じ相手と
/// 比較して連続で飛ばす）。残った件数を返し、容量が不足する
/// 場合は成長シーム（新しい容量は 2 倍と件数の大きい方）を呼ぶ。
pub fn dedup_points<Grow>(
    points: &mut Vec<Vec4>,
    tolerance: f32,
    capacity_state: u32,
    grow: Grow,
) -> usize
where
    Grow: FnMut(&mut Vec<Vec4>, usize),
{
    let mut grow = grow;
    let len = points.len() as i32;
    let mut cur: i32 = 0;
    let mut rem: i32 = len - 1;
    let mut out: i32 = 0;
    let mut last: i32 = -1;
    if rem >= 0 {
        while rem >= 0 {
            let mut lim = last;
            let mut dup = false;
            while lim >= 0 {
                let l = points[lim as usize];
                let c = points[cur as usize];
                if l[0] < c[0] - 0.01 {
                    break;
                }
                if distance_squared(l, c) < tolerance {
                    dup = true;
                    break;
                }
                lim -= 1;
            }
            if !dup {
                points[out as usize] = points[cur as usize];
                out += 1;
                last += 1;
            } else {
                let mut t = rem - 1;
                while t >= 0 {
                    let l = points[lim as usize];
                    let next = points[(cur + 1) as usize];
                    if !(distance_squared(l, next) < tolerance) {
                        break;
                    }
                    cur += 1;
                    rem -= 1;
                    t -= 1;
                }
            }
            cur += 1;
            rem -= 1;
        }
    }
    let count = out as usize;
    let cap = (capacity_state & 0x3fff_ffff) as usize;
    if cap < count {
        let cap2 = cap * 2;
        let new_cap = if count < cap2 { cap2 } else { count };
        grow(points, new_cap);
    }
    points.truncate(count);
    count
}

/// 辺のモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneEdge {
    /// 始点番号。
    pub a: i32,
    /// 終点番号。
    pub b: i32,
    /// 三角形の添字。
    pub tri: usize,
    /// 平面ベクトル。
    pub plane: Vec4,
}

/// 隣接三角形のモデル。
#[derive(Debug, Clone, Copy)]
pub struct Neighbour {
    /// 頂点 0。
    pub v0: i32,
    /// 頂点 1。
    pub v1: i32,
    /// 頂点 2。
    pub v2: i32,
    /// 平面ベクトル。
    pub plane: Vec4,
}

/// 平面群を再帰的に構築する（部分着地）。
///
/// 訪問済み辺なら戻る。訪問へ追加し、隣接探索シームが隣接列を
/// 返したら最初の隣接の平面を平面列へ追加する。各隣接について
/// 2 本の辺を作り、それぞれ法線決定（orient_normal）で平面を
/// 求めて再帰する。隣接探索は名前つきシームとして残す。
pub fn build_planes<FindNeighbours>(
    edge: &PlaneEdge,
    vertices: &[Vec4],
    visited: &mut Vec<PlaneEdge>,
    planes: &mut Vec<Vec4>,
    sign_mask: Vec4,
    find_neighbours: FindNeighbours,
) where
    FindNeighbours: Fn(&PlaneEdge) -> Option<Vec<Neighbour>>,
{
    if visited.contains(edge) {
        return;
    }
    visited.push(*edge);
    if let Some(neighbours) = find_neighbours(edge) {
        if let Some(first) = neighbours.first() {
            planes.push(first.plane);
        }
        for (i, n) in neighbours.iter().enumerate() {
            let mut e1 = PlaneEdge {
                a: n.v0,
                b: n.v2,
                tri: i,
                plane: [0.0; 4],
            };
            orient_normal(
                vertices,
                n.v0 as usize,
                n.v2 as usize,
                n.v1 as usize,
                sign_mask,
                &mut e1.plane,
            );
            build_planes(&e1, vertices, visited, planes, sign_mask, &find_neighbours);
            let mut e2 = PlaneEdge {
                a: n.v1,
                b: n.v2,
                tri: i,
                plane: [0.0; 4],
            };
            orient_normal(
                vertices,
                n.v1 as usize,
                n.v2 as usize,
                n.v0 as usize,
                sign_mask,
                &mut e2.plane,
            );
            build_planes(&e2, vertices, visited, planes, sign_mask, &find_neighbours);
        }
    }
}

/// 平面点のモデル。
#[derive(Debug, Clone, Copy, Default)]
pub struct PlanePoint {
    /// 位置。
    pub position: Vec4,
}

/// 最良の平面ペアを探索する（部分着地）。
///
/// 全ペアの内積を走査し、現在最良より大きく 0.8999999761581421
/// 未満で、訪問済みでないペアを新しい最良とする。ペアが無ければ
/// 1 を返す。法線を外積で作り、平面当てはめシームが 1 を返せば
/// 1 を返す。そうでなければ 2 点の差と法線の内積（倍精度で
/// 蓄積）を求め、それが -1.1920929e-07 より大きければ 0 を
/// 返し、残りは次の周回へ進む。訪問集合と当てはめはシーム。
#[allow(clippy::too_many_arguments)]
pub fn find_best_plane_pair<Fit>(
    vectors: &[Vec4],
    first: &mut i32,
    second: &mut i32,
    q: &mut PlanePoint,
    p: &mut PlanePoint,
    initial_best: f32,
    fit: Fit,
) -> i32
where
    Fit: Fn(&Vec4, &[Vec4], i32, i32, &mut PlanePoint, &mut PlanePoint) -> i32,
{
    let mut visited: Vec<(i32, i32)> = Vec::new();
    loop {
        let mut best = initial_best;
        let mut best_pair = (-1i32, -1i32);
        for i in 0..vectors.len() {
            for j in (i + 1)..vectors.len() {
                let a = vectors[i];
                let b = vectors[j];
                let score = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                if !(score > best && score < 0.8999999761581421) {
                    continue;
                }
                if visited.contains(&(i as i32, j as i32)) {
                    continue;
                }
                best = score;
                *first = i as i32;
                *second = j as i32;
                best_pair = (i as i32, j as i32);
            }
        }
        if best_pair.0 == -1 {
            return 1;
        }
        visited.push(best_pair);
        let b = vectors[*second as usize];
        let a = vectors[*first as usize];
        let mut normal: Vec4 = [
            a[1] * b[2] - a[2] * b[1],
            b[0] * a[2] - a[0] * b[2],
            a[0] * b[1] - b[0] * a[1],
            0.0,
        ];
        let _ = &mut normal;
        if fit(&normal, vectors, *first, *second, p, q) == 1 {
            return 1;
        }
        let diff: Vec4 = [
            p.position[0] - q.position[0],
            p.position[1] - q.position[1],
            p.position[2] - q.position[2],
            0.0,
        ];
        let mut d0 = normal[0] as f64;
        d0 *= diff[0] as f64;
        d0 += diff[1] as f64 * normal[1] as f64;
        d0 += diff[2] as f64 * normal[2] as f64;
        let d = d0 as f32;
        if d > -1.1920929e-07 {
            return 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_block_fields() {
        let src = CopyBlock {
            unk00: [1.0, 2.0, 3.0, 4.0],
            unk10: 5.0,
            unk14: 6.0,
            unk18: 7.0,
            unk1c: 8.0,
        };
        let mut dst = CopyBlock {
            unk00: [0.0; 4],
            unk10: 0.0,
            unk14: 0.0,
            unk18: 0.0,
            unk1c: 0.0,
        };
        dst.copy_from(&src);
        assert_eq!(dst, src);
    }

    #[test]
    fn orient_normal_flips_on_positive_dot() {
        // a=(1,0,0), b=(0,1,0) → 外積は (0,0,1) 系。c=(0,0,1) で内積正。
        let vectors = vec![
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        let mask = [-0.0f32; 4];
        let mut out = [9.0; 4];
        orient_normal(&vectors, 0, 1, 2, mask, &mut out);
        // 外積は (0,0,1)（a×b の向き）、内積が正なので符号マスクで
        // 反転して (0,0,-1) が書かれる。
        assert_eq!(out[2], -1.0);
    }

    #[test]
    fn dedup_removes_close_points() {
        let mut points = vec![
            [0.0, 0.0, 0.0, 0.0],
            [0.001, 0.0, 0.0, 0.0],
            [5.0, 0.0, 0.0, 0.0],
        ];
        let count = dedup_points(&mut points, 0.01, 16, |_, _| {});
        assert_eq!(count, 2);
        assert_eq!(points.len(), 2);
        assert_eq!(points[1], [5.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn best_pair_no_candidate() {
        let vectors = vec![[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]];
        let (mut f, mut s) = (0, 0);
        let (mut q, mut p) = (PlanePoint::default(), PlanePoint::default());
        // 内積 0 は initial_best=-1e30 より大きいが、fit が 1 を返す想定外。
        // ここでは fit が 0 を返し d 判定で 0 になるケースを避け、
        // score 条件 (0.8999 未満) を満たすため fit=1 で即 1 を確認する。
        let r = find_best_plane_pair(&vectors, &mut f, &mut s, &mut q, &mut p, -1.0e30, |_, _, _, _, _, _| 1);
        assert_eq!(r, 1);
        assert_eq!((f, s), (0, 1));
    }
}
