//! # 真偽値追加データ
//!
//! 真偽値を 1 つ保持する追加データの等値比較・複製・生成・読み込みと、
//! 引数ストリームへの書き出し、型情報／名前の配列追加を実装する。
//! 基底クラスの処理や文字列探索は名前つきシームとして明示する。

/// 真偽値追加データ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoolExtraData {
    /// 保持する真偽値。
    pub value: bool,
}

impl BoolExtraData {
    /// 他の追加データと等しいかどうか。
    ///
    /// 相手が無い場合は false、そうでなければ値同士の比較結果。
    pub fn is_equal_to(&self, other: Option<&BoolExtraData>) -> bool {
        match other {
            None => false,
            Some(other) => self.value == other.value,
        }
    }

    /// 複製する。
    ///
    /// 順序: 新規生成 → 基底部分の複製（シーム）→ 自身の値を上書きコピー。
    pub fn clone_bool(&self, copy_base: &dyn Fn(&mut BoolExtraData, &BoolExtraData)) -> BoolExtraData {
        let mut clone = BoolExtraData::default();
        copy_base(&mut clone, self);
        clone.value = self.value;
        clone
    }

    /// ストリームから読み込む。
    ///
    /// 順序: 基底の読み込み（シーム）→ 1 バイト読み、0 でなければ真。
    pub fn read_from_stream(&mut self, stream: &mut dyn BoolReadStream) {
        stream.base_read(self);
        let byte = stream.read_byte();
        self.value = byte != 0;
    }

    /// 引数ストリームへ書き出す。
    ///
    /// 順序: 補助処理（シーム）→ 対象の書き込み関数を値バイト 1 個で呼び、
    /// 戻り値を対象の書き込み総量へ加算する。
    pub fn write_to_arg_stream(
        &self,
        prepare: &dyn Fn(),
        target: &mut dyn ByteWriteTarget,
    ) {
        prepare();
        let byte = self.value as u8;
        let one: u32 = 1;
        let written = target.write_bytes(&byte, 1, &one, 1);
        target.add_written(written);
    }
}

/// 真偽値追加データを生成する（値は偽で初期化される）。
pub fn create_bool_extra_data() -> BoolExtraData {
    BoolExtraData { value: false }
}

/// 読み込みストリームのシーム。
pub trait BoolReadStream {
    /// 基底部分の読み込み。
    fn base_read(&mut self, data: &mut BoolExtraData);
    /// 1 バイト読む。
    fn read_byte(&mut self) -> u8;
}

/// バイト書き込み対象のシーム。
pub trait ByteWriteTarget {
    /// 書き込み関数（値・サイズ・個数への参照・フラグを受け、書き込み量を返す）。
    fn write_bytes(&mut self, value: &u8, size: u32, count: &u32, flag: u32) -> u32;
    /// 書き込み総量へ加算する。
    fn add_written(&mut self, amount: u32);
}

/// 型情報／名前を溜める配列（容量と増加量を持つ）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ObjArray {
    /// 要素列。
    pub items: Vec<u32>,
    /// 容量。
    pub capacity: usize,
    /// 不足時の増加量。
    pub growth: usize,
}

impl ObjArray {
    /// 要素数。
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// 容量を新しい値へ広げる（シーム相当の内部処理）。
    fn grow(&mut self, new_capacity: usize) {
        self.capacity = new_capacity;
    }

    /// 指定位置へ挿入する（末尾位置への追加が通常経路）。
    fn insert(&mut self, index: usize, value: u32) {
        if index >= self.items.len() {
            self.items.push(value);
        } else {
            self.items.insert(index, value);
        }
    }

    /// 容量を確認してから末尾へ追加する共通手順。
    fn push_checked(&mut self, value: u32) {
        let count = self.count();
        if count >= self.capacity {
            self.grow(count + self.growth);
        }
        self.insert(count, value);
    }
}

/// 型情報と名前を配列へ追加する。
///
/// 順序: 接触処理（シーム）→ 型情報の探索結果（シーム引数）を容量確認つきで追加
/// → 名前の探索結果（シーム引数）を同じ手順で追加。
pub fn append_rtti_and_name(
    array: &mut ObjArray,
    rtti_value: u32,
    name_value: u32,
    touch: &dyn Fn(),
) {
    touch();
    array.push_checked(rtti_value);
    array.push_checked(name_value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equality_requires_other_and_same_value() {
        let data = BoolExtraData { value: true };
        assert!(!data.is_equal_to(None));
        assert!(data.is_equal_to(Some(&BoolExtraData { value: true })));
        assert!(!data.is_equal_to(Some(&BoolExtraData { value: false })));
    }

    #[test]
    fn create_defaults_to_false() {
        assert!(!create_bool_extra_data().value);
    }

    #[test]
    fn clone_copies_value_after_base() {
        let data = BoolExtraData { value: true };
        let clone = data.clone_bool(&|_, _| {});
        assert!(clone.value);
    }

    struct FakeRead {
        byte: u8,
    }

    impl BoolReadStream for FakeRead {
        fn base_read(&mut self, _data: &mut BoolExtraData) {}
        fn read_byte(&mut self) -> u8 {
            self.byte
        }
    }

    #[test]
    fn read_sets_value_from_byte() {
        let mut data = BoolExtraData::default();
        data.read_from_stream(&mut FakeRead { byte: 2 });
        assert!(data.value);
        data.read_from_stream(&mut FakeRead { byte: 0 });
        assert!(!data.value);
    }

    struct FakeTarget {
        total: u32,
        seen: Vec<u8>,
    }

    impl ByteWriteTarget for FakeTarget {
        fn write_bytes(&mut self, value: &u8, _size: u32, _count: &u32, _flag: u32) -> u32 {
            self.seen.push(*value);
            1
        }
        fn add_written(&mut self, amount: u32) {
            self.total += amount;
        }
    }

    #[test]
    fn write_accumulates_returned_amount() {
        let data = BoolExtraData { value: true };
        let mut target = FakeTarget {
            total: 10,
            seen: Vec::new(),
        };
        data.write_to_arg_stream(&|| {}, &mut target);
        assert_eq!(target.seen, [1]);
        assert_eq!(target.total, 11);
    }

    #[test]
    fn append_rtti_and_name_grows_as_needed() {
        let mut array = ObjArray {
            items: Vec::new(),
            capacity: 0,
            growth: 2,
        };
        append_rtti_and_name(&mut array, 111, 222, &|| {});
        assert_eq!(array.items, [111, 222]);
        assert_eq!(array.capacity, 2);
    }
}
