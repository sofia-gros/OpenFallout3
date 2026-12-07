//! 対称 3x3 行列の三重対角化と固有値反復、およびストリーム読み込み。
//!
//! 計算の順序は台帳トレースの要素列に従う。

use super::b050_matrix3::{zero_small_values_with_threshold, Matrix3Entries};

/// 回転を 1 組の要素へ適用する。右要素は元の左要素と元の右要素から計算する。
fn rotate_pair(left: &mut f32, right: &mut f32, cosine: f32, sine: f32) {
    let old_right = *right;
    *right = sine * *left + cosine * old_right;
    *left = cosine * *left - sine * old_right;
}

impl Matrix3Entries {
    /// 対称行列を三重対角形へ変形する。対角を `diag`、副対角を `subd` へ書き、
    /// 第3列の符号反転が必要な場合に true を返す。
    pub fn tridiagonalize(&mut self, diag: &mut [f32; 3], subd: &mut [f32; 2]) -> bool {
        let e = self.entries;
        let mut m01 = e[0][1];
        let mut m02 = e[0][2];
        let m11 = e[1][1];
        let m12 = e[1][2];
        let m22 = e[2][2];
        diag[0] = e[0][0];
        if m02.abs() >= 1e-8 {
            subd[0] = (m02 * m02 + m01 * m01).sqrt();
            let inv = 1.0 / subd[0];
            m01 *= inv;
            m02 *= inv;
            let tmp = 2.0 * m01 * m12 + m02 * (m22 - m11);
            diag[1] = m11 + m02 * tmp;
            diag[2] = m22 - m02 * tmp;
            subd[1] = m12 - m01 * tmp;
            self.entries = [[1.0, 0.0, 0.0], [0.0, m01, m02], [0.0, m02, -m01]];
            true
        } else {
            diag[1] = m11;
            diag[2] = m22;
            subd[0] = m01;
            subd[1] = m12;
            self.entries = Matrix3Entries::identity().entries;
            false
        }
    }

    /// 三重対角形の固有値を最大 32 回の反復で求める。収束したら true。
    /// 反復途中の 2x2 ブロックが分離した場合はそのブロックを直接対角化して true を返す。
    pub fn eigen_solve(&mut self, diagonal: &mut [f32; 3], subdiagonal: &mut [f32; 2]) -> bool {
        for _iteration in 0..32 {
            let mut sum = diagonal[0].abs() + diagonal[1].abs();
            if subdiagonal[0].abs() + sum == sum {
                subdiagonal[0] = 0.0;
                sum = diagonal[1].abs() + diagonal[2].abs();
                if subdiagonal[1].abs() + sum == sum {
                    subdiagonal[1] = 0.0;
                    return true;
                }
                sum = diagonal[2] + diagonal[1];
                let difference = diagonal[1] - diagonal[2];
                let discriminant = (difference * difference + 4.0 * subdiagonal[1] * subdiagonal[1]).sqrt();
                let low = 0.5 * (sum - discriminant);
                let high = 0.5 * (sum + discriminant);
                let (mut cosine, mut sine) = if difference >= 0.0 {
                    (subdiagonal[1], diagonal[1] - low)
                } else {
                    (diagonal[2] - low, subdiagonal[1])
                };
                let scratch = 1.0 / (cosine * cosine + sine * sine).sqrt();
                cosine *= scratch;
                sine *= scratch;
                for row in 0..3 {
                    let row_ref = &mut self.entries[row];
                    let mut left = row_ref[1];
                    let mut right = row_ref[2];
                    rotate_pair(&mut left, &mut right, cosine, sine);
                    row_ref[1] = left;
                    row_ref[2] = right;
                }
                diagonal[1] = low;
                diagonal[2] = high;
                subdiagonal[1] = 0.0;
                return true;
            }
            sum = diagonal[1].abs() + diagonal[2].abs();
            if subdiagonal[1].abs() + sum == sum {
                subdiagonal[1] = 0.0;
                sum = diagonal[0].abs() + diagonal[1].abs();
                if subdiagonal[0].abs() + sum == sum {
                    subdiagonal[0] = 0.0;
                    return true;
                }
                sum = diagonal[0] + diagonal[1];
                let difference = diagonal[0] - diagonal[1];
                let discriminant = (difference * difference + 4.0 * subdiagonal[0] * subdiagonal[0]).sqrt();
                let low = 0.5 * (sum - discriminant);
                let high = 0.5 * (sum + discriminant);
                let (mut cosine, mut sine) = if difference >= 0.0 {
                    (subdiagonal[0], diagonal[0] - low)
                } else {
                    (diagonal[1] - low, subdiagonal[0])
                };
                let scratch = 1.0 / (cosine * cosine + sine * sine).sqrt();
                cosine *= scratch;
                sine *= scratch;
                for row in 0..3 {
                    let row_ref = &mut self.entries[row];
                    let mut left = row_ref[0];
                    let mut right = row_ref[1];
                    rotate_pair(&mut left, &mut right, cosine, sine);
                    row_ref[0] = left;
                    row_ref[1] = right;
                }
                diagonal[0] = low;
                diagonal[1] = high;
                subdiagonal[0] = 0.0;
                return true;
            }
            // 一般の 1 ステップ。
            let mut ratio = (diagonal[1] - diagonal[0]) / (2.0 * subdiagonal[0]);
            let mut root = (ratio * ratio + 1.0).sqrt();
            let mut off = subdiagonal[1];
            let mut shifted = diagonal[2] - diagonal[0];
            if ratio >= 0.0 {
                shifted += subdiagonal[0] / (ratio + root);
            } else {
                shifted += subdiagonal[0] / (ratio - root);
            }
            let (mut sine, mut cosine);
            if off.abs() >= shifted.abs() {
                ratio = shifted / off;
                sine = 1.0 / (ratio * ratio + 1.0).sqrt();
                cosine = ratio * sine;
            } else {
                ratio = off / shifted;
                cosine = 1.0 / (ratio * ratio + 1.0).sqrt();
                sine = ratio * cosine;
            }
            for row in 0..3 {
                let row_ref = &mut self.entries[row];
                let mut left = row_ref[1];
                let mut right = row_ref[2];
                rotate_pair(&mut left, &mut right, cosine, sine);
                row_ref[1] = left;
                row_ref[2] = right;
            }
            let mut update = (diagonal[1] - diagonal[2]) * sine + 2.0 * subdiagonal[1] * cosine;
            let coupled = cosine * subdiagonal[0];
            off = sine * subdiagonal[0];
            shifted = cosine * update - subdiagonal[1];
            update *= sine;
            if off.abs() >= shifted.abs() {
                ratio = shifted / off;
                root = (ratio * ratio + 1.0).sqrt();
                subdiagonal[1] = off * root;
                sine = 1.0 / root;
                cosine = ratio * sine;
            } else {
                ratio = off / shifted;
                root = (ratio * ratio + 1.0).sqrt();
                subdiagonal[1] = shifted * root;
                cosine = 1.0 / root;
                sine = ratio * cosine;
            }
            for row in 0..3 {
                let row_ref = &mut self.entries[row];
                let mut left = row_ref[0];
                let mut right = row_ref[1];
                rotate_pair(&mut left, &mut right, cosine, sine);
                row_ref[0] = left;
                row_ref[1] = right;
            }
            let middle = diagonal[1] - update;
            diagonal[2] += update;
            update = (diagonal[0] - middle) * sine + 2.0 * coupled * cosine;
            subdiagonal[0] = cosine * update - coupled;
            update *= sine;
            diagonal[1] = middle + update;
            diagonal[0] -= update;
        }
        false
    }

