//! 浮動小数アニメーションキーのデータ保持と入出力。
//!
//! キー列は型ごとのレイアウトを持つ生バイト列として保持する。
//! 型からキー 1 件のバイト数を引く表は原典では大域表として存在するが
//! 実値が同定できないため、サイズは呼び出し側が表シームから渡す。
//! キー配列の破棄・生成・充填も型ごとの関数表シームであり、
//! ここでは生バイト列の所有権移動として表す。

use crate::b039_key_window::{copy_key_window, update_slot_states};

/// キー型: 補間なし。
pub const KEY_TYPE_NO_INTERP: i32 = 0;
/// キー型: 汎用キー列（スロット状態の再帰対象）。
pub const KEY_TYPE_EULER: i32 = 4;

/// 浮動小数キーデータの状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FloatKeyData {
    /// キー列の生バイト列（なし = 未保持）
    pub keys: Option<Vec<u8>>,
    /// キーの個数
    pub num_keys: u32,
    /// キー型
    pub key_type: i32,
    /// キー 1 件のバイト数
    pub key_data_size: u8,
}

impl FloatKeyData {
    /// 生成直後の状態。全フィールド 0 / なし。
    pub fn new_created() -> Self {
        Self {
            keys: None,
            num_keys: 0,
            key_type: 0,
            key_data_size: 0,
        }
    }

    /// キー配列を破棄シームへ渡して手放す（デストラクタの中核）。
    pub fn destroy_key_array(&mut self, destroy: &mut dyn FnMut(Vec<u8>, i32)) {
        if let Some(keys) = self.keys.take() {
            destroy(keys, self.key_type);
        }
    }

    /// キーデータを設定する。
    ///
    /// キー列・個数・型のいずれかが空なら全フィールドを 0 に戻す。
    /// そうでなければ型表シームから得た `key_data_size` とともに保持する。
    pub fn set_key_data(
        &mut self,
        keys: Option<Vec<u8>>,
        num_keys: u32,
        key_type: i32,
        key_data_size: u8,
    ) {
        if keys.is_some() && num_keys != 0 && key_type != 0 {
            self.key_data_size = key_data_size;
            self.keys = keys;
            self.num_keys = num_keys;
            self.key_type = key_type;
        } else {
            self.num_keys = 0;
            self.keys = None;
            self.key_type = 0;
            self.key_data_size = 0;
        }
    }

    /// 色キー設定と同じ形でキー列を設定する。
    ///
    /// 旧キー列は先に破棄シームへ渡される（所有権上は単に手放す）。
    /// キー列・個数・型のいずれかが空なら型は補間なし (0) に戻る。
    pub fn set_color_keys(
        &mut self,
        keys: Option<Vec<u8>>,
        count: u32,
        key_type: i32,
        key_data_size: u8,
    ) {
        self.keys = None;
        if keys.is_some() && count != 0 && key_type != 0 {
            self.key_data_size = key_data_size;
            self.keys = keys;
            self.num_keys = count;
            self.key_type = key_type;
        } else {
            self.num_keys = 0;
            self.keys = None;
            self.key_data_size = 0;
            self.key_type = KEY_TYPE_NO_INTERP;
        }
    }

    /// 等価比較。基底の同値シーム (`base_same`) が偽なら即座に偽。
    /// 個数・型・キーサイズを比べ、最後にキーごとの比較シームで全キーを比べる。
    pub fn is_equal(
        &self,
        other: &FloatKeyData,
        base_same: bool,
        key_equals: &dyn Fn(&[u8], &[u8]) -> bool,
    ) -> bool {
        if !base_same {
            return false;
        }
        if self.num_keys != other.num_keys {
            return false;
        }
        if self.key_type != other.key_type {
            return false;
        }
        if self.key_data_size != other.key_data_size {
            return false;
        }
        let size = self.key_data_size as usize;
        let mut index = 0u32;
        if self.num_keys > 0 {
            loop {
                let offset = size * index as usize;
                let a = other
                    .keys
                    .as_ref()
                    .map(|k| &k[offset..offset + size]);
                let n = self.keys.as_ref().map(|k| &k[offset..offset + size]);
                match (n, a) {
                    (Some(n), Some(a)) => {
                        if !key_equals(n, a) {
                            return false;
                        }
                    }
                    _ => return false,
                }
                index += 1;
                if index >= self.num_keys {
                    break;
                }
            }
        }
        true
    }

    /// スロット状態の更新をキー列へ適用する（範囲更新の入口）。
    pub fn update_key_range(
        &mut self,
        start_time: f32,
        maximum_distance: f32,
        callback: &mut dyn FnMut(f32, &mut Option<Vec<u8>>, &mut i32),
    ) {
        let mut state = self.num_keys as i32;
        update_slot_states(
            0,
            self.key_type,
            &mut self.keys,
            &mut state,
            start_time,
            maximum_distance,
            callback,
        );
        self.num_keys = state as u32;
    }

