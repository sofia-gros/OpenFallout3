//! B028 ドラフト: 画面要素データ (原典トレース準拠の下書き)。
//! 検証は後段フェーズで行う。本モジュールは合格を主張しない。

/// ポリゴン 1 件 (頂点数、頂点オフセット、三角形数、三角形インデックスオフセット)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScreenPolygon {
    /// 頂点数。
    pub vertex_count: u16,
    /// 頂点オフセット。
    pub vertex_offset: u16,
    /// 三角形数。
    pub triangle_count: u16,
    /// 三角形インデックスオフセット。
    pub triangle_index_offset: u16,
}

/// 画面要素データのモデル。
#[derive(Clone, Debug)]
pub struct ScreenElementsData {
    /// ポリゴン配列。
    pub polygons: Vec<ScreenPolygon>,
    /// ポリゴンインデクサ (未使用は 0xffff)。
    pub p_indexer: Vec<u16>,
    /// ポリゴン最大数。
    pub max_p_quantity: u16,
    /// ポリゴン拡張単位。
    pub p_grow_by: u16,
    /// ポリゴン数。
    pub p_quantity: u16,
    /// 頂点配列。
    pub vertices: Vec<[f32; 3]>,
    /// 法線配列 (None は無し)。
    pub normals: Option<Vec<[f32; 3]>>,
    /// 色配列 (None は無し)。
    pub colors: Option<Vec<[f32; 4]>>,
    /// テクスチャ座標配列 (None は無し)。
    pub textures: Option<Vec<[f32; 2]>>,
    /// テクスチャ集合数 (低 1 ビットに保持)。
    pub texture_set_bits: u16,
    /// 頂点最大数。
    pub max_v_quantity: u16,
    /// 頂点拡張単位。
    pub v_grow_by: u16,
    /// 頂点総数。
    pub vertices_used: u16,
    /// 三角形総数。
    pub triangles_used: u16,
    /// 三角形リスト。
    pub tri_list: Vec<u16>,
    /// 三角形リスト長。
    pub tri_list_length: u32,
    /// インデックス最大数。
    pub max_i_quantity: u16,
    /// インデックス拡張単位。
    pub i_grow_by: u16,
    /// 形状初期化済みか。
    pub geometry_initialized: bool,
    /// 法線の元になるグローバル点 (負方向が既定法線)。
    pub normal_global: [f32; 3],
}

