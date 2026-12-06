//! B021 ドラフト: 平行移動つき凸形状と凸頂点形状。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 4 成分ベクトル。
pub type Vec4 = [f32; 4];

/// 内包形状のビュー（台帳 G226）。
pub trait ContainedShapeView {
    /// 0x2c 番の仮想呼び出し（台帳 G226:5）。
    fn refresh_cache(&self);
    /// 頂点取得本体（台帳 G226:7）。ids の各頂点を out へ書く。
    fn get_vertices(&self, ids: &[u16], out: &mut [Vec4]);
    /// サポート関数本体（台帳 G226:8）。
    fn support(&self, rotation: &RotationColumns, distance: f32, output: &mut [Vec4; 2]);
    /// レイキャスト本体（台帳 G226:9）。
    fn raycast(&self, input: &RayInput, results: &mut dyn RayResults) -> bool;
}

/// 回転行列の 3 列（台帳 G226:8）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RotationColumns {
    /// 第0列
    pub column0: Vec4,
    /// 第1列
    pub column1: Vec4,
    /// 第2列
    pub column2: Vec4,
}

/// レイ入力（台帳 G226:9）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayInput {
    /// 始点
    pub from: Vec4,
    /// 終点
    pub to: Vec4,
}

/// レイ結果のビュー（台帳 G226:9）。
pub trait RayResults {
    /// 階層レベルの変更。
    fn change_level(&mut self, delta: i32);
    /// キーの設定。
    fn set_key(&mut self, key: u32);
}

/// 計時マークのシーム（台帳 G226:9）。
pub trait TimerMark {
    /// マークを打つ。
    fn mark(&mut self, name: TimerName);
}

/// 計時マーク名（台帳 G226:9）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerName {
    /// 平行移動つき凸形状レイキャスト開始
    ConvexTranslateRaycast,
    /// 終了
    End,
}

/// 平行移動つき凸形状（台帳 G226）。
pub struct ConvexTranslateShape<'a> {
    /// 内包形状
    pub contained: &'a dyn ContainedShapeView,
    /// 平行移動ベクトル
    pub translation: Vec4,
}

impl ConvexTranslateShape<'_> {
    /// 内包形状のキャッシュ更新転送（台帳 G226:5）。
    pub fn refresh_cache(&self) {
        self.contained.refresh_cache();
    }

    /// 子と属性の取り付け（台帳 G226:6）。
    /// 対象へ "Child" という名前で内包形状を取り付け、続いて
    /// 属性集合トークンで属性登録シームを呼ぶ。
    pub fn attach_child_and_attribute(
        &self,
        target: &mut dyn AttachTarget,
        register_attribute: fn(usize, usize),
        target_token: usize,
    ) {
        target.attach_named_child("Child", self.contained_token(), 0);
        register_attribute(target_token, ATTRIBUTE_SET_TOKEN);
    }

    /// 内包形状のトークン（取り付け用）。
    fn contained_token(&self) -> usize {
        self.contained as *const dyn ContainedShapeView as *const () as usize
    }

    /// 頂点取得（台帳 G226:7）。
    /// 内包形状に書かせてから、各頂点へ平行移動を加える。
    pub fn get_vertices(&self, ids: &[u16], out: &mut [Vec4]) {
        self.contained.get_vertices(ids, out);
        for i in 0..ids.len() {
            for c in 0..4 {
                out[i][c] += self.translation[c];
            }
        }
    }

    /// サポート関数（台帳 G226:8）。
    /// 内包形状の結果へ、平行移動を回転で移したベクトルを両出力へ加える。
    pub fn support(&self, rotation: &RotationColumns, distance: f32, output: &mut [Vec4; 2]) {
        self.contained.support(rotation, distance, output);
        let t = self.translation;
        let mut moved = [0.0f32; 4];
        for c in 0..4 {
            moved[c] = t[1] * rotation.column1[c];
        }
        for c in 0..4 {
            moved[c] += t[0] * rotation.column0[c];
        }
        for c in 0..4 {
            moved[c] += t[2] * rotation.column2[c];
        }
        for c in 0..4 {
            output[0][c] += moved[c];
            output[1][c] += moved[c];
        }
    }

    /// レイキャスト（台帳 G226:9）。
    /// 入力を平行移動分引いて内包形状へ渡し、ヒット時はキーを 0 にする。
    pub fn raycast(
        &self,
        input: &RayInput,
        results: &mut dyn RayResults,
        timer: &mut dyn TimerMark,
    ) -> bool {
        timer.mark(TimerName::ConvexTranslateRaycast);
        let mut sub = *input;
        for c in 0..4 {
            sub.from[c] = input.from[c] - self.translation[c];
            sub.to[c] = input.to[c] - self.translation[c];
        }
        results.change_level(1);
        let hit = self.contained.raycast(&sub, results);
        results.change_level(-1);
        if hit {
            results.set_key(0);
        }
        timer.mark(TimerName::End);
        hit
    }
}

