//! B037 下書き: パワードチェーン制約データの計算群。
//!
//! サイズ情報の算出、2 ビットフィールドへの書き込み、ベクトル変換、
//! 既定値、制約情報の追加、終了処理時の登録、破棄時の解放走査を扱う。

/// サイズ情報レコード（要素数から算出される 6 ワード）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ChainSizeInfo {
    /// ワード 0（常に 0）。
    pub word0: i32,
    /// ワード 1（全体サイズ。初期値 0x10 の後で上書きされる）。
    pub word1: i32,
    /// ワード 2（要素数 * 6）。
    pub word2: i32,
    /// ワード 3（要素数 * 6）。
    pub word3: i32,
    /// ワード 5（常に 0xc）。
    pub word5: i32,
}

/// 要素数からサイズ情報を算出する。
/// ワード 4 は要素数フィールド自体のアドレスを格納する原典仕様のため、
/// ここでは対象外（呼び出し側シーム）。
pub fn chain_size_info(element_count: i32) -> ChainSizeInfo {
    let mut info = ChainSizeInfo::default();
    info.word0 = 0;
    info.word1 = 0x10;
    info.word5 = 0xc;
    let total = element_count * 3;
    let size = (element_count * 0x534 + 0x53) & 0xffff_fff0_u32 as i32;
    let total = total * 2;
    let size = size + 0x10;
    info.word1 = size;
    info.word2 = total;
    info.word3 = total;
    info
}

/// 別系統のサイズ算出: ストライドとオフセットを返す。
pub fn chain_stride_offset(element_count: i32) -> (i32, i32) {
    let size = element_count;
    let mut stride = size * 6;
    stride += size * 2;
    let aligned = (size + 3) & !3;
    (stride, aligned + stride * 8)
}

/// 2 ビットフィールドへ値 2 を書き込む。
/// 対象バイトは `data[count * 48 + index]`、マスクは `3 << (bit * 2)`。
pub fn set_two_bit_field(data: &mut [u8], count: usize, index: usize, bit: u32) {
    let pos = count * 48 + index;
    let mask = (3u32 << (bit * 2)) as u8;
    let value = (2u32 << (bit * 2)) as u8;
    data[pos] = (data[pos] & !mask) | value;
}

/// 変換元ベクトル（浮動小数として扱われる 6 成分）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ChainVectorSource {
    /// 成分 X。
    pub x: f32,
    /// 成分 Y。
    pub y: f32,
    /// 成分 Z。
    pub z: f32,
    /// 成分 W。
    pub w: f32,
    /// 点 A。
    pub point_a: f32,
    /// 点 B。
    pub point_b: f32,
}

/// 変換先ベクトル。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ChainVectorOut {
    /// 出力 X = 元 Z * s[1]。
    pub x: f32,
    /// 出力 Y = 元 W * s[1]。
    pub y: f32,
    /// 出力 Z = 元 Y（無変換）。
    pub z: f32,
    /// 出力 W = 点 A。
    pub w: f32,
    /// 出力 V = 点 B。
    pub v: f32,
}

/// ベクトル変換を行い、行き先の h 成分（s[2] * 元 X）も返す。
pub fn transform_chain_vector(src: &ChainVectorSource, s: &[f32; 3]) -> (ChainVectorOut, f32) {
    let out = ChainVectorOut {
        x: src.z * s[1],
        y: src.w * s[1],
        z: src.y,
        w: src.point_a,
        v: src.point_b,
    };
    (out, s[2] * src.x)
}

/// チェーンデータの既定値群。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoweredChainDefaults {
    /// +0x24 の既定値。
    pub value_24: f32,
    /// +0x28 の既定値。
    pub value_28: f32,
    /// +0x2c の既定値。
    pub value_2c: f32,
    /// +0x30 の既定値。
    pub value_30: f32,
    /// +0x34 の既定値。
    pub value_34: f32,
    /// +0x38 の既定値。
    pub value_38: f32,
    /// +0x3c の既定値。
    pub value_3c: f32,
}

impl Default for PoweredChainDefaults {
    fn default() -> Self {
        Self {
            value_24: 0.6,
            value_28: 1.0,
            value_2c: 1.192_092_9e-8,
            value_30: 1.0,
            value_34: 1.192_092_9e-8,
            value_38: 1.0,
            value_3c: 0.1,
        }
    }
}

