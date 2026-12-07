//! 穴埋め/キャップ構築で共有する格子ソルバーのシーム（バンドル B082）。

use crate::b082_mesh_geom::Vec4;

/// 格子上の整数点。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GridPoint {
    /// x 座標。
    pub x: i32,
    /// y 座標。
    pub y: i32,
}

/// 格子照会の結果。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct GridQuery {
    /// 状態コード。
    pub code: i32,
    /// ノードハンドル。
    pub node: usize,
    /// ノード内の添字。
    pub index: usize,
}

/// 境界記録 1 件（面ハンドルと辺添字）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoundaryRec {
    /// 面ハンドル。
    pub node: usize,
    /// 辺/頂点添字。
    pub index: usize,
}

/// ソルバー内の面（穴埋め再構築用）。
#[derive(Clone, Copy, Debug)]
pub struct SolverFace {
    /// フラグ（0x10 を持つ面が対象）。
    pub flags: u32,
    /// 各セルの利用者添字。
    pub user_indices: [i32; 3],
    /// リンク生値 3 つ。
    pub links_raw: [i32; 3],
}

/// ソルバー内の面（キャップ構築用、値 6 つ）。
#[derive(Clone, Copy, Debug)]
pub struct BuildSolverFace {
    /// フラグ（0x10 を持つ面が対象）。
    pub flags: u32,
    /// 値 6 つ（前半 3 つが頂点キー、後半 3 つがリンク）。
    pub values: [i32; 6],
}

/// 格子ソルバーのシーム。
pub trait HoleGridSolver {
    /// 位置列と平面から変換を構築する（角度合成の入口と同じ対象）。
    fn build_transform(&mut self, positions: &[Vec4], plane: Vec4, flag_a: u8, flag_b: u8);
    /// 2 次元変換の追加構築。
    fn build_2d_transform(&mut self, from: Vec4, to: Vec4, zero: f32, flag: bool);
    /// ワールド位置を格子点へ変換する。
    fn transform_world(&mut self, p: Vec4) -> GridPoint;
    /// 射影済み位置を格子点へ変換する。
    fn transform_point(&mut self, p: Vec4) -> GridPoint;
    /// 格子点の所在照会。
    fn locate_point(&mut self, x: i32, y: i32) -> GridQuery;
    /// 下限付きの格子点照会。
    fn locate_point_checked(&mut self, x: i32, y: i32, flag: i32, low: &GridQuery, extra: i32) -> GridQuery;
    /// 区間の制約。戻り値は状態コード（0 が正常）。
    fn constrain_segment(&mut self, from: GridPoint, to: GridPoint, flag: i32, indices: Option<&[i32]>) -> i32;
    /// フリップ処理。
    fn flip_pass(&mut self);
    /// 連結成分数。
    fn component_count(&mut self) -> i32;
    /// リンク整合の確認。戻り値は向きコード（0 が正常）。
    fn check_links(&mut self) -> i32;
    /// セルへ利用者添字を記録する。
    fn set_cell_user_index(&mut self, query: &GridQuery, value: i32);
    /// 面列（穴埋め再構築用）。
    fn faces(&self) -> Vec<SolverFace>;
    /// 面列（キャップ構築用）。
    fn build_faces(&self) -> Vec<BuildSolverFace>;
    /// ノードの値を読む。
    fn node_value(&mut self, node: usize, index: usize) -> i32;
    /// 2 点間の辺照会（キー素材のペア）。
    fn edge_between(&mut self, from: GridPoint, to: GridPoint) -> (i32, i32);
    /// ペア結果の検索（見つかれば先頭の整数）。
    fn lookup_pair_result(&mut self, node: usize, index: usize) -> Option<i32>;
}
