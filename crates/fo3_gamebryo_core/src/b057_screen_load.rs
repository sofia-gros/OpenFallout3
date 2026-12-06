//! 旧スクリーンスペース形状の保存・読込とカメラの下書き。
//!
//! バイト列の書き順・読み順と版数分岐を台帳トレースどおりに実装する。

use crate::b057_screen_space::{assign_core_pub, clear_collection, ElementCollection, GeomData, ScreenElement, ScreenPolygon};

/// バイト列ライタ（保存順序の観測用）。
#[derive(Default, Debug)]
pub struct ByteWriter {
    /// 書かれたバイト列。
    pub bytes: Vec<u8>,
}
impl ByteWriter {
    fn w_u8(&mut self, v: u8) {
        self.bytes.push(v);
    }
    fn w_u16(&mut self, v: u16) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    fn w_u32(&mut self, v: u32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    fn w_f32(&mut self, v: f32) {
        self.bytes.extend_from_slice(&v.to_le_bytes());
    }
    fn w_pt(&mut self, p: [f32; 2]) {
        self.w_f32(p[0]);
        self.w_f32(p[1]);
    }
    fn w_col(&mut self, c: [f32; 4]) {
        for v in c {
            self.w_f32(v);
        }
    }
}

/// 形状データを保存する。基本保存のあとフラグ、予備カウント、
/// 要素ごとのポリゴン数・頂点・色・頂点数・テクスチャの順に書く。
pub fn save_geom_data(w: &mut ByteWriter, d: &GeomData) {
    // 基本保存シームはバイトを書かない。
    w.w_u8(d.flag58);
    w.w_u32(d.count6a as u32);
    for i in 0..d.count6a as usize {
        let e = d.elements.get(i).and_then(|x| x.as_ref());
        let polys = e.map(|x| x.polygons).unwrap_or(0);
        w.w_u16(polys);
        if polys != 0 {
            let e = e.unwrap();
            w.w_u8(1);
            for j in 0..polys as usize {
                w.w_pt(e.vertex[j]);
            }
            w.w_u8(1);
            for j in 0..polys as usize {
                w.w_col(e.color[j]);
            }
            w.w_u16(e.vertices);
            if e.vertices != 0 {
                let total = polys as usize * e.vertices as usize;
                for t in e.texture.iter().take(total) {
                    w.w_pt(*t);
                }
            }
        }
    }
}

/// バイト列リーダ。
#[derive(Debug)]
pub struct ByteReader<'a> {
    /// 入力。
    pub data: &'a [u8],
    /// 位置。
    pub pos: usize,
}
impl<'a> ByteReader<'a> {
    /// 作る。
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn u8(&mut self) -> u8 {
        let v = self.data[self.pos];
        self.pos += 1;
        v
    }
    fn u16(&mut self) -> u16 {
        let v = u16::from_le_bytes([self.data[self.pos], self.data[self.pos + 1]]);
        self.pos += 2;
        v
    }
    fn u32(&mut self) -> u32 {
        let v = u32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        v
    }
    fn f32(&mut self) -> f32 {
        let v = f32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        v
    }
    fn pt(&mut self) -> [f32; 2] {
        [self.f32(), self.f32()]
    }
    fn col4(&mut self) -> [f32; 4] {
        [self.f32(), self.f32(), self.f32(), self.f32()]
    }
    fn col3(&mut self) -> [f32; 3] {
        [self.f32(), self.f32(), self.f32()]
    }
}

/// 読み込んだポリゴン。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadedPolygon {
    /// 頂点（3 成分色形式で読む）。
    pub vertices: Vec<[f32; 3]>,
    /// テクスチャ座標。
    pub texture: Option<Vec<[f32; 2]>>,
    /// 色。
    pub color: Option<Vec<[f32; 4]>>,
    /// 末尾で読んだリンク値。
    pub link_value: u32,
}

/// ポリゴンを読み込む。版数が古い場合は有無をポインタ値として読む。
pub fn load_polygon(r: &mut ByteReader, version: u32) -> LoadedPolygon {
    let n = r.u16();
    let mut vertices = Vec::new();
    for _ in 0..n {
        vertices.push(r.col3());
    }
    let has_tex = if version < 0x0401_0000 { r.u32() != 0 } else { r.u8() != 0 };
    let texture = if has_tex {
        let mut v = Vec::new();
        for _ in 0..n {
            v.push(r.pt());
        }
        Some(v)
    } else {
        None
    };
    let has_col = if version < 0x0401_0000 { r.u32() != 0 } else { r.u8() != 0 };
    let color = if has_col {
        let mut v = Vec::new();
        for _ in 0..n {
            v.push(r.col4());
        }
        Some(v)
    } else {
        None
    };
    let link_value = r.u32();
    LoadedPolygon { vertices, texture, color, link_value }
}

/// ポリゴンを保存する。頂点数、頂点、テクスチャ有無と中身、色有無と中身、
/// プロパティ数 7 と各リンク識別子の順に書く。
pub fn save_polygon(w: &mut ByteWriter, p: &ScreenPolygon, prop_ids: &[u32; 7]) {
    w.w_u16(p.vertices.len() as u16);
    for v in &p.vertices {
        w.w_pt(*v);
    }
    w.w_u8(p.texture.is_some() as u8);
    if let Some(t) = &p.texture {
        for v in t {
            w.w_pt(*v);
        }
    }
    w.w_u8(p.color.is_some() as u8);
    if let Some(c) = &p.color {
        for v in c {
            w.w_col(*v);
        }
    }
    w.w_u32(7);
    for id in prop_ids {
        w.w_u32(*id);
    }
}

