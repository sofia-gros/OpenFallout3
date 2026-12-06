//! B023 ドラフト: 材質色コントローラ (色取得・チャネル名・
//! 管理対象判定・読み込み・ノード構築と再初期化) の関数群。
//!
//! 各関数は原典の計算トレースをそのまま写す。未モデル化の
//! 被呼び出しは継ぎ目 (クロージャ引数) とする。

/// 色の取得元。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorSource {
    /// RGB 値。
    pub rgb: [f32; 3],
    /// 埋め込み色への参照 (なければ埋め込み先頭を使う)。
    pub color: Option<[f32; 3]>,
    /// 埋め込み色。
    pub embedded: [f32; 3],
}

/// 材質色コントローラの状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialColorState {
    /// モード (下位 3 ビットが種別)。
    pub mode: u32,
    /// 取得元。
    pub source: ColorSource,
    /// オブジェクトフラグ。
    pub object_flags: u32,
    /// チャネルフラグ (下位 3 ビットが種別)。
    pub channel_flags: u8,
}

impl MaterialColorState {
    /// 色の取得: 種別 0/1 は大域既定色ビット、種別 2 は取得元の RGB、
    /// 種別 3 は取得元の色 (なければ埋め込み) をビットのまま写す。
    pub fn get_color(&self, fallback_bits: [u32; 3], out: &mut [f32; 3]) {
        let mut red = 0.0f32;
        let mut green = 0.0f32;
        let mut blue = 0.0f32;
        match self.mode & 7 {
            0 | 1 => {
                red = f32::from_bits(fallback_bits[0]);
                green = f32::from_bits(fallback_bits[1]);
                blue = f32::from_bits(fallback_bits[2]);
            }
            2 => {
                red = self.source.rgb[0];
                green = self.source.rgb[1];
                blue = self.source.rgb[2];
            }
            3 => {
                let selected = self.source.color.unwrap_or(self.source.embedded);
                red = selected[0];
                green = selected[1];
                blue = selected[2];
            }
            _ => {}
        }
        out[0] = red;
        out[1] = green;
        out[2] = blue;
    }

    /// チャネル名: チャネルフラグの下位 3 ビットで選ぶ。
    /// 0=AMB、1=DIFF、2=SPEC、3=SELF_ILLUM、それ以外は無。
    pub fn channel_name(&self) -> Option<&'static str> {
        match self.channel_flags & 7 {
            0 => Some("AMB"),
            1 => Some("DIFF"),
            2 => Some("SPEC"),
            3 => Some("SELF_ILLUM"),
            _ => None,
        }
    }

    /// 管理対象判定: オブジェクトフラグの第 5 ビット。
    pub fn manager_controlled(&self) -> bool {
        (self.object_flags >> 5) & 1 == 1
    }

    /// 二進読み込み: 基底読み込みの継ぎ目を呼ぶ。
    pub fn load<BaseLoad>(&self, mut base_load: BaseLoad)
    where
        BaseLoad: FnMut(),
    {
        base_load();
    }
}

/// ノードの状態 (材質色コントローラの生成対象)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaterialNodeState {
    /// 表タグ。
    pub table_tag: u32,
    /// 浮動小数フィールド (オフセット 0xb0 相当)。
    pub field_b0: f32,
    /// 浮動小数フィールド (オフセット 0xb4 相当)。
    pub field_b4: f32,
    /// バイトフィールド (オフセット 0xac 相当)。
    pub byte_ac: u8,
    /// バイトフィールド (オフセット 0xad 相当)。
    pub byte_ad: u8,
}

/// ノードの表タグ。
pub const MATERIAL_NODE_TABLE_TAG: u32 = 1;

/// ノード構築: 基底を 0 で構築し、フィールドへ 100.0 と大域値を
/// 入れ、表タグを設定し、2 バイトを 0 にする。
pub fn construct_material_node(global_value: f32) -> MaterialNodeState {
    MaterialNodeState {
        table_tag: MATERIAL_NODE_TABLE_TAG,
        field_b0: global_value,
        field_b4: 100.0,
        byte_ac: 0,
        byte_ad: 0,
    }
}

