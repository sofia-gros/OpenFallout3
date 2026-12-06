//! B033 ドラフト: 00e2 台帳ブロック (四面体ハルの初期化、位置
//! 分割、行列転置、ベクトルの最小/最大、キー列初期化)。
//!
//! ジョブ追加とレイバッチは別モジュール (部分着地)。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// ハルの辺 (添字で参照する)。
#[derive(Clone, Copy, Debug, Default)]
pub struct HullEdge {
    /// 次の辺 (全辺通し添字)
    pub next: usize,
    /// 属する面
    pub face: usize,
    /// 頂点 (頂点添字)
    pub vertex: usize,
    /// 向かいの辺 (全辺通し添字)
    pub opposite: usize,
}

/// ハルの面。
#[derive(Clone, Debug)]
pub struct HullFace {
    /// 辺 3 本 (面内添字)
    pub edges: [HullEdge; 3],
    /// フラグ
    pub flags: u32,
    /// 法線
    pub normal: Vec4,
}

/// ハル初期化表の 1 エントリ (バイトオフセット)。
#[derive(Clone, Copy, Debug)]
pub struct HullInitEntry {
    /// 頂点へのバイトオフセット
    pub vertex_offset: usize,
    /// 面へのバイトオフセット
    pub face_offset: usize,
    /// 辺へのバイトオフセット
    pub edge_offset: usize,
}

/// 四面体ハル (面 4 つ、各 3 辺)。
#[derive(Clone, Debug)]
pub struct TetraHull {
    /// 面
    pub faces: Vec<HullFace>,
    /// 頂点位置
    pub vertices: Vec<Vec4>,
}

/// ハルを初期化する。辺の循環リンクと面フラグを設定し、初期化
/// 表 (シーム) から頂点と向かい辺を引く。末尾面の法線を求め、
/// 頂点 0→1 の差分と末尾面法線の内積が正なら辺の頂点を入れ
/// 替える。最後に全ての面の法線を求め直す。法線計算はシーム。
pub fn init_tetra_hull(
    hull: &mut TetraHull,
    init_table: &[HullInitEntry],
    vertex_stride: usize,
    edge_stride: usize,
    compute_normal: &mut dyn FnMut(&mut TetraHull, usize),
) {
    let mut init = init_table.iter();
    for f in 0..4 {
        hull.faces[f].edges[0].next = f * 3 + 1;
        hull.faces[f].edges[1].next = f * 3 + 2;
        hull.faces[f].flags = 0;
        hull.faces[f].edges[2].next = f * 3;
        for e in 0..3 {
            let entry = init.next().copied().unwrap_or(HullInitEntry {
                vertex_offset: 0,
                face_offset: 0,
                edge_offset: 0,
            });
            hull.faces[f].edges[e].face = f;
            hull.faces[f].edges[e].vertex = entry.vertex_offset / vertex_stride;
            hull.faces[f].edges[e].opposite = (entry.face_offset + entry.edge_offset) / edge_stride;
        }
    }
    compute_normal(hull, 3);
    let delta = [
        hull.vertices[0][0] - hull.vertices[1][0],
        hull.vertices[0][1] - hull.vertices[1][1],
        hull.vertices[0][2] - hull.vertices[1][2],
    ];
    let normal = hull.faces[3].normal;
    let d = delta[0] * normal[0] + delta[1] * normal[1] + delta[2] * normal[2];
    if d > 0.0 {
        hull.faces[2].edges[0].vertex = 1;
        hull.faces[1].edges[0].vertex = 1;
        hull.faces[0].edges[0].vertex = 1;
        hull.faces[3].edges[0].vertex = 0;
        hull.faces[1].edges[1].vertex = 0;
        hull.faces[0].edges[2].vertex = 0;
    }
    for f in 0..4 {
        compute_normal(hull, f);
    }
}

/// 分割元エントリ (添字列)。
#[derive(Clone, Debug)]
pub struct SplitSource {
    /// 添字列
    pub indices: Vec<usize>,
}

/// 単独出力アイテム。
#[derive(Clone, Copy, Debug)]
pub struct SplitOutSingle {
    /// 位置 A
    pub a: Vec4,
    /// 位置 B
    pub b: Vec4,
    /// 値 24 (0)
    pub val24: i32,
    /// フラグ 20 (0)
    pub flag20: i32,
    /// 元データへのオフセット (添字 × 0x60)
    pub ptr_offset: usize,
    /// フィールド 34 (1)
    pub one34: i32,
    /// フィールド 38 (0)
    pub zero38: i32,
    /// フラグ 3d (0)
    pub flag3d: u8,
}

