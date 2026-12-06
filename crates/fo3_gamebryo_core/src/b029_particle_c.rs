//! エミッタコントローラデータ（キー列保持）の計算モデル（下書き）。
//!
//! キー列の設定・等価比較・ストリーム読み込み・ビューア文字列追加を
//! 台帳トレースの計算順序そのままにモデル化する。比較関数表や生成関数表
//! などの関数表は名前つきシームとして渡す。

use crate::b029_particle_a::ViewerStringArray;

/// 名前テーブルへの参照トークン（エミッタコントローラデータ）。
pub const EMITTER_DATA_NAME_TABLE_TOKEN: usize = 0x0120_2760;

/// キー列データのモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmitterCtlrData {
    /// 第 1 キー列（バイト列）。
    pub key_array: Vec<u8>,
    /// 第 1 キー列のキー数。
    pub num_keys: u32,
    /// 要求種別（関数表の添字）。
    pub request_type: i32,
    /// 第 1 キーの 1 件あたりサイズ。
    pub key_data_size: u8,
    /// 第 2 キー列（バイト列）。
    pub keys2: Vec<u8>,
    /// 第 2 キー列のキー数。
    pub num_keys2: u32,
    /// 第 2 キーの 1 件あたりサイズ。
    pub key_size2: u8,
    /// オフセット 8 の値（出生率キー数）。
    pub value_at_offset8: u32,
    /// 出生率キー種別添字。
    pub birth_rate_key_index: i32,
    /// 浮動小数キー数。
    pub num_float_keys: u32,
    /// 可視性キー数。
    pub num_visibility_keys: u32,
    /// 解放シームの呼び出し記録（解放した要求種別）。
    pub freed_with_type: Vec<i32>,
}

/// 等価比較: 同一性シームが真で、キー数・要求種別・第 2 キー数・
/// キーサイズがすべて一致し、比較関数表で選んだ比較が全キーで真なら真。
/// 比較は相手キーを第 1 引数に取る。
pub fn emitter_data_equals(
    a: &EmitterCtlrData,
    b: &EmitterCtlrData,
    is_same: bool,
    compare_table: &[fn(&[u8], &[u8]) -> bool],
) -> bool {
    if !is_same {
        return false;
    }
    if b.num_keys != a.num_keys {
        return false;
    }
    if b.request_type != a.request_type {
        return false;
    }
    if b.num_keys2 != a.num_keys2 {
        return false;
    }
    if b.key_data_size != a.key_data_size {
        return false;
    }
    let compare = compare_table[a.request_type as usize];
    let stride = a.key_data_size as usize;
    for i in 0..a.num_keys as usize {
        let key = &a.key_array[i * stride..(i + 1) * stride];
        let other = &b.key_array[i * stride..(i + 1) * stride];
        if !compare(other, key) {
            return false;
        }
    }
    let stride2 = a.key_size2 as usize;
    for i in 0..a.num_keys2 as usize {
        let key = &a.keys2[i * stride2..(i + 1) * stride2];
        let other = &b.keys2[i * stride2..(i + 1) * stride2];
        if !compare(other, key) {
            return false;
        }
    }
    true
}

/// 第 1 キー列の設定: 既存キー列があれば解放シームを呼ぶ。
/// キーが有り数が正なら、サイズ表 type 番目からサイズを取り設定する。
/// それ以外はキー数・キー列・要求種別・サイズをすべて 0 にする。
pub fn set_key_array1(
    d: &mut EmitterCtlrData,
    keys: Option<Vec<u8>>,
    num_keys: u32,
    key_type: i32,
    size_table: &[u8],
    free: &dyn Fn(&mut EmitterCtlrData),
) {
    if !d.key_array.is_empty() {
        free(d);
        d.freed_with_type.push(d.request_type);
    }
    if let (Some(k), true) = (keys, num_keys > 0) {
        d.key_data_size = size_table[key_type as usize];
        d.key_array = k;
        d.num_keys = num_keys;
        d.request_type = key_type;
    } else {
        d.num_keys = 0;
        d.key_array = Vec::new();
        d.request_type = 0;
        d.key_data_size = 0;
    }
}

