//! B075 下書き: 拘束チェーンの分解 (ブロック三重対角とスカラ三重対角)、
//! および一時接点配列まわりのクエリラッパ。
//!
//! 検証は後段フェーズで行う。

/// 3x3 行列 (行優先)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat3 {
    /// 要素 [行][列]。
    pub m: [[f32; 3]; 3],
}

impl Mat3 {
    /// 転置を作る。
    pub fn transposed(&self) -> Mat3 {
        let mut r = Mat3::default();
        for i in 0..3 {
            for j in 0..3 {
                r.m[i][j] = self.m[j][i];
            }
        }
        r
    }
    /// 行列積 self * other。
    pub fn product(&self, other: &Mat3) -> Mat3 {
        let mut r = Mat3::default();
        for i in 0..3 {
            for j in 0..3 {
                r.m[i][j] = self.m[i][0] * other.m[0][j]
                    + self.m[i][1] * other.m[1][j]
                    + self.m[i][2] * other.m[2][j];
            }
        }
        r
    }
    /// 差 self - other。
    pub fn sub(&self, other: &Mat3) -> Mat3 {
        let mut r = Mat3::default();
        for i in 0..3 {
            for j in 0..3 {
                r.m[i][j] = self.m[i][j] - other.m[i][j];
            }
        }
        r
    }
}

/// 対角成分の下限 (チェーン分解で使う微小値)。
pub const DIAGONAL_FLOOR: f32 = 1.1920929e-7;

/// ブロック三重対角の 1 行ぶんの出力 (下三角・対角・上三角)。
#[derive(Clone, Copy, Debug, Default)]
pub struct BlockRow {
    /// 下三角ブロック。
    pub lower: Mat3,
    /// 対角ブロック (分解後)。
    pub diag: Mat3,
    /// 上三角ブロック。
    pub upper: Mat3,
}

/// ブロック対角要素を作るシーム (剛体ペアと行列要素の対応付けは別系統)。
pub trait BlockChainSeam {
    /// 対角ブロック要素: 行 r・列 c のジャコビアン組から値を得る。
    fn paired(&mut self, row: usize, r: usize, c: usize) -> f32;
    /// 隣接ブロック要素: 次行との共有要素。
    fn shared(&mut self, row: usize, r: usize, c: usize) -> f32;
    /// 対角ブロックの逆行列適用 (分解の仕上げ)。
    fn invert_diag(&mut self, diag: &mut Mat3);
}

/// ブロック三重対角チェーン分解の下書き。
/// 各行で対称な対角ブロック (上三角を作って鏡写し) を組み、対角へ
/// 正則化を加え、隣接ブロック (最終行は零) を作り、前行の下三角の
/// 転置との積を引いて対角を確定し、対角成分を下限で切り上げ、
/// 逆行列適用を経て上三角 = 対角 × 隣接 を得る部分着地
/// (要素の対応付けと逆行列はシーム)。
pub fn decompose_block_chain<S: BlockChainSeam>(
    seam: &mut S,
    row_count: i32,
    regularizer: f32,
    out: &mut Vec<BlockRow>,
) {
    let mut mat_previous = Mat3::default();
    let mut upper = Mat3::default();
    for row in 0..row_count.max(0) as usize {
        let mut diag = Mat3::default();
        for r in 0..3 {
            for c in r..3 {
                let v = seam.paired(row, r, c);
                diag.m[c][r] = v;
                diag.m[r][c] = v;
            }
            diag.m[r][r] += regularizer;
        }
        let mut mat_next = Mat3::default();
        if (row as i32) < row_count - 1 {
            for r in 0..3 {
                for c in 0..3 {
                    mat_next.m[r][c] = seam.shared(row, r, c);
                }
            }
        }
        let lower = mat_previous.transposed();
        let mut result = BlockRow {
            lower,
            diag,
            upper: Mat3::default(),
        };
        let product = result.lower.product(&upper);
        result.diag = result.diag.sub(&product);
        for i in 0..3 {
            result.diag.m[i][i] = result.diag.m[i][i].max(DIAGONAL_FLOOR);
        }
        seam.invert_diag(&mut result.diag);
        result.upper = result.diag.product(&mat_next);
        mat_previous = mat_next;
        upper = result.upper;
        out.push(result);
    }
}

/// スカラ三重対角の 1 行ぶん (下・対角・上)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TriRow {
    /// 下成分。
    pub lower: f32,
    /// 対角成分。
    pub diagonal: f32,
    /// 上成分。
    pub upper: f32,
}