/// 制約情報 1 件（3 フレーム + 3 モータ + 有効フラグ + 予備フレーム）。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ConstraintInfo {
    /// フレーム A。
    pub frame_a: [f32; 4],
    /// フレーム B。
    pub frame_b: [f32; 4],
    /// フレーム C。
    pub frame_c: [f32; 4],
    /// 予備フレーム（共有既定値が入る。シーム）。
    pub frame_d: [f32; 4],
    /// モータ A の識別子。
    pub motor_a: usize,
    /// モータ B の識別子。
    pub motor_b: usize,
    /// モータ C の識別子。
    pub motor_c: usize,
    /// 有効フラグ（追加直後は false）。
    pub enabled: bool,
}

/// モータ参照カウント操作のシーム。
pub trait MotorRefSeam {
    /// モータの参照を増やす。
    fn add_ref(&mut self, motor: usize);
    /// モータの参照を減らす。
    fn release(&mut self, motor: usize);
}

/// 制約情報リストへ 1 件追加する。追加時に 3 モータの参照を増やす。
pub fn add_constraint_info<S: MotorRefSeam>(
    infos: &mut Vec<ConstraintInfo>,
    seam: &mut S,
    frame_a: [f32; 4],
    frame_b: [f32; 4],
    frame_c: [f32; 4],
    frame_d_default: [f32; 4],
    motors: [usize; 3],
) {
    let mut info = ConstraintInfo {
        frame_a,
        frame_b,
        frame_c,
        frame_d: frame_d_default,
        motor_a: motors[0],
        motor_b: motors[1],
        motor_c: motors[2],
        enabled: false,
    };
    seam.add_ref(info.motor_a);
    info.motor_b = motors[1];
    seam.add_ref(info.motor_b);
    info.motor_c = motors[2];
    seam.add_ref(info.motor_c);
    info.enabled = false;
    info.frame_d = frame_d_default;
    infos.push(info);
}

/// 終了処理中フラグが立っている場合のみリンク登録を行うべきか。
pub fn should_register_on_finish(finishing: bool) -> bool {
    finishing
}

/// 破棄時: 各エントリの 3 オブジェクトについて存在するものだけ解放する。
pub fn release_chain_entries<S: MotorRefSeam>(
    entries: &[[Option<usize>; 3]],
    seam: &mut S,
) {
    for entry in entries {
        for obj in entry.iter().flatten() {
            seam.release(*obj);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_info_literals() {
        let info = chain_size_info(2);
        assert_eq!(info.word0, 0);
        assert_eq!(info.word2, 12);
        assert_eq!(info.word3, 12);
        assert_eq!(info.word5, 0xc);
        // (2*0x534+0x53) & !15 = 0xa68+0x53=0xabb -> 0xab0, +0x10 = 0xac0
        assert_eq!(info.word1, 0xac0);
        assert_eq!(chain_size_info(0).word1, 0x60);
    }

    #[test]
    fn stride_offset_literals() {
        assert_eq!(chain_stride_offset(4), (32, 4 + 256));
        assert_eq!(chain_stride_offset(5), (40, 8 + 320));
    }

    #[test]
    fn two_bit_field_writes() {
        let mut data = vec![0xffu8; 200];
        set_two_bit_field(&mut data, 1, 3, 1);
        // pos=51, mask=0b1100, value=0b1000 -> 0xff & !0x0c | 0x08 = 0xfb
        assert_eq!(data[51], 0xfb);
    }

    #[test]
    fn vector_transform_literals() {
        let src = ChainVectorSource { x: 2.0, y: 3.0, z: 4.0, w: 5.0, point_a: 6.0, point_b: 7.0 };
        let (out, h) = transform_chain_vector(&src, &[10.0, 2.0, 3.0]);
        assert_eq!((out.x, out.y, out.z, out.w, out.v), (8.0, 10.0, 3.0, 6.0, 7.0));
        assert_eq!(h, 6.0);
    }

    #[test]
    fn defaults_and_release_order() {
        let d = PoweredChainDefaults::default();
        assert_eq!(d.value_24, 0.6);
        assert_eq!(d.value_3c, 0.1);
        struct Rec(Vec<usize>);
        impl MotorRefSeam for Rec {
            fn add_ref(&mut self, _m: usize) {}
            fn release(&mut self, m: usize) {
                self.0.push(m);
            }
        }
        let mut rec = Rec(vec![]);
        release_chain_entries(&[[Some(1), None, Some(2)], [Some(3), Some(4), None]], &mut rec);
        assert_eq!(rec.0, vec![1, 2, 3, 4]);
    }
}
