//! 経路探索まわりの下書きその 3（近傍展開の完全版）。
//!
//! 未モデル化の呼び出し先（接線計算・円弧走行・位置射影・
//! キャッシュ参照・結果登録など、別行の関数）は名前つきシーム
//! として ExpandHooks に集め、呼び出し順序と計算は原典の
//! 計算トレースどおりに保つ。
//!
//! 交差判定の第 2 閾値は原典で外部の倍精度グローバル定数
//! であり、その数値は正典データ側で確定したため、固定定数
//! CROSS_THRESHOLD_B として比較箇所で直接読む形にした。

use super::b022_search::{add3, cross3, len3, sqr_len_xy, sub3, Vec3};
use super::b022_search_b::Sphere;

/// 2 成分ベクトル。
pub type Vec2 = [f32; 2];

/// 勾配係数（固定の倍精度グローバル定数）。
pub const GRADIENT_SLOPE: f64 = 1.2000000476837158;

/// 交差判定の第 2 閾値（固定の倍精度グローバル定数。
/// 単精度の -0.1 を倍精度へ昇格した値）。
pub const CROSS_THRESHOLD_B: f64 = -0.10000000149011612;

/// 高さ差の上限。
pub const HEIGHT_LIMIT: f32 = 180.0;

/// デバッグ描画の色スロット: 失敗時。
pub const DRAW_FAILURE: i32 = 0;
/// デバッグ描画の色スロット: 係数が最大値で打ち切られた時。
pub const DRAW_FACTOR_MAX: i32 = 1;
/// デバッグ描画の色スロット: 成功時。
pub const DRAW_SUCCESS: i32 = 2;

/// 角度から単位ベクトルを作る（x = cos、y = sin。倍精度で
/// 計算して単精度へ戻す）。
pub fn vec2_from_angle(angle: f32) -> Vec2 {
    [
        (angle as f64).cos() as f32,
        (angle as f64).sin() as f32,
    ]
}

/// 左回転との合成。
pub fn vec2_left(v: Vec2, o: Vec2) -> Vec2 {
    let a = v[0];
    let b = v[1];
    let c = o[0];
    let s = o[1];
    [a * c - b * s, a * s + b * c]
}

/// 右回転との合成。
pub fn vec2_right(v: Vec2, o: Vec2) -> Vec2 {
    let b = v[0];
    let a = v[1];
    [b * o[0] + a * o[1], a * o[0] - b * o[1]]
}

/// 角度差ベクトル（x 成分は内積を倍精度で途中計算、y 成分は外積）。
pub fn vec2_angle_between(a: Vec2, b: Vec2) -> Vec2 {
    let mut sum = (a[1] * b[1]) as f64;
    sum += (a[0] * b[0]) as f64;
    [sum as f32, -(a[0] * b[1]) + a[1] * b[0]]
}

/// 半径つきの点へ変換する（z は 0）。
pub fn vec2_to_point(v: Vec2, radius: f32) -> Vec3 {
    [radius * v[0], radius * v[1], 0.0]
}

/// 円弧（始方向・終方向・回転方向）のモデル。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExpandArc {
    /// 始方向。
    pub from: Vec2,
    /// 終方向。
    pub to: Vec2,
    /// 回転方向（0 か否か）。
    pub direction: i32,
}

/// 位置情報のモデル（ルート・タグ・フラグ・位置）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ExpandLocation {
    /// ルートのトークン（無しは None）。
    pub root: Option<usize>,
    /// タグ。
    pub tag: u16,
    /// フラグ。
    pub flags: i32,
    /// 位置。
    pub position: Vec3,
}

/// 近傍展開のノードモデル。id はポインタ同一性の代用トークン。
#[derive(Debug, Clone, Copy)]
pub struct ExpandNode {
    /// ポインタ同一性トークン。
    pub id: usize,
    /// 種別。
    pub kind: i32,
    /// 位置。
    pub position: Vec3,
    /// 半径。
    pub radius: f32,
    /// 辺 A。
    pub side_a: Vec3,
    /// 辺 B。
    pub side_b: Vec3,
    /// 追加コスト。
    pub extra_cost: f32,
}

/// 親クエリのモデル（親ノードの同一性だけを持つ）。
#[derive(Debug, Clone, Copy)]
pub struct ExpandParent {
    /// 親ノードの同一性トークン。
    pub node_id: usize,
}

