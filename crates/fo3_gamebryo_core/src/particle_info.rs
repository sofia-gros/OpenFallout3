//! パーティクルシステムのデータブロックが保持する、パーティクル1件分の
//! 記録。速度点に加え、経過時間・寿命・生成オフセットの浮動小数点値と、
//! 世代/フラグ用カウンタ2つを持つ。
//!
//! 既定構築・等価比較・ストリーム読み取りの3つを実装する。既定構築が
//! 速度をコピーする共有の既定点は、読み込み時にゼロで埋められる領域に
//! あり、正典のどこからも書き込まれないことが確認済みのため、その値は
//! (0.0, 0.0, 0.0) で確定する。点のストリーム読み取りは色の読み取りと
//! 同じ共有本体で、要素ごとに1回ずつ読み取りプリミティブを呼ぶ。

/// 速度メンバと同じ配置の、3成分の点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ParticlePoint {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// パーティクル1件分の情報記録 (原典配置では28バイト: 速度点がオフセット
/// 0、浮動小数点値3つが 12/16/20、カウンタ2つが 24/26)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3ParameterData {
    pub value: ParticlePoint,
    pub x_value: f32,
    pub y_value: f32,
    pub z_value: f32,
    pub first_value: u16,
    pub second_value: u16,
}

/// パーティクル情報の読み取りが走るストリームの最小モデル。ファイル
/// バージョンと入力バイト列を持ち、読み取りプリミティブは要求サイズ分
/// (残量が足りなければ残量分) を読み、実際に読んだバイト数を返す。
/// 要素読み取りのラッパはその戻り値を消費カウンタへ加算する。
#[derive(Clone, Debug, Default)]
pub struct ParticleInfoStream {
    /// ゲート判定に使うファイルバージョン。
    pub file_version: u32,
    /// 読み取り対象のバイト列。
    pub input: Vec<u8>,
    /// 現在の読み取り位置。
    pub position: usize,
    /// 読み取りプリミティブの戻り値の累計 (消費バイト数カウンタ)。
    pub consumed: u32,
    /// プリミティブが呼ばれた順に記録した、各回の要求サイズ列。
    pub read_sizes: Vec<u32>,
}

impl ParticleInfoStream {
    /// 指定バージョンと入力バイト列でストリームを作る。
    pub fn new(file_version: u32, input: Vec<u8>) -> Self {
        ParticleInfoStream {
            file_version,
            input,
            ..Default::default()
        }
    }

    /// 読み取りプリミティブ: `size` バイトを読み取り先へコピーし、実際に
    /// 読んだバイト数を返す。要求サイズは呼び出し順に記録される。
    fn read_primitive(&mut self, size: u32) -> (Vec<u8>, u32) {
        self.read_sizes.push(size);
        let available = self.input.len() - self.position;
        let count = (size as usize).min(available);
        let bytes = self.input[self.position..self.position + count].to_vec();
        self.position += count;
        (bytes, count as u32)
    }

    /// 要素読み取りラッパ: 要素1個分をプリミティブで読み、その戻り値を
    /// 消費カウンタへ加算して読み取ったバイト列を返す。
    fn binary_read(&mut self, size: u32) -> Vec<u8> {
        let (bytes, read) = self.read_primitive(size);
        self.consumed += read;
        bytes
    }

    /// 浮動小数点要素を1個読む (4バイト、リトルエンディアン)。
    fn load_f32(&mut self) -> f32 {
        let bytes = self.binary_read(4);
        let mut buf = [0u8; 4];
        buf[..bytes.len()].copy_from_slice(&bytes);
        f32::from_le_bytes(buf)
    }

    /// 符号なし短整数要素を1個読む (2バイト、リトルエンディアン)。
    fn load_u16(&mut self) -> u16 {
        let bytes = self.binary_read(2);
        let mut buf = [0u8; 2];
        buf[..bytes.len()].copy_from_slice(&bytes);
        u16::from_le_bytes(buf)
    }
}

impl ParticlePoint {
    /// 点のストリーム読み取り。色の読み取りと共有される本体で、x・y・z の
    /// 順に要素1個 (4バイト) ずつ読み取る。
    pub fn load_binary(&mut self, stream: &mut ParticleInfoStream) {
        self.x = stream.load_f32();
        self.y = stream.load_f32();
        self.z = stream.load_f32();
    }
}

