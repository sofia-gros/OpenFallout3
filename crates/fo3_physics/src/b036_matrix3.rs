//! 3x3行列まわりの下書き: 重み最大の対象選択、その場転置、別行列からの転置、
//! 可変長ノルム、行列ノルム、上三角の最大要素探索、チェーン分解の1行処理。

/// 重み最大の対象選択: 5つの重みを順に比べ、厳密に大きい場合のみ
/// 対応する対象へ差し替える。最後の6番目の重みが最大を超えた場合は
/// 対象なし（None）を返すという原典の癖をそのまま写す。
/// 引数 pairs は (対象識別子, 重み) の5件。
pub fn select_actor_by_max_weight(pairs: &[(u64, f32); 5], sixth_weight: f32) -> Option<u64> {
    let mut best = 0.0f32;
    let mut sel: Option<u64> = None;
    for (id, v) in pairs {
        if *v > best {
            sel = Some(*id);
            best = *v;
        }
    }
    if sixth_weight > best {
        return None;
    }
    sel
}

/// その場転置: 3x4 並びの要素 [1][0]↔[0][1]、[2][0]↔[0][2]、[2][1]↔[1][2]
/// を交換する。4列目は触らない。
pub fn transpose_in_place_3x4(m: &mut [[f32; 4]; 3]) {
    let t = m[1][0];
    m[1][0] = m[0][1];
    m[0][1] = t;
    let t = m[2][0];
    m[2][0] = m[0][2];
    m[0][2] = t;
    let t = m[2][1];
    m[2][1] = m[1][2];
    m[1][2] = t;
}

/// 別行列からの転置: 対角はそのまま、非対角を入れ替え、出力の各列の
/// 4番目成分は 0 にする。入力は列優先の4成分×3列。
pub fn transpose_from_columns(src: &[[f32; 4]; 3]) -> [[f32; 4]; 3] {
    let mut out = [[0.0f32; 4]; 3];
    out[0][0] = src[0][0];
    out[1][1] = src[1][1];
    out[2][2] = src[2][2];
    out[0][1] = src[1][0];
    out[1][0] = src[0][1];
    out[0][2] = src[2][0];
    out[2][0] = src[0][2];
    out[1][2] = src[2][1];
    out[2][1] = src[1][2];
    out
}

/// 可変長ノルム: 件数分の要素の二乗和の平方根。
pub fn variable_norm(elements: &[f32], count: usize) -> f32 {
    let mut sum = 0.0f32;
    for i in 0..count.min(elements.len()) {
        sum += elements[i] * elements[i];
    }
    sum.sqrt()
}

/// 行列ノルム: 3x4 並びから要素 [0,4,8, 1,5,9, 2,6,10] の順に
/// 二乗を加算していき平方根を返す（加算順序も原典どおり）。
pub fn matrix_frobenius_norm(m: &[f32; 12]) -> f32 {
    let order = [0usize, 4, 8, 1, 5, 9, 2, 6, 10];
    let mut sum = 0.0f32;
    for idx in order {
        sum = m[idx] * m[idx] + sum;
    }
    sum.sqrt()
}

/// 上三角の最大要素探索: i<j の要素だけを走査し、絶対値が現在最大以上
/// （>=）のたびに行・列・最大値を更新する。戻り値は (行, 列, 最大値)。
pub fn find_max_upper_element(m: &[[f32; 3]; 3]) -> (usize, usize, f32) {
    let mut max_val = 0.0f32;
    let mut row_out = 0usize;
    let mut col_out = 0usize;
    for i in 0..3 {
        for j in 0..3 {
            if i < j {
                let v = m[i][j].abs();
                if v >= max_val {
                    row_out = i;
                    max_val = v;
                    col_out = j;
                }
            }
        }
    }
    (row_out, col_out, max_val)
}

/// チェーン分解の正則化下限。
pub const CHAIN_DIAGONAL_FLOOR: f32 = 1.1920929e-7;

/// 対称3x3行列同士の積（下三角参照の計算に使う）。
fn mat3_mul(a: &[[f32; 3]; 3], b: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = a[r][0] * b[0][c] + a[r][1] * b[1][c] + a[r][2] * b[2][c];
        }
    }
    o
}

fn mat3_transpose(m: &[[f32; 3]; 3]) -> [[f32; 3]; 3] {
    let mut o = [[0.0; 3]; 3];
    for r in 0..3 {
        for c in 0..3 {
            o[r][c] = m[c][r];
        }
    }
    o
}

/// チェーン分解の1行分の出力。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChainRowOutput {
    /// 下三角（前行列の転置）
    pub lower: [[f32; 3]; 3],
    /// 対角ブロック（正則化・積の引き算・下限クランプ・反転シーム適用後）
    pub diag: [[f32; 3]; 3],
    /// 上三角（対角ブロック × 次行列）
    pub upper: [[f32; 3]; 3],
    /// 次行へ渡す行列
    pub next: [[f32; 3]; 3],
}

