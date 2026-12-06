//! 変換補間器のデータ参照系 (G062 前半)。
use crate::b065_common::{EventLog, Vec3};

/// 無効値を表す float マーカー (-FLT_MAX)。
pub const INVALID_FLOAT: f32 = -3.4028235e38;
/// 開始時刻の初期値 (+FLT_MAX)。
pub const BEGIN_TIME_INIT: f32 = 3.4028235e38;

/// キー内容の種別。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyContent {
    /// 四元数
    Quaternion,
    /// 位置
    Position,
    /// なし
    None,
    /// 接線
    Tangent,
}

/// チャンネル番号からキー内容を返す。0=四元数、1=位置、2=なし、それ以外=接線。
pub fn key_content_for_channel(channel: u16) -> KeyContent {
    if channel == 0 {
        return KeyContent::Quaternion;
    }
    if channel == 1 {
        return KeyContent::Position;
    }
    if channel == 2 {
        return KeyContent::None;
    }
    KeyContent::Tangent
}

/// 変換データのモデル (オフセットはトレース由来: キー数 0x8/0xa/0xc、
/// キー配列 0x10/0x14/0x18、キー種別 0x20/0x24/0x28、要フラグ 0x1c/0x1d/0x1e)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransformDataModel {
    /// 位置キー数 (+0x8)
    pub num_pos_keys: u16,
    /// 回転キー数 (+0xa)
    pub num_rot_keys: u16,
    /// スケールキー数 (+0xc)
    pub num_scale_keys: u16,
    /// 位置キー配列トークン (+0x10)
    pub pos_key_array: usize,
    /// 回転キー配列トークン (+0x14)
    pub rot_key_array: usize,
    /// スケールキー配列トークン (+0x18)
    pub scale_key_array: usize,
    /// 位置要フラグ (+0x1c)
    pub pos_required: bool,
    /// 回転要フラグ (+0x1d)
    pub rot_required: bool,
    /// スケール要フラグ (+0x1e)
    pub scale_required: bool,
    /// 位置キー種別 (+0x20)
    pub pos_key_type: i32,
    /// 回転キー種別 (+0x24)
    pub rot_key_type: i32,
    /// スケールキー種別 (+0x28)
    pub scale_key_type: i32,
    /// スケールキー数 (u32 版、取得行用)
    pub scale_key_count: u32,
    /// スケールキー要素サイズ
    pub scale_key_size: u8,
}

/// 補間器モデル。データ参照は Option で保持する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransformInterpolatorModel {
    /// 変換データ (+0x2c)
    pub data: Option<TransformDataModel>,
    /// 既定変換の平行移動
    pub default_translate: Vec3,
    /// 既定変換の回転 y 成分 (無効判定に使う)
    pub default_rotate_y: f32,
    /// 既定変換のスケール
    pub default_scale: f32,
    /// 最終回転キー索引
    pub last_rotation_key_index: u16,
    /// 最終位置キー索引
    pub last_position_key_index: u16,
    /// 最終スケールキー索引
    pub last_scale_key_index: u16,
    /// ポーズ有効フラグ
    pub pose_valid: bool,
}