impl Point3ParameterData {
    /// 既定構築。速度は共有の既定点からコピーされ、浮動小数点値3つは
    /// 0.0、カウンタ2つは 0 になる。既定点は読み込み時にゼロで埋められ
    /// 正典のどこからも書き込まれないため、コピー結果は (0.0, 0.0, 0.0)
    /// で確定する。
    pub fn new() -> Self {
        Point3ParameterData {
            value: ParticlePoint {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            x_value: 0.0,
            y_value: 0.0,
            z_value: 0.0,
            first_value: 0,
            second_value: 0,
        }
    }

    /// ストリーム読み取り。まず速度点全体を読み、ファイルバージョンが
    /// 0x0a030005 未満なら回転軸の局所点を読み捨て、続いて浮動小数点値
    /// 3つとカウンタ2つを順に読む。
    pub fn load_binary(&mut self, stream: &mut ParticleInfoStream) {
        self.value.load_binary(stream);
        if stream.file_version < 0x0a030005 {
            let mut rotation_axis = ParticlePoint::default();
            rotation_axis.load_binary(stream);
        }
        self.x_value = stream.load_f32();
        self.y_value = stream.load_f32();
        self.z_value = stream.load_f32();
        self.first_value = stream.load_u16();
        self.second_value = stream.load_u16();
    }

    /// 全メンバを原典の順序 (速度の x・y・z、浮動小数点値3つ、カウンタ2つ)
    /// で `other` と比較し、不一致の和集合が成立すれば false、全メンバが
    /// 等しい場合のみ true を返す。
    pub fn equals(&self, other: &Point3ParameterData) -> bool {
        if self.value.x != other.value.x
            || self.value.y != other.value.y
            || self.value.z != other.value.z
            || self.x_value != other.x_value
            || self.y_value != other.y_value
            || self.z_value != other.z_value
            || self.first_value != other.first_value
            || self.second_value != other.second_value
        {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Point3ParameterData {
        Point3ParameterData {
            value: ParticlePoint {
                x: 1.0,
                y: -2.0,
                z: 3.5,
            },
            x_value: 0.25,
            y_value: 4.0,
            z_value: -0.5,
            first_value: 7,
            second_value: 9,
        }
    }

    #[test]
    fn identical_records_are_equal() {
        let a = sample();
        assert!(a.equals(&sample()));
    }

    #[test]
    fn each_single_member_difference_breaks_equality() {
        let a = sample();
        let mut b = sample();
        b.value.x = 1.5;
        assert!(!a.equals(&b));
        let mut b = sample();
        b.value.y = 0.0;
        assert!(!a.equals(&b));
        let mut b = sample();
        b.value.z = 0.0;
        assert!(!a.equals(&b));
        let mut b = sample();
        b.x_value = 0.0;
        assert!(!a.equals(&b));
        let mut b = sample();
        b.y_value = 0.0;
        assert!(!a.equals(&b));
        let mut b = sample();
        b.z_value = 0.0;
        assert!(!a.equals(&b));
        let mut b = sample();
        b.first_value = 8;
        assert!(!a.equals(&b));
        let mut b = sample();
        b.second_value = 10;
        assert!(!a.equals(&b));
    }

    #[test]
    fn zero_records_are_equal() {
        let a = Point3ParameterData::default();
        assert!(a.equals(&Point3ParameterData::default()));
    }

    #[test]
    fn constructor_yields_zero_default_point_and_cleared_fields() {
        let record = Point3ParameterData::new();
        assert_eq!(
            record.value,
            ParticlePoint {
                x: 0.0,
                y: 0.0,
                z: 0.0
            }
        );
        assert_eq!(record.x_value, 0.0);
        assert_eq!(record.y_value, 0.0);
        assert_eq!(record.z_value, 0.0);
        assert_eq!(record.first_value, 0);
        assert_eq!(record.second_value, 0);
    }

    fn load_input(with_axis: bool) -> Vec<u8> {
        let mut bytes = Vec::new();
        for value in [1.0f32, -2.0, 3.5] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        if with_axis {
            for value in [9.0f32, 8.0, 7.0] {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
        }
        for value in [0.25f32, 4.0, -0.5] {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
        bytes.extend_from_slice(&7u16.to_le_bytes());
        bytes.extend_from_slice(&9u16.to_le_bytes());
        bytes
    }

    fn assert_loaded_fields(record: &Point3ParameterData) {
        assert_eq!(
            record.value,
            ParticlePoint {
                x: 1.0,
                y: -2.0,
                z: 3.5
            }
        );
        assert_eq!(record.x_value, 0.25);
        assert_eq!(record.y_value, 4.0);
        assert_eq!(record.z_value, -0.5);
        assert_eq!(record.first_value, 7);
        assert_eq!(record.second_value, 9);
    }

    #[test]
    fn load_binary_at_gate_version_skips_axis_point() {
        let mut stream = ParticleInfoStream::new(0x0a030005, load_input(false));
        let mut record = Point3ParameterData::default();
        record.load_binary(&mut stream);
        assert_loaded_fields(&record);
        assert_eq!(stream.read_sizes, vec![4, 4, 4, 4, 4, 4, 2, 2]);
        assert_eq!(stream.consumed, 28);
        assert_eq!(stream.position, 28);
    }

    #[test]
    fn load_binary_below_gate_version_reads_and_discards_axis_point() {
        let mut stream = ParticleInfoStream::new(0x0a030004, load_input(true));
        let mut record = Point3ParameterData::default();
        record.load_binary(&mut stream);
        assert_loaded_fields(&record);
        assert_eq!(
            stream.read_sizes,
            vec![4, 4, 4, 4, 4, 4, 4, 4, 4, 2, 2]
        );
        assert_eq!(stream.consumed, 40);
        assert_eq!(stream.position, 40);
    }
}
