//! レコードの代入・初期化・リセット処理。
//! 代入と初期化の順序は正典どおりに保つ。

/// 3 成分ベクトルと 2 つの語を持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VectorRecord {
    /// オフセット 0x00 のベクトル。
    pub vector: [i32; 3],
    /// オフセット 0xac の値。
    pub value_at_0xac: i32,
    /// オフセット 0x10 側の値（ベクトルの直後ではない方の語）。
    pub value_at_0xa10: i32,
}

impl VectorRecord {
    /// ベクトルを複写し、次に第 1 の語、最後に第 2 の語を 0 にする順序で書く。
    pub fn assign_vector(&mut self, source: &[i32; 3], word: i32) {
        self.vector = *source;
        self.value_at_0xac = word;
        self.value_at_0xa10 = 0;
    }
}

/// 16 バイトのブロックと後続フィールドを持つレコード。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BlockRecord {
    /// 先頭ブロック（4 語）。
    pub block: [i32; 4],
    /// オフセット 0x10 の値。
    pub value_at_0x10: i32,
    /// オフセット 0x14 の値。
    pub value_at_0x14: i32,
    /// オフセット 0x18 の小数。
    pub value_at_0x18: f32,
    /// オフセット 0x1c の値。
    pub value_at_0x1c: i32,
}

impl BlockRecord {
    /// 供給元からブロック、0x10、0x14、0x18、0x1c の順に複写する。
    pub fn copy_from(&mut self, source: &BlockRecord) {
        self.block = source.block;
        self.value_at_0x10 = source.value_at_0x10;
        self.value_at_0x14 = source.value_at_0x14;
        self.value_at_0x18 = source.value_at_0x18;
        self.value_at_0x1c = source.value_at_0x1c;
    }
}

/// コピー構築で移される部分: 3 つの点と 7 つのバイト。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CopiedPart {
    /// オフセット 0x28 の点。
    pub point_at_0x28: [f32; 3],
    /// オフセット 0x34 の点。
    pub point_at_0x34: [f32; 3],
    /// オフセット 0x40 の点。
    pub point_at_0x40: [f32; 3],
    /// オフセット 0x4c から 7 バイト。
    pub bytes_at_0x4c: [u8; 7],
}

impl CopiedPart {
    /// 点 3 つ、バイト 7 つを正典の順序で複写する（基底部分の複写は
    /// 構築の殻として扱う）。
    pub fn copy_from(&mut self, other: &CopiedPart) {
        self.point_at_0x28 = other.point_at_0x28;
        self.point_at_0x34 = other.point_at_0x34;
        self.point_at_0x40 = other.point_at_0x40;
        self.bytes_at_0x4c = other.bytes_at_0x4c;
    }
}

/// 状態語と 0x58 バイトのブロック 3 つを持つレコード。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TripleBlockRecord {
    /// 状態語。
    pub state: i32,
    /// 1 つ目のブロック。
    pub first: [u8; 0x58],
    /// 2 つ目のブロック。
    pub second: [u8; 0x58],
    /// 3 つ目のブロック。
    pub third: [u8; 0x58],
}

impl Default for TripleBlockRecord {
    fn default() -> Self {
        Self { state: 0, first: [0; 0x58], second: [0; 0x58], third: [0; 0x58] }
    }
}

impl TripleBlockRecord {
    /// 状態を 0 にし、ブロックを順にゼロで埋めて自分を返す。
    pub fn reset_blocks(&mut self) -> &mut Self {
        self.state = 0;
        self.first = [0; 0x58];
        self.second = [0; 0x58];
        self.third = [0; 0x58];
        self
    }
}

/// 配列状態。消去は保持データを解放してから行う。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArrayState {
    /// 保持データの識別子（0 は空）。
    pub base: usize,
    /// 件数。
    pub size: u32,
    /// 最大件数。
    pub max_size: u32,
}

impl ArrayState {
    /// 空でなければ解放し、識別子、最大件数、件数の順に 0 にする。
    pub fn clear(&mut self, release: &mut dyn FnMut(usize)) {
        if self.base != 0 {
            release(self.base);
            self.base = 0;
            self.max_size = 0;
            self.size = 0;
        }
    }
}

