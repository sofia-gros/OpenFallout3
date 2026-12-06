//! MOPP キャッシュ形状メディエータの下書き。
//!
//! 整数初期化、5ポインタコピー、レコード列挙、軸範囲計算を
//! 台帳トレースどおりに写す。衝突ワールドへの委譲はシームにする。

/// 整数を 0 に初期化し、成功コード 1 を返す。
pub fn init_int_to_zero(value: &mut i32) -> i32 {
    *value = 0;
    1
}

/// 5つのポインタ幅値を連続コピーする（未使用引数は受け取るだけ）。
pub fn copy_five_pointers(source: &[usize; 5], dest: &mut [usize; 5]) {
    for i in 0..5 {
        dest[i] = source[i];
    }
}

/// 列挙レコード。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumRecord {
    /// ハンドル（走査位置）。
    pub handle: usize,
    /// 添字。
    pub index: i32,
}

/// コレクション列挙：個数分、先頭から順に (位置, 添字) を書き出す。
pub fn enumerate_records(handles: &[usize]) -> Vec<EnumRecord> {
    handles
        .iter()
        .enumerate()
        .map(|(i, h)| EnumRecord { handle: *h, index: i as i32 })
        .collect()
}

/// 観測元つきコレクション：構築時に元の個数を控える。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObservedCollection {
    /// 観測元トークン。
    pub source: i64,
    /// 構築時点の個数。
    pub item_count: u32,
}

impl ObservedCollection {
    /// 構築：元を控え、個数シームの戻りを保存する。
    pub fn new(source: i64, count: u32) -> Self {
        Self { source, item_count: count }
    }
}

/// 処理対象の種別集合（軸範囲計算を行う種別）。
pub const AXIS_RANGE_KINDS: [i32; 7] = [1, 2, 4, 5, 7, 12, 13];

/// 項目走査：個数が正の間、種別が対象集合に含まれる項目だけ
/// 軸範囲シームを呼び、カーソルを進める。
pub fn process_items(kinds: &[i32], mut on_item: impl FnMut(usize)) -> u32 {
    let mut processed = 0;
    for (cursor, kind) in kinds.iter().enumerate() {
        if AXIS_RANGE_KINDS.contains(kind) {
            on_item(cursor);
            processed += 1;
        }
    }
    processed
}

/// 衝突問い合わせの分岐記録。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollisionMode {
    /// 全件モード。
    All,
    /// 最近接モード（末尾フラグの書き換えあり）。
    Closest,
}

/// 問い合わせ分岐：入力フラグが立っていれば全件モード、
/// そうでなければ最近接モードで、結果の末尾フラグに「入力値が 0 か」を書く。
pub fn collision_query_mode(use_all: bool, input_flag: u8) -> (CollisionMode, bool) {
    if use_all {
        (CollisionMode::All, false)
    } else {
        (CollisionMode::Closest, input_flag == 0)
    }
}

/// 軸範囲（下限・上限）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AxisRange {
    /// 下限。
    pub lo: f32,
    /// 上限。
    pub hi: f32,
}

/// 軸範囲計算：各項目について、全頂点デルタとの内積から
/// dot-w / dot+w の最小最大を求める。頂点がなければ 0/0。
/// デルタは (x, y, z, w) の列、項目は軸端点 (x, y, z, 任意) を持つ。
pub fn compute_axis_ranges(deltas: &[[f32; 4]], item_axes: &[[f32; 4]]) -> Vec<AxisRange> {
    let mut out = Vec::with_capacity(item_axes.len());
    for axis in item_axes {
        if deltas.is_empty() {
            out.push(AxisRange { lo: 0.0, hi: 0.0 });
            continue;
        }
        let mut lo = f32::MAX;
        let mut hi = f32::MIN;
        for d in deltas {
            let dot = d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2];
            let l = dot - d[3];
            let h = dot + d[3];
            if l < lo { lo = l; }
            if h > hi { hi = h; }
        }
        out.push(AxisRange { lo, hi });
    }
    out
}

/// 破棄時の後始末：追加フィールドを 0 に戻す。
pub fn clear_extra_on_destroy(extra: &mut i32) {
    *extra = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_and_copy() {
        let mut v = 42;
        assert_eq!(init_int_to_zero(&mut v), 1);
        assert_eq!(v, 0);
        let mut d = [0usize; 5];
        copy_five_pointers(&[10, 20, 30, 40, 50], &mut d);
        assert_eq!(d, [10, 20, 30, 40, 50]);
    }

    #[test]
    fn enumerate_order() {
        let recs = enumerate_records(&[7, 8, 9]);
        assert_eq!(recs[1], EnumRecord { handle: 8, index: 1 });
        assert_eq!(recs.len(), 3);
    }

    #[test]
    fn process_kinds() {
        let mut seen = Vec::new();
        let n = process_items(&[1, 3, 4, 6, 13], |i| seen.push(i));
        assert_eq!(n, 3);
        assert_eq!(seen, vec![0, 2, 4]);
    }

    #[test]
    fn axis_ranges() {
        // デルタ (1,0,0,w=0.5) と (0,1,0,w=0.25)、軸 (1,0,0)
        // dot は 1 と 0 → lo=min(0.5,-0.25)=-0.25, hi=max(1.5,0.25)=1.5
        let r = compute_axis_ranges(&[[1.0, 0.0, 0.0, 0.5], [0.0, 1.0, 0.0, 0.25]], &[[1.0, 0.0, 0.0, 0.0]]);
        assert_eq!(r[0], AxisRange { lo: -0.25, hi: 1.5 });
        let empty = compute_axis_ranges(&[], &[[1.0, 0.0, 0.0, 0.0]]);
        assert_eq!(empty[0], AxisRange { lo: 0.0, hi: 0.0 });
    }

    #[test]
    fn mode_branch() {
        assert_eq!(collision_query_mode(true, 0), (CollisionMode::All, false));
        assert_eq!(collision_query_mode(false, 0), (CollisionMode::Closest, true));
        assert_eq!(collision_query_mode(false, 3), (CollisionMode::Closest, false));
    }
}
