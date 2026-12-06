//! B011 ドラフト: OBB ルート/統合境界ボリュームとバウンディング球。
//!
//! 根拠はステップ1監査台帳の要素トレース。内部ビューへの転送は
//! トレイトとして受け取り、意味を発明しない。

/// OBB ルート同士の境界比較 (台帳 G063:150)。
/// 同一オブジェクトなら 0。そうでなければ自分の内部ビューの比較関数へ、
/// 相手ビュー・引数4つ・双方の補助値の順で転送する。
pub trait ObbBoundView {
    /// 境界比較の本体。
    fn compare(
        &self,
        other: &dyn ObbBoundView,
        a2: i32,
        a3: i32,
        a4: i32,
        a5: i32,
        mine: i32,
        theirs: i32,
    ) -> u8;
}

/// OBB ルート状態。
pub struct ObbRootState<'a> {
    /// 内部ビュー
    pub view: &'a dyn ObbBoundView,
    /// 補助値 (オフセット0x50)
    pub aux: i32,
}

impl ObbRootState<'_> {
    /// 境界比較。
    pub fn compare_bounds(&self, other: &ObbRootState, a2: i32, a3: i32, a4: i32, a5: i32) -> u8 {
        if std::ptr::eq(self, other) {
            return 0;
        }
        self.view.compare(other.view, a2, a3, a4, a5, self.aux, other.aux)
    }
    /// 相手へのテスト (台帳 G063:151)。同一なら 0、そうでなければ内部ビューへ転送する。
    pub fn test_against(
        &self,
        other: &ObbRootState,
        args: [i32; 6],
        extra: i32,
        test_fn: &dyn Fn(&dyn ObbBoundView, &dyn ObbBoundView, [i32; 6], i32, i32, i32) -> i32,
    ) -> i32 {
        if std::ptr::eq(self, other) {
            return 0;
        }
        test_fn(self.view, other.view, args, self.aux, other.aux, extra)
    }
    /// 子への転送 (台帳 G063:187)。
    pub fn forward_to_child<F: FnMut(i32) + ?Sized>(&self, a: i32, forward: &mut F) {
        forward(a);
    }
}

/// 統合境界ボリュームの全項目破棄 (台帳 G063:44)。
/// まず全項目を走査して非null を破棄し、次に全スロットを 0 で上書きし、
/// 最後に項目数と補助数を 0 にする。
pub struct UnionBvState {
    /// 項目列 (None は null)
    pub items: Vec<Option<u32>>,
    /// 補助数
    pub aux_count: u32,
}

impl UnionBvState {
    /// 全破棄。`delete_item` は項目の破棄処理。
    pub fn delete_all<D: FnMut(u32) + ?Sized>(&mut self, delete_item: &mut D) {
        let count = self.items.len();
        if count > 0 {
            let mut i = 0;
            loop {
                if let Some(item) = self.items[i] {
                    delete_item(item);
                }
                i += 1;
                if i >= count {
                    break;
                }
            }
        }
        if count > 0 {
            let mut n = 0;
            loop {
                self.items[n] = None;
                n += 1;
                if n >= count {
                    break;
                }
            }
        }
        self.items.clear();
        self.aux_count = 0;
    }
}

/// 統合境界ボリュームの生成 (台帳 G063:53)。
/// 0x18 バイトを確保し、成功したら初期化して返し、失敗したら None。
pub fn create_union_bv<A: FnMut() -> Option<u32> + ?Sized, I: FnMut(u32) -> u32 + ?Sized>(
    allocate: &mut A,
    init: &mut I,
) -> Option<u32> {
    let raw = allocate()?;
    Some(init(raw))
}

/// パック済み追加ジオメトリデータの等価判定 (台帳 G071:23)。
/// 基本判定が真で、シェーダ宣言インデックスと未知値が一致すれば真。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PackedGeometryKey {
    /// シェーダ宣言インデックス
    pub shader_declaration_index: u32,
    /// 未知値
    pub unknown_value: u32,
}