/// チェーン分解の1行処理の中核: 対角ブロックは paired 計算（シーム）の
/// 対称埋め＋正則化加算、次行列は最終行でなければ shared 計算（シーム）、
/// 最終行なら全ゼロ。下三角は前行列の転置、対角から下三角×前上三角の積を引き、
/// 対角成分を下限でクランプし、反転（シーム）を通してから次行列を掛けて上三角にする。
#[allow(clippy::too_many_arguments)]
pub fn process_chain_row(
    diag_paired: impl Fn(usize, usize) -> f32,
    next_shared: impl Fn(usize, usize) -> f32,
    is_last: bool,
    regularizer: f32,
    previous: &[[f32; 3]; 3],
    previous_upper: &[[f32; 3]; 3],
    invert_in_place: impl Fn(&mut [[f32; 3]; 3]),
) -> ChainRowOutput {
    let mut diag = [[0.0f32; 3]; 3];
    for r in 0..3 {
        for c in r..3 {
            let v = diag_paired(r, c);
            diag[c][r] = v;
            diag[r][c] = v;
        }
        diag[r][r] += regularizer;
    }
    let mut next = [[0.0f32; 3]; 3];
    if !is_last {
        for r in 0..3 {
            for c in 0..3 {
                next[r][c] = next_shared(r, c);
            }
        }
    }
    let lower = mat3_transpose(previous);
    let product = mat3_mul(&lower, previous_upper);
    for r in 0..3 {
        for c in 0..3 {
            diag[r][c] -= product[r][c];
        }
    }
    for i in 0..3 {
        diag[i][i] = diag[i][i].max(CHAIN_DIAGONAL_FLOOR);
    }
    invert_in_place(&mut diag);
    let upper = mat3_mul(&diag, &next);
    ChainRowOutput { lower, diag, upper, next }
}

/// 行列演算ブリッジ呼び出しの記録。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BridgeCall {
    /// 第1配列（相手の +0x10.. の4要素）
    pub b: [f32; 4],
    /// 第2配列（相手の +0x20.. の4要素）
    pub a: [f32; 4],
    /// スカラー引数（相手の +0x04）
    pub scalar: f32,
}

/// ブリッジ中核: 引数をポインタとして解釈した相手がヌルでなければ
/// 2配列を取り出してブリッジ計算（シーム）を呼び、その後必ず
/// 仮想スロット47（シーム）の結果を返す。
pub fn bridge_epsilon_check(
    target: Option<&( [f32; 4], [f32; 4], f32 )>,
    bridge: impl Fn(BridgeCall),
    v47: impl Fn() -> bool,
) -> bool {
    if let Some((b, a, scalar)) = target {
        bridge(BridgeCall { b: *b, a: *a, scalar: *scalar });
    }
    v47()
}

/// 塊の生成と提出の中核順序: 生成（シーム）が48バイト塊を作り、
/// 提出（シーム）がそれを受け取る。戻り値は提出側の戻り値。
pub fn build_and_submit_blob<B, R>(
    build: impl Fn() -> B,
    submit: impl Fn(B) -> R,
) -> R {
    let blob = build();
    submit(blob)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_by_weight() {
        let pairs = [(10, 0.5), (11, 0.9), (12, 0.9), (13, 0.1), (14, 0.2)];
        // 同点では先勝ち（厳密に大きい場合のみ差し替え）
        assert_eq!(select_actor_by_max_weight(&pairs, 0.0), Some(11));
        // 6番目が最大を超えると対象なし
        assert_eq!(select_actor_by_max_weight(&pairs, 1.5), None);
        // 全て0以下なら未選択のまま
        let zeros = [(1, 0.0), (2, -1.0), (3, 0.0), (4, 0.0), (5, 0.0)];
        assert_eq!(select_actor_by_max_weight(&zeros, 0.0), None);
    }

    #[test]
    fn transposes() {
        let mut m = [[1.0, 2.0, 3.0, 9.0], [4.0, 5.0, 6.0, 9.0], [7.0, 8.0, 10.0, 9.0]];
        transpose_in_place_3x4(&mut m);
        assert_eq!(m, [[1.0, 4.0, 7.0, 9.0], [2.0, 5.0, 8.0, 9.0], [3.0, 6.0, 10.0, 9.0]]);
        let src = [[1.0, 2.0, 3.0, 7.0], [4.0, 5.0, 6.0, 8.0], [9.0, 10.0, 11.0, 12.0]];
        let out = transpose_from_columns(&src);
        assert_eq!(out[0], [1.0, 4.0, 9.0, 0.0]);
        assert_eq!(out[1], [2.0, 5.0, 10.0, 0.0]);
        assert_eq!(out[2], [3.0, 6.0, 11.0, 0.0]);
    }

    #[test]
    fn norms() {
        assert_eq!(variable_norm(&[3.0, 4.0, 99.0], 2), 5.0);
        let m = [1.0, 0.0, 0.0, 99.0, 2.0, 0.0, 0.0, 99.0, 2.0, 0.0, 0.0, 99.0];
        // 対象要素は 1,2,2 の二乗和=9 → 3
        assert_eq!(matrix_frobenius_norm(&m), 3.0);
    }

    #[test]
    fn max_upper() {
        let m = [[0.0, -5.0, 3.0], [0.0, 0.0, 5.0], [0.0, 0.0, 0.0]];
        // >= 更新のため同点の後の要素 (1,2) が勝つ
        assert_eq!(find_max_upper_element(&m), (1, 2, 5.0));
    }

    #[test]
    fn chain_row() {
        let prev = [[0.0; 3]; 3];
        let prev_upper = [[0.0; 3]; 3];
        let out = process_chain_row(|r, c| if r == c { 2.0 } else { 0.0 }, |_, _| 0.0, true, 0.5, &prev, &prev_upper, |_| {});
        assert_eq!(out.diag[0][0], 2.5);
        assert_eq!(out.next, [[0.0; 3]; 3]);
        // 対角が負なら下限へクランプ
        let out2 = process_chain_row(|_, _| -3.0, |_, _| 0.0, true, 0.0, &prev, &prev_upper, |_| {});
        assert_eq!(out2.diag[1][1], CHAIN_DIAGONAL_FLOOR);
    }
}