/// スカラ三重対角要素のシーム。
pub trait ScalarChainSeam {
    /// 対角要素 (自位置の組)。
    fn diagonal(&mut self, index: usize) -> f32;
    /// 隣接要素 (次行との組)。最終行では呼ばれない。
    fn adjacent(&mut self, index: usize) -> f32;
}

/// スカラ三重対角チェーン分解。
/// 対角は要素値 + 減衰、隣接は次があるときだけ取得し、
/// 対角 = 対角 - 前隣接 × 前上、を下限で切り上げ、
/// 上 = 隣接 / 対角 として前進する。
pub fn decompose_scalar_chain<S: ScalarChainSeam>(
    seam: &mut S,
    count: i32,
    damping: f32,
) -> Vec<TriRow> {
    let mut previous = 0.0f32;
    let mut upper = 0.0f32;
    let mut out = Vec::new();
    for index in 0..count.max(0) {
        let diagonal = seam.diagonal(index as usize) + damping;
        let adjacent = if index < count - 1 {
            seam.adjacent(index as usize)
        } else {
            0.0
        };
        let mut row = TriRow {
            lower: previous,
            diagonal: diagonal - previous * upper,
            upper: 0.0,
        };
        row.diagonal = row.diagonal.max(DIAGONAL_FLOOR);
        row.upper = adjacent / row.diagonal;
        previous = adjacent;
        upper = row.upper;
        out.push(row);
    }
    out
}

/// 一時接点配列の要約 (容量フラグ付き)。
#[derive(Clone, Copy, Debug, Default)]
pub struct TempContacts {
    /// 要素数ぶんの容量 (最上位ビットが「解放しない」印)。
    pub capacity: i32,
    /// 要素 1 個のバイト数。
    pub element_size: usize,
}

/// 一時配列の解放シーム。
pub trait TempAllocSeam {
    /// 要素数と要素サイズと整列種別を指定して解放する。
    fn free_array(&mut self, count: usize, element_size: usize, kind: u32);
    /// クエリ本体 (結果と接点配列を埋める)。
    fn run_query(&mut self, contacts: &mut TempContacts) -> u64;
}

/// クエリラッパ: 本体を実行し、接点配列の容量に解放禁止ビットが
/// 立っていなければ (容量の下位 30 ビット × 要素サイズ) を解放し、
/// 出力トークンをそのまま返す。
pub fn run_query_wrapper<S: TempAllocSeam>(seam: &mut S, output_token: u64) -> u64 {
    let mut contacts = TempContacts {
        capacity: i32::MIN,
        element_size: 32,
    };
    let _result = seam.run_query(&mut contacts);
    if (contacts.capacity as u32 & 0x8000_0000) == 0 {
        let capacity = (contacts.capacity as u32 & 0x3FFF_FFFF) as usize;
        seam.free_array(capacity, contacts.element_size, 0x17);
    }
    output_token
}

#[cfg(test)]
mod tests {
    use super::*;

    struct IdentitySeam;
    impl ScalarChainSeam for IdentitySeam {
        fn diagonal(&mut self, _index: usize) -> f32 {
            2.0
        }
        fn adjacent(&mut self, _index: usize) -> f32 {
            1.0
        }
    }

    /// スカラ分解: 対角 2, 隣接 1, 減衰 0 の 2 行。
    /// 1 行目: 対角 2, 上 0.5。2 行目: 下 1, 対角 2 - 1*0.5 = 1.5, 上 0。
    #[test]
    fn scalar_chain_two_rows() {
        let rows = decompose_scalar_chain(&mut IdentitySeam, 2, 0.0);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], TriRow { lower: 0.0, diagonal: 2.0, upper: 0.5 });
        assert_eq!(rows[1], TriRow { lower: 1.0, diagonal: 1.5, upper: 0.0 });
    }

    struct QuerySeam {
        freed: Option<(usize, usize, u32)>,
        capacity: i32,
    }
    impl TempAllocSeam for QuerySeam {
        fn free_array(&mut self, count: usize, element_size: usize, kind: u32) {
            self.freed = Some((count, element_size, kind));
        }
        fn run_query(&mut self, contacts: &mut TempContacts) -> u64 {
            contacts.capacity = self.capacity;
            contacts.element_size = 32;
            0
        }
    }

    /// 解放禁止ビットが無い容量 4 は解放され、立つ容量は解放されない。
    #[test]
    fn query_wrapper_free_rule() {
        let mut s = QuerySeam { freed: None, capacity: 4 };
        assert_eq!(run_query_wrapper(&mut s, 77), 77);
        assert_eq!(s.freed, Some((4, 32, 0x17)));
        let mut s2 = QuerySeam { freed: None, capacity: -2147483644 };
        run_query_wrapper(&mut s2, 1);
        assert_eq!(s2.freed, None);
    }
}
