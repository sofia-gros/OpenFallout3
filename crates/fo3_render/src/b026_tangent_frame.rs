//! B026 ドラフト: 接線フレーム計算 (追加データ経路と三角形累積)。
//!
//! 計算順序は台帳トレース通り (縮退除外・ストリップ反転・直交化)。

/// 3 成分点。
pub type Point3 = [f32; 3];
/// 2 成分 UV。
pub type Point2 = [f32; 2];

fn sub3(a: Point3, b: Point3) -> Point3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross3(a: Point3, b: Point3) -> Point3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot3(a: Point3, b: Point3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn normalize3(v: Point3) -> Point3 {
    let len = dot3(v, v).sqrt();
    if len == 0.0 {
        return v;
    }
    [v[0] / len, v[1] / len, v[2] / len]
}

/// 接線フレーム (法線・従法線・接線の 3 配列)。
#[derive(Debug, Clone, PartialEq)]
pub struct TangentFrame {
    /// 法線 (入力のコピー)。
    pub normals: Vec<Point3>,
    /// 従法線。
    pub binormals: Vec<Point3>,
    /// 接線。
    pub tangents: Vec<Point3>,
}

/// 追加データから接線を取り出す経路: データ列の後半分が第 1 配列、
/// 前半分が第 2 配列 (各要素は 3 浮動小数)。
pub fn tangent_arrays_from_extra_data(data: &[f32], count: usize) -> (Vec<Point3>, Vec<Point3>) {
    let second: Vec<Point3> = (0..count)
        .map(|i| [data[i * 3], data[i * 3 + 1], data[i * 3 + 2]])
        .collect();
    let first: Vec<Point3> = (0..count)
        .map(|i| {
            let o = (count + i) * 3;
            [data[o], data[o + 1], data[o + 2]]
        })
        .collect();
    (first, second)
}

/// 接線フレームを計算する (中核計算の着地)。
///
/// 三角形ごとに (ストリップ時は交互に a/c を入れ替え、縮退三角形は
/// 除外) 辺ベクトルと UV 差分から接線/従法線を求めて頂点へ累積し、
/// 最後に法線で直交化 (t' = t - n*(n・t))、従法線 = 法線 × 接線とし、
/// 両者を正規化する。法線が無い (空の) 場合は None を返す。
pub fn compute_tangent_frame(
    positions: &[Point3],
    normals: &[Point3],
    uv_coords: &[Point2],
    indices: &[u16],
    triangle_count: usize,
    is_tri_strips: bool,
) -> Option<TangentFrame> {
    if normals.is_empty() {
        return None;
    }
    let count = normals.len();
    let mut tangent_accum = vec![[0.0f32; 3]; count];
    let mut binormal_accum = vec![[0.0f32; 3]; count];
    let mut flip = false;
    for t in 0..triangle_count {
        let (mut a, b, mut c);
        if is_tri_strips {
            let base = t;
            a = indices[base] as usize;
            b = indices[base + 1] as usize;
            c = indices[base + 2] as usize;
            if flip {
                std::mem::swap(&mut a, &mut c);
            }
            flip = !flip;
        } else {
            a = indices[t * 3] as usize;
            b = indices[t * 3 + 1] as usize;
            c = indices[t * 3 + 2] as usize;
        }
        if a == b || b == c || a == c {
            continue;
        }
        let (pa, pb, pc) = (positions[a], positions[b], positions[c]);
        let x1 = pb[0] - pa[0];
        let x2 = pc[0] - pa[0];
        let y1 = pb[1] - pa[1];
        let y2 = pc[1] - pa[1];
        let z1 = pb[2] - pa[2];
        let z2 = pc[2] - pa[2];
        let s1 = uv_coords[b][0] - uv_coords[a][0];
        let s2 = uv_coords[c][0] - uv_coords[a][0];
        let t1 = uv_coords[b][1] - uv_coords[a][1];
        let t2 = uv_coords[c][1] - uv_coords[a][1];
        let r = 1.0 / (s1 * t2 - t1 * s2);
        let tangent = [
            (t2 * x1 - t1 * x2) * r,
            (t2 * y1 - t1 * y2) * r,
            (t2 * z1 - t1 * z2) * r,
        ];
        let binormal = [
            (s1 * x2 - s2 * x1) * r,
            (s1 * y2 - s2 * y1) * r,
            (s1 * z2 - s2 * z1) * r,
        ];
        for idx in [a, b, c] {
            for k in 0..3 {
                tangent_accum[idx][k] += tangent[k];
                binormal_accum[idx][k] += binormal[k];
            }
        }
    }
    let mut tangents = vec![[0.0f32; 3]; count];
    let mut binormals = vec![[0.0f32; 3]; count];
    for i in 0..count {
        let n = normals[i];
        let dot = dot3(n, tangent_accum[i]);
        let mut out_t = [
            tangent_accum[i][0] - n[0] * dot,
            tangent_accum[i][1] - n[1] * dot,
            tangent_accum[i][2] - n[2] * dot,
        ];
        let mut out_b = cross3(n, out_t);
        out_t = normalize3(out_t);
        out_b = normalize3(out_b);
        tangents[i] = out_t;
        binormals[i] = out_b;
    }
    Some(TangentFrame {
        normals: normals.to_vec(),
        binormals,
        tangents,
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tangent_frame_for_single_triangle() {
        let positions = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let normals = [[0.0, 0.0, 1.0]; 3];
        let uvs = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]];
        let frame = compute_tangent_frame(&positions, &normals, &uvs, &[0, 1, 2], 1, false)
            .expect("frame");
        // 接線 = (1,0,0)、従法線 = 法線×接線 = (0,1,0)。
        assert_eq!(frame.tangents[0], [1.0, 0.0, 0.0]);
        assert_eq!(frame.binormals[0], [0.0, 1.0, 0.0]);
    }

    #[test]
    fn tangent_frame_none_without_normals() {
        assert!(compute_tangent_frame(&[], &[], &[], &[], 0, false).is_none());
    }

    #[test]
    fn extra_data_split() {
        let data: Vec<f32> = (0..18).map(|i| i as f32).collect();
        let (first, second) = tangent_arrays_from_extra_data(&data, 3);
        assert_eq!(second[0], [0.0, 1.0, 2.0]);
        assert_eq!(first[0], [9.0, 10.0, 11.0]);
    }

}
