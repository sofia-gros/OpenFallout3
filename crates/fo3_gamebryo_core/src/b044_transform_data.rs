//! 変換データのキー列保持、差し替え、範囲切り取り、保存と表示。
//!
//! キー種類は符号なし整数で表し、種類ごとのキーサイズは表から引く。
//! 無補間は種類 0 とする。

/// 無補間のキー種類。
pub const NO_INTERP: u32 = 0;
/// オイラーキーのキー種類（回転キーの浮動小数サブキー消去が必要な種類）。
pub const EULER_KEY: u32 = 4;

/// 種類ごとのキーサイズ表（回転用シーム）。範囲外は 0。
pub fn key_size_from_table(table: &[u8], key_type: u32) -> u8 {
    table.get(key_type as usize).copied().unwrap_or(0)
}

/// 時間付き回転キーの浮動小数サブキー列の消去記録。
/// 3 つのサブキーについて、存在すれば種類ごとの削除関数で消し、
/// 本体・個数・種類の順序どおりに 0 へ戻す流れを記録する。
pub fn clear_float_keys_record(present: [bool; 3], delete_fn_index: [u32; 3]) -> Vec<String> {
    let mut out = Vec::new();
    for i in 0..3 {
        if present[i] {
            out.push(format!("delete_subkey_{i}_via_{}", delete_fn_index[i]));
        }
        out.push(format!("clear_subkey_{i}"));
        out.push(format!("clear_count_{i}"));
        out.push(format!("clear_type_{i}"));
    }
    out
}

/// 変換データの下書きモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TransformData {
    /// 回転キー個数。
    pub num_rotation_keys: u16,
    /// 位置キー個数。
    pub num_position_keys: u16,
    /// 拡大縮小キー個数。
    pub num_scale_keys: u16,
    /// 回転キー種類。
    pub rotation_key_type: u32,
    /// 位置キー種類。
    pub position_key_type: u32,
    /// 拡大縮小キー種類。
    pub scale_key_type: u32,
    /// 回転キーサイズ。
    pub rotation_key_size: u8,
    /// 位置キーサイズ。
    pub position_key_size: u8,
    /// 拡大縮小キーサイズ。
    pub scale_key_size: u8,
    /// 回転キー列の識別値（保持の有無を兼ねる）。
    pub rotation_keys: Option<u32>,
    /// 位置キー列の識別値。
    pub position_keys: Option<u32>,
    /// 拡大縮小キー列の識別値。
    pub scale_keys: Option<u32>,
    /// 破棄済みかどうか。
    pub destroyed: bool,
}

impl TransformData {
    /// 回転キーを差し替える。旧キーがあり種類がオイラーならサブキーを消してから削除する。
    /// 新キーが存在し個数が正なら個数（16 ビット化）・キー・種類・サイズを設定し、
    /// そうでなければ 0 件・なし・無補間・サイズ 0 にする。
    pub fn set_rotation_keys(
        &mut self,
        keys: Option<u32>,
        count: u32,
        key_type: u32,
        size_table: &[u8],
        log: &mut Vec<String>,
    ) {
        if let Some(_old) = self.rotation_keys {
            if self.rotation_key_type == EULER_KEY {
                log.push("clear_float_subkeys".to_string());
            }
            log.push(format!("delete_rotation_keys_via_{}", self.rotation_key_type));
        }
        if keys.is_some() && count != 0 {
            self.num_rotation_keys = count as u16;
            self.rotation_keys = keys;
            self.rotation_key_type = key_type;
            self.rotation_key_size = key_size_from_table(size_table, key_type);
        } else {
            self.num_rotation_keys = 0;
            self.rotation_keys = None;
            self.rotation_key_type = NO_INTERP;
            self.rotation_key_size = 0;
        }
    }

