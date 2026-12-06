//! # 三角形ストリップ／形状の生成と描画ディスパッチ
//!
//! 三角形ストリップの生成印、レンダラ状態に応じた描画ディスパッチ、
//! 三角形頂点の取得、三角形形状の生成を扱う。レンダラと仮想テーブル
//! 呼び出しは名前つきシームとして分離し、状態判定と添字計算を再現する。

/// 3次元頂点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vertex3 {
    /// X 成分。
    pub x: f32,
    /// Y 成分。
    pub y: f32,
    /// Z 成分。
    pub z: f32,
}

/// 三角形ストリップ。生成時は種別印のみが設定される。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriStrips {
    /// 種別印が設定済みか（仮想テーブル設定相当）。
    pub kind_set: bool,
}

/// 三角形ストリップを生成する。種別印を設定した状態で返す。
pub fn create_tri_strips() -> TriStrips {
    TriStrips { kind_set: true }
}

/// レンダラの状態モデル。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RendererState {
    /// レンダラ状態値（オフセット 0x200 相当）。
    pub state: i32,
    /// レンダラフラグ（オフセット 0x208 相当、1 のとき有効）。
    pub flag: u8,
}

/// 描画ディスパッチのシーム。
pub trait RenderDispatchSeams {
    /// 基底の描画前処理を行う。
    fn base_render(&mut self, object: u32);
    /// レンダラの仮想スロットを呼ぶ（スロット番号指定）。
    fn call_renderer_slot(&mut self, slot: usize, object: u32);
}

/// ストリップ描画のディスパッチその1。
///
/// 基底処理の後、レンダラ状態が 1 または 2 で、フラグが 1 の場合のみ
/// スロット108を呼ぶ。
pub fn render_tri_strips_a(
    seams: &mut dyn RenderDispatchSeams,
    renderer: &RendererState,
    object: u32,
) {
    seams.base_render(object);
    if (renderer.state == 1 || renderer.state == 2) && renderer.flag == 1 {
        seams.call_renderer_slot(108, object);
    }
}

/// ストリップ描画のディスパッチその2。
///
/// 基底処理の後、レンダラ状態が 1 または 2 で、フラグが 1 の場合のみ
/// スロット110を呼ぶ。
pub fn render_tri_strips_b(
    seams: &mut dyn RenderDispatchSeams,
    renderer: &RendererState,
    object: u32,
) {
    seams.base_render(object);
    if (renderer.state == 1 || renderer.state == 2) && renderer.flag == 1 {
        seams.call_renderer_slot(110, object);
    }
}

/// 形状描画のディスパッチその1。
///
/// 基底処理の後、レンダラ状態が 1 または 2 で、フラグが 1 の場合のみ
/// スロット107を呼ぶ。
pub fn render_tri_shape_a(
    seams: &mut dyn RenderDispatchSeams,
    renderer: &RendererState,
    object: u32,
) {
    seams.base_render(object);
    if (renderer.state == 1 || renderer.state == 2) && renderer.flag == 1 {
        seams.call_renderer_slot(107, object);
    }
}

/// 形状描画のディスパッチその2。
///
/// 基底処理の後、レンダラ状態が 1 または 2 で、フラグが 1 の場合のみ
/// スロット109（バイトオフセット 0x1b4 相当）を呼ぶ。
pub fn render_tri_shape_b(
    seams: &mut dyn RenderDispatchSeams,
    renderer: &RendererState,
    object: u32,
) {
    seams.base_render(object);
    if (renderer.state == 1 || renderer.state == 2) && renderer.flag == 1 {
        seams.call_renderer_slot(109, object);
    }
}

/// ストリップ用モデルデータ。
#[derive(Clone, Debug, Default)]
pub struct StripModelData {
    /// 頂点列。
    pub vertices: Vec<Vertex3>,
    /// 三角形ごとの頂点添字（3つ組）。
    pub triangle_indices: Vec<[u16; 3]>,
}