/// 近傍展開のクエリモデル。
#[derive(Debug, Clone, Copy)]
pub struct ExpandQuery {
    /// 自ノードの同一性トークン。
    pub self_node_id: usize,
    /// 回転方向。
    pub direction: i32,
    /// ここまでのコスト。
    pub cost: f32,
    /// 自リンクの前方向。
    pub link_forward: Vec2,
    /// 自リンクの位置情報。
    pub link_location: ExpandLocation,
    /// 親（無い場合は None）。
    pub parent: Option<ExpandParent>,
}

/// 接線 1 本のモデル。
#[derive(Debug, Clone, Copy)]
pub struct ExpandTangent {
    /// 端点番号。
    pub endpoint: i32,
    /// 始方向。
    pub from: Vec2,
    /// 終方向。
    pub to: Vec2,
}

/// 出力結果 1 件のモデル。
#[derive(Debug, Clone, Copy)]
pub struct ExpandResult {
    /// 結果トークン（登録シームが返す）。
    pub id: usize,
    /// 入口の位置情報。
    pub location_a: ExpandLocation,
    /// 出口の位置情報。
    pub location_b: ExpandLocation,
    /// 始方向。
    pub from: Vec2,
    /// 終方向。
    pub to: Vec2,
    /// コスト。
    pub cost: f32,
}

/// 近傍展開のシーム集。呼び出し先はすべて別行の関数のため、
/// ここでは名前つきシームとして受け取る。
pub struct ExpandHooks<'a> {
    /// 2 円の接線を計算する。
    pub tangents: &'a mut (dyn FnMut(&ExpandNode, &ExpandNode) -> Vec<ExpandTangent> + 'a),
    /// 相対角度が区間に含まれるかの最終判定。
    pub angle_within_span: &'a mut (dyn FnMut(Vec2, Vec2) -> bool + 'a),
    /// キャッシュからルート・タグ・位置を引く。
    pub cache_lookup: &'a mut (dyn FnMut() -> Option<(Option<usize>, u16, Vec3)> + 'a),
    /// 位置情報から点への射影。
    pub project_location:
        &'a mut (dyn FnMut(&ExpandLocation, Vec3) -> (bool, ExpandLocation) + 'a),
    /// 円弧走行（入口位置情報を求める）。
    pub arc_traverse:
        &'a mut (dyn FnMut(&ExpandLocation, &Sphere, &ExpandArc) -> (bool, ExpandLocation) + 'a),
    /// 円弧係数。
    pub arc_factor: &'a mut (dyn FnMut(&ExpandNode, &ExpandArc, &ExpandNode) -> f32 + 'a),
    /// 区間係数。
    pub segment_factor: &'a mut (dyn FnMut(&ExpandNode, Vec3, Vec3, &ExpandNode) -> f32 + 'a),
    /// 円弧長係数。
    pub arc_length_factor: &'a mut (dyn FnMut(&ExpandArc, f32) -> f32 + 'a),
    /// 結果の挿入判定（キーとコストから動作区分と結果トークン）。
    pub insert_result: &'a mut (dyn FnMut(u32, f32) -> (i32, usize) + 'a),
    /// 結果の登録（動作区分 0 のときだけ呼ばれる）。
    pub register_result: &'a mut (dyn FnMut(usize, usize, i32, usize) + 'a),
    /// デバッグ描画（円弧）。
    pub draw_arc: &'a mut (dyn FnMut(&Sphere, &ExpandArc, i32) + 'a),
    /// デバッグ描画（区間）。
    pub draw_segment: &'a mut (dyn FnMut(Vec3, Vec3, i32) + 'a),
    /// デバッグ描画が有効か。
    pub debug_enabled: bool,
}

/// くさび（親リンク方向から作る扇形）に角度が含まれるか。
///
/// 始・終の取り方は回転方向で入れ替わる。相対角度の計算までを
/// ここで行い、区間内かどうかの最終判定だけをシームへ渡す。
pub fn wedge_contains(hooks: &mut ExpandHooks, wedge: &ExpandArc, sample: Vec2) -> bool {
    let first = if wedge.direction == 0 { wedge.from } else { wedge.to };
    let last = if wedge.direction == 0 { wedge.to } else { wedge.from };
    let span = vec2_angle_between(last, first);
    let relative = [
        sample[0] * first[0] + sample[1] * first[1],
        -(sample[0] * first[1]) + sample[1] * first[0],
    ];
    (hooks.angle_within_span)(relative, span)
}
