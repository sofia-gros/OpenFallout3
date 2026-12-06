//! ビットマスク・符号エンコード・最小レコード初期化の純計算の下書き。

/// スタンドイン初期化レコード（G031:51 INIT-STORE）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct StandInRecord {
    /// 先頭識別値。
    pub unk00: u32,
    /// 有効フラグ相当。
    pub unk06: u16,
    /// 末尾値。
    pub unk08: u32,
}
/// スタンドインを初期化して返す値を作る：順に 1、識別値、0x20000 を入れる。
pub fn init_stand_in() -> StandInRecord {
    StandInRecord { unk06: 1, unk00: 0x00e8_5764, unk08: 0x0002_0000 }
}

/// 浮動小数ベクトルの初期化レコード（G031:113）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FloatInitRecord {
    /// 基準値が入る成分。
    pub unk18: f32,
    /// 0 になる成分列。
    pub tail: [f32; 4],
}
/// 4成分を 0 にし、基準成分へ与えられた定数を入れる。
pub fn init_float_record(record: &mut FloatInitRecord, base_value: f32) {
    record.tail = [0.0, 0.0, 0.0, 0.0];
    record.unk18 = base_value;
}

/// 時刻付きレコードの所有者（G031:126）。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TimedRecord {
    /// 成分。
    pub v: [f32; 7],
    /// 時刻。
    pub time: f32,
}
/// 時刻付きレコード所有者の状態。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TimedOwner {
    /// 有効かどうか。
    pub active: bool,
    /// 現在レコード。
    pub record: TimedRecord,
    /// 所有者側時刻。
    pub time: f32,
}
/// 未有効、または新しい時刻が既存より小さい場合だけレコードを採用する。
pub fn adopt_timed_record(owner: &mut TimedOwner, p: &TimedRecord) {
    if !owner.active || p.time < owner.record.time {
        owner.active = true;
        owner.record = *p;
        owner.time = p.time;
    }
}

/// セルビットを条件付きで立てる共通処理：対象ビットの2倍のビットが未設定なら加える。
fn add_cell_bit(p: &mut u32, bit: u32) {
    if *p & (bit * 2) == 0 { *p += bit; }
}
/// キーとフラグから最大3つのセルビットを立てる（G031:129）。
/// x/y/z はキー上位ビットの反転から作る。flag と異なる番号の段だけ処理する。
pub fn set_mask_cells(key: i32, mask: &mut u32, flag: i32) {
    let u = (key >> 4) as u32;
    let z = (!(u >> 3)) & 1;
    let y = (!(u >> 2)) & 1;
    let x = (!(u >> 1)) & 1;
    if flag != 0 { add_cell_bit(mask, 1u32 << (2 * (y + 2 * x))); }
    if flag != 1 { add_cell_bit(mask, 1u32 << (2 * (z + 2 * x + 4))); }
    if flag != 2 { add_cell_bit(mask, 1u32 << (2 * (z + 2 * y + 8))); }
}
/// セル追加シーム（G031:130 の呼び出し先）。
pub trait CellAdder {
    /// インデックスで指定されるセルをマスクへ加える。
    fn add_cell9(&mut self, mask: &mut i32, index: i32);
}
/// パック値から軸を選び、反転ビットで作ったインデックスでセル追加を呼ぶ（G031:130）。
pub fn add_packed_cell<A: CellAdder>(adder: &mut A, mask: &mut i32, packed_value: i32) {
    let axis = packed_value & 15;
    let bits = packed_value >> 4;
    let x = (!(bits >> 3)) & 1;
    let y = (!(bits >> 2)) & 1;
    let z = (!(bits >> 1)) & 1;
    if axis == 0 { adder.add_cell9(mask, y + 2 * z); }
    else if axis == 1 { adder.add_cell9(mask, x + 2 * z + 4); }
    else { adder.add_cell9(mask, x + 2 * y + 8); }
}

/// 3値の最大成分のインデックスとフラグを返す（G031:132）。
/// 順に [0]vs[1]、勝者 vs[2] を比べ、フラグは 0x80/0x40/0x20。
pub fn max_component(values: &[f32; 3]) -> (i32, u32) {
    let (mut idx, mut flag) = if values[0] > values[1] { (0i32, 0x80u32) } else { (1i32, 0x40u32) };
    if values[2] > values[idx as usize] { idx = 2; flag = 0x20; }
    (idx, flag)
}

/// 符号テーブルへのオフセット計算（G031:133）。アドレスではなくオフセット値を返す形で写す。
pub fn sign_table_offset(x: u32) -> u32 { (x >> 1) & 0x70 }

/// 符号マスク計算シーム：成分列から負数マスクを作る。
pub fn neg_mask(v: &[f32; 4]) -> u32 {
    (if v[0] < 0.0 {8} else {0}) | (if v[1] < 0.0 {4} else {0}) | (if v[2] < 0.0 {2} else {0}) | (if v[3] < 0.0 {1} else {0})
}
/// 2ベクトルの指定成分を 1 にしてから符号マスクを2バイトへ符号化する（G031:134）。
pub fn encode_sign_pair(a_in: &[f32; 4], b_in: &[f32; 4], i: usize, j: usize) -> [u8; 2] {
    let mut a = *a_in; let mut b = *b_in;
    a[i] = 1.0; b[j] = 1.0;
    let na = neg_mask(&a); let nb = neg_mask(&b);
    let out0 = (((na | 1) * 16) | (i as u32)) as u8;
    let hi = ((!nb) & 0xe) as u8;
    [out0, (hi << 4) + (j as u8)]
}

