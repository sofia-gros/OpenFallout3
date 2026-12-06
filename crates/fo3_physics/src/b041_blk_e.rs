//! 領域ブロック（0xE00000 台）の下書き。
//!
//! シングルトン初期化の呼び出し回数、境界の最小最大走査、
//! 変換の組み立て、縁スコア計算を台帳トレースどおりに写す。
//! 実オブジェクト生成は名前つきシームにする。

/// 4成分ベクトル。
pub type V4 = [f32; 4];

/// シングルトン初期化の記録。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SingletonInit {
    /// テーブルタグ。
    pub table_tag: u32,
    /// 配列データ（空）。
    pub data_len: usize,
    /// 配列サイズ。
    pub size: u16,
    /// 容量とフラグ（0x8000）。
    pub capacity_and_flags: u16,
    /// 子初期化の呼び出し回数。
    pub sub_inits: u32,
}

/// 単一子を持つシングルトン初期化：空配列（容量フラグ 0x8000）を作り子初期化を1回呼ぶ。
pub fn singleton_init_single(table_tag: u32, sub_init: impl FnOnce()) -> SingletonInit {
    sub_init();
    SingletonInit { table_tag, data_len: 0, size: 0, capacity_and_flags: 0x8000, sub_inits: 1 }
}

/// 4子を持つシングルトン初期化：子初期化を4回順に呼ぶ。
pub fn singleton_init_quad(table_tag: u32, mut sub_init: impl FnMut()) -> SingletonInit {
    for _ in 0..4 { sub_init(); }
    SingletonInit { table_tag, data_len: 0, size: 0, capacity_and_flags: 0, sub_inits: 4 }
}

/// ファクトリ戻り値の抽出：生成オブジェクトの先頭ワードを返す（シーム=生成済み前提）。
pub fn factory_first_word(first_word: usize) -> usize { first_word }

/// 引数 0 で構築シームを呼び、結果の第1フィールドを int として返す。
pub fn construct_and_first(construct: impl FnOnce(i32) -> i64) -> i32 {
    construct(0) as i32
}

/// 境界走査：連結リスト状の境界列から成分ごとの最小（第1出力）と
/// 最大（第2出力）を求める。空なら None。
pub fn bounds_min_max(bounds: &[V4]) -> Option<(V4, V4)> {
    if bounds.is_empty() { return None; }
    let mut lo = bounds[0];
    let mut hi = bounds[0];
    for b in bounds {
        for k in 0..4 {
            lo[k] = lo[k].min(b[k]);
            hi[k] = hi[k].max(b[k]);
        }
    }
    Some((lo, hi))
}

/// 回転つき変換の組み立て記録。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuiltTransform {
    /// 平行移動。
    pub translation: V4,
    /// 回転の列0。
    pub col0: V4,
    /// 回転の列1。
    pub col1: V4,
    /// 回転の列2。
    pub col2: V4,
}

/// 変換の組み立て：平行移動はゼロベクトル定数、回転は入力の3列をそのまま置く。
pub fn build_transform_from_rotation(cols: &[V4; 3], zero_translation: V4) -> BuiltTransform {
    BuiltTransform { translation: zero_translation, col0: cols[0], col1: cols[1], col2: cols[2] }
}

/// 変換の組み立て（平行移動つき）：回転は大域定数シームから、平行移動は入力を置く。
pub fn build_transform_with_translation(rotation_cols: [V4; 3], translation: V4) -> BuiltTransform {
    BuiltTransform { translation, col0: rotation_cols[0], col1: rotation_cols[1], col2: rotation_cols[2] }
}

/// 縁スコア計算：隣接法線とのなす角（クランプ付き acos）を全縁について求め、
/// 最大値で割って正規化する。
pub fn edge_scores(normals_a: &[V4], normals_b: &[V4]) -> Vec<f32> {
    let mut scores: Vec<f32> = normals_a
        .iter()
        .zip(normals_b.iter())
        .map(|(a, b)| {
            let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            dot.clamp(-1.0, 1.0).acos()
        })
        .collect();
    let mut maximum = 0.0f32;
    for s in &scores {
        if *s > maximum { maximum = *s; }
    }
    for s in scores.iter_mut() {
        *s /= maximum;
    }
    scores
}

/// 縁の抽出判定：しきい値より大きいスコアの縁だけが対象。
pub fn edges_over_threshold(scores: &[f32], threshold: f32) -> Vec<usize> {
    scores
        .iter()
        .enumerate()
        .filter(|(_, s)| **s > threshold)
        .map(|(i, _)| i)
        .collect()
}

/// 縁頂点の押し出し：頂点位置へ法線×距離を加える。
pub fn push_along_normal(position: V4, normal: V4, distance: f32) -> V4 {
    [
        position[0] + normal[0] * distance,
        position[1] + normal[1] * distance,
        position[2] + normal[2] * distance,
        position[3] + normal[3] * distance,
    ]
}

/// 必要容量：要素数の3倍。
pub fn required_capacity(count: usize) -> usize { count * 3 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn singleton_inits() {
        let mut n = 0;
        let s = singleton_init_single(7, || n += 1);
        assert_eq!((s.capacity_and_flags, s.sub_inits, n), (0x8000, 1, 1));
        let mut m = 0;
        let q = singleton_init_quad(9, || m += 1);
        assert_eq!((q.sub_inits, m), (4, 4));
    }

    #[test]
    fn bounds_scan() {
        let (lo, hi) = bounds_min_max(&[[1.0, 5.0, -2.0, 0.0], [3.0, 2.0, 4.0, 1.0]]).unwrap();
        assert_eq!(lo, [1.0, 2.0, -2.0, 0.0]);
        assert_eq!(hi, [3.0, 5.0, 4.0, 1.0]);
        assert!(bounds_min_max(&[]).is_none());
    }

    #[test]
    fn edge_scores_normalized() {
        // 同方向→0、逆方向→π。正規化後は 0 と 1。
        let s = edge_scores(
            &[[1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]],
            &[[1.0, 0.0, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]],
        );
        assert_eq!(s[0], 0.0);
        assert!((s[1] - 1.0).abs() < 1e-6);
        assert_eq!(edges_over_threshold(&s, 0.5), vec![1]);
    }

    #[test]
    fn push_and_capacity() {
        assert_eq!(push_along_normal([1.0, 2.0, 3.0, 0.0], [0.0, 1.0, 0.0, 0.0], 2.0), [1.0, 4.0, 3.0, 0.0]);
        assert_eq!(required_capacity(5), 15);
    }
}