/// 属性集合トークン（台帳 G226:6 の属性登録先）。
pub const ATTRIBUTE_SET_TOKEN: usize = 0x0126_8940;

/// 取り付け対象のビュー（台帳 G226:6）。
pub trait AttachTarget {
    /// 名前つきで子を取り付ける（0x0c 番仮想呼び出し）。
    fn attach_named_child(&mut self, name: &str, child_token: usize, unused: i32);
}

/// 行列の第0行抽出（台帳 G227:5）。
/// 4x4 行列の先頭列相当（要素 0, 4, 8）を出し、末尾は 0。
pub fn extract_matrix_column0(matrix: &[f32; 12], out: &mut [f32; 4]) {
    out[0] = matrix[0];
    out[1] = matrix[4];
    out[2] = matrix[8];
    out[3] = 0.0;
}

/// 回転済み頂点バンドル（台帳 G227:6〜8）。
/// 4 頂点分の x/y/z を分離して持つ。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct VertexBundle {
    /// x 成分（4 頂点分）
    pub x: [f32; 4],
    /// y 成分（4 頂点分）
    pub y: [f32; 4],
    /// z 成分（4 頂点分）
    pub z: [f32; 4],
}

/// 24 ビット整数 w つき頂点（台帳 G227:6）。
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct VertexWithInt24W {
    /// x
    pub x: f32,
    /// y
    pub y: f32,
    /// z
    pub z: f32,
    /// 頂点 id を 24 ビット整数として保持する w
    pub w_int24: i32,
}

/// 凸頂点形状の状態（台帳 G227）。
#[derive(Debug, Default, Clone)]
pub struct ConvexVerticesShape {
    /// 回転済み頂点バンドル列
    pub rotated_vertices: Vec<VertexBundle>,
    /// ストライド頂点数
    pub strided_vertex_count: i32,
    /// AABB 中心
    pub aabb_center: Vec4,
    /// AABB 半径
    pub aabb_half_extents: Vec4,
}

impl ConvexVerticesShape {
    /// id 列から頂点を取り出す（台帳 G227:6）。
    /// 後ろの id から順に処理し、各頂点の w へ id を書き込む。
    pub fn get_vertices_by_ids(&self, ids: &[u16], out: &mut [VertexWithInt24W]) {
        let n = ids.len();
        for k in 0..n {
            let vertex_id = ids[k] as usize;
            let bundle = &self.rotated_vertices[vertex_id >> 2];
            let a = vertex_id & 3;
            out[k].x = bundle.x[a];
            out[k].y = bundle.y[a];
            out[k].z = bundle.z[a];
            out[k].w_int24 = vertex_id as i32;
        }
    }

    /// 全頂点を平坦な配列へ取り出す（台帳 G227:7）。
    /// 件数分にリサイズシームで伸ばし、w = 0 で書く。
    pub fn get_all_vertices(&self, out: &mut Vec<Vec4>) {
        let count = self.strided_vertex_count as usize;
        out.resize(count, [0.0; 4]);
        for i in 0..count {
            let bundle = &self.rotated_vertices[i >> 2];
            let b = i & 3;
            out[i] = [bundle.x[b], bundle.y[b], bundle.z[b], 0.0];
        }
    }

    /// ストライド入力から回転済み頂点を構築する（台帳 G227:8）。
    /// 件数を 4 の倍数へ切り上げて確保し、余りは最後の頂点で埋める。
    /// その後 AABB シームの結果から中心と半径を
    /// （最小+最大）×0.5 / （最大−最小）×0.5 で作る。
    pub fn build_from_strided(
        &mut self,
        vertex_bytes: &[u8],
        byte_striding: usize,
        num_vertices: i32,
        calc_aabb: fn(&[u8], i32, usize) -> ([f32; 4], [f32; 4]),
    ) {
        self.strided_vertex_count = num_vertices;
        let padded = (num_vertices + 3) & !3;
        self.rotated_vertices
            .resize((padded / 4) as usize, VertexBundle::default());
        let read_vertex = |index: i32| -> [f32; 3] {
            let base = (index as usize) * byte_striding;
            let mut v = [0.0f32; 3];
            for c in 0..3 {
                let off = base + c * 4;
                v[c] = f32::from_le_bytes([
                    vertex_bytes[off],
                    vertex_bytes[off + 1],
                    vertex_bytes[off + 2],
                    vertex_bytes[off + 3],
                ]);
            }
            v
        };
        for i in 0..num_vertices {
            let v = read_vertex(i);
            let bundle = &mut self.rotated_vertices[(i >> 2) as usize];
            let b = (i & 3) as usize;
            bundle.x[b] = v[0];
            bundle.y[b] = v[1];
            bundle.z[b] = v[2];
        }
        if num_vertices > 0 {
            let last = read_vertex(num_vertices - 1);
            for i in num_vertices..padded {
                let bundle = &mut self.rotated_vertices[(i >> 2) as usize];
                let b = (i & 3) as usize;
                bundle.x[b] = last[0];
                bundle.y[b] = last[1];
                bundle.z[b] = last[2];
            }
        }
        let (min, max) = calc_aabb(vertex_bytes, num_vertices, byte_striding);
        for c in 0..4 {
            self.aabb_center[c] = min[c] + max[c];
        }
        for c in 0..4 {
            self.aabb_center[c] *= 0.5;
        }
        for c in 0..4 {
            self.aabb_half_extents[c] = max[c] - min[c];
        }
        for c in 0..4 {
            self.aabb_half_extents[c] *= 0.5;
        }
    }
}

