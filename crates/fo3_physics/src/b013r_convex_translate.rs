//! 平行移動付き凸形状の支持計算（B013 残り分）。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 内積の 3 成分合計（(x + y) + z の順）。
fn dot3(a: Vec4, b: Vec4) -> f32 {
    let m = [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]];
    (m[0] + m[1]) + m[2]
}

/// 支持距離: 内包形状の支持値に平行移動との内積を加える。
pub fn support_distance(
    inner_support: &mut dyn FnMut(Vec4) -> f32,
    direction: Vec4,
    translation: Vec4,
) -> f32 {
    let mut d = inner_support(direction);
    d += dot3(direction, translation);
    d
}

/// 点の問い合わせ: 内包形状へ委譲した後、結果へ平行移動を加える。
pub fn translate_query_point(
    inner: &mut dyn FnMut(&mut Vec4, &mut Vec4),
    translation: Vec4,
    a: &mut Vec4,
    b: &mut Vec4,
) {
    inner(a, b);
    for i in 0..4 {
        b[i] += translation[i];
    }
}

/// 変換合成のシーム。
pub trait TransformCompose {
    /// 移動なし変換と平行移動変換を合成する。
    fn compose(&mut self, motion: i32, translation_transform: &[Vec4; 4]) -> i32;
}

/// 平行移動を差し引いた点列で内包形状へ委譲する（部分着地）。
///
/// 順序: 点列を複写し、先頭 2 点から平行移動を引く。平行移動を第 4 列に
/// 持つ単位回転変換を作り、文脈の移動と合成（シーム）し、合成結果を
/// 親文脈として内包形状へ渡す（シーム）。
pub fn cast_with_translation(
    points: &[Vec4; 3],
    translation: Vec4,
    motion: i32,
    parent_context: i32,
    contained_shape: i32,
    value: i32,
    composer: &mut dyn TransformCompose,
    invoke_contained: &mut dyn FnMut(&[Vec4; 3], i32, i32, i32),
) {
    let mut local = *points;
    for i in 0..4 {
        local[0][i] = points[0][i] - translation[i];
        local[1][i] = points[1][i] - translation[i];
    }
    let transform: [Vec4; 4] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        translation,
    ];
    let composed = composer.compose(motion, &transform);
    invoke_contained(&local, composed, parent_context, value);
    let _ = contained_shape;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn support_adds_dot() {
        // 内積: (1*4 + 2*5) + 3*6 = 32、支持値 10 と合計 42。
        let v = support_distance(&mut |_| 10.0, [1.0, 2.0, 3.0, 0.0], [4.0, 5.0, 6.0, 0.0]);
        assert_eq!(v, 42.0);
    }

    #[test]
    fn query_point_translated() {
        let mut a = [0.0; 4];
        let mut b = [1.0, 1.0, 1.0, 1.0];
        translate_query_point(&mut |_a, _b| {}, [10.0, 20.0, 30.0, 40.0], &mut a, &mut b);
        assert_eq!(b, [11.0, 21.0, 31.0, 41.0]);
    }

    struct Composer;
    impl TransformCompose for Composer {
        fn compose(&mut self, _m: i32, _t: &[Vec4; 4]) -> i32 {
            99
        }
    }

    #[test]
    fn cast_subtracts_translation() {
        let points = [[5.0, 5.0, 5.0, 0.0], [7.0, 7.0, 7.0, 0.0], [1.0, 1.0, 1.0, 0.0]];
        let seen = RefCell::new(vec![]);
        cast_with_translation(
            &points,
            [5.0, 5.0, 5.0, 0.0],
            1,
            2,
            3,
            4,
            &mut Composer,
            &mut |local, composed, _p, _v| {
                seen.borrow_mut().push((local[0], local[1], composed));
            },
        );
        assert_eq!(*seen.borrow(), vec![([0.0, 0.0, 0.0, 0.0], [2.0, 2.0, 2.0, 0.0], 99)]);
    }
}