/// 表示用文字列列へ項目を追加する。基本項目、型名、4 フィールド、
/// 7 プロパティの型名の順。
pub fn append_viewer_strings(
    rtti_name: &str,
    p: &ScreenPolygon,
    prop_rtti: &[&str; 7],
) -> Vec<String> {
    let mut out = vec!["<camera-path>".to_string(), rtti_name.to_string()];
    out.push(format!("m_usVertices = {}", p.vertices.len()));
    out.push("m_pkVertex".to_string());
    out.push("m_pkTexture".to_string());
    out.push("m_pkColor".to_string());
    for name in prop_rtti {
        out.push((*name).to_string());
    }
    out
}

/// 数列の複製先（複製シームは識別子をそのまま写す）。
pub fn clone_sequence_lists(
    a: &[Option<i32>],
    b: &[Option<i32>],
) -> (Vec<Option<i32>>, Vec<Option<i32>>) {
    (a.to_vec(), b.to_vec())
}

/// 読み込んだ形状要素（版数分岐つき読込用）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LoadedGeomElement {
    /// 頂点数。
    pub vertices: u16,
    /// 頂点列。
    pub points: Vec<[f32; 2]>,
    /// 色列。
    pub colors: Vec<[f32; 4]>,
    /// テクスチャ列。
    pub textures: Vec<[f32; 2]>,
    /// テクスチャ集合数。
    pub sets: u16,
}

/// 版数分岐つき形状読込の結果。
#[derive(Clone, Debug, Default)]
pub struct LoadedGeomData {
    /// フラグ。
    pub flag58: bool,
    /// 旧式カウント 1。
    pub count08: u16,
    /// その他の値。
    pub value40: u32,
    /// 旧式カウント 2。
    pub count44: u16,
    /// 旧式配列。
    pub legacy_array: Vec<u16>,
    /// 要素列。
    pub elements: Vec<LoadedGeomElement>,
    /// 基本読込シームの回数（旧式 / 新式）。
    pub base_reads: (usize, usize),
}

/// 形状データを版数に応じて読み込む中核。
/// 旧版では基本読込と追加フィールドを読み、新版では別基本読込を使う。
/// 要素は頂点数が非 0 のものだけ作る。
pub fn load_geom_data_versioned(r: &mut ByteReader, version: u32) -> LoadedGeomData {
    let mut out = LoadedGeomData::default();
    if version < 0x0a00_010f {
        out.base_reads.0 += 1;
    } else {
        out.base_reads.1 += 1;
    }
    out.flag58 = r.u8() != 0;
    if version < 0x0a00_010f {
        out.count08 = r.u16();
        out.value40 = r.u32();
    }
    if version < 0x0a00_010f {
        out.count44 = r.u16();
        if out.count44 > 0 {
            for _ in 0..out.count44 {
                out.legacy_array.push(r.u16());
            }
        }
    }
    let count = r.u32();
    if count != 0 {
        for _ in 0..count {
            let vertices = r.u16();
            if vertices != 0 {
                let has_points = r.u8() != 0;
                let points = if has_points {
                    (0..vertices).map(|_| r.pt()).collect()
                } else {
                    Vec::new()
                };
                let has_colors = r.u8() != 0;
                let colors = if has_colors {
                    (0..vertices).map(|_| r.col4()).collect()
                } else {
                    Vec::new()
                };
                let sets = r.u16();
                let textures = if sets != 0 {
                    (0..sets as usize * vertices as usize).map(|_| r.pt()).collect()
                } else {
                    Vec::new()
                };
                out.elements.push(LoadedGeomElement { vertices, points, colors, textures, sets });
            }
        }
    }
    out
}

/// カメラ（配列 2 本と汚れフラグを持つ）。
#[derive(Clone, Debug)]
pub struct ScreenCamera {
    /// オブジェクトポインタ配列。
    pub array_a: ElementCollection,
    /// 浮動小数値配列（要素コレクションで代用）。
    pub array_b: ElementCollection,
    /// ビューポート汚れフラグ。
    pub viewport_dirty: bool,
    /// ワールドデータ更新シーム回数。
    pub world_updates: usize,
    /// ワールド境界更新シーム回数。
    pub bound_updates: usize,
}

/// カメラを作る。両配列は容量・増加量 5 で始まり（ここでは空で表現）、
/// ビューポート汚れを立ててワールド更新を 1 回ずつ呼ぶ。
pub fn new_screen_camera() -> ScreenCamera {
    ScreenCamera {
        array_a: ElementCollection::default(),
        array_b: ElementCollection::default(),
        viewport_dirty: true,
        world_updates: 1,
        bound_updates: 1,
    }
}

/// カメラのリンク処理。各配列について元のサイズ分だけ自分自身の要素を
/// 追加してから全解放する。
pub fn link_camera_arrays(cam: &mut ScreenCamera) {
    for arr in [&mut cam.array_a, &mut cam.array_b] {
        let n = arr.size as usize;
        let snapshot: Vec<Option<ScreenElement>> =
            (0..n).map(|i| arr.data.get(i).cloned().flatten()).collect();
        for item in snapshot {
            let idx = arr.size as usize;
            assign_core_pub(arr, idx, item);
        }
        clear_collection(arr);
    }
}
