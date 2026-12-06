//! 粒子データ配列の操作（削除時の末尾詰め、描画順ソート、等価判定、保存ヘッダ）。
//! 根拠: 台帳要素トレース（粒子データ本体ファイルの各行）。
//! 計算トレース（条件評価順・反復順・代入順・定数）を一致対象とする。

/// 粒子データの配列群。存在しない配列は `None` で表す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticlesData {
    /// 頂点総数。
    pub vertex_count: u16,
    /// 有効粒子数。
    pub active: u16,
    /// 頂点位置。
    pub vertex: Vec<[f32; 3]>,
    /// 色（任意）。
    pub color: Option<Vec<[f32; 4]>>,
    /// 法線（任意）。
    pub normal: Option<Vec<[f32; 3]>>,
    /// 半径（任意）。
    pub radii: Option<Vec<f32>>,
    /// 大きさ（任意）。
    pub sizes: Option<Vec<f32>>,
    /// 回転（任意）。
    pub rotations: Option<Vec<[f32; 4]>>,
    /// 回転角（任意）。
    pub rotation_angles: Option<Vec<f32>>,
    /// 回転軸（任意）。
    pub rotation_axes: Option<Vec<[f32; 3]>>,
    /// テクスチャ番号（任意）。
    pub texture_indices: Option<Vec<u8>>,
    /// サブテクスチャずれの数。
    pub sub_texture_offset_count: u8,
    /// サブテクスチャずれ（任意）。
    pub sub_texture_offsets: Option<Vec<[f32; 4]>>,
}

impl ParticlesData {
    /// 粒子を削除する: 末尾を削除位置へコピーし有効数を 1 減らす。
    /// 任意配列は頂点→色→法線→半径→大きさ→回転→回転角→軸→番号の順。
    pub fn remove_particle(&mut self, index: u16) {
        let last = self.active - 1;
        if index != last {
            let (i, l) = (index as usize, last as usize);
            self.vertex[i] = self.vertex[l];
            if let Some(a) = &mut self.color { let v = a[l]; a[i] = v; }
            if let Some(a) = &mut self.normal { let v = a[l]; a[i] = v; }
            if let Some(a) = &mut self.radii { let v = a[l]; a[i] = v; }
            if let Some(a) = &mut self.sizes { let v = a[l]; a[i] = v; }
            if let Some(a) = &mut self.rotations { let v = a[l]; a[i] = v; }
            if let Some(a) = &mut self.rotation_angles { let v = a[l]; a[i] = v; }
            if let Some(a) = &mut self.rotation_axes { let v = a[l]; a[i] = v; }
            if let Some(a) = &mut self.texture_indices { let v = a[l]; a[i] = v; }
        }
        self.active -= 1;
    }

    /// 回転配列を差し替える（旧配列は破棄される）。
    pub fn set_rotations(&mut self, rotations: Option<Vec<[f32; 4]>>) {
        self.rotations = rotations;
    }

    /// 基底の等価判定（シーム）を前提に各配列をトレース順に比較する。
    pub fn particles_equal(&self, other: &Self, base_equal: bool) -> bool {
        if !base_equal { return false; }
        if self.radii.is_some() != other.radii.is_some() { return false; }
        if let Some(a) = &self.radii {
            for i in 0..self.vertex_count as usize {
                if a[i] != other.radii.as_ref().unwrap()[i] { return false; }
            }
        }
        if self.active != other.active { return false; }
        if self.sizes.is_some() != other.sizes.is_some() { return false; }
        if let Some(a) = &self.sizes {
            for i in 0..self.active as usize {
                if a[i] != other.sizes.as_ref().unwrap()[i] { return false; }
            }
        }
        if self.rotations.is_some() != other.rotations.is_some() { return false; }
        if let Some(a) = &self.rotations {
            for i in 0..self.active as usize {
                if a[i] != other.rotations.as_ref().unwrap()[i] { return false; }
            }
        }
        if let Some(a) = &self.rotation_angles {
            for i in 0..self.active as usize {
                if a[i] != other.rotation_angles.as_ref().unwrap()[i] { return false; }
            }
        }
        if let Some(a) = &self.rotation_axes {
            for i in 0..self.active as usize {
                if a[i] != other.rotation_axes.as_ref().unwrap()[i] { return false; }
            }
        }
        if let Some(a) = &self.texture_indices {
            for i in 0..self.active as usize {
                if a[i] != other.texture_indices.as_ref().unwrap()[i] { return false; }
            }
        }
        if let Some(a) = &self.sub_texture_offsets {
            for i in 0..self.sub_texture_offset_count as usize {
                if a[i] != other.sub_texture_offsets.as_ref().unwrap()[i] { return false; }
            }
        }
        true
    }