impl ScreenElementsData {
    /// コンストラクタ: 基底初期化の後、各最大数と拡張単位は
    /// 「引数が 0 より大ならその値、そうでなければ 1」(インデックス系は 3 倍 / 3)
    /// で決める。インデクサは 0xff で埋め、法線はグローバル点の負方向、
    /// テクスチャ集合数は低 1 ビットへ格納する。
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        want_normals: bool,
        want_colors: bool,
        num_texture_sets: u16,
        max_p: i32,
        p_grow: i32,
        max_v: i32,
        v_grow: i32,
        max_t: i32,
        t_grow: i32,
        normal_global: [f32; 3],
    ) -> Self {
        let max_p_quantity = if max_p > 0 { max_p as u16 } else { 1 };
        let max_v_quantity = if max_v > 0 { max_v as u16 } else { 1 };
        let neg = [-normal_global[0], -normal_global[1], -normal_global[2]];
        Self {
            polygons: vec![ScreenPolygon::default(); max_p_quantity as usize],
            p_indexer: vec![0xffff; max_p_quantity as usize],
            max_p_quantity,
            p_grow_by: if p_grow > 0 { p_grow as u16 } else { 1 },
            p_quantity: 0,
            vertices: vec![[0.0; 3]; max_v_quantity as usize],
            normals: if want_normals { Some(vec![neg; max_v_quantity as usize]) } else { None },
            colors: if want_colors { Some(vec![[0.0; 4]; max_v_quantity as usize]) } else { None },
            textures: if num_texture_sets > 0 {
                Some(vec![[0.0; 2]; max_v_quantity as usize * num_texture_sets as usize])
            } else {
                None
            },
            texture_set_bits: num_texture_sets & 1,
            max_v_quantity,
            v_grow_by: if v_grow > 0 { v_grow as u16 } else { 1 },
            vertices_used: 0,
            triangles_used: 0,
            tri_list: vec![0; if max_t > 0 { (3 * max_t) as usize } else { 3 }],
            tri_list_length: 0,
            max_i_quantity: if max_t > 0 { (3 * max_t) as u16 } else { 3 },
            i_grow_by: if t_grow > 0 { (3 * t_grow) as u16 } else { 3 },
            geometry_initialized: false,
            normal_global,
        }
    }

    /// 等価判定: 基底等価の後、7 つの数量フィールド、ポリゴン配列 memcmp、
    /// インデクサ memcmp の順に調べる。
    pub fn is_equal(&self, base_equal: bool, other: &ScreenElementsData) -> bool {
        if !base_equal {
            return false;
        }
        if self.max_p_quantity != other.max_p_quantity
            || self.p_grow_by != other.p_grow_by
            || self.p_quantity != other.p_quantity
            || self.max_v_quantity != other.max_v_quantity
            || self.v_grow_by != other.v_grow_by
            || self.max_i_quantity != other.max_i_quantity
            || self.i_grow_by != other.i_grow_by
        {
            return false;
        }
        let n = self.max_p_quantity as usize;
        if self.polygons[..n] != other.polygons[..n] {
            return false;
        }
        if self.p_indexer[..n] != other.p_indexer[..n] {
            return false;
        }
        true
    }

    /// ポリゴン追加: 頂点数 3 未満、または三角形数 > 0 でリストが無い場合は
    /// 0xffffffff。三角形数 0 は頂点数 - 2 に直す。ポリゴン枠、頂点枠、
    /// インデックス枠の順に拡張し、三角形リスト (与えられれば頂点オフセットを
    /// 加算、無ければ扇形) を書き、最後に更新通知 (引数 1) を呼んで
    /// インデクサ位置を返す。
    pub fn add_polygon(&mut self, vertex_count: u16, triangle_count_in: u16, tri_list: Option<&[u16]>, events: &mut Vec<String>) -> u32 {
        if vertex_count < 3 {
            return 0xffffffff;
        }
        if triangle_count_in > 0 && tri_list.is_none() {
            return 0xffffffff;
        }
        let triangle_count = if triangle_count_in == 0 { vertex_count - 2 } else { triangle_count_in };
        let mut polygon_index = self.p_quantity;
        self.p_quantity += 1;
        if self.p_quantity > self.max_p_quantity {
            let new_max = self.max_p_quantity + self.p_grow_by;
            self.polygons.resize(new_max as usize, ScreenPolygon::default());
            let old_max = self.max_p_quantity as usize;
            self.p_indexer.resize(new_max as usize, 0xffff);
            let _ = old_max;
            self.max_p_quantity = new_max;
        }
        let mut polygon = ScreenPolygon {
            vertex_count,
            vertex_offset: self.vertices_used,
            triangle_count,
            triangle_index_offset: 3 * self.triangles_used,
        };
        self.polygons[polygon_index as usize] = polygon;
        for i in 0..self.p_quantity as usize {
            if self.p_indexer[i] == 0xffff {
                self.p_indexer[i] = polygon_index;
                polygon_index = i as u16;
                break;
            }
        }
        self.vertices_used += polygon.vertex_count;
        let excess = self.vertices_used as i32 - self.max_v_quantity as i32;
        if excess > 0 {
            let z = excess as f32 / self.v_grow_by as f32;
            let grow_count = (z + 0.5) as u16;
            let new_max_v = (grow_count + 1) * self.v_grow_by + self.max_v_quantity;
            let old_max_v = self.max_v_quantity as usize;
            self.vertices.resize(new_max_v as usize, [0.0; 3]);
            if let Some(n) = self.normals.as_mut() {
                let neg = [-self.normal_global[0], -self.normal_global[1], -self.normal_global[2]];
                n.resize(new_max_v as usize, neg);
                for slot in n.iter_mut().skip(old_max_v) {
                    *slot = neg;
                }
            }
            if let Some(c) = self.colors.as_mut() {
                c.resize(new_max_v as usize, [0.0; 4]);
            }
            let set_count = (self.texture_set_bits & 1) as usize;
            if set_count > 0 {
                // トレースの複写は集合ごとに現在の頂点総数を刻みに使う (原文どおり)。
                let mut new_tex = vec![[0.0f32; 2]; set_count * new_max_v as usize];
                if let Some(old) = self.textures.as_ref() {
                    for i in 0..set_count {
                        let dst = i * self.vertices_used as usize;
                        let src = i * self.vertices_used as usize;
                        let cnt = old_max_v.min(old.len().saturating_sub(src));
                        new_tex[dst..dst + cnt].copy_from_slice(&old[src..src + cnt]);
                    }
                }
                self.textures = Some(new_tex);
            }
            self.max_v_quantity = new_max_v;
        }
        self.triangles_used += triangle_count;
        self.tri_list_length += 3 * triangle_count as u32;
        let idx = 3 * self.triangles_used as i32 - self.max_i_quantity as i32;
        if idx > 0 {
            let f = idx as f32 / self.i_grow_by as f32;
            let grow_count = (f + 0.5) as u16;
            let new_max_i = (grow_count + 1) * self.i_grow_by + self.max_i_quantity;
            self.tri_list.resize(new_max_i as usize, 0);
            self.max_i_quantity = new_max_i;
        }
        polygon = self.polygons[self.p_indexer[polygon_index as usize] as usize];
        let out_base = polygon.triangle_index_offset as usize;
        if let Some(list) = tri_list {
            for i in 0..3 * triangle_count as usize {
                self.tri_list[out_base + i] = list[i] + polygon.vertex_offset;
            }
        } else {
            let mut out = out_base;
            for i in 0..triangle_count {
                self.tri_list[out] = polygon.vertex_offset;
                self.tri_list[out + 1] = polygon.vertex_offset + i + 1;
                self.tri_list[out + 2] = i + polygon.vertex_offset + 2;
                out += 3;
            }
        }
        events.push("mark_dirty:1".to_string());
        polygon_index as u32
    }

    /// 矩形設定: 範囲外、未使用枠、頂点数 4 以外は false。
    /// 4 頂点を (左,上), (左,下), (右,下), (右,上) (z は全て 0) に書き、
    /// ダーティフラグ 1 を立て、初期化済みにして true。
    pub fn set_rectangle(&mut self, polygon_slot: i32, left: f32, top: f32, width: f32, height: f32, events: &mut Vec<String>) -> bool {
        if polygon_slot < 0 || polygon_slot >= self.max_p_quantity as i32 {
            return false;
        }
        let index = self.p_indexer[polygon_slot as usize];
        if index == 0xffff {
            return false;
        }
        let polygon = self.polygons[index as usize];
        if polygon.vertex_count != 4 {
            return false;
        }
        let mut i = polygon.vertex_offset as usize;
        let right = left + width;
        let bottom = top + height;
        self.vertices[i] = [left, top, 0.0];
        i += 1;
        self.vertices[i] = [left, bottom, 0.0];
        i += 1;
        self.vertices[i] = [right, bottom, 0.0];
        i += 1;
        self.vertices[i] = [right, top, 0.0];
        events.push("set_dirty_flags:1".to_string());
        self.geometry_initialized = true;
        true
    }

    /// 矩形テクスチャ範囲設定: テクスチャが有り、範囲内、未使用でなく、
    /// 頂点数 4 で集合インデックスが集合数未満なら 4 点を書き、
    /// ダーティフラグ 8 を立てて true。それ以外は false。
    pub fn set_rectangle_bounds(&mut self, polygon_slot: i32, texture_set: u16, left: f32, top: f32, right: f32, bottom: f32, events: &mut Vec<String>) -> bool {
        if self.textures.is_none() || polygon_slot < 0 || polygon_slot >= self.max_p_quantity as i32 {
            return false;
        }
        let index = self.p_indexer[polygon_slot as usize];
        if index == 0xffff {
            return false;
        }
        let polygon = self.polygons[index as usize];
        if polygon.vertex_count != 4 || texture_set >= (self.texture_set_bits & 1) {
            return false;
        }
        let base = texture_set as usize * self.max_v_quantity as usize + polygon.vertex_offset as usize;
        let tex = self.textures.as_mut().unwrap();
        tex[base] = [left, top];
        tex[base + 1] = [left, bottom];
        tex[base + 2] = [right, bottom];
        tex[base + 3] = [right, top];
        events.push("set_dirty_flags:8".to_string());
        true
    }

    /// 読み込み: 基底読み込みの後、最大ポリゴン数、ポリゴン配列、インデクサ、
    /// 拡張単位、数量、最大頂点数、頂点拡張、最大インデックス数、
    /// インデックス拡張の順に読む。
    pub fn load_binary(&mut self, values: &[u16], polygons: Vec<ScreenPolygon>, indexer: Vec<u16>, events: &mut Vec<String>) {
        events.push("base_load".to_string());
        self.max_p_quantity = values[0];
        self.polygons = polygons;
        self.p_indexer = indexer;
        self.p_grow_by = values[1];
        self.p_quantity = values[2];
        self.max_v_quantity = values[3];
        self.v_grow_by = values[4];
        self.max_i_quantity = values[5];
        self.i_grow_by = values[6];
    }

    /// 書き出し: 基底書き出しの後、読み込みと同じ順序で書く。
    pub fn write_to_stream(&self, events: &mut Vec<String>) {
        events.push("base_write".to_string());
        events.push(format!("write_u16:{}", self.max_p_quantity));
        events.push(format!("write_polygons:{}", self.max_p_quantity));
        events.push(format!("write_indexer:{}", self.max_p_quantity));
        events.push(format!("write_u16:{}", self.p_grow_by));
        events.push(format!("write_u16:{}", self.p_quantity));
        events.push(format!("write_u16:{}", self.max_v_quantity));
        events.push(format!("write_u16:{}", self.v_grow_by));
        events.push(format!("write_u16:{}", self.max_i_quantity));
        events.push(format!("write_u16:{}", self.i_grow_by));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make() -> ScreenElementsData {
        ScreenElementsData::new(true, false, 1, 2, 2, 8, 4, 4, 2, [0.0, 0.0, 1.0])
    }

    #[test]
    fn ctor_clamps_and_fills() {
        let d = ScreenElementsData::new(true, false, 0, 0, 0, 0, 0, 0, 0, [0.0, 1.0, 0.0]);
        assert_eq!((d.max_p_quantity, d.p_grow_by, d.max_v_quantity, d.max_i_quantity, d.i_grow_by), (1, 1, 1, 3, 3));
        assert_eq!(d.p_indexer, vec![0xffff]);
        assert_eq!(d.normals.unwrap()[0], [0.0, -1.0, 0.0]);
    }

    #[test]
    fn add_polygon_guards_and_fan() {
        let mut d = make();
        let mut ev = vec![];
        assert_eq!(d.add_polygon(2, 0, None, &mut ev), 0xffffffff);
        assert_eq!(d.add_polygon(4, 1, None, &mut ev), 0xffffffff);
        let idx = d.add_polygon(4, 0, None, &mut ev);
        assert_eq!(idx, 0);
        assert_eq!(&d.tri_list[..6], &[0, 1, 2, 0, 2, 3]);
        assert_eq!(ev, vec!["mark_dirty:1"]);
    }

    #[test]
    fn add_polygon_with_list_offsets() {
        let mut d = make();
        let mut ev = vec![];
        d.add_polygon(3, 1, Some(&[5, 6, 7]), &mut ev);
        assert_eq!(&d.tri_list[..3], &[5, 6, 7]);
        let idx = d.add_polygon(3, 1, Some(&[0, 1, 2]), &mut ev);
        assert_eq!(idx, 1);
        assert_eq!(&d.tri_list[3..6], &[3, 4, 5]);
    }

    #[test]
    fn set_rectangle_writes_corners() {
        let mut d = make();
        let mut ev = vec![];
        d.add_polygon(4, 0, None, &mut ev);
        assert!(d.set_rectangle(0, 1.0, 2.0, 10.0, 20.0, &mut ev));
        assert_eq!(d.vertices[0], [1.0, 2.0, 0.0]);
        assert_eq!(d.vertices[1], [1.0, 22.0, 0.0]);
        assert_eq!(d.vertices[2], [11.0, 22.0, 0.0]);
        assert_eq!(d.vertices[3], [11.0, 2.0, 0.0]);
        assert!(d.geometry_initialized);
        assert!(!d.set_rectangle(1, 0.0, 0.0, 1.0, 1.0, &mut ev));
    }

    #[test]
    fn set_rectangle_bounds_guards() {
        let mut d = make();
        let mut ev = vec![];
        d.add_polygon(4, 0, None, &mut ev);
        assert!(d.set_rectangle_bounds(0, 0, 0.0, 0.0, 1.0, 1.0, &mut ev));
        assert_eq!(d.textures.as_ref().unwrap()[2], [1.0, 1.0]);
        assert!(!d.set_rectangle_bounds(0, 1, 0.0, 0.0, 1.0, 1.0, &mut ev));
    }
}
