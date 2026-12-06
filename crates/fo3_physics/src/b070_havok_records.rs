//! B070 下書き: 埋め込み状態・2スロットレコード・量子化パッキング・レコードクリア。
//!
//! 台帳要素トレースの計算順序をそのまま写す下書き。検証は後段フェーズ。

use super::b070_havok_copies::{vec4_add, Vec4};

// ---------------------------------------------------------------------------
// G030:398 埋め込み状態レコードのコピー
// ---------------------------------------------------------------------------

/// 埋め込み状態レコード。種別まわりと浮動小数列、末尾フィールドを持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EmbeddedStateRecord {
    /// 種別。
    pub kind: u16,
    /// 補助値 02。
    pub unk02: u16,
    /// 補助値 04。
    pub unk04: u32,
    /// 補助値 06。
    pub unk06: u16,
    /// 浮動小数 f10。
    pub f10: f32,
    /// 整数として読み替える領域 40。
    pub unk40: u32,
    /// 浮動小数 f14。
    pub f14: f32,
    /// 整数として読み替える領域 44。
    pub unk44: u32,
    /// f18..f38 の浮動小数列 (9個)。
    pub mid: [f32; 9],
    /// 末尾浮動小数 f3c。
    pub f3c: f32,
    /// 末尾補助値 48。
    pub unk48: u32,
}

impl EmbeddedStateRecord {
    /// 元レコードをトレース順にコピーする (末尾は元への参照経由で読む)。
    pub fn assign_from(&mut self, source: &EmbeddedStateRecord) {
        self.kind = source.kind;
        self.unk02 = source.unk02;
        self.unk04 = source.unk04;
        self.unk06 = source.unk06;
        let a40 = source.unk40;
        self.f10 = source.f10;
        self.unk40 = a40;
        let a44 = source.unk44;
        self.f14 = source.f14;
        self.unk44 = a44;
        self.mid = source.mid;
        let tail: &EmbeddedStateRecord = source;
        self.f3c = tail.f3c;
        self.unk48 = tail.unk48;
    }
}

// ---------------------------------------------------------------------------
// G030:399 / 400 / 401 2つの変換スロットを持つレコード群の代入
// ---------------------------------------------------------------------------

/// 変換スロット (16成分) のコピー。元は専用コピー関数の呼び出しだった。
pub fn copy_transform_slot(dst: &mut [f32; 16], src: &[f32; 16]) {
    *dst = *src;
}

/// 2スロット + 末尾14浮動小数のレコード (G030:399)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DualSlotRecordA {
    /// 種別。
    pub kind: u32,
    /// 第1スロット。
    pub first: [f32; 16],
    /// 第2スロット。
    pub second: [f32; 16],
    /// 末尾浮動小数列 (オフセット 0x90..0xc4)。
    pub tail: [f32; 14],
}

impl DualSlotRecordA {
    /// トレース順に代入する。
    pub fn assign_from(&mut self, source: &DualSlotRecordA) {
        self.kind = source.kind;
        copy_transform_slot(&mut self.first, &source.first);
        copy_transform_slot(&mut self.second, &source.second);
        self.tail = source.tail;
    }
}

/// 2スロット + 末尾9浮動小数 + バイト塊コピーのレコード (G030:400)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DualSlotRecordB {
    /// 種別。
    pub kind: u32,
    /// 第1スロット。
    pub first: [f32; 16],
    /// 第2スロット。
    pub second: [f32; 16],
    /// 末尾浮動小数列 (オフセット 0x90..0xb0)。
    pub tail: [f32; 9],
    /// バイト塊として丸ごとコピーされる末尾領域。
    pub tail_block: [u8; 16],
}

impl DualSlotRecordB {
    /// トレース順に代入する (末尾塊はバイトコピー)。
    pub fn assign_from(&mut self, source: &DualSlotRecordB) {
        self.kind = source.kind;
        copy_transform_slot(&mut self.first, &source.first);
        copy_transform_slot(&mut self.second, &source.second);
        self.tail = source.tail;
        self.tail_block = source.tail_block;
    }
}

/// 2スロット + 埋め込み状態 + 末尾19浮動小数のレコード (G030:401)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DualSlotRecordC {
    /// 種別。
    pub kind: u32,
    /// 第1スロット。
    pub first: [f32; 16],
    /// 第2スロット。
    pub second: [f32; 16],
    /// 埋め込み状態。
    pub state: EmbeddedStateRecord,
    /// 末尾浮動小数列 (オフセット 0xe0..0x128)。
    pub tail: [f32; 19],
}

impl DualSlotRecordC {
    /// トレース順に代入する (状態はそのコピー関数経由)。
    pub fn assign_from(&mut self, source: &DualSlotRecordC) {
        self.kind = source.kind;
        copy_transform_slot(&mut self.first, &source.first);
        copy_transform_slot(&mut self.second, &source.second);
        self.state.assign_from(&source.state);
        self.tail = source.tail;
    }
}

// ---------------------------------------------------------------------------
// G030:403 スケール付き複製 (第4行だけ倍率を掛ける)
// ---------------------------------------------------------------------------

/// 複製元オブジェクト。先頭値・バイト値・2つの16成分行列を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScaledCloneSource {
    /// 先頭浮動小数。
    pub f1c: f32,
    /// バイト値。
    pub b20: u8,
    /// 第1行列。
    pub m1: [f32; 16],
    /// 第2行列。
    pub m2: [f32; 16],
}

/// 複製先オブジェクト (中身は元と同形)。
pub type ScaledCloneDest = ScaledCloneSource;

