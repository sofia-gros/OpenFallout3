//! B026 ドラフト: インデックス列からの平面構築。
//!
//! 法線の外積・正規化・距離項・構築数更新は台帳トレース通り。

/// 平面レコード (法線・距離・追加 2 成分)。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlaneRecord {
    /// 平面法線。
    pub normal: [f32; 4],
    /// 距離項。
    pub dist: f32,
    /// 追加成分 0 (元データ列の現在要素 [0])。
    pub field_40: f32,
    /// 追加成分 1 (元データ列の現在要素 [1])。
    pub field_44: f32,
}

/// 頂点列の所有者 (平面構築の対象)。
#[derive(Debug, Default)]
pub struct PlaneBase {
    /// 頂点列。
    pub verts: Vec<[f32; 4]>,
    /// 構築済み平面数。
    pub count: usize,
}

fn cross3(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

fn length_squared3(v: [f32; 4]) -> f32 {
    v[0] * v[0] + v[1] * v[1] + v[2] * v[2]
}

fn dot3(a: [f32; 4], b: [f32; 4]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// インデックス列を 1 つ進めて頂点対から平面を構築する。
///
/// 順序: インデックスカーソルを前進させて idx を読み、法線係数を 0.5 に
/// 初期化し、a = verts[idx]、b = verts[idx+3] の外積を法線とする。
/// 法線の二乗長が 1.1920929e-07 未満なら何もせず戻る。正規化し、
/// 距離項 = a・b (3 成分)、追加成分は元データ列の現在要素 [0]/[1] を
/// 読みカーソルを進める。最後に書き出しシームを呼び、構築数を増やす。
pub fn build_plane_from_index_stream(
    index_cursor: &mut usize,
    indices: &[i32],
    source_cursor: &mut usize,
    sources: &[[f32; 4]],
    base: &mut PlaneBase,
    arg: i32,
    mut emit: impl FnMut(&PlaneRecord, i32),
) {
    *index_cursor += 1;
    let idx = indices[*index_cursor] as usize;
    let _normal_scale = 0.5f32;
    let a = base.verts[idx];
    let b = base.verts[idx + 3];
    let mut normal = cross3(a, b);
    if length_squared3(normal) < 1.192_092_9e-07 {
        return;
    }
    let len = length_squared3(normal).sqrt();
    for c in normal.iter_mut().take(3) {
        *c /= len;
    }
    let src = sources[*source_cursor];
    *source_cursor += 1;
    let record = PlaneRecord {
        normal,
        dist: dot3(a, b),
        field_40: src[0],
        field_44: src[1],
    };
    emit(&record, arg);
    base.count += 1;
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_plane_normalizes_and_counts() {
        let mut base = PlaneBase {
            verts: vec![
                [1.0, 0.0, 0.0, 0.0],
                [0.0; 4],
                [0.0; 4],
                [0.0, 1.0, 0.0, 0.0],
            ],
            count: 0,
        };
        let indices = [0, 0];
        let sources = [[7.0, 8.0, 0.0, 0.0]];
        let (mut ic, mut sc) = (0usize, 0usize);
        let mut emitted = Vec::new();
        build_plane_from_index_stream(&mut ic, &indices, &mut sc, &sources, &mut base, 3, |r, a| {
            emitted.push((*r, a));
        });
        assert_eq!(base.count, 1);
        // 法線 = (1,0,0)×(0,1,0) = (0,0,1)、距離 = a・b = 0。
        assert_eq!(emitted[0].0.normal, [0.0, 0.0, 1.0, 0.0]);
        assert_eq!(emitted[0].0.dist, 0.0);
        assert_eq!(emitted[0].0.field_40, 7.0);
        assert_eq!(emitted[0].0.field_44, 8.0);
        assert_eq!(emitted[0].1, 3);
    }

    #[test]
    fn build_plane_degenerate_returns_without_count() {
        let mut base = PlaneBase { verts: vec![[1.0, 0.0, 0.0, 0.0], [0.0; 4], [0.0; 4], [2.0, 0.0, 0.0, 0.0]], count: 0 };
        let indices = [0, 0];
        let sources = [[0.0; 4]];
        let (mut ic, mut sc) = (0usize, 0usize);
        build_plane_from_index_stream(&mut ic, &indices, &mut sc, &sources, &mut base, 0, |_, _| {
            panic!("emit must not be called")
        });
        assert_eq!(base.count, 0);
    }
}
