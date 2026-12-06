//! スプラインデータの下書き：等価判定、制御点列に対する基底重みの合成
//! （非圧縮・圧縮の2経路）、制御点のストリーム読み込み、ビューア文字列。

/// スプラインデータの状態。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SplineData {
    /// 制御点数。
    pub control_point_count: u32,
    /// 圧縮制御点数。
    pub compact_control_point_count: u32,
    /// 非圧縮制御点列。
    pub control_points: Vec<f32>,
    /// 圧縮制御点列（i16）。
    pub compact_control_points: Vec<i16>,
    /// 基底の等価キー。
    pub base_equal_key: u32,
}

impl SplineData {
    /// 等価判定。基底判定が一致し、相手の制御点数と圧縮制御点数が双方とも
    /// 自分と一致する場合だけ真。
    pub fn is_equal(&self, other: &Self, base_match: bool) -> bool {
        if base_match
            && other.control_point_count == self.control_point_count
            && other.compact_control_point_count == self.compact_control_point_count
        {
            return true;
        }
        false
    }

    /// 非圧縮経路の評価。基底計算シームが返す（先頭インデックス, 末尾
    /// インデックス, 重み列）を使い、開始オフセット＋先頭×次元の位置から
    /// 重み付き和を取る。最初の項は代入、以降は加算。
    pub fn evaluate_plain(
        &self,
        dimension: usize,
        control_point_offset: usize,
        basis: (usize, usize, Vec<f32>),
        out: &mut [f32],
    ) {
        let (first, max, weights) = basis;
        let mut src = control_point_offset + first * dimension;
        for j in 0..dimension {
            out[j] = weights[0] * self.control_points[src];
            src += 1;
        }
        for i in (first + 1)..=max {
            let w = weights[i - first];
            for j in 0..dimension {
                out[j] += w * self.control_points[src];
                src += 1;
            }
        }
    }

    /// 圧縮経路の評価。基底計算シームで（先頭, 末尾, 重み列）を得て、
    /// ハンドル位置から次元×4 バイト分を非圧縮化シームで展開し、重み付き和
    /// を取る。各項ごとに展開位置を次元分進める。
    pub fn evaluate_compact(
        &self,
        dimension: usize,
        handle: usize,
        offset: f32,
        half_range: f32,
        basis: (usize, usize, Vec<f32>),
        decompact: impl Fn(&[i16], f32, f32, &mut [f32]),
        out: &mut [f32],
    ) {
        let (first, max, weights) = basis;
        let mut points = vec![0.0f32; dimension * (max - first + 1).max(1)];
        let start = dimension * first + handle;
        let slice = &self.compact_control_points[start.min(self.compact_control_points.len())..];
        decompact(slice, offset, half_range, &mut points);
        for j in 0..dimension {
            out[j] = points[j] * weights[0];
        }
        let mut index = dimension;
        for i in (first + 1)..=max {
            let w = weights[i - first];
            for j in 0..dimension {
                out[j] += points[index] * w;
                index += 1;
            }
        }
    }
}

/// ストリーム読み込みイベント。
#[derive(Debug, Clone, PartialEq)]
pub enum LoadEvent {
    /// 基底読み込み。
    BaseLoad,
    /// 制御点数を読み込んだ。
    ReadControlPointCount(u32),
    /// 非圧縮制御点列を既存バッファへ読み込んだ（要素数）。
    ReadControlPoints(usize),
    /// 圧縮制御点数を読み込んだ。
    ReadCompactCount(u32),
    /// 圧縮制御点列を既存バッファへ読み込んだ（要素数）。
    ReadCompactPoints(usize),
}

/// 制御点のストリーム読み込み。基底読み込み→制御点数→（0でなければ既存
/// バッファへ要素数分読み込み）→圧縮制御点数→（0でなければ読み込み）の順。
/// バッファの再確保は行わない。
pub fn load_control_points(
    data: &mut SplineData,
    counts_and_values: (u32, &[f32], u32, &[i16]),
    events: &mut Vec<LoadEvent>,
) {
    events.push(LoadEvent::BaseLoad);
    let (count, values, compact_count, compact_values) = counts_and_values;
    data.control_point_count = count;
    events.push(LoadEvent::ReadControlPointCount(count));
    if count != 0 {
        let n = (count as usize).min(values.len()).min(data.control_points.len());
        data.control_points[..n].copy_from_slice(&values[..n]);
        events.push(LoadEvent::ReadControlPoints(count as usize));
    }
    data.compact_control_point_count = compact_count;
    events.push(LoadEvent::ReadCompactCount(compact_count));
    if compact_count != 0 {
        let n = (compact_count as usize)
            .min(compact_values.len())
            .min(data.compact_control_points.len());
        data.compact_control_points[..n].copy_from_slice(&compact_values[..n]);
        events.push(LoadEvent::ReadCompactPoints(compact_count as usize));
    }
}

/// ビューア文字列の生成。基底文字列の後に、見出し1件と数値項目2件
/// （オフセット 0x10 と 0x14 の値）を追加する。
pub fn viewer_strings(base: &[String], value_at_10: u32, value_at_14: u32) -> Vec<String> {
    let mut out = base.to_vec();
    out.push("NiBSplineData".to_string());
    out.push(format!("m_uiControlPointCount: {value_at_10}"));
    out.push(format!("m_uiCompactControlPointCount: {value_at_14}"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_checks_counts() {
        let a = SplineData {
            control_point_count: 4,
            compact_control_point_count: 2,
            ..Default::default()
        };
        let b = a.clone();
        assert!(a.is_equal(&b, true));
        assert!(!a.is_equal(&b, false));
        let mut c = a.clone();
        c.compact_control_point_count = 3;
        assert!(!a.is_equal(&c, true));
    }

    #[test]
    fn plain_weighted_sum() {
        let data = SplineData {
            control_points: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
            ..Default::default()
        };
        let mut out = [0.0f32; 2];
        // 先頭0・末尾1・重み [0.25, 0.75]: (0.25*1+0.75*3, 0.25*2+0.75*4)
        data.evaluate_plain(2, 0, (0, 1, vec![0.25, 0.75]), &mut out);
        assert_eq!(out, [2.5, 3.5]);
    }

    #[test]
    fn compact_weighted_sum() {
        let data = SplineData {
            compact_control_points: vec![10, 20, 30, 40],
            ..Default::default()
        };
        let mut out = [0.0f32; 2];
        data.evaluate_compact(
            2,
            0,
            0.0,
            1.0,
            (0, 1, vec![0.5, 0.5]),
            |slice, _, _, points| {
                for (i, p) in points.iter_mut().enumerate() {
                    *p = slice[i] as f32;
                }
            },
            &mut out,
        );
        assert_eq!(out, [20.0, 30.0]);
    }

    #[test]
    fn load_order_and_skip_empty() {
        let mut data = SplineData {
            control_points: vec![0.0; 2],
            compact_control_points: vec![0; 1],
            ..Default::default()
        };
        let mut events = Vec::new();
        load_control_points(&mut data, (2, &[9.0, 8.0], 0, &[]), &mut events);
        assert_eq!(data.control_points, vec![9.0, 8.0]);
        assert_eq!(
            events,
            vec![
                LoadEvent::BaseLoad,
                LoadEvent::ReadControlPointCount(2),
                LoadEvent::ReadControlPoints(2),
                LoadEvent::ReadCompactCount(0),
            ]
        );
    }
}