/// 等価判定。`base_check` は原典の基本判定。
pub fn packed_geometry_equals<B: FnMut() -> bool + ?Sized>(
    mine: &PackedGeometryKey,
    other: &PackedGeometryKey,
    base_check: &mut B,
) -> bool {
    base_check()
        && mine.shader_declaration_index == other.shader_declaration_index
        && mine.unknown_value == other.unknown_value
}

/// バウンディング球 (台帳 G071:25)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoundingSphere {
    /// 中心
    pub center: [f32; 3],
    /// 半径
    pub radius: f32,
}

impl BoundingSphere {
    /// 点群からバウンディング球を計算する。
    /// 点が無ければ中心は原典の零点定数 (台帳上は定数参照のみ。RA 検証対象)、半径 0。
    /// そうでなければ最小/最大コーナーの中点を中心とし、全点との距離二乗の
    /// 最大値の平方根を半径とする (走査の展開形は計算トレースと等価)。
    pub fn compute_from_points(&mut self, points: &[[f32; 3]]) {
        if points.is_empty() {
            self.center = [0.0; 3];
            self.radius = 0.0;
            return;
        }
        let mut min_corner = points[0];
        let mut max_corner = points[0];
        for point in &points[1..] {
            for c in 0..3 {
                if min_corner[c] > point[c] {
                    min_corner[c] = point[c];
                }
                if max_corner[c] < point[c] {
                    max_corner[c] = point[c];
                }
            }
        }
        self.center = [
            (min_corner[0] + max_corner[0]) * 0.5,
            (min_corner[1] + max_corner[1]) * 0.5,
            (min_corner[2] + max_corner[2]) * 0.5,
        ];
        let mut max_dist_sq = 0.0f32;
        for point in points {
            let delta = [
                point[0] - self.center[0],
                point[1] - self.center[1],
                point[2] - self.center[2],
            ];
            let squared = delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2];
            if squared > max_dist_sq {
                max_dist_sq = squared;
            }
        }
        self.radius = max_dist_sq.sqrt();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_from_two_points() {
        // 独立リテラル: 点 (0,0,0) と (2,0,0) の中心は (1,0,0)、半径は 1。
        let mut s = BoundingSphere { center: [9.0; 3], radius: 9.0 };
        s.compute_from_points(&[[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
        assert_eq!(s.center, [1.0, 0.0, 0.0]);
        assert_eq!(s.radius, 1.0);
    }

    #[test]
    fn sphere_empty_points_zeroes() {
        let mut s = BoundingSphere { center: [9.0; 3], radius: 9.0 };
        s.compute_from_points(&[]);
        assert_eq!(s.center, [0.0, 0.0, 0.0]);
        assert_eq!(s.radius, 0.0);
    }

    #[test]
    fn sphere_from_cube_corners() {
        // 独立リテラル: 一辺2の立方体の中心は原点、半径は sqrt(3)。
        let mut pts = Vec::new();
        for &x in &[-1.0f32, 1.0] {
            for &y in &[-1.0f32, 1.0] {
                for &z in &[-1.0f32, 1.0] {
                    pts.push([x, y, z]);
                }
            }
        }
        let mut s = BoundingSphere { center: [9.0; 3], radius: 0.0 };
        s.compute_from_points(&pts);
        assert_eq!(s.center, [0.0, 0.0, 0.0]);
        assert!((s.radius - 3.0f32.sqrt()).abs() < 1e-6);
    }

    #[test]
    fn union_bv_delete_all_clears_in_order() {
        let mut state = UnionBvState { items: vec![Some(5), None, Some(7)], aux_count: 3 };
        let mut deleted = Vec::new();
        state.delete_all(&mut |v| deleted.push(v));
        assert_eq!(deleted, [5, 7]);
        assert!(state.items.is_empty());
        assert_eq!(state.aux_count, 0);
    }

    #[test]
    fn packed_geometry_equality_needs_all_parts() {
        let a = PackedGeometryKey { shader_declaration_index: 1, unknown_value: 2 };
        let b = PackedGeometryKey { shader_declaration_index: 1, unknown_value: 3 };
        assert!(!packed_geometry_equals(&a, &b, &mut || true));
        assert!(packed_geometry_equals(&a, &a, &mut || true));
        assert!(!packed_geometry_equals(&a, &a, &mut || false));
    }
}
