//! 単純メッシュ形状の三角形走査・材料 ID 書込みと、MOPP 端末除去修飾子の
//! ビット判定・パック値追加・対象 AABB 集約の下書き。
//!
//! 退化三角形判定や形状取得など外部依存は名前つきシームとして分離し、
//! 走査・書込み・集約の計算順序は台帳トレースどおりに再現する。

/// 頂点座標（4 成分）。
pub type Vertex = [f32; 4];

/// 三角形の頂点インデックス組。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriangleIndices {
    /// 第 1 頂点。
    pub point_a: u32,
    /// 第 2 頂点。
    pub point_b: u32,
    /// 第 3 頂点。
    pub third: u32,
    /// 溶接情報。
    pub welding_info: u32,
}

/// 退化三角形判定のシーム。閾値を用いた判定結果を返す。
pub trait DegenerateCheck {
    /// 3 頂点が退化しているか。
    fn is_degenerate(&self, a: Vertex, b: Vertex, c: Vertex) -> bool;
}

/// 退化していない最初の三角形のインデックスを探す。無ければ -1。
pub fn find_first_non_degenerate(
    vertices: &[Vertex],
    triangles: &[TriangleIndices],
    check: &dyn DegenerateCheck,
) -> i32 {
    for i in 0..triangles.len() {
        let t = &triangles[i];
        if !check.is_degenerate(
            vertices[t.point_a as usize],
            vertices[t.point_b as usize],
            vertices[t.third as usize],
        ) {
            return i as i32;
        }
    }
    -1
}

/// 前キーの次の位置から退化していない三角形を探す。無ければ u32 の最大値。
pub fn find_next_non_degenerate(
    vertices: &[Vertex],
    triangles: &[TriangleIndices],
    old_key: u32,
    check: &dyn DegenerateCheck,
) -> u32 {
    let mut i = old_key as i32 + 1;
    while (i as usize) < triangles.len() {
        let t = &triangles[i as usize];
        if !check.is_degenerate(
            vertices[t.point_a as usize],
            vertices[t.point_b as usize],
            vertices[t.third as usize],
        ) {
            return i as u32;
        }
        i += 1;
    }
    0xffff_ffff
}

/// 材料 ID の書込み。単語配列の (index*4+3) 番目の単語の下位 16 ビットへ書く。
pub fn write_material_id(words: &mut [u32], index: i32, value: u16) {
    let slot = (index * 4 + 3) as usize;
    words[slot] = (words[slot] & 0xffff_0000) | value as u32;
}

/// 単一バイト値の保持セッター。
#[derive(Clone, Copy, Debug, Default)]
pub struct ByteValueHolder {
    /// 保持値。
    pub value: u8,
}

impl ByteValueHolder {
    /// 引数をそのまま保持する。
    pub fn set_value(&mut self, arg: u8) {
        self.value = arg;
    }
}

/// 三角形形状のシーム。頂点設定を受け付ける。
pub trait TriangleShapeOut {
    /// 頂点を設定する。
    fn set_vertex(&mut self, slot: usize, v: Vertex);
}

/// 三角形形状の構成材料。
pub struct TriangleShapeData {
    /// 球半径。
    pub sphere_radius: f32,
    /// 溶接情報。
    pub welding_info: u32,
    /// 溶接種別。
    pub welding_type: u32,
    /// 設定された頂点。
    pub vertices: [Vertex; 3],
}

impl TriangleShapeOut for TriangleShapeData {
    fn set_vertex(&mut self, slot: usize, v: Vertex) {
        self.vertices[slot] = v;
    }
}

/// キーに対応する三角形形状を構成する。頂点は A、B、第 3 の順に設定する。
pub fn build_triangle_shape(
    sphere_radius: f32,
    triangles: &[TriangleIndices],
    vertices: &[Vertex],
    key: u32,
) -> TriangleShapeData {
    let t = &triangles[key as usize];
    let mut shape = TriangleShapeData {
        sphere_radius,
        welding_info: t.welding_info,
        welding_type: 0,
        vertices: [[0.0; 4]; 3],
    };
    shape.set_vertex(0, vertices[t.point_a as usize]);
    shape.set_vertex(1, vertices[t.point_b as usize]);
    shape.set_vertex(2, vertices[t.third as usize]);
    shape
}

/// 統計収集のシーム。
pub trait StatsCollector {
    /// 配列項目を追加する。
    fn add_array(&mut self, name: &str, kind: u32, count: usize);
    /// 基底側の統計収集を行う。
    fn collect_base(&mut self);
}

/// メッシュ形状の統計を収集する。頂点、三角形、材料 ID の順に追加し、
/// 最後に基底収集を行う。
pub fn collect_mesh_stats(
    collector: &mut dyn StatsCollector,
    vertex_count: usize,
    triangle_count: usize,
    material_count: usize,
) {
    collector.add_array("Vertices", 3, vertex_count);
    collector.add_array("Triangles", 3, triangle_count);
    collector.add_array("MaterialIds", 3, material_count);
    collector.collect_base();
}

/// 端末 ID 一覧のシーム。
pub trait IdIndex {
    /// ID の位置。無ければ負値。
    fn index_of(&self, id: u32) -> i32;
}

/// 端末が除去対象かどうか。一覧に含まれれば真。
pub fn is_terminal_removed(ids: &dyn IdIndex, id: u32) -> bool {
    ids.index_of(id) >= 0
}

/// パック値の 1 要素。下位は常に 0、上位に値を入れる。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PackedEntry {
    /// 下位値。
    pub lo: i32,
    /// 上位値。
    pub hi: i32,
}