impl TransformInterpolatorModel {
    /// チャンネル別キー数。0→+0xa、1→+0x8、2→+0xc、データなし/その他→0。
    pub fn key_count(&self, channel: u16) -> u32 {
        if channel == 0 {
            if let Some(d) = &self.data {
                return d.num_rot_keys as u32;
            }
        } else if channel == 1 {
            if let Some(d) = &self.data {
                return d.num_pos_keys as u32;
            }
        } else if channel == 2 {
            if let Some(d) = &self.data {
                return d.num_scale_keys as u32;
            }
        }
        0
    }
    /// 索引別キー配列トークン。0→+0x14、1→+0x10、2→+0x18、なし→0。
    pub fn key_array(&self, index: i16) -> usize {
        if index == 0 {
            if let Some(d) = &self.data {
                return d.rot_key_array;
            }
        } else if index == 1 {
            if let Some(d) = &self.data {
                return d.pos_key_array;
            }
        } else if index == 2 {
            if let Some(d) = &self.data {
                return d.scale_key_array;
            }
        }
        0
    }
    /// 索引別キー種別。0→+0x24、1→+0x20、2→+0x28、なし→0。
    pub fn key_type(&self, index: i16) -> i32 {
        if index == 0 {
            if let Some(d) = &self.data {
                return d.rot_key_type;
            }
        } else if index == 1 {
            if let Some(d) = &self.data {
                return d.pos_key_type;
            }
        } else if index == 2 {
            if let Some(d) = &self.data {
                return d.scale_key_type;
            }
        }
        0
    }
    /// チャンネル別要フラグ。0→+0x1d、1→+0x1c、2→+0x1e、なし→false。
    pub fn channel_required(&self, channel: u16) -> bool {
        if channel == 0 {
            if let Some(d) = &self.data {
                return d.rot_required;
            }
        } else if channel == 1 {
            if let Some(d) = &self.data {
                return d.pos_required;
            }
        } else if channel == 2 {
            if let Some(d) = &self.data {
                return d.scale_required;
            }
        }
        false
    }
    /// データがあれば圧縮時刻範囲の更新をデータ側シームへ委譲する。
    pub fn compact_data(&self, begin: f32, end: f32, log: &mut EventLog) {
        if self.data.is_some() {
            let _ = (begin, end);
            log.push("data.compact_time_range");
        }
    }
    /// チャンネル値が既定と異なるか。データがありキー数が正なら false を返す。
    /// mode 0→平行移動 x、1→回転 y、2→スケール を無効マーカーと比較する。
    pub fn channel_differs_from_invalid(&self, mode: u16) -> bool {
        let value = match mode {
            0 => {
                if self.data.is_some() && self.key_count(mode) > 0 {
                    return false;
                }
                self.default_translate.x
            }
            1 => {
                if self.data.is_some() && self.key_count(mode) > 0 {
                    return false;
                }
                self.default_rotate_y
            }
            2 => {
                if self.data.is_some() && self.key_count(mode) > 0 {
                    return false;
                }
                self.default_scale
            }
            _ => return false,
        };
        INVALID_FLOAT != value
    }
    /// バイナリ読み込み: 基底→既定変換→最終平行移動=既定平行移動→
    /// データ復元→ポーズ = データなし かつ 既定変換が無効でない。
    pub fn load_binary(&mut self, log: &mut EventLog, restored: Option<TransformDataModel>) {
        log.push("base.load_binary");
        log.push("default_transform.load_binary");
        let loaded_translate = self.default_translate;
        self.default_translate = loaded_translate;
        self.data = restored;
        log.push("stream.deserialize_object");
        self.pose_valid =
            self.data.is_none() && self.default_translate.x != INVALID_FLOAT;
    }
    /// ストリーム読み込み: 基底シーム→既定変換シーム (+0x0c)→データのストリーム仮想呼び出し、の順。
    pub fn load_from_stream(&self, log: &mut EventLog) {
        log.push("base.load_stream");
        log.push("default_transform.load_stream");
        if self.data.is_some() {
            log.push("data.stream_vf30");
        }
    }
    /// データ差し替え: 同一なら参照操作なし。旧を減算、新を加算し、最終索引3つを 0 にする。
    pub fn set_transform_data(
        &mut self,
        new_data: Option<TransformDataModel>,
        log: &mut EventLog,
    ) {
        if self.data != new_data {
            if self.data.is_some() {
                log.push("old.dec_ref");
            }
            self.data = new_data;
            if self.data.is_some() {
                log.push("new.inc_ref");
            }
        }
        self.last_scale_key_index = 0;
        self.last_rotation_key_index = 0;
        self.last_position_key_index = 0;
    }
    /// 位置キー取得の3出力 (キー数 u16、キー配列トークン、要フラグ相当の種別 i32)。
    /// データなしでは全て 0 を書き、戻り値は回転種別 (+0x24)。
    pub fn get_pos_key_info(&self, count: &mut u16, array: &mut usize, flag: &mut u8) -> i32 {
        if let Some(d) = &self.data {
            *count = d.num_pos_keys;
            *array = d.rot_key_array;
            *flag = d.rot_required as u8;
            return d.rot_key_type;
        }
        *count = 0;
        *array = 0;
        *flag = 0;
        0
    }
    /// スケールキー取得: データがあれば (数, 種別, サイズ, 配列トークン)、なければ (0, 0=補間なし, 0, 0)。
    pub fn get_scale_keys(&self) -> (u32, i32, u8, usize) {
        if let Some(d) = &self.data {
            (
                d.scale_key_count,
                d.scale_key_type,
                d.scale_key_size,
                d.scale_key_array,
            )
        } else {
            (0, 0, 0, 0)
        }
    }
    /// データなしコンストラクタ: 既定変換の平行移動 x・回転 y・スケールを無効マーカーにし、
    /// 最終索引3つとポーズを初期化する。
    pub fn new_without_data() -> Self {
        Self {
            data: None,
            default_translate: Vec3::new(INVALID_FLOAT, 0.0, 0.0),
            default_rotate_y: INVALID_FLOAT,
            default_scale: INVALID_FLOAT,
            last_rotation_key_index: 0,
            last_position_key_index: 0,
            last_scale_key_index: 0,
            pose_valid: false,
        }
    }
    /// 変換指定コンストラクタ: 既定変換を受け取り、データなし、最終索引 0、ポーズ無効。
    pub fn new_with_transform(translate: Vec3, rotate_y: f32, scale: f32) -> Self {
        Self {
            data: None,
            default_translate: translate,
            default_rotate_y: rotate_y,
            default_scale: scale,
            last_rotation_key_index: 0,
            last_position_key_index: 0,
            last_scale_key_index: 0,
            pose_valid: false,
        }
    }
}

