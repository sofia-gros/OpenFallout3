//! B037 下書き: ピクセルライティングシェーダプロパティ群。
//!
//! テクスチャセット割り当て、フラグ伝播、レンダーパス種別選択、
//! ストリーム読み込み、アルファのクランプ、フェード距離のキー無効化を扱う。

/// テクスチャセット（6 行 x 容量、圧縮フラグ付き）。
#[derive(Debug, Clone, PartialEq)]
pub struct TextureSet {
    /// 6 行のテクスチャ識別子（None は空き）。
    pub textures: [Vec<Option<usize>>; 6],
    /// 容量（10 未満なら Grow シームで拡張）。
    pub capacity: u16,
    /// 要素数。
    pub element_count: u16,
    /// 行 1 の形式種別（圧縮判定用）。
    pub row1_format_types: Vec<Option<i32>>,
    /// CC フラグ列。
    pub cc_flags: Vec<bool>,
    /// C4 フラグ列。
    pub c4_flags: Vec<bool>,
}

impl TextureSet {
    /// 空のセットを作る。
    pub fn new(capacity: u16) -> Self {
        Self {
            textures: Default::default(),
            capacity,
            element_count: 0,
            row1_format_types: vec![None; capacity as usize],
            cc_flags: vec![false; capacity as usize],
            c4_flags: vec![false; capacity as usize],
        }
    }

    /// インデックスへテクスチャソースを割り当てる。
    /// `source` は行ごとのテクスチャ取得シーム（None はソースなし）。
    pub fn assign(&mut self, index: usize, source: Option<&dyn Fn(usize) -> Option<usize>>) {
        if self.capacity < 10 {
            // Grow シーム: 容量を 10 まで拡張する
            let new_cap = 10usize;
            for row in self.textures.iter_mut() {
                row.resize(new_cap, None);
            }
            self.row1_format_types.resize(new_cap, None);
            self.cc_flags.resize(new_cap, false);
            self.c4_flags.resize(new_cap, false);
            self.capacity = 10;
        }
        self.cc_flags[index] = false;
        self.c4_flags[index] = false;
        for i in 0..6 {
            let slot = source.and_then(|f| f(i));
            if self.textures[i].len() <= index {
                self.textures[i].resize(index + 1, None);
            }
            self.textures[i][index] = slot;
            if i == 1 {
                let format = self.row1_format_types.get(index).copied().flatten();
                if let Some(t) = format {
                    self.cc_flags[index] = t == 5 || t == 6 || t == 1;
                }
            }
        }
        let mut n = 0usize;
        while n < 9 {
            if self.textures[0].get(n).copied().flatten().is_none() {
                break;
            }
            n += 1;
        }
        self.element_count = if n > 0 { (n - 1) as u16 } else { 0 };
    }
}

/// シェーダフラグ伝播の対象ノード。
#[derive(Debug, Clone, PartialEq)]
pub enum ShaderFlagNode {
    /// ジオメトリ（シェーダ種別とフラグ群を持つ）。
    Geometry {
        /// シェーダ種別（7..=11 が対象）。
        shader_type: i32,
        /// フラグ 15。
        flag15: bool,
        /// フラグ 16。
        flag16: bool,
        /// フラグ 36。
        flag36: bool,
        /// 浮動小数値。
        float_value: f32,
        /// E4 整数値。
        value_e4: i32,
    },
    /// 子を持つノード。
    Node(Vec<ShaderFlagNode>),
    /// 対象外の葉。
    Other,
}

/// フラグ伝播: ジオメトリのシェーダ種別が 7..=11 のとき
/// flag15 / (flag15 && flag16) / (flag15 && flag36) を設定し、
/// 浮動小数を書き、flag16 が真なら E4 へ整数化して格納する。
/// ノードは子へ再帰する。
pub fn propagate_shader_flags(
    node: &mut ShaderFlagNode,
    flag15: bool,
    float_value: f32,
    flag16: bool,
    value_e4: f32,
    flag36: bool,
) {
    match node {
        ShaderFlagNode::Geometry { shader_type, flag15: f15, flag16: f16, flag36: f36, float_value: fv, value_e4: e4 } => {
            if *shader_type >= 7 && *shader_type <= 11 {
                *f15 = flag15;
                *f16 = flag15 && flag16;
                *f36 = flag15 && flag36;
                *fv = float_value;
                if flag16 {
                    *e4 = value_e4 as i32;
                }
            }
        }
        ShaderFlagNode::Node(children) => {
            for child in children.iter_mut() {
                if !matches!(child, ShaderFlagNode::Other) {
                    propagate_shader_flags(child, flag15, float_value, flag16, value_e4, flag36);
                }
            }
        }
        ShaderFlagNode::Other => {}
    }
}

/// レンダーパス ID の選択: 光沢フラグ (+0x20 の 0x20) と
/// 方向フラグ (+0x20 の 2) とアニメーション有無で 0x2d8..=0x2eb を選ぶ。
pub fn select_render_pass_id(flags_20: u32, flags_24: u32, has_animation: bool) -> u32 {
    let specular = flags_24 & 0x20 > 0;
    let base = if flags_20 & 2 > 0 {
        match (specular, has_animation) {
            (true, true) => 0x2eb,
            (true, false) => 0x2e5,
            (false, true) => 0x2df,
            (false, false) => 0x2d9,
        }
    } else {
        match (specular, has_animation) {
            (true, true) => 0x2ea,
            (true, false) => 0x2e4,
            (false, true) => 0x2de,
            (false, false) => 0x2d8,
        }
    };
    base
}

