//! 真偽値補間器と真偽キーデータ。
//!
//! 根拠: 台帳要素トレース（真偽補間器本体ファイルの各行）。
//! 無効センチネルはバイト値 2（原典バイナリ実測）。ストリームのリンク解決と
//! 基底クラスの読み書きは名前つきシームとして明示する。

/// 真偽値の無効センチネル。
pub const INVALID_BOOL_VALUE: u8 = 2;

/// チャンネル数アクセサの返す値（グループ識別子）。
pub fn bool_channel_count(_channel: u16) -> i32 {
    5
}

/// 真偽キー: 時刻と真偽値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoolKey {
    /// 時刻。
    pub time: f32,
    /// 値（0 か 1）。
    pub value: u8,
}

/// 真偽キーデータ。
#[derive(Clone, Debug, PartialEq)]
pub struct BoolData {
    /// 生成時に渡されたフラグ。
    pub flag: bool,
    /// キー列。
    pub keys: Vec<BoolKey>,
    /// キー種別（補間関数の選択に使う）。
    pub key_type: u32,
    /// キー数フィールド（キー列の長さと一致する想定）。
    pub num_keys: u32,
    /// 1 キーのバイトサイズ。
    pub key_data_size: u8,
    /// キー要求種別（定数判定に使う）。
    pub request_type: i32,
}

impl Default for BoolData {
    fn default() -> Self {
        BoolData { flag: false, keys: Vec::new(), key_type: 0, num_keys: 0, key_data_size: 0, request_type: 0 }
    }
}

impl BoolData {
    /// 構築: フラグを保持し、キー配列は空（ポインタなし・キー数 0）。
    pub fn new(flag: bool) -> Self {
        BoolData { flag, ..Default::default() }
    }

    /// 時刻位置の計算結果（名前つきシーム）: キー列・キー数・要求種別・
    /// キーサイズを返す。原典ではキー列の時刻位置を解決して返す。
    pub fn compute_position_at_time(&self) -> (Vec<BoolKey>, u32, i32, u8) {
        (self.keys.clone(), self.num_keys, self.request_type, self.key_data_size)
    }

    /// 真偽キーを追加する（時刻と値を 1 件積む）。
    pub fn add_boolean_key(&mut self, time: f32, value: f32) {
        self.keys.push(BoolKey { time, value: (value != 0.0) as u8 });
        self.num_keys = self.keys.len() as u32;
    }

    /// 等価判定（名前つきシーム）: キー列が完全一致するか。
    pub fn data_equals(&self, other: &BoolData) -> bool {
        self.keys == other.keys && self.key_type == other.key_type
    }
}

/// 真偽キーの段差補間（名前つきシーム）: 区間始点キーの値を返す。
pub fn bool_key_step_interpolate(key0: &BoolKey, _key1: &BoolKey, _norm_time: f32) -> bool {
    key0.value != 0
}

/// 真偽キー列の補間: 最終インデックスを更新しながら時刻に対する値を求める。
pub fn interpolate_boolean_key(
    time: f32,
    keys: &[BoolKey],
    key_type: u32,
    num_keys: u32,
    last_idx: &mut u32,
    _key_size: u8,
) -> bool {
    let _ = key_type;
    if num_keys == 1 || time == -3.4028234663852886e38f32 {
        return keys[0].value != 0;
    }
    let num_keys_m1 = num_keys - 1;
    let mut idx = *last_idx;
    let mut last_time = keys[idx as usize].time;
    if time < last_time {
        idx = 0;
        last_time = keys[0].time;
    }
    let mut next_time = 0.0f32;
    let mut i = idx + 1;
    while i <= num_keys_m1 {
        let key = &keys[i as usize];
        next_time = key.time;
        if time <= next_time {
            break;
        }
        last_time = next_time;
        idx += 1;
        i += 1;
    }
    let norm_time = (time - last_time) / (next_time - last_time);
    let key0 = &keys[idx as usize];
    let key1 = &keys[i as usize];
    let result = bool_key_step_interpolate(key0, key1, norm_time);
    *last_idx = idx;
    result
}

/// 真偽補間器。
#[derive(Clone, Debug, PartialEq)]
pub struct BoolInterpolator {
    /// 最終評価時刻。
    pub last_time: f32,
    /// 現在の真偽値（無効センチネル 2 を取りうる）。
    pub bool_value: u8,
    /// 真偽キーデータ（なし = 定数動作）。
    pub data: Option<BoolData>,
    /// 最終キーインデックス。
    pub last_key_index: u32,
}

impl Default for BoolInterpolator {
    fn default() -> Self {
        BoolInterpolator {
            last_time: -3.4028234663852886e38f32,
            bool_value: INVALID_BOOL_VALUE,
            data: None,
            last_key_index: 0,
        }
    }
}

impl BoolInterpolator {
    /// データの第 3 ワード（オフセット 8）を返す。データがなければ 0。
    /// 原典はキー配列ポインタそのものをワードとして返すため、モデルでは
    /// キー配列の要素数で代替する。
    pub fn data_word_at_8(&self) -> i32 {
        match &self.data {
            None => 0,
            Some(data) => data.keys.len() as i32,
        }
    }