    /// 三重対角化と固有値反復を行い、固有ベクトル行列を列優先の 9 要素で返す。
    /// 第3列は三重対角化の戻り値が true のとき符号を反転する。
    pub fn eigen_matrix(&self, diag: &mut [f32; 3]) -> [f32; 9] {
        let mut record = *self;
        let mut intermediate = [0.0f32; 2];
        let negate = record.tridiagonalize(diag, &mut intermediate);
        record.eigen_solve(diag, &mut intermediate);
        let e = record.entries;
        let mut out = [0.0f32; 9];
        out[0] = e[0][0];
        out[1] = e[1][0];
        out[2] = e[2][0];
        out[3] = e[0][1];
        out[4] = e[1][1];
        out[5] = e[2][1];
        if negate {
            out[6] = -e[0][2];
            out[7] = -e[1][2];
            out[8] = -e[2][2];
        } else {
            out[6] = e[0][2];
            out[7] = e[1][2];
            out[8] = e[2][2];
        }
        out
    }

    /// ストリームから 9 要素を行優先の順で読み込む。読み取りは名前つきシームとしてクロージャで受ける。
    pub fn load_from_stream(&mut self, read_next: &mut dyn FnMut() -> f32) {
        for i in 0..3 {
            for j in 0..3 {
                self.entries[i][j] = read_next();
            }
        }
    }

    /// 小さい値を消してからストリームの 9 要素を読み込む。閾値と読み取りは名前つきシーム。
    pub fn read_matrix_from_stream(&mut self, threshold: f64, read_next: &mut dyn FnMut() -> f32) {
        zero_small_values_with_threshold(self, threshold);
        for i in 0..3 {
            for j in 0..3 {
                self.entries[i][j] = read_next();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::b050_matrix3::Matrix3Entries;

    #[test]
    fn tridiagonalize_diagonal_matrix() {
        let mut m = Matrix3Entries::from_rows([[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 5.0]]);
        let mut diag = [0.0; 3];
        let mut subd = [0.0; 2];
        let negate = m.tridiagonalize(&mut diag, &mut subd);
        assert!(!negate);
        assert_eq!(diag, [2.0, 3.0, 5.0]);
        assert_eq!(subd, [0.0, 0.0]);
        assert!(m.eigen_solve(&mut diag, &mut subd));
        assert_eq!(diag, [2.0, 3.0, 5.0]);
    }

    #[test]
    fn eigen_matrix_diagonal() {
        let m = Matrix3Entries::from_rows([[2.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 5.0]]);
        let mut diag = [0.0; 3];
        let out = m.eigen_matrix(&mut diag);
        assert_eq!(out, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(diag, [2.0, 3.0, 5.0]);
    }

    #[test]
    fn stream_load_order() {
        let mut m = Matrix3Entries::default();
        let mut values = (1..=9).map(|v| v as f32);
        m.load_from_stream(&mut || values.next().unwrap());
        assert_eq!(m.entries[0], [1.0, 2.0, 3.0]);
        assert_eq!(m.entries[2], [7.0, 8.0, 9.0]);
    }
}