/// パック値配列。容量不足時は成長シームを呼ぶ。
pub struct PackedArray {
    /// 要素列。
    pub entries: Vec<PackedEntry>,
    /// 容量マスク済み値（下位 30 ビットが容量を表す）。
    pub capacity_word: u32,
}

impl PackedArray {
    /// 論理要素数。
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    /// 空かどうか。
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// パック値を追加する。要素数が容量（容量ワード下位 30 ビット）と等しい
/// 場合に成長シームを呼び、その後に lo=0、hi=value の要素を追加する。
pub fn append_packed_value(arr: &mut PackedArray, value: i32, grow: &mut dyn FnMut(&mut PackedArray)) {
    if arr.entries.len() as i32 == (arr.capacity_word & 0x3fff_ffff) as i32 {
        grow(arr);
    }
    arr.entries.push(PackedEntry { lo: 0, hi: value });
}

/// ビット集合のシーム。
pub trait BitSetView {
    /// ビットを取得する。
    fn get(&self, index: i32) -> bool;
}

/// ビットがクリアされているか。取得結果の否定を返す。
pub fn is_bit_clear(bits: &dyn BitSetView, index: i32) -> bool {
    !bits.get(index)
}

/// 一時オブジェクト構築のシーム。3 引数を受け取る。
pub trait TemporaryBuilder {
    /// 一時オブジェクトを構築する。
    fn build_temporary(&mut self, a: i32, b: i32, c: i32);
}

/// 一時オブジェクトを構築する。内部で一時領域を作り構築関数を呼ぶ写し。
pub fn construct_temporary_object(builder: &mut dyn TemporaryBuilder, a: i32, b: i32, c: i32) {
    builder.build_temporary(a, b, c);
}

/// 修飾子のコンストラクタ写し。文脈値を保持領域へ入れ、一時構築を行い、
/// その後保持領域を 0 に戻す。
pub struct ModifierCtorState {
    /// オフセット 0x0C 相当の保持値。
    pub context_slot: usize,
}

impl ModifierCtorState {
    /// 構築手順。文脈を保持し、構築シームを呼び、保持を 0 に戻す。
    pub fn construct(
        &mut self,
        first: usize,
        second: usize,
        context: usize,
        build: &mut dyn FnMut(usize, usize, &mut ModifierCtorState),
    ) {
        self.context_slot = context;
        build(first, second, self);
        self.context_slot = 0;
    }
}

/// AABB（最小・最大コーナー）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    /// 最小コーナー。
    pub min: Vertex,
    /// 最大コーナー。
    pub max: Vertex,
}

/// 形状の AABB 取得シーム。
pub trait ShapeAabbSource {
    /// キーに対応する形状の AABB を返す。無ければ None。
    fn aabb_for_key(&self, key: u32) -> Option<Aabb>;
}

/// 除去対象形状群の AABB を集約し、一時構築シームへ渡す対象範囲を求める。
/// 対象が空なら何もしない。最初の形状で初期化し、残りは最小の最小化・
/// 最大の最大化で合成する。
pub fn aggregate_removal_aabb(
    source: &dyn ShapeAabbSource,
    keys: &[u32],
) -> Option<Aabb> {
    if keys.is_empty() {
        return None;
    }
    let mut acc = source.aabb_for_key(keys[0])?;
    for &k in &keys[1..] {
        if let Some(next) = source.aabb_for_key(k) {
            let mut out = acc;
            for c in 0..4 {
                out.min[c] = out.min[c].min(next.min[c]);
                out.max[c] = out.max[c].max(next.max[c]);
            }
            acc = out;
        }
    }
    Some(acc)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct NeverDegenerate;
    impl DegenerateCheck for NeverDegenerate {
        fn is_degenerate(&self, _a: Vertex, _b: Vertex, _c: Vertex) -> bool {
            false
        }
    }
    struct AlwaysDegenerate;
    impl DegenerateCheck for AlwaysDegenerate {
        fn is_degenerate(&self, _a: Vertex, _b: Vertex, _c: Vertex) -> bool {
            true
        }
    }

    fn tris() -> Vec<TriangleIndices> {
        vec![
            TriangleIndices { point_a: 0, point_b: 1, third: 2, welding_info: 0 },
            TriangleIndices { point_a: 0, point_b: 1, third: 2, welding_info: 0 },
        ]
    }
    fn verts() -> Vec<Vertex> {
        vec![[0.0; 4], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]]
    }

    #[test]
    fn search_first_and_next() {
        assert_eq!(find_first_non_degenerate(&verts(), &tris(), &NeverDegenerate), 0);
        assert_eq!(find_first_non_degenerate(&verts(), &tris(), &AlwaysDegenerate), -1);
        assert_eq!(find_next_non_degenerate(&verts(), &tris(), 0, &NeverDegenerate), 1);
        assert_eq!(find_next_non_degenerate(&verts(), &tris(), 1, &NeverDegenerate), 0xffff_ffff);
    }

    #[test]
    fn packed_append_and_bit_clear() {
        let mut arr = PackedArray { entries: Vec::new(), capacity_word: 0 };
        let mut grew = 0;
        append_packed_value(&mut arr, 42, &mut |a| {
            grew += 1;
            a.capacity_word = 16;
        });
        assert_eq!(grew, 1);
        assert_eq!(arr.entries[0], PackedEntry { lo: 0, hi: 42 });
        struct Bits;
        impl BitSetView for Bits {
            fn get(&self, _i: i32) -> bool {
                false
            }
        }
        assert!(is_bit_clear(&Bits, 3));
    }

    #[test]
    fn material_write() {
        let mut words = [0u32; 8];
        write_material_id(&mut words, 1, 0x1234);
        assert_eq!(words[7], 0x1234);
    }
}