/// リセット対象の所有レコード。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OwnerResetRecord {
    /// オフセット 0xd0 の語。
    pub word_at_0xd0: i32,
    /// オフセット 0xd4 の語。
    pub word_at_0xd4: i32,
    /// オフセット 0xdc の小数。
    pub float_at_0xdc: f32,
    /// オフセット 0xe4 の小数。
    pub float_at_0xe4: f32,
    /// オフセット 0xe8 の角度値。
    pub angle_at_0xe8: f32,
    /// オフセット 0xf0 の点。
    pub point_at_0xf0: [f32; 3],
    /// オフセット 0xfc の語。
    pub word_at_0xfc: i32,
    /// オフセット 0x100 の点。
    pub point_at_0x100: [f32; 3],
    /// オフセット 0x10c の小数。
    pub float_at_0x10c: f32,
    /// オフセット 0x130 の語。
    pub word_at_0x130: i32,
    /// オフセット 0x134 の語。
    pub word_at_0x134: i32,
    /// オフセット 0x110 の配列。
    pub array_at_0x110: ArrayState,
    /// オフセット 0x120 の配列。
    pub array_at_0x120: ArrayState,
}

impl OwnerResetRecord {
    /// 正典の代入順序でリセットする。最後に 2 つの配列を消去する。
    pub fn reset_values(&mut self, angle_global: f32, point_global: [f32; 3], release: &mut dyn FnMut(usize)) {
        self.word_at_0xd4 = 0;
        self.word_at_0x130 = 0;
        self.word_at_0x134 = 0;
        self.float_at_0xdc = 0.0;
        self.word_at_0xd0 = 0;
        self.float_at_0xe4 = 0.0;
        self.angle_at_0xe8 = angle_global;
        self.float_at_0x10c = 0.0;
        self.point_at_0xf0 = point_global;
        self.word_at_0xfc = 0;
        self.point_at_0x100 = point_global;
        self.array_at_0x110.clear(release);
        self.array_at_0x120.clear(release);
    }
}

/// 本体 0x50 バイトと末尾 3 語が、部分ごとのゼロ初期化で作られるレコード。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroedBody {
    /// 先頭 0x50 バイト。
    pub head: [u8; 0x50],
    /// 末尾の 3 語。
    pub tail: [i32; 3],
}

impl Default for ZeroedBody {
    fn default() -> Self {
        Self { head: [0; 0x50], tail: [0; 3] }
    }
}

impl ZeroedBody {
    /// 両部分ともゼロ初期化して構築する（本体の構築子自体は空）。
    pub fn new_zeroed() -> Self {
        Self { head: [0; 0x50], tail: [0; 3] }
    }
}

/// 構築時に引数と大域値から組み立てられる値レコード。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ConstructedValues {
    /// オフセット 0x00 の整数。
    pub value_a: i32,
    /// オフセット 0x04 の小数。
    pub value_b: f32,
    /// オフセット 0x08 の小数。
    pub value_c: f32,
    /// オフセット 0x0c の小数。
    pub value_d: f32,
    /// オフセット 0x10 の小数。
    pub value_e: f32,
    /// オフセット 0x14 の語。
    pub word_at_0x14: i32,
    /// オフセット 0x18 の語。
    pub word_at_0x18: i32,
    /// オフセット 0x1c の語。
    pub word_at_0x1c: i32,
    /// 点。
    pub point: [f32; 3],
    /// オフセット 0x2c の小数。
    pub value_at_0x2c: f32,
}