    /// 位置キーを差し替える。旧キーがあれば種類ごとの削除を行い、
    /// 新キーの有無と個数で設定か初期化かを決める。
    pub fn set_position_keys(
        &mut self,
        keys: Option<u32>,
        count: u32,
        key_type: u32,
        size_table: &[u8],
        log: &mut Vec<String>,
    ) {
        if self.position_keys.is_some() {
            log.push(format!("delete_position_keys_via_{}", self.position_key_type));
        }
        if keys.is_some() && count != 0 {
            self.num_position_keys = count as u16;
            self.position_keys = keys;
            self.position_key_type = key_type;
            self.position_key_size = key_size_from_table(size_table, key_type);
        } else {
            self.num_position_keys = 0;
            self.position_keys = None;
            self.position_key_type = NO_INTERP;
            self.position_key_size = 0;
        }
    }

    /// 拡大縮小キーを差し替える。初期化時はサイズ・個数・キーを 0 にし種類を無補間にする。
    pub fn set_scale_keys(
        &mut self,
        keys: Option<u32>,
        count: u32,
        key_type: u32,
        size_table: &[u8],
        log: &mut Vec<String>,
    ) {
        if self.scale_keys.is_some() {
            log.push(format!("delete_scale_keys_via_{}", self.scale_key_type));
        }
        if keys.is_some() && count != 0 {
            self.num_scale_keys = count as u16;
            self.scale_keys = keys;
            self.scale_key_type = key_type;
            self.scale_key_size = key_size_from_table(size_table, key_type);
        } else {
            self.num_scale_keys = 0;
            self.scale_keys = None;
            self.scale_key_size = 0;
            self.scale_key_type = NO_INTERP;
        }
    }

    /// 破棄。回転（オイラーならサブキー消去つき）、位置、拡大縮小の順に
    /// 保持キーを削除し、最後に基底破棄を行う流れを記録する。
    pub fn destroy_record(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        if self.rotation_keys.is_some() {
            if self.rotation_key_type == EULER_KEY {
                out.push("clear_float_subkeys".to_string());
            }
            out.push(format!("delete_rotation_keys_via_{}", self.rotation_key_type));
        }
        if self.position_keys.is_some() {
            out.push(format!("delete_position_keys_via_{}", self.position_key_type));
        }
        if self.scale_keys.is_some() {
            out.push(format!("delete_scale_keys_via_{}", self.scale_key_type));
        }
        out.push("destroy_base".to_string());
        self.destroyed = true;
        out
    }

    /// 範囲切り取り。回転・位置・拡大縮小の順に、件数があれば
    /// スロット状態更新シームへ種類と件数を渡し、結果の件数とキーを書き戻す。
    pub fn apply_range_record(&self, start: f32, end: f32) -> Vec<String> {
        let mut out = Vec::new();
        if self.num_rotation_keys != 0 {
            out.push(format!("slot2:type{}:count{}:{}:{}", self.rotation_key_type, self.num_rotation_keys, start, end));
        }
        if self.num_position_keys != 0 {
            out.push(format!("slot1:type{}:count{}:{}:{}", self.position_key_type, self.num_position_keys, start, end));
        }
        if self.num_scale_keys != 0 {
            out.push(format!("slot0:type{}:count{}:{}:{}", self.scale_key_type, self.num_scale_keys, start, end));
        }
        out
    }

    /// 保存。基底保存の後、各チャンネルについて件数を書き、件数が正なら
    /// 種類とキー列を書く流れを記録する。
    pub fn save_record(&self) -> Vec<String> {
        let mut out = vec!["save_base".to_string()];
        out.push(format!("count={}", self.num_rotation_keys));
        if self.num_rotation_keys > 0 {
            out.push(format!("save_rotation:type{}:count{}", self.rotation_key_type, self.num_rotation_keys));
        }
        out.push(format!("count={}", self.num_position_keys));
        if self.num_position_keys > 0 {
            out.push(format!("save_position:type{}:count{}", self.position_key_type, self.num_position_keys));
        }
        out.push(format!("count={}", self.num_scale_keys));
        if self.num_scale_keys > 0 {
            out.push(format!("save_scale:type{}:count{}", self.scale_key_type, self.num_scale_keys));
        }
        out
    }