/// ノードの破棄付き再初期化: フィールドと表タグと 2 バイトを
/// 構築時と同じ値へ戻し、後始末の継ぎ目を呼び、フラグの第 1
/// ビットがあれば解放継ぎ目へ (自分, 0xb8) を渡す。
pub fn reinitialize_material_node<Cleanup, Release>(
    node: &mut MaterialNodeState,
    global_value: f32,
    flags: i32,
    mut cleanup: Cleanup,
    mut release: Release,
) where
    Cleanup: FnMut(&MaterialNodeState),
    Release: FnMut(usize),
{
    node.field_b4 = 100.0;
    node.field_b0 = global_value;
    node.table_tag = MATERIAL_NODE_TABLE_TAG;
    node.byte_ad = 0;
    node.byte_ac = 0;
    cleanup(node);
    if flags & 1 != 0 {
        release(0xb8);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_color_modes() {
        let fallback = [0x3f800000, 0x40000000, 0x40400000];
        let mut state = MaterialColorState {
            mode: 0,
            source: ColorSource {
                rgb: [0.1, 0.2, 0.3],
                color: None,
                embedded: [0.7, 0.8, 0.9],
            },
            object_flags: 0,
            channel_flags: 0,
        };
        let mut out = [0.0; 3];
        state.get_color(fallback, &mut out);
        assert_eq!(out, [1.0, 2.0, 3.0]);
        state.mode = 2;
        state.get_color(fallback, &mut out);
        assert_eq!(out, [0.1, 0.2, 0.3]);
        state.mode = 3;
        state.get_color(fallback, &mut out);
        assert_eq!(out, [0.7, 0.8, 0.9]);
        state.source.color = Some([0.4, 0.5, 0.6]);
        state.get_color(fallback, &mut out);
        assert_eq!(out, [0.4, 0.5, 0.6]);
    }

    #[test]
    fn material_channel_and_flags() {
        let mut state = MaterialColorState {
            mode: 0,
            source: ColorSource {
                rgb: [0.0; 3],
                color: None,
                embedded: [0.0; 3],
            },
            object_flags: 0b100000,
            channel_flags: 3,
        };
        assert_eq!(state.channel_name(), Some("SELF_ILLUM"));
        state.channel_flags = 0;
        assert_eq!(state.channel_name(), Some("AMB"));
        state.channel_flags = 9;
        assert_eq!(state.channel_name(), Some("DIFF"));
        state.channel_flags = 5;
        assert_eq!(state.channel_name(), None);
        assert!(state.manager_controlled());
        state.object_flags = 0;
        assert!(!state.manager_controlled());
        let mut called = 0;
        state.load(|| called += 1);
        assert_eq!(called, 1);
    }

    #[test]
    fn material_node_lifecycle() {
        let node = construct_material_node(2.5);
        assert_eq!(node.field_b4, 100.0);
        assert_eq!(node.field_b0, 2.5);
        assert_eq!((node.byte_ac, node.byte_ad), (0, 0));
        let mut node = MaterialNodeState {
            table_tag: 0,
            field_b0: 0.0,
            field_b4: 0.0,
            byte_ac: 9,
            byte_ad: 9,
        };
        let mut released = Vec::new();
        let mut cleaned = 0;
        reinitialize_material_node(
            &mut node,
            3.5,
            1,
            |_| cleaned += 1,
            |size| released.push(size),
        );
        assert_eq!(node.field_b4, 100.0);
        assert_eq!(node.field_b0, 3.5);
        assert_eq!(cleaned, 1);
        assert_eq!(released, vec![0xb8]);
        let mut released2 = Vec::new();
        reinitialize_material_node(&mut node, 3.5, 0, |_| {}, |size| released2.push(size));
        assert!(released2.is_empty());
    }
}
