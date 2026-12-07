//! 転送ラッパ群。引数をそのまま内側の処理へ渡し、戻り値をそのまま
//! 返す行と、2 フィールドをそのまま書き込む行を集める。
//!
//! 部分着地: 「新しいオブジェクトを生成して返す」2 行は、生成対象の
//! 型が台帳トレースからは確定しないため、生成シームを名前つきで
//! 残し、呼び出し順序（生成してそのまま返す）だけを中核として着地
//! させる。

/// バイト列コピーのシーム（コピー先・コピー元・長さ）。
pub trait ByteCopy {
    /// コピーを行う。
    fn copy(&mut self, dst: usize, src: usize, len: u32);
}

/// コピーシームへ (dst, src, len) をそのまま渡し、コピー先を返す。
pub fn forward_byte_copy(dst: usize, src: usize, len: u32, copier: &mut dyn ByteCopy) -> usize {
    copier.copy(dst, src, len);
    dst
}

/// 2 フィールドの保持体。整数と短整数を 1 つずつ持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IntPair {
    /// 整数フィールド。
    pub first: i32,
    /// 短整数フィールド。
    pub second: i16,
}

impl IntPair {
    /// 両フィールドへ引数をそのまま代入する。
    pub fn store_pair(&mut self, first: i32, second: i16) {
        self.first = first;
        self.second = second;
    }
}

/// 3 引数転送先のシーム。対象ごとに異なる内側メソッドへ委譲する。
pub trait TripleForward {
    /// 内側の処理へ (b, c) を渡す。
    fn invoke(&mut self, b: i32, c: i32);
}

/// 転送先 A への 3 引数転送。
pub fn forward_triple_a(target: &mut dyn TripleForward, b: i32, c: i32) {
    target.invoke(b, c);
}

/// 転送先 B への 3 引数転送。
pub fn forward_triple_b(target: &mut dyn TripleForward, b: i32, c: i32) {
    target.invoke(b, c);
}

/// 転送先 C への 3 引数転送。
pub fn forward_triple_c(target: &mut dyn TripleForward, b: i32, c: i32) {
    target.invoke(b, c);
}

/// 転送先 D への 3 引数転送。
pub fn forward_triple_d(target: &mut dyn TripleForward, b: i32, c: i32) {
    target.invoke(b, c);
}

/// オブジェクト生成のシーム。生成対象の型は後段で接続される。
pub trait ObjectFactory {
    /// 新しいオブジェクトを生成し、その識別子を返す。
    fn create(&mut self) -> usize;
}

/// 生成シームを 1 回呼び、結果をそのまま返す（生成行その 1）。
pub fn create_and_return_first(factory: &mut dyn ObjectFactory) -> usize {
    factory.create()
}

/// 生成シームを 1 回呼び、結果をそのまま返す（生成行その 2）。
pub fn create_and_return_second(factory: &mut dyn ObjectFactory) -> usize {
    factory.create()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Log {
        copies: Vec<(usize, usize, u32)>,
        triples: Vec<(i32, i32)>,
        creates: usize,
    }
    impl ByteCopy for Log {
        fn copy(&mut self, dst: usize, src: usize, len: u32) {
            self.copies.push((dst, src, len));
        }
    }
    impl TripleForward for Log {
        fn invoke(&mut self, b: i32, c: i32) {
            self.triples.push((b, c));
        }
    }
    impl ObjectFactory for Log {
        fn create(&mut self) -> usize {
            self.creates += 1;
            42
        }
    }

    #[test]
    fn byte_copy_forwards_args_and_returns_dst() {
        let mut log = Log::default();
        assert_eq!(forward_byte_copy(100, 200, 16, &mut log), 100);
        assert_eq!(log.copies, vec![(100, 200, 16)]);
    }

    #[test]
    fn pair_store_and_triple_forward_pass_values_through() {
        let mut pair = IntPair::default();
        pair.store_pair(-7, 1234);
        assert_eq!((pair.first, pair.second), (-7, 1234));
        let mut log = Log::default();
        forward_triple_a(&mut log, 3, -4);
        forward_triple_d(&mut log, 5, 6);
        assert_eq!(log.triples, vec![(3, -4), (5, 6)]);
    }

    #[test]
    fn create_wrappers_call_factory_once() {
        let mut log = Log::default();
        assert_eq!(create_and_return_first(&mut log), 42);
        assert_eq!(create_and_return_second(&mut log), 42);
        assert_eq!(log.creates, 2);
    }
}