/// グループ出力。
#[derive(Clone, Debug)]
pub struct SplitOutGroup {
    /// アイテム列 (a/b のみ使う)
    pub items: Vec<(Vec4, Vec4)>,
    /// 元データへのオフセット列
    pub ptr_offsets: Vec<usize>,
    /// 個数
    pub count: usize,
    /// フラグ c4 (0)
    pub flag_c4: u8,
}

/// 位置列を分割する。添字 1 個のエントリは単独出力へ、複数個は
/// グループ出力へ振り分ける。戻り値は (単独列, グループ列,
/// 単独数, グループ数)。
pub fn split_positions(
    sources: &[SplitSource],
    pos_a: &[Vec4],
    pos_b: &[Vec4],
) -> (Vec<SplitOutSingle>, Vec<SplitOutGroup>, usize, usize) {
    let mut out1: Vec<SplitOutSingle> = Vec::new();
    let mut out2: Vec<SplitOutGroup> = Vec::new();
    for source in sources {
        let n = source.indices.len();
        if n == 1 {
            let k = source.indices[0];
            out1.push(SplitOutSingle {
                a: pos_a[k],
                b: pos_b[k],
                val24: 0,
                flag20: 0,
                ptr_offset: k * 0x60,
                one34: 1,
                zero38: 0,
                flag3d: 0,
            });
        } else {
            let mut group = SplitOutGroup {
                items: Vec::with_capacity(n),
                ptr_offsets: Vec::with_capacity(n),
                count: n,
                flag_c4: 0,
            };
            for &k in &source.indices {
                group.items.push((pos_a[k], pos_b[k]));
                group.ptr_offsets.push(k * 0x60);
            }
            out2.push(group);
        }
    }
    let n1 = out1.len();
    let n2 = out2.len();
    (out1, out2, n1, n2)
}

/// シャッフル (a の下位 2 成分と b の上位 2 成分を選ぶ)。
pub fn shuffle_ps(a: &Vec4, b: &Vec4, imm: u8) -> Vec4 {
    [
        a[(imm & 3) as usize],
        a[((imm >> 2) & 3) as usize],
        b[((imm >> 4) & 3) as usize],
        b[((imm >> 6) & 3) as usize],
    ]
}

/// 3x4 相当の転置。入力 11 ベクトルから 2 つの 3 ベクトル列へ
/// 転置する。戻り値は out1。
pub fn transpose_vectors(src: &[Vec4], out1: &mut [Vec4; 3], out2: &mut [Vec4; 3]) {
    out1[0] = src[0];
    out2[0] = src[1];
    out1[1] = src[3];
    out2[1] = src[4];
    out1[2] = src[6];
    out2[2] = src[7];
    let d0 = src[9];
    let a2 = out1[2];
    let a0 = out1[0];
    let d1 = src[10];
    let a1 = out1[1];
    let t2 = shuffle_ps(&a2, &d0, 0x44);
    let t1 = shuffle_ps(&a0, &a1, 0xee);
    let t3 = shuffle_ps(&a2, &d0, 0xee);
    let t0 = shuffle_ps(&a0, &a1, 0x44);
    out1[0] = shuffle_ps(&t0, &t2, 0x88);
    out1[2] = shuffle_ps(&t1, &t3, 0x88);
    out1[1] = shuffle_ps(&t0, &t2, 0xdd);
    let b0 = out2[0];
    let b1 = out2[1];
    let b2 = out2[2];
    let u0 = shuffle_ps(&b0, &b1, 0x44);
    let u1 = shuffle_ps(&b0, &b1, 0xee);
    let u2 = shuffle_ps(&b2, &d1, 0x44);
    let u3 = shuffle_ps(&b2, &d1, 0xee);
    out2[0] = shuffle_ps(&u0, &u2, 0x88);
    out2[1] = shuffle_ps(&u0, &u2, 0xdd);
    out2[2] = shuffle_ps(&u1, &u3, 0x88);
}

/// ベクトル列の成分ごとの最小。空列は原典では未定義のため
/// ゼロベクトルを返す (記録済みの逸脱)。
pub fn min_vector_array(values: &[Vec4]) -> Vec4 {
    let mut result = match values.first() {
        Some(first) => *first,
        None => return [0.0; 4],
    };
    for value in &values[1..] {
        for i in 0..4 {
            result[i] = result[i].min(value[i]);
        }
    }
    result
}