/// パス配列が返される条件: 浮動小数フィールド (+0xe0) が 0 以下であること。
/// 既存パス数が非ゼロなら追加しない。
pub fn render_pass_array_action(field_e0: f32, existing_count: i32) -> bool {
    if field_e0 > 0.0 {
        return false;
    }
    existing_count == 0
}

/// ストリームから読み込むプロパティ値群。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StreamedPropertyValues {
    /// 値 D8。
    pub value_d8: u32,
    /// バージョン 0x17 未満でのみ読み飛ばされる未使用バイト。
    pub unused_byte: Option<u8>,
    /// 値 E0。
    pub value_e0: u32,
    /// 値 E4。
    pub value_e4: u32,
    /// 値 E8。
    pub value_e8: u32,
    /// 値 EC。
    pub value_ec: u32,
}

/// バイナリ読み込みシーム。
pub trait BinaryReadSeam {
    /// u32 を 1 件読む。
    fn read_u32(&mut self) -> u32;
    /// u8 を 1 件読む。
    fn read_u8(&mut self) -> u8;
    /// リンク ID を登録する（第 2 系統の読み込み用）。
    fn link_id(&mut self, id: u32);
}

/// プロパティ値の読み込み順序: D8、(旧版のみ未使用バイト)、E0、E4、E8、EC。
pub fn load_property_values<S: BinaryReadSeam>(seam: &mut S, version: u32) -> StreamedPropertyValues {
    let value_d8 = seam.read_u32();
    let unused_byte = if version < 0x17 { Some(seam.read_u8()) } else { None };
    StreamedPropertyValues {
        value_d8,
        unused_byte,
        value_e0: seam.read_u32(),
        value_e4: seam.read_u32(),
        value_e8: seam.read_u32(),
        value_ec: seam.read_u32(),
    }
}

/// 第 2 系統の読み込み: D8 の後にリンク ID を登録し、E0..EC を読む。
pub fn load_property_values_linked<S: BinaryReadSeam>(
    seam: &mut S,
    link_target: u32,
) -> StreamedPropertyValues {
    let value_d8 = seam.read_u32();
    seam.link_id(link_target);
    StreamedPropertyValues {
        value_d8,
        unused_byte: None,
        value_e0: seam.read_u32(),
        value_e4: seam.read_u32(),
        value_e8: seam.read_u32(),
        value_ec: seam.read_u32(),
    }
}

/// アルファのクランプ: 負値は 0、上限は 1（閾値定数は共有定数シーム値）。
pub fn clamp_alpha(alpha: f32, lower_threshold: f32) -> f32 {
    let temp = if alpha < lower_threshold { 0.0 } else { alpha };
    temp.min(1.0)
}

/// フェード距離のしきい値跨ぎ判定（キー無効化条件）。
/// 前回距離と今回距離でしきい値を跨いだら true。
pub fn crossed_threshold(distance: f32, previous: f32, threshold: f32) -> bool {
    (distance < threshold && threshold <= previous)
        || (distance >= threshold && previous < threshold)
}

/// パス ID の後処理: 先頭 ID が対象なら減らす（件数 > 1 のとき）。
pub fn decrement_first_pass_id(ids: &mut [u32], is_target: &dyn Fn(u32) -> bool) {
    if ids.len() > 1 && is_target(ids[0]) {
        ids[0] -= 1;
    }
}

/// パス ID の後処理 2: ID が 0xfc / 0x102 の要素を減らし走査を打ち切る（件数 > 2）。
pub fn decrement_special_pass_ids(ids: &mut [u32]) {
    if ids.len() > 2 {
        for i in 0..ids.len() {
            let id = ids[i];
            if id == 0xfc || id == 0x102 {
                ids[i] -= 1;
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pass_id_table() {
        assert_eq!(select_render_pass_id(2, 0x20, true), 0x2eb);
        assert_eq!(select_render_pass_id(2, 0, false), 0x2d9);
        assert_eq!(select_render_pass_id(0, 0x20, false), 0x2e4);
        assert_eq!(select_render_pass_id(0, 0, false), 0x2d8);
    }

    #[test]
    fn clamp_and_cross() {
        assert_eq!(clamp_alpha(-1.0, 0.0), 0.0);
        assert_eq!(clamp_alpha(2.0, 0.0), 1.0);
        assert_eq!(clamp_alpha(0.5, 0.0), 0.5);
        assert!(crossed_threshold(5.0, 15.0, 10.0));
        assert!(!crossed_threshold(5.0, 6.0, 10.0));
    }

    struct Seq(Vec<u32>);
    impl BinaryReadSeam for Seq {
        fn read_u32(&mut self) -> u32 {
            self.0.remove(0)
        }
        fn read_u8(&mut self) -> u8 {
            0xaa
        }
        fn link_id(&mut self, _id: u32) {}
    }

    #[test]
    fn load_order_and_version() {
        let mut s = Seq(vec![1, 2, 3, 4, 5]);
        let v = load_property_values(&mut s, 0x10);
        assert_eq!(v.unused_byte, Some(0xaa));
        assert_eq!((v.value_d8, v.value_e0, v.value_ec), (1, 2, 5));
        let mut s = Seq(vec![1, 2, 3, 4, 5]);
        assert_eq!(load_property_values(&mut s, 0x17).unused_byte, None);
    }

    #[test]
    fn texture_assign_count() {
        let mut set = TextureSet::new(10);
        set.textures[0] = vec![Some(1), Some(2), None];
        set.assign(0, None);
        // row0[0] は assign で None に上書きされるため走査は即停止し 0
        assert_eq!(set.element_count, 0);
        assert!(!set.cc_flags[0]);
    }
}