/// 第 2 キー列の設定: 既存キー列があれば解放シームを呼ぶ。
/// キーが有り数が正なら、サイズ表 type+30 番目からサイズを取り設定する。
/// それ以外はキー数・キー列・サイズを 0 にする（要求種別は変更しない）。
pub fn set_key_array2(
    d: &mut EmitterCtlrData,
    keys: Option<Vec<u8>>,
    num_keys: u32,
    key_type: i32,
    size_table: &[u8],
    free: &dyn Fn(&mut EmitterCtlrData),
) {
    if !d.key_array.is_empty() {
        free(d);
        d.freed_with_type.push(d.request_type);
    }
    if let (Some(k), true) = (keys, num_keys > 0) {
        let size = size_table[(key_type + 30) as usize];
        d.key_data_size = size;
        d.key_array = k;
        d.num_keys = num_keys;
        d.request_type = key_type;
    } else {
        d.num_keys = 0;
        d.key_array = Vec::new();
        d.key_data_size = 0;
    }
}

/// ストリーム読み込みシーム。
pub trait KeyStream {
    /// グループ読み込み。
    fn read_group(&mut self);
    /// 32 ビット値の読み込み。
    fn read_u32(&mut self) -> u32;
    /// キー種別の読み込み。
    fn read_key_type(&mut self) -> i32;
    /// 書式バージョン。
    fn format_version(&self) -> u32;
}

/// キー生成・補完関数表シーム。
pub struct KeyFactory<'a> {
    /// 種別ごとのキーサイズ（第 1 系）。
    pub size1: &'a dyn Fn(i32) -> u8,
    /// 種別ごとのキー生成（第 1 系）。
    pub create1: &'a dyn Fn(&mut dyn KeyStream, u32) -> Vec<u8>,
    /// 種別ごとの補完（第 1 系）。
    pub fill1: &'a dyn Fn(&mut Vec<u8>, u32, u8),
    /// 種別ごとのキーサイズ（第 2 系）。
    pub size2: &'a dyn Fn(i32) -> u8,
    /// 種別ごとのキー生成（第 2 系）。
    pub create2: &'a dyn Fn(&mut dyn KeyStream, u32) -> Vec<u8>,
    /// 種別ごとの補完（第 2 系）。
    pub fill2: &'a dyn Fn(&mut Vec<u8>, u32, u8),
}

/// 段階キー種別の既定値。
pub const STEP_KEY_TYPE: i32 = 0;

/// 読み込み: グループを読み、出生率キー（数が正なら種別・サイズ・生成・
/// 補完・設定）を読み、続いてエミッタ有効キー（数が正なら、バージョンが
/// 0x0a010068 以上で種別を読み、それ以外は段階キーを既定とする）を読む。
pub fn emitter_data_load(
    d: &mut EmitterCtlrData,
    stream: &mut dyn KeyStream,
    factory: &KeyFactory,
    size_table: &[u8],
    free: &dyn Fn(&mut EmitterCtlrData),
) {
    stream.read_group();
    let num_birth = stream.read_u32();
    if num_birth > 0 {
        let e_type = stream.read_key_type();
        let uc_size = (factory.size1)(e_type);
        let mut keys = (factory.create1)(stream, num_birth);
        (factory.fill1)(&mut keys, num_birth, uc_size);
        set_key_array1(d, Some(keys), num_birth, e_type, size_table, free);
    }
    let num_active = stream.read_u32();
    if num_active > 0 {
        let mut e_type = STEP_KEY_TYPE;
        if stream.format_version() >= 0x0a01_0068 {
            e_type = stream.read_key_type();
        }
        let uc_size = (factory.size2)(e_type);
        let mut keys = (factory.create2)(stream, num_active);
        (factory.fill2)(&mut keys, num_active, uc_size);
        set_key_array2(d, Some(keys), num_active, e_type, size_table, free);
    }
}

/// バイナリ読み込みシーム（関数表でキーを読む）。
pub trait BinaryKeyStream {
    /// 基底読み込み。
    fn load_base(&mut self);
    /// 32 ビット値の読み込み。
    fn read_u32(&mut self) -> u32;
    /// 関数表添字でキーを読む（添字, キー数）。
    fn read_keys_by_index(&mut self, index: i32, count: u32);
}