/// 点の非等価判定: 全成分が等しい場合のみ false。
pub fn point_not_equal(a: Vec3, b: Vec3) -> bool {
    !(a.x == b.x && a.y == b.y && a.z == b.z)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn data() -> TransformDataModel {
        TransformDataModel {
            num_pos_keys: 11,
            num_rot_keys: 22,
            num_scale_keys: 33,
            pos_key_array: 101,
            rot_key_array: 202,
            scale_key_array: 303,
            pos_required: true,
            rot_required: false,
            scale_required: true,
            pos_key_type: 5,
            rot_key_type: 6,
            scale_key_type: 7,
            scale_key_count: 44,
            scale_key_size: 9,
        }
    }
    #[test]
    fn channel_content() {
        assert_eq!(key_content_for_channel(0), KeyContent::Quaternion);
        assert_eq!(key_content_for_channel(1), KeyContent::Position);
        assert_eq!(key_content_for_channel(2), KeyContent::None);
        assert_eq!(key_content_for_channel(3), KeyContent::Tangent);
    }
    #[test]
    fn counts_and_arrays() {
        let m = TransformInterpolatorModel { data: Some(data()), ..Default::default() };
        assert_eq!(m.key_count(0), 22);
        assert_eq!(m.key_count(1), 11);
        assert_eq!(m.key_count(2), 33);
        assert_eq!(m.key_count(9), 0);
        assert_eq!(m.key_array(0), 202);
        assert_eq!(m.key_array(1), 101);
        assert_eq!(m.key_array(2), 303);
        assert_eq!(m.key_type(0), 6);
        assert_eq!(m.key_type(1), 5);
        assert!(m.channel_required(0) == false && m.channel_required(1));
        let empty = TransformInterpolatorModel::default();
        assert_eq!(empty.key_count(0), 0);
        assert_eq!(empty.key_array(0), 0);
    }
    #[test]
    fn differs_and_set_data() {
        let mut m = TransformInterpolatorModel::new_without_data();
        assert!(!m.channel_differs_from_invalid(0));
        m.default_translate.x = 1.0;
        assert!(m.channel_differs_from_invalid(0));
        assert!(!m.channel_differs_from_invalid(7));
        let mut log = Vec::new();
        m.last_position_key_index = 4;
        m.set_transform_data(Some(data()), &mut log);
        assert_eq!(log, vec!["new.inc_ref"]);
        assert_eq!(m.last_position_key_index, 0);
    }
    #[test]
    fn pos_info_and_scale() {
        let m = TransformInterpolatorModel { data: Some(data()), ..Default::default() };
        let (mut c, mut a, mut f) = (9u16, 9usize, 9u8);
        assert_eq!(m.get_pos_key_info(&mut c, &mut a, &mut f), 6);
        assert_eq!((c, a, f), (11, 202, 0));
        assert_eq!(m.get_scale_keys(), (44, 7, 9, 303));
        let e = TransformInterpolatorModel::default();
        assert_eq!(e.get_scale_keys(), (0, 0, 0, 0));
        assert!(point_not_equal(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.0, 4.0)));
        assert!(!point_not_equal(Vec3::new(1.0, 2.0, 3.0), Vec3::new(1.0, 2.0, 3.0)));
    }
}