    /// 保存ヘッダの書出順序を (名前, 値) 列として返す（実書出はシーム）。
    pub fn save_header_fields(&self) -> Vec<(&'static str, u16)> {
        vec![
            ("has_radii", self.radii.is_some() as u16),
            ("active", self.active),
            ("has_sizes", self.sizes.is_some() as u16),
            ("has_rotations", self.rotations.is_some() as u16),
            ("has_rotation_angles", self.rotation_angles.is_some() as u16),
            ("has_rotation_axes", self.rotation_axes.is_some() as u16),
            ("has_texture_indices", self.texture_indices.is_some() as u16),
            ("sub_texture_offset_count", self.sub_texture_offset_count as u16),
        ]
    }

    /// 表示用文字列の項目名をトレース順に返す（文字列生成はシーム）。
    pub fn viewer_string_names(&self) -> Vec<&'static str> {
        vec![
            "particles_data", "m_pfRadii", "m_usActive", "m_pfSizes",
            "m_pkRotations", "m_pfRotationAngles", "m_pkRotationAxes",
            "m_pucTextureIndices", "m_ucSubTextureOffsetCount",
            "m_pkSubTextureOffsets",
        ]
    }
}

/// 描画順ソート用の索引と値。索引が無ければ頂点数ぶん確保する。
#[derive(Clone, Debug, Default)]
pub struct RenderOrder {
    /// 粒子索引（未確保なら空）。
    pub indices: Vec<u16>,
    /// ソート値（未確保なら空）。
    pub sort_values: Vec<f32>,
}

/// 視点フレームの 3 軸（各軸の y 成分だけを使う）。
#[derive(Clone, Copy, Debug, Default)]
pub struct ViewFrame {
    /// X 軸。
    pub axis_x: [f32; 3],
    /// Y 軸。
    pub axis_y: [f32; 3],
    /// Z 軸。
    pub axis_z: [f32; 3],
}

/// クイックソート本体: 左端を軸に、軸値以下を右から、軸値以上を左から詰め、
/// 軸位置で分割して左右を再帰する（トレースの比較・増減順そのまま）。
pub fn sort_render_order(indices: &mut [u16], values: &[f32], mut left: i32, mut right: i32) {
    let saved_left = left;
    let saved_right = right;
    let pivot_value_holder = indices[left as usize];
    let pivot_value = values[pivot_value_holder as usize];
    while left < right {
        while values[indices[right as usize] as usize] <= pivot_value && left < right {
            right -= 1;
        }
        if left != right {
            indices[left as usize] = indices[right as usize];
            left += 1;
        }
        while values[indices[left as usize] as usize] >= pivot_value && left < right {
            left += 1;
        }
        if left != right {
            indices[right as usize] = indices[left as usize];
            right -= 1;
        }
    }
    indices[left as usize] = pivot_value_holder;
    let pivot = left;
    if saved_left < pivot {
        sort_render_order(indices, values, saved_left, pivot - 1);
    }
    if saved_right > pivot {
        sort_render_order(indices, values, pivot + 1, saved_right);
    }
}

