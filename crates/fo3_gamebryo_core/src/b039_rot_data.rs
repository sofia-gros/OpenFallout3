//! 回転アニメーションキーのデータ保持と入出力。
//!
//! 浮動小数キーデータと同じく、キー列は型ごとのレイアウトを持つ
//! 生バイト列として保持し、型表・生成・充填はシームに置く。

use crate::b039_float_data::{FloatKeyData, KEY_TYPE_NO_INTERP};
use crate::b039_key_window::copy_key_window;

/// 回転キーデータの状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RotKeyData {
    /// キー列の生バイト列（なし = 未保持）
    pub keys: Option<Vec<u8>>,
    /// キーの個数
    pub num_keys: u32,
    /// キー型
    pub key_type: i32,
    /// キー 1 件のバイト数
    pub key_data_size: u8,
}

impl RotKeyData {
    /// 回転キーを設定する。
    ///
    /// 旧キー列は先に手放される。キー列と個数の両方がある場合だけ
    /// 型表シームのサイズとともに保持し、そうでなければ
    /// 型は補間なし (0)、サイズは 0 に戻る（型自体の有無は条件に含めない）。
    pub fn set_rotation_keys(
        &mut self,
        keys: Option<Vec<u8>>,
        num_keys: u32,
        key_type: i32,
        key_data_size: u8,
    ) {
        self.keys = None;
        if keys.is_some() && num_keys != 0 {
            self.key_data_size = key_data_size;
            self.keys = keys;
            self.num_keys = num_keys;
            self.key_type = key_type;
        } else {
            self.num_keys = 0;
            self.keys = None;
            self.key_type = KEY_TYPE_NO_INTERP;
            self.key_data_size = 0;
        }
    }

    /// 等価比較。基底の等価シーム (`base_equal`) が偽なら即座に偽。
    /// 個数・型・キーサイズを比べ、キーごとの比較関数ポインタ相当の
    /// シームで全キーを順に比べる。
    pub fn is_equal(
        &self,
        other: &RotKeyData,
        base_equal: bool,
        key_equals: &dyn Fn(&[u8], &[u8]) -> bool,
    ) -> bool {
        if !base_equal {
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
        for ui in 0..self.num_keys {
            let offset = size * ui as usize;
            let b = other
                .keys
                .as_ref()
                .map(|k| &k[offset..offset + size]);
            let a = self.keys.as_ref().map(|k| &k[offset..offset + size]);
            match (a, b) {
                (Some(a), Some(b)) => {
                    if !key_equals(a, b) {
                        return false;
                    }
                }
                _ => return false,
            }
        }
        true
    }

    /// 時間窓で切り出した複写を作る（グループ 2 の窓コピー）。
    ///
    /// キーがある場合だけ切り出しを行い、結果へ設定する。
    /// 参照カウントの増減は所有権シームとして省略する。
    pub fn copy_to_window(
        &self,
        time: f32,
        duration: f32,
        euler_copy: &mut dyn FnMut(&FloatKeyData, f32, f32) -> (Option<Vec<u8>>, u32),
    ) -> RotKeyData {
        let mut result = RotKeyData::default();
        if self.num_keys > 0 {
            let (keys, count) = copy_key_window(
                2,
                self.key_type,
                self.keys.as_deref(),
                self.num_keys,
                self.key_data_size,
                time,
                duration,
                euler_copy,
            );
            result.set_rotation_keys(keys, count, self.key_type, self.key_data_size);
        }
        result
    }

    /// バイナリ読み込み。基底読み込みは呼び出し側シームに置く。
    ///
    /// 個数を読み、0 より大きければ型を読み、型表シームのサイズで
    /// キー列を読み、派生値充填シーム（型ごとの後処理）を経て
    /// 回転キー設定へ渡す。派生値充填は生バイト列では恒等として扱う。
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
            self.set_rotation_keys(Some(keys), num_keys, key_type, size);
        }
    }

    /// リンク段のバイナリ書き出し。基底書き出しは呼び出し側シームに置く。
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
}

/// 破棄デストラクタの中核（部分着地）。
///
/// 保持していたキー配列を解放シームへ渡し、フラグの bit0 が
/// 立っている場合だけオブジェクト自体の解放シームを呼ぶ。
/// 仮想関数表の差し替えは所有権シームとして省略する。
pub fn destroy_rot_data_object(
    key_array: Option<Vec<u8>>,
    flags: u32,
    release_array: &mut dyn FnMut(Vec<u8>),
    deallocate: &mut dyn FnMut(),
) {
    if let Some(array) = key_array {
        release_array(array);
    }
    if flags & 1 != 0 {
        deallocate();
    }
}