impl StripModelData {
    /// 三角形の頂点添字3つを取得する。
    pub fn triangle_vertex_indices(&self, triangle: u16) -> (u16, u16, u16) {
        let entry = self.triangle_indices[triangle as usize];
        (entry[0], entry[1], entry[2])
    }
}

/// ストリップから三角形の頂点3つを取得する。
///
/// モデルデータの頂点列と三角形添字を使い、3頂点への参照を返す。
pub fn get_strip_triangle_vertices<'a>(
    data: &'a StripModelData,
    triangle: u16,
) -> (&'a Vertex3, &'a Vertex3, &'a Vertex3) {
    let (i0, i1, i2) = data.triangle_vertex_indices(triangle);
    (
        &data.vertices[i0 as usize],
        &data.vertices[i1 as usize],
        &data.vertices[i2 as usize],
    )
}

/// 形状用モデルデータ。
#[derive(Clone, Debug, Default)]
pub struct ShapeModelData {
    /// 頂点列。
    pub vertices: Vec<Vertex3>,
    /// 三角形リスト（平坦な添字列）。
    pub triangle_list: Vec<u16>,
}

/// 形状から三角形の頂点3つを取得する。
///
/// 三角形添字×3 を開始位置として三角形リストを順に読み、対応する
/// 頂点への参照を返す。
pub fn get_shape_triangle_vertices<'a>(
    data: &'a ShapeModelData,
    triangle: u16,
) -> (&'a Vertex3, &'a Vertex3, &'a Vertex3) {
    let mut offset = triangle as usize * 3;
    let p0 = &data.vertices[data.triangle_list[offset] as usize];
    offset += 1;
    let p1 = &data.vertices[data.triangle_list[offset] as usize];
    offset += 1;
    let p2 = &data.vertices[data.triangle_list[offset] as usize];
    (p0, p1, p2)
}

/// 拡張三角形形状を生成する（生成シーム経由）。
pub fn create_tri_shape_x<Shape>(create: &mut dyn FnMut() -> Shape) -> Shape {
    create()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Seams {
        base: usize,
        slots: Vec<usize>,
    }

    impl RenderDispatchSeams for Seams {
        fn base_render(&mut self, _o: u32) { self.base += 1; }
        fn call_renderer_slot(&mut self, slot: usize, _o: u32) { self.slots.push(slot); }
    }

    #[test]
    fn dispatch_gates_on_state_and_flag() {
        let mut s = Seams::default();
        render_tri_strips_a(&mut s, &RendererState { state: 1, flag: 1 }, 5);
        assert_eq!(s.slots, vec![108]);
        render_tri_strips_a(&mut s, &RendererState { state: 3, flag: 1 }, 5);
        render_tri_strips_b(&mut s, &RendererState { state: 2, flag: 0 }, 5);
        assert_eq!(s.slots, vec![108]);
        render_tri_shape_b(&mut s, &RendererState { state: 2, flag: 1 }, 5);
        assert_eq!(s.slots, vec![108, 109]);
        assert_eq!(s.base, 4);
    }

    #[test]
    fn strip_triangle_vertices() {
        let data = StripModelData {
            vertices: vec![
                Vertex3 { x: 1.0, ..Default::default() },
                Vertex3 { x: 2.0, ..Default::default() },
                Vertex3 { x: 3.0, ..Default::default() },
            ],
            triangle_indices: vec![[2, 0, 1]],
        };
        let (a, b, c) = get_strip_triangle_vertices(&data, 0);
        assert_eq!((a.x, b.x, c.x), (3.0, 1.0, 2.0));
    }

    #[test]
    fn shape_triangle_vertices() {
        let data = ShapeModelData {
            vertices: vec![
                Vertex3 { x: 1.0, ..Default::default() },
                Vertex3 { x: 2.0, ..Default::default() },
                Vertex3 { x: 3.0, ..Default::default() },
            ],
            triangle_list: vec![1, 2, 0],
        };
        let (a, b, c) = get_shape_triangle_vertices(&data, 0);
        assert_eq!((a.x, b.x, c.x), (2.0, 3.0, 1.0));
    }
}