/// 浮動小数パラメータつき転送（台帳 G227:9）。
/// 自身 +0x20 と +0x30 のトークン、+0x10 の値へ⊿を足したもの、
/// 件数を呼び先へ渡す。
pub fn forward_with_float_param(
    call: fn(usize, usize, usize, f32, i32),
    target: usize,
    token_at_0x20: usize,
    token_at_0x30: usize,
    value_at_0x10: f32,
    delta: f32,
    count: i32,
) {
    call(target, token_at_0x20, token_at_0x30, value_at_0x10 + delta, count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column0_extract() {
        let m: [f32; 12] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0];
        let mut out = [9.0; 4];
        extract_matrix_column0(&m, &mut out);
        assert_eq!(out, [1.0, 5.0, 9.0, 0.0]);
    }

    #[test]
    fn build_pads_with_last_vertex() {
        let mut bytes = Vec::new();
        for v in [[1.0f32, 2.0, 3.0], [4.0, 5.0, 6.0], [7.0, 8.0, 9.0]] {
            for f in v {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
        }
        let mut shape = ConvexVerticesShape::default();
        shape.build_from_strided(&bytes, 12, 3, |_b, _n, _s| ([0.0; 4], [2.0, 4.0, 6.0, 8.0]));
        assert_eq!(shape.rotated_vertices.len(), 1);
        assert_eq!(shape.rotated_vertices[0].x, [1.0, 4.0, 7.0, 7.0]);
        assert_eq!(shape.aabb_center, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(shape.aabb_half_extents, [1.0, 2.0, 3.0, 4.0]);
        let mut out = [VertexWithInt24W::default(); 2];
        shape.get_vertices_by_ids(&[2, 0], &mut out);
        assert_eq!(out[0].x, 7.0);
        assert_eq!(out[0].w_int24, 2);
        assert_eq!(out[1].x, 1.0);
    }

    struct DummyContained;
    impl ContainedShapeView for DummyContained {
        fn refresh_cache(&self) {}
        fn get_vertices(&self, _ids: &[u16], out: &mut [Vec4]) {
            for v in out.iter_mut() {
                *v = [1.0, 1.0, 1.0, 1.0];
            }
        }
        fn support(&self, _r: &RotationColumns, _d: f32, out: &mut [Vec4; 2]) {
            *out = [[0.0; 4], [0.0; 4]];
        }
        fn raycast(&self, _i: &RayInput, _r: &mut dyn RayResults) -> bool {
            true
        }
    }
    struct DummyResults {
        levels: i32,
        key: u32,
    }
    impl RayResults for DummyResults {
        fn change_level(&mut self, d: i32) {
            self.levels += d;
        }
        fn set_key(&mut self, k: u32) {
            self.key = k;
        }
    }
    struct DummyTimer;
    impl TimerMark for DummyTimer {
        fn mark(&mut self, _n: TimerName) {}
    }

    #[test]
    fn translate_vertices_and_raycast() {
        let shape = ConvexTranslateShape {
            contained: &DummyContained,
            translation: [10.0, 20.0, 30.0, 40.0],
        };
        let mut out = [[0.0; 4]];
        shape.get_vertices(&[0], &mut out);
        assert_eq!(out[0], [11.0, 21.0, 31.0, 41.0]);
        let mut res = DummyResults { levels: 0, key: 9 };
        let mut timer = DummyTimer;
        let hit = shape.raycast(
            &RayInput { from: [1.0; 4], to: [2.0; 4] },
            &mut res,
            &mut timer,
        );
        assert!(hit);
        assert_eq!(res.levels, 0);
        assert_eq!(res.key, 0);
    }
}