/// 回転キーヘッダ（リンク済みキー列への参照情報）。
#[derive(Clone, Debug, PartialEq)]
pub struct RotKeyHeader {
    /// キー添字
    pub key_index: i32,
    /// キー列本体
    pub keys: Option<Vec<u8>>,
    /// キーの個数
    pub key_count: i32,
    /// キー 1 件のバイト数
    pub key_size: u8,
}

/// 回転キーデータの取得。ヘッダがあればその 4 フィールドを出力し、
/// なければ全て 0 / なしを出力する。
/// 戻り値は (キー列, キー添字, キー個数, キーサイズ) の順。
pub fn get_rot_key_data(
    header: Option<&RotKeyHeader>,
) -> (Option<&[u8]>, i32, i32, u8) {
    match header {
        Some(h) => (h.keys.as_deref(), h.key_index, h.key_count, h.key_size),
        None => (None, 0, 0, 0),
    }
}

/// 仮想スロットスタブ用の不透明ノード。
#[derive(Default)]
pub struct StubNode {
    /// スタブが触れるモード値
    pub mode_value: i32,
}

/// テキスト引数のスタブ転送。第 1 段を (テキスト, データ) で呼び、
/// 続けて仮想スロット相当をテキストだけで呼ぶ。
pub fn stub_forward_text(
    text: &str,
    data: &[u8],
    stage1: &mut dyn FnMut(&str, &[u8]),
    stage2: &mut dyn FnMut(&str),
) {
    stage1(text, data);
    stage2(text);
}

/// 添字引数のスタブ転送。第 1 段を (ノード, 第 1 添字, 第 2 添字) で呼び、
/// 続けて仮想スロット相当を第 2 添字だけで呼ぶ。
pub fn stub_forward_indexed(
    node: &mut StubNode,
    first: i32,
    second: i32,
    stage1: &mut dyn FnMut(&mut StubNode, i32, i32),
    stage2: &mut dyn FnMut(&mut StubNode, i32),
) {
    stage1(node, first, second);
    stage2(node, second);
}

impl StubNode {
    /// モード値の設定。3 以外の値が来たら 3 を、3 が来たら 0 を入れる。
    pub fn set_mode_value(&mut self, value: i32) {
        self.mode_value = if value != 3 { 3 } else { 0 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_rotation_keys_accepts_zero_type_with_keys() {
        let mut d = RotKeyData::default();
        d.set_rotation_keys(Some(vec![0; 20]), 1, 0, 20);
        // 原典の条件はキー列と個数のみ（型 0 でも保持される）
        assert_eq!(d.num_keys, 1);
        assert_eq!(d.key_data_size, 20);
        d.set_rotation_keys(None, 0, 1, 20);
        assert_eq!(d.key_type, KEY_TYPE_NO_INTERP);
        assert_eq!(d.key_data_size, 0);
    }

    #[test]
    fn get_rot_key_data_none_is_zeroed() {
        let (keys, idx, count, size) = get_rot_key_data(None);
        assert!(keys.is_none());
        assert_eq!((idx, count, size), (0, 0, 0));
        let header = RotKeyHeader {
            key_index: 5,
            keys: Some(vec![1, 2]),
            key_count: 3,
            key_size: 20,
        };
        let (keys, idx, count, size) = get_rot_key_data(Some(&header));
        assert_eq!(keys, Some(&[1u8, 2][..]));
        assert_eq!((idx, count, size), (5, 3, 20));
    }

    #[test]
    fn mode_value_clamps_to_three_or_zero() {
        let mut node = StubNode::default();
        node.set_mode_value(7);
        assert_eq!(node.mode_value, 3);
        node.set_mode_value(3);
        assert_eq!(node.mode_value, 0);
    }

    #[test]
    fn destroy_releases_and_conditionally_deallocates() {
        let mut released = 0;
        let mut deallocated = 0;
        {
            let mut rel = |_: Vec<u8>| released += 1;
            let mut dealloc = || deallocated += 1;
            destroy_rot_data_object(Some(vec![1]), 0, &mut rel, &mut dealloc);
            destroy_rot_data_object(None, 1, &mut rel, &mut dealloc);
        }
        assert_eq!(released, 1);
        assert_eq!(deallocated, 1);
    }

    #[test]
    fn rot_equality_and_window_copy() {
        let mut bytes = Vec::new();
        for t in [0.0f32, 1.0, 2.0] {
            bytes.extend_from_slice(&t.to_le_bytes());
            bytes.extend_from_slice(&[0u8; 16]);
        }
        let mut d = RotKeyData::default();
        d.set_rotation_keys(Some(bytes), 3, 1, 20);
        assert!(d.is_equal(&d.clone(), true, &|a, b| a == b));
        let mut euler = |_: &FloatKeyData, _: f32, _: f32| (None, 0);
        let copied = d.copy_to_window(0.5, 1.5, &mut euler);
        assert_eq!(copied.num_keys, 1);
    }
}