impl ParticlesData {
    /// 視点方向との内積でソート値を埋め、描画順を整える。
    /// 索引が無ければ頂点数ぶん確保し、0..有効数 を素の順で初期化する。
    /// 有効数が 1 より大きい場合だけ内積とソートを行う。
    pub fn prepare_render_order(&self, order: &mut RenderOrder, frame: &ViewFrame) {
        if order.indices.is_empty() {
            order.indices = vec![0; self.vertex_count as usize];
            order.sort_values = vec![0.0; self.vertex_count as usize];
        }
        for i in 0..self.active {
            order.indices[i as usize] = i;
        }
        if self.active > 1 {
            let dir = [frame.axis_x[1], frame.axis_y[1], frame.axis_z[1]];
            for i in 0..self.active as usize {
                let p = self.vertex[i];
                order.sort_values[i] = p[0] * dir[0] + p[1] * dir[1] + p[2] * dir[2];
            }
            sort_render_order(
                &mut order.indices,
                &order.sort_values.clone(),
                0,
                (self.active - 1) as i32,
            );
        }
    }
}

/// 所有ポインタの差し替えスロット（旧所有物は破棄される）。
#[derive(Clone, Debug, Default)]
pub struct PointerSlot<T> {
    /// 現在の所有物。
    pub current: Option<T>,
}

impl<T> PointerSlot<T> {
    /// 旧所有物を破棄して新しい所有物を入れる。
    pub fn set_pointer(&mut self, new: Option<T>) {
        self.current = new;
    }
}

/// 上限付き別名スロット: 個数は 0x10 で頭打ちにし、旧別名を解放して差し替える。
#[derive(Clone, Debug, Default)]
pub struct CappedAliasSlot<T> {
    /// 現在の別名対象。
    pub current: Option<T>,
    /// 個数（最大 0x10）。
    pub count: u8,
}

impl<T> CappedAliasSlot<T> {
    /// 個数を 0x10 で丸めてから、旧対象を破棄し新しい対象と個数を入れる。
    pub fn set_alias(&mut self, new: Option<T>, mut count: u8) {
        if count >= 0x10 {
            count = 0x10;
        }
        self.count = count;
        self.current = new;
    }
}

/// 粒子データの生成結果（生成直後の初期化済みフィールド）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatedParticlesData {
    /// 一貫性モード（生成直後は 0）。
    pub consistency: u8,
    /// ゼロ初期化される第 1 フィールド。
    pub field_a: u32,
    /// ゼロ初期化される第 2 フィールド。
    pub field_b: u32,
    /// ゼロ初期化される 6 要素ブロック。
    pub block: [u32; 6],
    /// ゼロ初期化される末尾フィールド。
    pub field_c: u32,
    /// ゼロ初期化される中間フィールド。
    pub field_d: u32,
    /// 最後にゼロ初期化されるフィールド。
    pub field_e: u32,
}

/// 粒子データを生成する（基底構築はシーム: `base_ok` が成功を表す）。
/// 成功時は各フィールドをトレース順に 0 で初期化し、一貫性を 0 にする。
pub fn create_particles_data(base_ok: bool) -> Option<CreatedParticlesData> {
    if !base_ok {
        return None;
    }
    Some(CreatedParticlesData::default())
}

/// 固定サイズ (0x70 バイト) の生成物。生成直後に印フィールドへ 1 を入れる。
#[derive(Clone, Debug, PartialEq)]
pub struct CreatedSizedObject {
    /// 確保サイズ。
    pub size: usize,
    /// 印フィールド（生成直後は 1）。
    pub mark: u32,
}

/// 0x70 バイト確保して印に 1 を入れた生成物を返す。
pub fn create_sized_object() -> CreatedSizedObject {
    CreatedSizedObject { size: 0x70, mark: 1 }
}