/// バイナリ読み込み: 基底読み込みの後、オフセット 8 の数が正なら
/// 種別添字を読み関数表で出生率キーを読む。続いて浮動小数キー数を読み、
/// その回数だけ（毎回、可視性キー数を読み直して関数表で読む）繰り返す。
pub fn emitter_data_load_binary(d: &mut EmitterCtlrData, stream: &mut dyn BinaryKeyStream) {
    stream.load_base();
    d.value_at_offset8 = stream.read_u32();
    if d.value_at_offset8 > 0 {
        d.birth_rate_key_index = stream.read_u32() as i32;
        stream.read_keys_by_index(d.birth_rate_key_index, d.value_at_offset8);
    }
    d.num_float_keys = stream.read_u32();
    for _ in 0..d.num_float_keys {
        if d.num_float_keys > 0 {
            d.num_visibility_keys = stream.read_u32();
            stream.read_keys_by_index(d.num_visibility_keys as i32, d.num_float_keys);
        }
    }
}

/// 出生率キー情報のビューア文字列追加: 基底追加の後、型名・出生率キー数・
/// キー種別名（1=直線, 2=ベジエ, 3=TCB, それ以外=Unknown）・
/// エミッタ有効キー数の 4 件を順に追加する。
pub fn append_birth_rate_keys(
    d: &EmitterCtlrData,
    array: &mut ViewerStringArray,
    base_append: &dyn Fn(&mut ViewerStringArray),
    type_name: &str,
) {
    base_append(array);
    array.append_entry(type_name.to_string());
    array.append_entry(format!("Num Birth Rate Keys: {}", d.value_at_offset8));
    let key_type_name = match d.birth_rate_key_index {
        1 => "LINKEY",
        2 => "BEZKEY",
        3 => "TCBKEY",
        _ => "Unknown",
    };
    array.append_entry(format!("Birth Rate Key Type: {key_type_name}"));
    array.append_entry(format!("Num Emitter Active Keys: {}", d.num_float_keys));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> EmitterCtlrData {
        EmitterCtlrData {
            key_array: vec![1, 2, 3, 4],
            num_keys: 2,
            request_type: 0,
            key_data_size: 2,
            keys2: vec![9],
            num_keys2: 1,
            key_size2: 1,
            ..Default::default()
        }
    }

    #[test]
    fn equals_checks_all_fields_and_keys() {
        let a = data();
        let b = data();
        let table: [fn(&[u8], &[u8]) -> bool; 1] = [|x, y| x == y];
        assert!(emitter_data_equals(&a, &b, true, &table));
        let mut c = data();
        c.key_array[0] = 7;
        assert!(!emitter_data_equals(&a, &c, true, &table));
        let mut e = data();
        e.num_keys2 = 5;
        assert!(!emitter_data_equals(&a, &e, true, &table));
        assert!(!emitter_data_equals(&a, &b, false, &table));
    }

    #[test]
    fn set_array1_zeroes_all_on_empty() {
        let mut d = data();
        set_key_array1(&mut d, None, 0, 3, &[0u8; 64], &|_| {});
        assert_eq!(d.num_keys, 0);
        assert_eq!(d.request_type, 0);
        assert_eq!(d.key_data_size, 0);
        assert_eq!(d.freed_with_type, vec![0]);
    }

    #[test]
    fn set_array2_keeps_type_on_empty_and_uses_offset30_size() {
        let mut table = [0u8; 64];
        table[32] = 9;
        let mut d = data();
        d.request_type = 5;
        set_key_array2(&mut d, Some(vec![1, 2]), 2, 2, &table, &|_| {});
        assert_eq!(d.key_data_size, 9);
        assert_eq!(d.request_type, 2);
        set_key_array2(&mut d, None, 0, 2, &table, &|_| {});
        assert_eq!(d.request_type, 2);
        assert_eq!(d.key_data_size, 0);
    }

    #[test]
    fn append_birth_rate_keys_names() {
        let mut d = data();
        d.value_at_offset8 = 3;
        d.birth_rate_key_index = 2;
        d.num_float_keys = 4;
        let mut arr = ViewerStringArray { capacity: 16, grow_by: 4, ..Default::default() };
        append_birth_rate_keys(&d, &mut arr, &|_| {}, "Type");
        assert_eq!(
            arr.items,
            vec![
                "Type".to_string(),
                "Num Birth Rate Keys: 3".to_string(),
                "Birth Rate Key Type: BEZKEY".to_string(),
                "Num Emitter Active Keys: 4".to_string()
            ]
        );
    }
}