/// 点列の成分ごとの最大。空列は原典では未定義のためゼロ
/// ベクトルを返す (記録済みの逸脱)。
pub fn max_point_array(values: &[Vec4]) -> Vec4 {
    let mut result = match values.first() {
        Some(first) => *first,
        None => return [0.0; 4],
    };
    for value in &values[1..] {
        for i in 0..4 {
            result[i] = result[i].max(value[i]);
        }
    }
    result
}

/// キー列の初期化。カーソルへキー数を入れ、キー数を 0 に戻し、
/// カーソルぶんだけキー生成シームの結果を追加する。
pub fn init_track_keys(
    ray_cursor: &mut i32,
    num_keys: &mut i32,
    keys: &mut Vec<u64>,
    num: i32,
    make_key: &mut dyn FnMut() -> u64,
) {
    *ray_cursor = num;
    *num_keys = 0;
    let mut i = 0;
    while i < *ray_cursor {
        keys.push(make_key());
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hull_links_and_swap() {
        let mut hull = TetraHull {
            faces: (0..4)
                .map(|_| HullFace {
                    edges: [HullEdge::default(); 3],
                    flags: 9,
                    normal: [0.0; 4],
                })
                .collect(),
            vertices: vec![
                [0.0, 0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
            ],
        };
        let init: Vec<HullInitEntry> = (0..12)
            .map(|i| HullInitEntry {
                vertex_offset: (i % 4) * 16,
                face_offset: 0,
                edge_offset: i * 32,
            })
            .collect();
        init_tetra_hull(&mut hull, &init, 16, 32, &mut |h, f| {
            h.faces[f].normal = [-1.0, 0.0, 0.0, 0.0];
        });
        assert_eq!(hull.faces[0].edges[0].next, 1);
        assert_eq!(hull.faces[0].edges[2].next, 0);
        assert_eq!(hull.faces[0].flags, 0);
        // delta = v0 - v1 = (-1,0,0); dot with (-1,0,0) = 1 > 0 -> swap
        assert_eq!(hull.faces[2].edges[0].vertex, 1);
        assert_eq!(hull.faces[3].edges[0].vertex, 0);
        assert_eq!(hull.faces[1].edges[1].vertex, 0);
    }

    #[test]
    fn split_and_transpose() {
        let pos_a: Vec<Vec4> = (0..3).map(|i| [i as f32, 0.0, 0.0, 0.0]).collect();
        let pos_b: Vec<Vec4> = (0..3).map(|i| [0.0, i as f32, 0.0, 0.0]).collect();
        let sources = vec![
            SplitSource { indices: vec![2] },
            SplitSource { indices: vec![0, 1] },
        ];
        let (out1, out2, n1, n2) = split_positions(&sources, &pos_a, &pos_b);
        assert_eq!((n1, n2), (1, 1));
        assert_eq!(out1[0].ptr_offset, 2 * 0x60);
        assert_eq!(out1[0].one34, 1);
        assert_eq!(out2[0].count, 2);
        assert_eq!(out2[0].items[1].0, [1.0, 0.0, 0.0, 0.0]);

        let src: Vec<Vec4> = (0..11).map(|i| [i as f32, 0.0, 0.0, 0.0]).collect();
        let mut o1 = [[0.0; 4]; 3];
        let mut o2 = [[0.0; 4]; 3];
        transpose_vectors(&src, &mut o1, &mut o2);
        // out1[0] = shuffle(t0,t2,0x88) = [t0[0], t0[2], t2[0], t2[2]] = [0,3,6,9]
        assert_eq!(o1[0], [0.0, 3.0, 6.0, 9.0]);
    }

    #[test]
    fn min_max_and_keys() {
        assert_eq!(
            min_vector_array(&[[1.0, 5.0, 0.0, 2.0], [3.0, 4.0, -1.0, 9.0]]),
            [1.0, 4.0, -1.0, 2.0]
        );
        assert_eq!(
            max_point_array(&[[1.0, 5.0, 0.0, 2.0], [3.0, 4.0, -1.0, 9.0]]),
            [3.0, 5.0, 0.0, 9.0]
        );
        let (mut cursor, mut num, mut keys) = (0, 99, Vec::new());
        init_track_keys(&mut cursor, &mut num, &mut keys, 3, &mut || 7);
        assert_eq!(cursor, 3);
        assert_eq!(num, 0);
        assert_eq!(keys, vec![7, 7, 7]);
    }
}