/// 読込時の値決定: 旧形式は単一値を全頂点へ、新形式は無ければ 1.0 で埋める。
pub fn load_fill_values(
    vertex_count: u16,
    old_format: bool,
    single_value: f32,
    has_elements: bool,
    elements: Option<&[f32]>,
) -> Vec<f32> {
    if old_format {
        return vec![single_value; vertex_count as usize];
    }
    if has_elements {
        if let Some(e) = elements {
            return e.to_vec();
        }
    }
    vec![1.0; vertex_count as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ParticlesData {
        ParticlesData {
            vertex_count: 3,
            active: 3,
            vertex: vec![[1.0, 0.0, 0.0], [2.0, 0.0, 0.0], [3.0, 0.0, 0.0]],
            radii: Some(vec![0.1, 0.2, 0.3]),
            sizes: Some(vec![1.0, 2.0, 3.0]),
            ..Default::default()
        }
    }

    #[test]
    fn remove_swaps_last_into_hole() {
        let mut d = sample();
        d.remove_particle(0);
        assert_eq!(d.active, 2);
        assert_eq!(d.vertex[0], [3.0, 0.0, 0.0]);
        assert_eq!(d.radii.as_ref().unwrap()[0], 0.3);
        assert_eq!(d.sizes.as_ref().unwrap()[0], 3.0);
    }

    #[test]
    fn remove_last_only_decrements() {
        let mut d = sample();
        d.remove_particle(2);
        assert_eq!(d.active, 2);
        assert_eq!(d.vertex[0], [1.0, 0.0, 0.0]);
    }

    #[test]
    fn sort_orders_by_value() {
        // 期待値はトレースの比較規則から独立に決めたリテラル。
        let mut idx = vec![0u16, 1, 2, 3];
        let vals = vec![4.0f32, 1.0, 3.0, 2.0];
        sort_render_order(&mut idx, &vals, 0, 3);
        // トレースの比較方向（右は軸値以下、左は軸値以上で進む）は降順になる。
        let sorted: Vec<f32> = idx.iter().map(|&i| vals[i as usize]).collect();
        assert_eq!(sorted, vec![4.0, 3.0, 2.0, 1.0]);
    }

    #[test]
    fn capped_alias_clamps_to_16() {
        let mut s: CappedAliasSlot<u32> = CappedAliasSlot::default();
        s.set_alias(Some(7), 0x25);
        assert_eq!(s.count, 0x10);
        assert_eq!(s.current, Some(7));
        s.set_alias(None, 3);
        assert_eq!(s.count, 3);
    }

    #[test]
    fn equality_detects_radii_presence_and_active() {
        let a = sample();
        let mut b = sample();
        assert!(a.particles_equal(&b, true));
        b.radii = None;
        assert!(!a.particles_equal(&b, true));
        let mut c = sample();
        c.active = 2;
        assert!(!a.particles_equal(&c, true));
        assert!(!a.particles_equal(&sample(), false));
    }

    #[test]
    fn create_helpers() {
        assert!(create_particles_data(false).is_none());
        assert_eq!(create_particles_data(true).unwrap().consistency, 0);
        let o = create_sized_object();
        assert_eq!((o.size, o.mark), (0x70, 1));
    }

    #[test]
    fn load_fill_defaults_to_one() {
        assert_eq!(load_fill_values(3, false, 9.0, false, None), vec![1.0, 1.0, 1.0]);
        assert_eq!(load_fill_values(2, true, 2.5, false, None), vec![2.5, 2.5]);
    }

    #[test]
    fn prepare_render_order_sorts_by_depth() {
        let mut d = sample();
        d.vertex = vec![[0.0, 1.0, 0.0], [0.0, 3.0, 0.0], [0.0, 2.0, 0.0]];
        let frame = ViewFrame { axis_x: [0.0, 0.0, 0.0], axis_y: [0.0, 1.0, 0.0], axis_z: [0.0, 0.0, 0.0] };
        let mut order = RenderOrder::default();
        d.prepare_render_order(&mut order, &frame);
        // 内積は 1,3,2。トレースのソートは値の降順に索引を並べる。
        let vals: Vec<f32> = order.indices[..3].iter().map(|&i| order.sort_values[i as usize]).collect();
        assert_eq!(vals, vec![3.0, 2.0, 1.0]);
    }
}