    /// 時間窓で切り出した複写を作る。
    ///
    /// 新規オブジェクトを作り、キーがある場合だけ窓コピー
    /// （グループ 0）で切り出したキー列を設定して返す。
    /// 参照カウントの増減は所有権シームとして省略する。
    pub fn copy_to_window(
        &self,
        start_time: f32,
        maximum_distance: f32,
        euler_copy: &mut dyn FnMut(&FloatKeyData, f32, f32) -> (Option<Vec<u8>>, u32),
    ) -> FloatKeyData {
        let mut result = FloatKeyData::new_created();
        if self.num_keys > 0 {
            let (keys, count) = copy_key_window(
                0,
                self.key_type,
                self.keys.as_deref(),
                self.num_keys,
                self.key_data_size,
                start_time,
                maximum_distance,
                euler_copy,
            );
            result.set_color_keys(keys, count, self.key_type, self.key_data_size);
        }
        result
    }

    /// バイナリ読み込み。基底読み込みは呼び出し側シームに置く。
    ///
    /// 個数を読み、0 より大きければ型を読み、型表シームのサイズで
    /// キー列のバイト列を読み取って設定シームへ渡す。
    pub fn load_binary(
        &mut self,
        cursor: &mut crate::b039_blend_io::BlendStreamCursor,
        key_data_size_for: &dyn Fn(i32) -> u8,
    ) {
        let num_keys = cursor.read_i32() as u32;
        if num_keys > 0 {
            let key_type = cursor.read_i32();
            let size = key_data_size_for(key_type);
            let total = size as usize * num_keys as usize;
            let start = cursor.pos;
            let keys = cursor.data[start..start + total].to_vec();
            cursor.pos += total;
            self.set_key_data(Some(keys), num_keys, key_type, size);
        }
    }

    /// バイナリ書き出し。基底書き出しは呼び出し側シームに置く。
    /// 個数を書き、0 より大きければ型とキー列を書く。
    pub fn save_binary(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.num_keys.to_le_bytes());
        if self.num_keys > 0 {
            out.extend_from_slice(&self.key_type.to_le_bytes());
            if let Some(keys) = &self.keys {
                out.extend_from_slice(keys);
            }
        }
    }

    /// 閲覧用文字列。基底項目は呼び出し側シームで先に追加される。
    pub fn viewer_strings(&self) -> Vec<String> {
        vec![
            "NiFloatData".to_string(),
            format!("m_uiNumKeys = {}", self.num_keys),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_keys(times: &[f32]) -> Vec<u8> {
        let mut v = Vec::new();
        for t in times {
            v.extend_from_slice(&t.to_le_bytes());
            v.extend_from_slice(&1.0f32.to_le_bytes());
        }
        v
    }

    #[test]
    fn set_key_data_rejects_empty() {
        let mut d = FloatKeyData::new_created();
        d.set_key_data(Some(vec![0; 8]), 1, 0, 8);
        assert_eq!(d.num_keys, 0);
        assert!(d.keys.is_none());
        d.set_key_data(Some(vec![0; 8]), 1, 1, 8);
        assert_eq!(d.num_keys, 1);
        assert_eq!(d.key_data_size, 8);
    }

    #[test]
    fn set_color_keys_clears_to_nointerp() {
        let mut d = FloatKeyData::new_created();
        d.set_color_keys(Some(vec![0; 8]), 1, 1, 8);
        d.set_color_keys(None, 0, 0, 0);
        assert_eq!(d.key_type, KEY_TYPE_NO_INTERP);
        assert_eq!(d.key_data_size, 0);
    }

    #[test]
    fn window_copy_shifts_times() {
        let keys = make_keys(&[0.5, 1.0, 2.0, 3.5]);
        let mut euler = |_: &FloatKeyData, _: f32, _: f32| (None, 0);
        let (out, count) = copy_key_window(0, 1, Some(&keys), 4, 8, 1.0, 3.0, &mut euler);
        assert_eq!(count, 2);
        let out = out.unwrap();
        let t0 = f32::from_le_bytes([out[0], out[1], out[2], out[3]]);
        let t1 = f32::from_le_bytes([out[8], out[9], out[10], out[11]]);
        assert_eq!(t0, 0.0);
        assert_eq!(t1, 1.0);
    }

    #[test]
    fn equality_detects_key_difference() {
        let mut a = FloatKeyData::new_created();
        a.set_key_data(Some(make_keys(&[1.0])), 1, 1, 8);
        let mut b = a.clone();
        assert!(a.is_equal(&b, true, &|x, y| x == y));
        b.keys.as_mut().unwrap()[4] = 9;
        assert!(!a.is_equal(&b, true, &|x, y| x == y));
        assert!(!a.is_equal(&b, false, &|x, y| x == y));
    }

    #[test]
    fn save_and_load_roundtrip_layout() {
        let mut d = FloatKeyData::new_created();
        d.set_key_data(Some(make_keys(&[1.0, 2.0])), 2, 1, 8);
        let mut out = Vec::new();
        d.save_binary(&mut out);
        assert_eq!(out.len(), 4 + 4 + 16);
        let mut loaded = FloatKeyData::new_created();
        let mut cursor = crate::b039_blend_io::BlendStreamCursor::new(&out);
        loaded.load_binary(&mut cursor, &|t| if t == 1 { 8 } else { 0 });
        assert_eq!(loaded.num_keys, 2);
        assert_eq!(loaded.keys, d.keys);
    }
}