/// 符号ビットを集めて上位へ寄せ、追加ビット列の上位と合成する（G031:135）。
pub fn sign_bits_word(p: &[f32; 4], bits: f32) -> u16 {
    let a = if p[0] < 0.0 {8} else {0};
    let b = if p[1] < 0.0 {4} else {0};
    let c = if p[2] < 0.0 {2} else {0};
    let d = if p[3] < 0.0 {1} else {0};
    let mut mask: u32 = a | b | c | d;
    mask &= 14;
    mask <<= 4;
    (mask | (((bits.to_bits() >> 28) & 8) as u32)) as u16
}

/// 整数列を浮動小数列へビット再解釈で写す変換（G031:109）。
/// 先に [8] へ 4番目成分、次に [0..4] へ順に写し、その後モードで分岐する。
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ConvertSource {
    /// モード1判定値。
    pub mode0: i32,
    /// モード2判定値。
    pub mode1: i32,
    /// モード1用ベクトル。
    pub vec1: [f32; 4],
    /// モード2用基準ベクトル。
    pub base2: [f32; 4],
    /// 既定ベクトル。
    pub fallback: [f32; 4],
}
/// 変換を実行する。
pub fn convert_int_to_float(src: &ConvertSource, param_int: &[i32; 4], out: &mut [f32; 9]) {
    out[8] = f32::from_bits(param_int[3] as u32);
    out[0] = f32::from_bits(param_int[0] as u32);
    out[1] = f32::from_bits(param_int[1] as u32);
    out[2] = f32::from_bits(param_int[2] as u32);
    out[3] = f32::from_bits(param_int[3] as u32);
    if src.mode0 == 1 {
        out[4] = src.vec1[0]; out[5] = src.vec1[1]; out[6] = src.vec1[2]; out[7] = src.vec1[3];
        return;
    }
    if src.mode1 == 1 {
        let f = f32::from_bits(param_int[3] as u32);
        out[4] = src.base2[0] + f * out[0];
        out[5] = out[1] * f + src.base2[1];
        out[6] = out[2] * f + src.base2[2];
        out[7] = f * out[3] + src.base2[3];
        return;
    }
    out[4] = src.fallback[0]; out[5] = src.fallback[1]; out[6] = src.fallback[2]; out[7] = src.fallback[3];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stand_in_values() { let s = init_stand_in(); assert_eq!((s.unk06, s.unk08), (1, 0x20000)); assert_eq!(s.unk00, 0x00e85764); }
    #[test]
    fn max_comp() {
        assert_eq!(max_component(&[3.0, 1.0, 2.0]), (0, 0x80));
        assert_eq!(max_component(&[1.0, 3.0, 2.0]), (1, 0x40));
        assert_eq!(max_component(&[1.0, 2.0, 3.0]), (2, 0x20));
        // 同値では先勝ち側が残る: [2,2,1] -> idx1 flag0x40
        assert_eq!(max_component(&[2.0, 2.0, 1.0]), (1, 0x40));
    }
    #[test]
    fn sign_word() {
        // p all negative -> mask 15&14=14 <<4=224 ; bits 0 -> upper 0
        assert_eq!(sign_bits_word(&[-1.0, -1.0, -1.0, -1.0], 0.0), 224);
        // p positive -> 0
        assert_eq!(sign_bits_word(&[1.0, 1.0, 1.0, 1.0], 0.0), 0);
    }
    #[test]
    fn offset_calc() { assert_eq!(sign_table_offset(0xff), 0x70); assert_eq!(sign_table_offset(0), 0); assert_eq!(sign_table_offset(0x22), 0x10); }
    #[test]
    fn timed_adopt() {
        let mut o = TimedOwner::default();
        adopt_timed_record(&mut o, &TimedRecord { v: [1.0; 7], time: 5.0 });
        assert!(o.active && o.time == 5.0);
        adopt_timed_record(&mut o, &TimedRecord { v: [2.0; 7], time: 9.0 });
        assert_eq!(o.record.v[0], 1.0);
        adopt_timed_record(&mut o, &TimedRecord { v: [3.0; 7], time: 2.0 });
        assert_eq!(o.record.v[0], 3.0);
    }
    #[test]
    fn mask_cells_flag0() {
        // key=0 -> u=0, x=y=z=1 ; flag=0 skips first, does 2nd: bit=1<<(2*(1+2+4))=1<<14 ; 3rd: 1<<(2*(1+2+8))=1<<22
        let mut m = 0u32; set_mask_cells(0, &mut m, 0);
        assert_eq!(m, (1 << 14) + (1 << 22));
    }
    #[test]
    fn convert_fallback() {
        let src = ConvertSource { fallback: [9.0, 8.0, 7.0, 6.0], ..Default::default() };
        let mut out = [0.0f32; 9];
        convert_int_to_float(&src, &[0, 0, 0, 0], &mut out);
        assert_eq!(&out[4..8], &[9.0, 8.0, 7.0, 6.0]);
    }
    #[test]
    fn encode_pair() {
        // a all +, i=0 sets a[0]=1 (already +) na=0 ; b all -, j=1 sets b[1]=1 -> nb = 8|2|1=11 ; hi=(~11)&14=4 ; out0=((0|1)*16)|0=16 ; out1=(4<<4)+1=65
        assert_eq!(encode_sign_pair(&[1.0, 1.0, 1.0, 1.0], &[-1.0, -1.0, -1.0, -1.0], 0, 1), [16, 65]);
    }
}