impl ConstructedValues {
    /// 正典の代入順序で構築する。途中で c／d は 0 にされてから
    /// 大域時刻 + 引数で上書きされ、0x2c は 0 の後に大域の
    /// 倍精度値を小数へ変換して書かれる。
    pub fn new_with_values(a: i32, b: f32, c: f32, d: f32, e: f32, time_value: f32, global_double: f64, global_point: [f32; 3]) -> Self {
        let mut record = Self::default();
        record.value_c = 0.0;
        record.value_d = 0.0;
        record.word_at_0x14 = 0;
        record.value_at_0x2c = 0.0;
        record.value_a = a;
        record.value_b = b;
        record.value_c = time_value + c;
        record.value_d = time_value + d;
        record.word_at_0x18 = 0;
        record.word_at_0x1c = 0;
        record.value_e = e;
        let combined = global_double;
        record.point = global_point;
        record.value_at_0x2c = combined as f32;
        record
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::wv_b19_records2::*;

    #[test]
    fn vector_and_block_copies() {
        let mut record = VectorRecord::default();
        record.assign_vector(&[1, 2, 3], 9);
        assert_eq!(record, VectorRecord { vector: [1, 2, 3], value_at_0xac: 9, value_at_0xa10: 0 });
        let source = BlockRecord { block: [1, 2, 3, 4], value_at_0x10: 5, value_at_0x14: 6, value_at_0x18: 7.5, value_at_0x1c: 8 };
        let mut copied = BlockRecord::default();
        copied.copy_from(&source);
        assert_eq!(copied, source);
        let part_source = CopiedPart { point_at_0x28: [1.0; 3], point_at_0x34: [2.0; 3], point_at_0x40: [3.0; 3], bytes_at_0x4c: [9; 7] };
        let mut part = CopiedPart::default();
        part.copy_from(&part_source);
        assert_eq!(part, part_source);
    }

    #[test]
    fn triple_block_reset_and_zeroed_body() {
        let mut record = TripleBlockRecord { state: 5, first: [1; 0x58], second: [2; 0x58], third: [3; 0x58] };
        record.reset_blocks();
        assert_eq!(record, TripleBlockRecord::default());
        assert_eq!(ZeroedBody::new_zeroed(), ZeroedBody::default());
    }

    #[test]
    fn timer_and_global_bits() {
        let mut timer = TimerRecord { word_at_0x94: 0, value_at_0x9c: 2.5 };
        timer.stamp_with_time(1.5, 2.5);
        assert_eq!(timer.word_at_0x94, 1.5f32.to_bits());
        assert_eq!(timer.value_at_0x9c, 1.5);
        let mut timer2 = TimerRecord { word_at_0x94: 0, value_at_0x9c: 3.5 };
        timer2.stamp_with_time(1.5, 2.5);
        assert_eq!(timer2.value_at_0x9c, 3.5);
        let mut bits = GlobalBitsRecord::default();
        bits.store_global_bits(-0.25);
        assert_eq!(bits.word_at_0x94, (-0.25f32).to_bits());
    }

    #[test]
    fn keyed_pairs_write_on_match_only() {
        let mut record = KeyedPairRecord { keys: [100, 200], pairs: [(0.0, 0.0); 2] };
        record.apply_key(200, 8.0, 4.25);
        assert_eq!(record.pairs, [(0.0, 0.0), (8.0, 4.25)]);
        record.apply_key(300, 1.0, 1.0);
        assert_eq!(record.pairs, [(0.0, 0.0), (8.0, 4.25)]);
    }

    #[test]
    fn owner_reset_order_and_array_clear() {
        let mut released = Vec::new();
        let mut record = OwnerResetRecord {
            word_at_0xd0: 1, word_at_0xd4: 1, float_at_0xdc: 1.0, float_at_0xe4: 1.0,
            angle_at_0xe8: 0.0, point_at_0xf0: [9.0; 3], word_at_0xfc: 1,
            point_at_0x100: [9.0; 3], float_at_0x10c: 1.0, word_at_0x130: 1, word_at_0x134: 1,
            array_at_0x110: ArrayState { base: 111, size: 2, max_size: 4 },
            array_at_0x120: ArrayState { base: 0, size: 3, max_size: 5 },
        };
        {
            let mut release = |base: usize| released.push(base);
            record.reset_values(7.0, [1.0, 2.0, 3.0], &mut release);
        }
        assert_eq!(released, vec![111]);
        assert_eq!(record.angle_at_0xe8, 7.0);
        assert_eq!(record.point_at_0x100, [1.0, 2.0, 3.0]);
        assert_eq!(record.array_at_0x110, ArrayState::default());
        // 空の配列は消去で触らない。
        assert_eq!(record.array_at_0x120, ArrayState { base: 0, size: 3, max_size: 5 });
    }

    #[test]
    fn constructed_values_order() {
        let record = ConstructedValues::new_with_values(1, 2.0, 3.0, 4.0, 5.0, 10.0, 6.5, [7.0, 8.0, 9.0]);
        assert_eq!(record.value_a, 1);
        assert_eq!(record.value_c, 13.0);
        assert_eq!(record.value_d, 14.0);
        assert_eq!(record.value_at_0x2c, 6.5);
        assert_eq!(record.point, [7.0, 8.0, 9.0]);
    }

    #[test]
    fn dual_handle_clear_sequence() {
        let mut owner = DualHandleOwner::default();
        let log = std::cell::RefCell::new(Vec::new());
        {
            let mut valid1 = |_: &HandleState| true;
            let mut first1 = |_: &mut HandleState| log.borrow_mut().push("f1");
            let mut second1 = |_: &mut HandleState| log.borrow_mut().push("s1");
            let mut ops1 = HandleClearOps { is_valid: &mut valid1, release_first: &mut first1, release_second: &mut second1 };
            let mut valid2 = |_: &HandleState| false;
            let mut first2 = |_: &mut HandleState| log.borrow_mut().push("f2");
            let mut second2 = |_: &mut HandleState| log.borrow_mut().push("s2");
            let mut ops2 = HandleClearOps { is_valid: &mut valid2, release_first: &mut first2, release_second: &mut second2 };
            owner.clear_both(&mut ops1, &mut ops2);
        }
        assert_eq!(*log.borrow(), vec!["f1", "s1"]);
    }
}
