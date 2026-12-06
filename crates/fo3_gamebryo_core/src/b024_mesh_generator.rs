//! # メッシュ生成器（ストリップ構築）
//!
//! 行（ストリップ）ごとに 4 頂点ずつを書き出し、三角形ストリップの
//! インデックス列を構築する。元データへのアクセス（要素取得・色取得・
//! 列の巻き戻し等）は名前つきシーム（トレイト）として明示する。

/// 3 成分ベクトル。
pub type Vec3f = [f32; 3];

/// 浮動小数を整数へ変換する（切り捨て）。
fn float_to_int(value: f32) -> i32 {
    value as i32
}

/// RGBA 色を ARGB の 32 ビット値へ詰める。
fn pack_color(color: [f32; 4]) -> u32 {
    let a = float_to_int(color[3] * 255.0) as u32;
    let r = float_to_int(color[0] * 255.0) as u32;
    let g = float_to_int(color[1] * 255.0) as u32;
    let b = float_to_int(color[2] * 255.0) as u32;
    (a << 24) | (r << 16) | (g << 8) | b
}

/// 書き出される頂点 1 個。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshVertex {
    /// 位置。
    pub pos: Vec3f,
    /// 法線。
    pub normal: Vec3f,
    /// 詰めた色。
    pub color: u32,
    /// テクスチャ座標 u（行内の縦位置）。
    pub u: f32,
    /// テクスチャ座標 v。
    pub v: f32,
    /// 追加成分 w（アルファ行列がある場合はその値、なければ -1）。
    pub w: f32,
}

/// ストリップ元データのシーム。
pub trait StripSource {
    /// 行数。
    fn rows(&self) -> u16;
    /// 行ごとのパス数。
    fn pass_count(&mut self, row: u16) -> u16;
    /// 行開始前の副作用呼び出し（シーム）。
    fn prepare_row(&mut self);
    /// 行の縦ステップ（2 回呼ばれ、2 回目の戻り値が使われる）。
    fn v_step(&mut self, row: u16) -> f32;
    /// 行の開始列。
    fn strip_start(&self, row: u16) -> u16;
    /// 列の巻き戻し。
    fn wrap_column(&self, row: u16, column: u16) -> u16;
    /// 要素の位置 4 点。
    fn element_positions(&self, row: u16, column: u16) -> [Vec3f; 4];
    /// 要素の法線 2 本。
    fn element_normals(&self, row: u16, column: u16) -> [Vec3f; 2];
    /// 粒子の色。
    fn particle_color(&self, row: u16, column: u16) -> [f32; 4];
    /// アルファ行列（行ごとの値）。なければ `None`。
    fn alphas(&self) -> Option<&[f32]>;
}

/// 構築結果。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MeshOutput {
    /// 頂点列。
    pub vertices: Vec<MeshVertex>,
    /// インデックス列。
    pub indices: Vec<u16>,
    /// 頂点総数（出力値）。
    pub total_vertices: u32,
    /// インデックス総数（出力値 = 追加分＋頂点総数）。
    pub total_indices: u32,
}

