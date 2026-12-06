//! ブレンド補間子の閲覧用文字列とストリーム読み込み。

use super::b039_blend::{BlendInterpolatorState, BlendItem};

impl BlendInterpolatorState {
    /// 閲覧用文字列の一覧を返す（中核部分）。
    ///
    /// クラス名・配列サイズ・各種フラグと合計・項目数・単一添字に加え、
    /// 有効項目ごとに優先度と重み類を整形する。子補間子自身の文字列は
    /// 呼び出し側シームで追加する。原典の 3 番目の項目（バイト大域値）は
    /// 意味が同定できないためシームとして残す。
    pub fn viewer_strings(&self) -> Vec<String> {
        let mut out = Vec::new();
        out.push("NiBlendInterpolator".to_string());
        out.push(format!("m_ucArraySize = {}", self.items.len()));
        out.push(format!(
            "m_bBlend = {}",
            (self.object_flags & 1) != 0
        ));
        out.push(format!("m_fWeightThreshold = {}", self.weight_threshold));
        out.push(format!("m_cHighPriority = {}", self.high_priority));
        out.push(format!(
            "m_cNextHighPriority = {}",
            self.next_high_priority
        ));
        out.push(format!(
            "m_fHighSumOfWeights = {}",
            self.high_sum_of_weights
        ));
        out.push(format!(
            "m_fNextHighSumOfWeights = {}",
            self.next_high_sum_of_weights
        ));
        out.push(format!(
            "m_bOnlyHighestWeight = {}",
            ((self.object_flags >> 1) & 1) != 0
        ));
        out.push(format!("m_ucInterpCount = {}", self.interp_count));
        out.push(format!("m_ucSingleIdx = {}", self.single_idx));
        for item in &self.items {
            if item.interpolator.is_some() {
                out.push(format!(
                    "m_cPriority = {}",
                    item.priority as u8
                ));
                out.push(format!("m_fWeight = {}", item.weight));
                out.push(format!(
                    "m_fNormalizedWeight = {}",
                    item.normalized_weight
                ));
                out.push(format!("m_fEaseSpinner = {}", item.ease_spinner));
            }
        }
        out
    }
}

/// バイト列を順に読む小さなカーソル（ストリーム読み込み用）。
pub struct BlendStreamCursor<'a> {
    /// 読み込み対象のバイト列
    pub data: &'a [u8],
    /// 現在位置
    pub pos: usize,
}

impl<'a> BlendStreamCursor<'a> {
    /// 先頭から読むカーソルを作る。
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// リトルエンディアンの f32 を読む。
    pub fn read_f32(&mut self) -> f32 {
        let b = &self.data[self.pos..self.pos + 4];
        self.pos += 4;
        f32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }

    /// リトルエンディアンの i32 を読む。
    pub fn read_i32(&mut self) -> i32 {
        let b = &self.data[self.pos..self.pos + 4];
        self.pos += 4;
        i32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }

    /// 1 バイト読む。
    pub fn read_u8(&mut self) -> u8 {
        let v = self.data[self.pos];
        self.pos += 1;
        v
    }
}

/// 項目 1 件をストリームから読み込む。
///
/// 補間子は読み込み済みオブジェクト解決シーム（`loaded_object`）から受け取り、
/// 重み・正規化重みを読み、優先度はストリームバージョンが
/// 0x0a01006e 未満なら i32 で読み（最小の i32 は -128 へ写す）、
/// それ以外は 1 バイトで読む。最後にイーズスピナーを読む。
pub fn load_blend_item(
    item: &mut BlendItem,
    loaded_object: Option<u32>,
    cursor: &mut BlendStreamCursor,
    stream_version: u32,
) {
    item.interpolator = loaded_object;
    item.weight = cursor.read_f32();
    item.normalized_weight = cursor.read_f32();
    if stream_version < 0x0a01_006e {
        let priority32 = cursor.read_i32();
        if priority32 == i32::MIN {
            item.priority = -128;
        } else {
            item.priority = priority32 as i8;
        }
    } else {
        item.priority = cursor.read_u8() as i8;
    }
    item.ease_spinner = cursor.read_f32();
}


#[cfg(test)]
mod tests {
    use super::*;

        #[test]
        fn load_item_old_version_maps_int_min_to_minus_128() {
            let mut bytes = Vec::new();
            bytes.extend_from_slice(&2.0f32.to_le_bytes());
            bytes.extend_from_slice(&0.5f32.to_le_bytes());
            bytes.extend_from_slice(&i32::MIN.to_le_bytes());
            bytes.extend_from_slice(&0.75f32.to_le_bytes());
            let mut cursor = BlendStreamCursor::new(&bytes);
            let mut item = BlendItem::default();
            load_blend_item(&mut item, Some(7), &mut cursor, 0x0a00_0000);
            assert_eq!(item.interpolator, Some(7));
            assert_eq!(item.weight, 2.0);
            assert_eq!(item.priority, -128);
            assert_eq!(item.ease_spinner, 0.75);
        }

        #[test]
        fn load_item_new_version_reads_byte_priority() {
            let mut bytes = Vec::new();
            bytes.extend_from_slice(&1.0f32.to_le_bytes());
            bytes.extend_from_slice(&1.0f32.to_le_bytes());
            bytes.push(0xfb);
            bytes.extend_from_slice(&0.5f32.to_le_bytes());
            let mut cursor = BlendStreamCursor::new(&bytes);
            let mut item = BlendItem::default();
            load_blend_item(&mut item, None, &mut cursor, 0x0a01_006e);
            assert_eq!(item.priority, -5);
        }
}