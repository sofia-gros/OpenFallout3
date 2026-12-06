//! B021 ドラフト: 旧式レポート接触マネージャの形状ペア処理。
//!
//! 根拠はステップ1監査台帳の要素トレース。未接続の呼び先は名前つき
//! シームとして受け取り、意味を発明しない。

/// 形状ビュー（台帳 G256:6）。バイト列と部分形状オフセットで見る。
#[derive(Debug, Clone, Copy)]
pub struct ShapeBytes<'a> {
    /// 形状全体のバイト列
    pub bytes: &'a [u8],
    /// 部分形状へのオフセット
    pub subshape_offset: usize,
    /// 形状トークン
    pub token: usize,
}

impl ShapeBytes<'_> {
    fn u16_at(&self, offset: usize) -> u16 {
        let at = self.subshape_offset + offset;
        u16::from_le_bytes([self.bytes[at], self.bytes[at + 1]])
    }
}

/// レイ範囲（台帳 G256:6）。
#[derive(Debug, Clone, Copy)]
pub struct PairRange {
    /// 範囲先頭からの終端オフセット
    pub end_offset_from_base: i32,
    /// 範囲トークン
    pub token: usize,
}

/// 形状ペア処理の仕事（台帳 G256:6）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapePairWork {
    /// 第1形状トークン
    pub first_shape: usize,
    /// 第2形状トークン
    pub second_shape: usize,
    /// 範囲トークン
    pub range: usize,
    /// オーナトークン
    pub owner: usize,
    /// スクラッチ添字列
    pub scratch_indices: Vec<i32>,
}

/// 形状ペア処理のシーム（台帳 G256:6）。
pub trait ShapePairSeams {
    /// リスナ集合へ仕事を通知する。
    fn notify_listeners(&mut self, controller: usize, work: &ShapePairWork);
    /// 形状側リスナへ通知する。
    fn notify_shape(&mut self, shape_token: usize, work: &ShapePairWork);
}

/// 形状ペア処理オーナ（台帳 G256:6）。
#[derive(Debug, Clone, Copy)]
pub struct ShapePairOwner {
    /// 残り件数
    pub remaining_count: i32,
    /// コントローラトークン
    pub controller: usize,
    /// オーナトークン
    pub token: usize,
}

/// 形状ペアの処理（台帳 G256:6）。
/// 残り件数の後置減算が 0 でない間は即座に戻る。0 のときだけ
/// 両形状の件数の小さい方を残り件数にし、エントリ数分の
/// スクラッチを 0 で用意してリスナへ通知する。
pub fn process_shape_pair(
    owner: &mut ShapePairOwner,
    seams: &mut dyn ShapePairSeams,
    shape_a: &ShapeBytes,
    shape_b: &ShapeBytes,
    range: &PairRange,
) {
    let previous = owner.remaining_count;
    owner.remaining_count -= 1;
    if previous != 0 {
        return;
    }
    let count_b = shape_b.u16_at(0x96);
    let count_a = shape_a.u16_at(0x96);
    let next_count = if count_a < count_b { count_a } else { count_b };
    let mut work = ShapePairWork {
        first_shape: shape_a.token,
        second_shape: shape_b.token,
        range: range.token,
        owner: 0,
        scratch_indices: Vec::new(),
    };
    owner.remaining_count = next_count as i32;
    let entries = (range.end_offset_from_base - 16) / 48;
    work.owner = owner.token;
    work.scratch_indices = vec![0; entries.max(0) as usize];
    seams.notify_listeners(owner.controller, &work);
    if shape_a.u16_at(0x1f4) != 0 {
        seams.notify_shape(shape_a.token, &work);
    }
    if shape_b.u16_at(0x1f4) != 0 {
        seams.notify_shape(shape_b.token, &work);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shape_pair_gate() {
        struct PSeams;
        impl ShapePairSeams for PSeams {
            fn notify_listeners(&mut self, _c: usize, _w: &ShapePairWork) {}
            fn notify_shape(&mut self, _t: usize, _w: &ShapePairWork) {}
        }
        let mut owner = ShapePairOwner { remaining_count: 2, controller: 0, token: 9 };
        let bytes = vec![0u8; 0x200];
        let shape = ShapeBytes { bytes: &bytes, subshape_offset: 0, token: 1 };
        let range = PairRange { end_offset_from_base: 16, token: 3 };
        let mut seams = PSeams;
        process_shape_pair(&mut owner, &mut seams, &shape, &shape, &range);
        assert_eq!(owner.remaining_count, 1);
    }
}