/// ストリップを構築する。
///
/// 行ごとに: パス数が 2 以上なら、2 行目以降は継ぎ目インデックス 2 個を
/// 追加する。行内では 4 頂点を書き出し（法線は前半 2 頂点が 1 本目、
/// 後半 2 頂点が 2 本目）、縦座標をステップずつ進め、インデックスを
/// 2 個ずつ追加する。行の終わりに末尾インデックス 2 個と、
/// パス数ぶんの 2 個組インデックスを追加する。
pub fn build_mesh_strips(source: &mut dyn StripSource) -> MeshOutput {
    let alphas: Option<Vec<f32>> = source.alphas().map(|a| a.to_vec());
    let mut out = MeshOutput::default();
    let mut ui_verts: u32 = 0;
    let mut ui_extra: u32 = 0;
    let mut ui_index: u32 = 0;
    let mut effect_flag = false;
    for row in 0..source.rows() {
        let pass_count = source.pass_count(row);
        if pass_count >= 2 {
            if effect_flag {
                out.indices.push((ui_index - 1) as u16);
                out.indices.push(ui_index as u16);
                ui_extra += 2;
            } else {
                effect_flag = true;
            }
            source.prepare_row();
            let _ = source.v_step(row);
            let mut f_v = 0.0f32;
            let f_step = source.v_step(row);
            let mut us_base = (ui_index + 2) as u16;
            let mut us_col = source.strip_start(row);
            for _ in 0..pass_count {
                ui_verts += 4;
                let positions = source.element_positions(row, us_col);
                let normals = source.element_normals(row, us_col);
                let color = pack_color(source.particle_color(row, us_col));
                let f_w = match &alphas {
                    Some(values) => values[row as usize],
                    None => -1.0,
                };
                let specs = [
                    (positions[0], normals[0], 0.0),
                    (positions[1], normals[0], 1.0),
                    (positions[2], normals[1], 0.0),
                    (positions[3], normals[1], 1.0),
                ];
                for (pos, normal, v) in specs {
                    out.vertices.push(MeshVertex {
                        pos,
                        normal,
                        color,
                        u: f_v,
                        v,
                        w: f_w,
                    });
                }
                f_v += f_step;
                out.indices.push(ui_index as u16);
                ui_index += 1;
                out.indices.push(ui_index as u16);
                ui_index += 3;
                us_col = source.wrap_column(row, us_col + 1);
            }
            ui_extra += 2;
            out.indices.push((ui_index - 3) as u16);
            out.indices.push(us_base);
            for _ in 0..pass_count {
                out.indices.push(us_base);
                out.indices.push(us_base + 1);
                us_base += 4;
            }
        }
    }
    out.total_vertices = ui_verts;
    out.total_indices = ui_extra + ui_verts;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeSource {
        alphas: Option<Vec<f32>>,
    }

    impl StripSource for FakeSource {
        fn rows(&self) -> u16 {
            2
        }
        fn pass_count(&mut self, _row: u16) -> u16 {
            2
        }
        fn prepare_row(&mut self) {}
        fn v_step(&mut self, _row: u16) -> f32 {
            0.25
        }
        fn strip_start(&self, _row: u16) -> u16 {
            0
        }
        fn wrap_column(&self, _row: u16, column: u16) -> u16 {
            column % 2
        }
        fn element_positions(&self, _row: u16, column: u16) -> [Vec3f; 4] {
            let base = column as f32;
            [
                [base, 0.0, 0.0],
                [base, 1.0, 0.0],
                [base, 2.0, 0.0],
                [base, 3.0, 0.0],
            ]
        }
        fn element_normals(&self, _row: u16, _column: u16) -> [Vec3f; 2] {
            [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0]]
        }
        fn particle_color(&self, _row: u16, _column: u16) -> [f32; 4] {
            [1.0, 1.0, 1.0, 1.0]
        }
        fn alphas(&self) -> Option<&[f32]> {
            self.alphas.as_deref()
        }
    }

    #[test]
    fn two_rows_build_expected_indices() {
        let mut source = FakeSource { alphas: None };
        let out = build_mesh_strips(&mut source);
        assert_eq!(out.vertices.len(), 16);
        assert_eq!(out.total_vertices, 16);
        // 追加分: 1 行目の末尾 2 + 2 行目の継ぎ目 2 + 末尾 2 = 6
        assert_eq!(out.total_indices, 6 + 16);
        // 1 行目: [0,1, 1(base=2へ向け末尾), ...] の順序を確認する
        assert_eq!(out.indices[0], 0);
        assert_eq!(out.indices[1], 1);
        assert_eq!(out.indices[2], 4);
        assert_eq!(out.indices[3], 5);
        // 行末: (uiIndex-3)=5, usBase=2、その後 (2,3),(6,7)
        assert_eq!(out.indices[4], 5);
        assert_eq!(out.indices[5], 2);
        assert_eq!(out.indices[6], 2);
        assert_eq!(out.indices[7], 3);
        assert_eq!(out.indices[8], 6);
        assert_eq!(out.indices[9], 7);
        // アルファなしでは w = -1
        assert_eq!(out.vertices[0].w, -1.0);
        // 縦座標は 0, 0, 0.25, 0.25...（要素ごとに進む）
        assert_eq!(out.vertices[0].u, 0.0);
        assert_eq!(out.vertices[4].u, 0.25);
    }

    #[test]
    fn alphas_supply_w_component() {
        let mut source = FakeSource {
            alphas: Some(vec![0.5, 0.75]),
        };
        let out = build_mesh_strips(&mut source);
        assert_eq!(out.vertices[0].w, 0.5);
        assert_eq!(out.vertices[8].w, 0.75);
    }
}