    /// データのオフセット 0xC のワード（キー種別）を返す。データがなければ 0。
    pub fn data_word_at_c(&self) -> i32 {
        match &self.data {
            None => 0,
            Some(data) => data.key_type as i32,
        }
    }

    /// 値が有効か: データがある場合は常に無効（0）、ない場合は
    /// 現在値がセンチネルでないこと。
    pub fn is_valid_value(&self) -> u8 {
        if self.data.is_some() {
            return 0;
        }
        (self.bool_value != INVALID_BOOL_VALUE) as u8
    }

    /// 真偽値を確定する: キーが全て同値ならデータを取り外して定数化する。
    pub fn finalize_bool_value(&mut self) {
        if let Some(data) = &self.data {
            let (keys, num_keys, request_type, _key_size) = data.compute_position_at_time();
            if num_keys == 0 {
                self.data = None;
                self.bool_value = INVALID_BOOL_VALUE;
            } else {
                let first_value = keys[0].value;
                let mut constant = false;
                if num_keys == 1 {
                    constant = true;
                } else if request_type == 1 || request_type == 5 {
                    constant = true;
                    let mut i = 1;
                    while constant && i < num_keys {
                        if keys[i as usize].value != first_value {
                            constant = false;
                        }
                        i += 1;
                    }
                }
                if constant {
                    self.data = None;
                    self.bool_value = first_value;
                }
            }
        }
    }

    /// 定数値を設定する: データを取り外し、値を格納する。
    pub fn set_bool_value(&mut self, value: bool) {
        self.data = None;
        self.bool_value = value as u8;
    }

    /// 派生値の充填: データがある場合だけ真偽キーを追加する。
    pub fn fill_derived_value(&mut self, arg1: f32, arg2: f32) {
        if let Some(data) = &mut self.data {
            data.add_boolean_key(arg1, arg2);
        }
    }

    /// 時刻に対する値を更新する。値が無効なら out は 0 で false。
    pub fn update_value(&mut self, time: f32, out: &mut u8) -> bool {
        if self.last_time == time {
            if self.bool_value == INVALID_BOOL_VALUE {
                *out = 0;
                return false;
            }
            *out = (self.bool_value != 0) as u8;
            return true;
        }
        if let Some(data) = &self.data {
            let (num_keys, key_type, key_size, has_keys) =
                (data.num_keys, data.key_type, data.key_data_size, !data.keys.is_empty());
            if has_keys {
                let keys = data.keys.clone();
                let value = interpolate_boolean_key(
                    time,
                    &keys,
                    key_type,
                    num_keys,
                    &mut self.last_key_index,
                    key_size,
                );
                self.bool_value = value as u8;
            }
        }
        if self.bool_value == INVALID_BOOL_VALUE {
            *out = 0;
            return false;
        }
        *out = (self.bool_value != 0) as u8;
        self.last_time = time;
        true
    }

    /// 等価判定: 基底等価（名前つきシーム）の後、フィルタ値とデータ等価を見る。
    pub fn equals(&self, other: &BoolInterpolator, base_equal: bool) -> bool {
        if !base_equal {
            return false;
        }
        match (&self.data, &other.data) {
            (Some(_), None) | (None, Some(_)) => return false,
            (Some(a), Some(b)) => {
                if !a.data_equals(b) {
                    return false;
                }
            }
            (None, None) => {}
        }
        true
    }

    /// 複製先へ写す（名前つきシーム）: 基底複写の後、値とデータ参照を写す。
    pub fn clone_to(&self, dest: &mut BoolInterpolator) {
        dest.bool_value = self.bool_value;
        dest.data = self.data.clone();
        dest.last_key_index = self.last_key_index;
        dest.last_time = self.last_time;
    }

    /// 複製を作る: 新規構築して複写する。
    pub fn create_clone(&self) -> BoolInterpolator {
        let mut clone = BoolInterpolator::default();
        self.clone_to(&mut clone);
        clone
    }

    /// 読み込み: 基底読み込み（名前つきシーム）の後、真偽値 1 バイトを読み、
    /// リンク識別子からデータを解決する（解決は名前つきシーム）。
    pub fn load_binary(
        &mut self,
        cursor: &mut &[u8],
        resolve: &dyn Fn(u32) -> Option<BoolData>,
    ) -> bool {
        if cursor.len() < 5 {
            return false;
        }
        self.bool_value = cursor[0];
        let link_id = u32::from_le_bytes([cursor[1], cursor[2], cursor[3], cursor[4]]);
        *cursor = &cursor[5..];
        self.data = resolve(link_id);
        true
    }

    /// 書き出し: 基底書き出し（名前つきシーム）の後、真偽値 1 バイトと
    /// データのリンク識別子を書く。
    pub fn save_binary(&self, out: &mut Vec<u8>, data_link_id: u32) {
        out.push(self.bool_value);
        out.extend_from_slice(&data_link_id.to_le_bytes());
    }

    /// 表示用文字列の列: 基底分（名前つきシーム）の後にクラス名・真偽値・
    /// データ有無を加える。
    pub fn viewer_strings(&self) -> Vec<String> {
        vec![
            "NiBoolInterpolator".to_string(),
            format!("m_bBoolValue = {}", self.bool_value),
            format!("m_spBoolData = {}", if self.data.is_some() { "set" } else { "null" }),
        ]
    }
}