    /// ビューア表示用のキー個数項目。
    pub fn viewer_key_counts(&self) -> Vec<String> {
        vec![
            format!("m_usNumRotKeys = {}", self.num_rotation_keys),
            format!("m_usNumPosKeys = {}", self.num_position_keys),
            format!("m_usNumScaleKeys = {}", self.num_scale_keys),
        ]
    }

    /// 範囲切り取りで新しい変換データを作る流れの記録。
    /// チャンネルごとに件数があれば切り取りシームを呼び、結果へ移す。
    pub fn create_clipped_record(&self) -> Vec<String> {
        let mut out = vec!["create_new".to_string()];
        if self.num_rotation_keys > 0 {
            out.push("clip_channel2".to_string());
        }
        if self.num_position_keys > 0 {
            out.push("clip_channel1".to_string());
        }
        if self.num_scale_keys > 0 {
            out.push("clip_channel0".to_string());
        }
        out.push("assign_out".to_string());
        out
    }
}

/// 読込み時の 1 チャンネル分の処理記録。
/// 件数が正なら種類を読み、サイズを引き、生成・読込みを行い、
/// 65535 を超えたら警告して 65535 に丸める。
pub fn load_channel_record(num_keys: u32, channel_name: &str) -> Vec<String> {
    let mut out = Vec::new();
    if num_keys > 0 {
        out.push(format!("read_type_{channel_name}"));
        out.push(format!("create_{channel_name}"));
        out.push(format!("load_{channel_name}"));
        if num_keys > 65535 {
            out.push(format!("warn_over_65535_{channel_name}"));
            out.push("clamp_65535".to_string());
        }
        out.push(format!("set_keys_{channel_name}"));
    }
    out
}

/// ブレンド補間器を作るシーム。確保できれば生成パラメータを記録し、
/// できなければなしを返す流れを真偽で表す。
pub fn create_blend_interpolator_record(
    allocated: bool,
    manager_controlled: bool,
    weight_threshold: f32,
    array_size: u8,
) -> Option<String> {
    if allocated {
        Some(format!("blend:{manager_controlled}:{weight_threshold}:{array_size}"))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_rotation_literals() {
        let table = [0u8, 10, 20, 30, 40];
        let mut d = TransformData::default();
        let mut log = Vec::new();
        d.set_rotation_keys(Some(7), 3, 2, &table, &mut log);
        assert_eq!(d.num_rotation_keys, 3);
        assert_eq!(d.rotation_key_size, 20);
        d.set_rotation_keys(None, 0, 1, &table, &mut log);
        assert_eq!(d.num_rotation_keys, 0);
        assert_eq!(d.rotation_key_type, NO_INTERP);
        assert_eq!(d.rotation_key_size, 0);
        assert_eq!(log, vec!["delete_rotation_keys_via_2"]);
    }

    #[test]
    fn euler_destroy_order() {
        let mut d = TransformData {
            rotation_keys: Some(1),
            rotation_key_type: EULER_KEY,
            position_keys: Some(2),
            position_key_type: 1,
            ..Default::default()
        };
        assert_eq!(
            d.destroy_record(),
            vec!["clear_float_subkeys", "delete_rotation_keys_via_4", "delete_position_keys_via_1", "destroy_base"]
        );
    }

    #[test]
    fn save_and_load_records() {
        let d = TransformData { num_rotation_keys: 2, rotation_key_type: 1, ..Default::default() };
        assert_eq!(d.save_record(), vec!["save_base", "count=2", "save_rotation:type1:count2", "count=0", "count=0"]);
        assert!(load_channel_record(70000, "rot").contains(&"clamp_65535".to_string()));
        assert!(load_channel_record(0, "rot").is_empty());
        assert_eq!(d.viewer_key_counts()[0], "m_usNumRotKeys = 2");
    }
}