/// 元を複製し、倍率が 1.0 でなければ両行列の第4行 (添字12..15) へ倍率を掛ける。
///
/// 最後に呼ばれる仕上げ処理はシームとしてクロージャで受け取る (部分着地)。
pub fn clone_with_scale(
    src: &ScaledCloneSource,
    scale: f32,
    finalize: &mut dyn FnMut(&mut ScaledCloneDest),
) -> ScaledCloneDest {
    let mut dest = ScaledCloneDest {
        f1c: src.f1c,
        b20: src.b20,
        m1: [0.0; 16],
        m2: [0.0; 16],
    };
    copy_transform_slot(&mut dest.m1, &src.m1);
    copy_transform_slot(&mut dest.m2, &src.m2);
    let factor = scale;
    if factor != 1.0 {
        for i in 12..16 {
            dest.m1[i] *= factor;
        }
        let mut p = 12usize;
        for _ in 0..4 {
            dest.m2[p] *= factor;
            p += 1;
        }
    }
    finalize(&mut dest);
    dest
}

// ---------------------------------------------------------------------------
// G030:409 4成分を量子化して32ビットへ詰めるパッキング
// ---------------------------------------------------------------------------

/// 4つの浮動小数を量子化し、1つの32ビット値へ詰めて返す。
///
/// 各成分を 116.36363220214844 倍し、196736.5 を足した浮動小数のビット列から
/// 決まったマスクとシフトで取り出す。
pub fn pack_quantized_vec4(input: &[f32; 4]) -> u32 {
    let mut scaled = [0f32; 4];
    let mut biased = [0f32; 4];
    for i in 0..4 {
        scaled[i] = (input[i] as f64 * 116.36363220214844) as f32;
    }
    for i in 0..4 {
        biased[i] = (scaled[i] as f64 + 196736.5) as f32;
    }
    for i in 0..4 {
        scaled[i] = biased[i];
    }
    let u = [
        scaled[0].to_bits(),
        scaled[1].to_bits(),
        scaled[2].to_bits(),
        scaled[3].to_bits(),
    ];
    ((u[3] & 0xffff_ffc0) << 18)
        | ((u[2] & 0x3fc0) << 10)
        | ((u[1] & 0x3fc0) << 2)
        | ((u[0] >> 6) & 0xff)
}

// ---------------------------------------------------------------------------
// G030:424 種別付きレコード列のクリア走査
// ---------------------------------------------------------------------------

/// クリア対象レコード。種別・線形値・角値・位置を持つ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClearRecord {
    /// 種別 (0, 1, 2, 3 のいずれか。その他は異常停止)。
    pub kind: i32,
    /// 線形値。
    pub linear: Vec4,
    /// 角値。
    pub angular: Vec4,
    /// 位置。
    pub position: Vec4,
}

/// レコード列を走査し、種別ごとに線形値・角値を消去する。
///
/// 種別 0 の連続区間では位置へオフセットを加える。種別 3 で即座に終了する。
/// 終端が None の場合は列の最後までを範囲とする (元の番兵表現に相当)。
/// 未知の種別では panic する (元のデバッグ停止に相当)。
pub fn clear_records(records: &mut [ClearRecord], end: Option<usize>, offset: Vec4) {
    let limit = end.unwrap_or(records.len());
    let mut cur = 0usize;
    while cur < limit {
        match records[cur].kind {
            1 | 2 => {
                records[cur].linear = [0.0; 4];
                records[cur].angular = [0.0; 4];
                cur += 1;
            }
            0 => {
                loop {
                    records[cur].linear = [0.0; 4];
                    records[cur].angular = [0.0; 4];
                    records[cur].position = vec4_add(records[cur].position, offset);
                    cur += 1;
                    if !(cur < limit && records[cur.min(limit - 1)].kind == 0 && cur < limit) {
                        break;
                    }
                    if cur >= limit {
                        break;
                    }
                }
            }
            3 => return,
            _ => panic!("clear_records: unknown record kind"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_zero_input() {
        // 入力 0: scaled=0, biased=196736.5。そのビット列からの手計算値。
        let biased = 196736.5f32.to_bits();
        let expect = ((biased & 0xffff_ffc0) << 18)
            | ((biased & 0x3fc0) << 10)
            | ((biased & 0x3fc0) << 2)
            | ((biased >> 6) & 0xff);
        assert_eq!(pack_quantized_vec4(&[0.0; 4]), expect);
    }

    #[test]
    fn clear_records_kinds() {
        let mut recs = vec![
            ClearRecord { kind: 0, linear: [1.0; 4], angular: [2.0; 4], position: [10.0, 0.0, 0.0, 0.0] },
            ClearRecord { kind: 0, linear: [1.0; 4], angular: [2.0; 4], position: [20.0, 0.0, 0.0, 0.0] },
            ClearRecord { kind: 1, linear: [3.0; 4], angular: [4.0; 4], position: [30.0, 0.0, 0.0, 0.0] },
            ClearRecord { kind: 3, linear: [5.0; 4], angular: [6.0; 4], position: [40.0, 0.0, 0.0, 0.0] },
            ClearRecord { kind: 1, linear: [7.0; 4], angular: [8.0; 4], position: [50.0, 0.0, 0.0, 0.0] },
        ];
        clear_records(&mut recs, None, [100.0, 0.0, 0.0, 0.0]);
        assert_eq!(recs[0].position[0], 110.0);
        assert_eq!(recs[1].position[0], 120.0);
        assert_eq!(recs[0].linear, [0.0; 4]);
        assert_eq!(recs[2].linear, [0.0; 4]);
        assert_eq!(recs[2].position[0], 30.0);
        // 種別3で終了するので、それ以降は手付かず。
        assert_eq!(recs[4].linear, [7.0; 4]);
    }
}
