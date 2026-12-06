//! MOPP 形状メディエータ周辺のフィールド読取り、レコード充填、投影範囲計算、
//! 生成元からの初期化、割当て解除の下書き。

/// バイト列のオフセット +4 から 32 ビット整数を読み、出力へ書き込む。
/// 常に 1 を返す。
pub fn read_int_field(bytes: &[u8], out: &mut i32) -> i32 {
    let v = i32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    *out = v;
    1
}

/// 値供給のシーム。現在値の取得と、消費して次値へ進める操作を持つ。
pub trait ValueSource {
    /// 現在値を取得する。
    fn get_value(&mut self) -> i32;
    /// 値を消費し、次の値を返す。
    fn use_value(&mut self, value: i32) -> i32;
}

/// 充填先レコード。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FillRecord {
    /// 値。
    pub value: i32,
    /// 予約領域（常に 0）。
    pub reserved: i32,
}

/// レコード列を充填する。件数分だけ、値を書き込み予約を 0 にし、
/// 供給元から次値を取得する順序を繰り返す。
pub fn fill_records(source: &mut dyn ValueSource, count: i32, records: &mut [FillRecord]) {
    let mut n = count;
    let mut value = source.get_value();
    let mut idx = 0usize;
    if n > 0 {
        loop {
            records[idx].value = value;
            records[idx].reserved = 0;
            idx += 1;
            value = source.use_value(value);
            n -= 1;
            if n == 0 {
                break;
            }
        }
    }
}

/// 構造体コピー。引数の一部は使わず、発生元全体を宛先へコピーする。
pub fn copy_record<T: Copy>(src: &T, _a1: i32, _a2: i32, _a3: i32, dst: &mut T) {
    *dst = *src;
}

/// 生成元のシーム。第 2 値を返す。
pub trait SpawnedSourceView {
    /// 第 2 の構成要素を取得する。
    fn second(&self) -> u64;
}

/// 生成元からの初期化対象。
pub struct SpawnedInit {
    /// フラグ（初期化で 1 を立てる）。
    pub flag: u8,
    /// 生成元識別値。
    pub source_id: u64,
    /// 生成元から得た結果値。
    pub result: u64,
}

impl SpawnedInit {
    /// 生成元で初期化する。フラグを 1 にし、基底破棄シームを挟んで
    /// 生成元とその第 2 値を保持する。
    pub fn init_from_source(&mut self, source_id: u64, source: &dyn SpawnedSourceView, base_dtor: &mut dyn FnMut()) {
        self.flag = 1;
        base_dtor();
        self.source_id = source_id;
        self.result = source.second();
    }
}

/// 投影サンプル。
#[derive(Clone, Copy, Debug, Default)]
pub struct ProjectionSample {
    /// 形状キー。
    pub key: u32,
    /// 最小コーナー投影値。
    pub min_corner: f32,
    /// 最大コーナー投影値。
    pub max_corner: f32,
}

/// 最大投影の取得シーム。
pub trait MaxProjectionShape {
    /// 方向への最大投影を返す。
    fn maximum_projection(&self, direction: [f32; 4]) -> f32;
}

/// 形状コンテナのシーム。
pub trait ProjectionContainer {
    /// キーに対応する形状を返す。
    fn shape_for_key(&self, key: u32) -> Option<&dyn MaxProjectionShape>;
}

/// 投影範囲を計算する。各サンプルについて形状の最大投影と、反転方向での
/// 最大投影の否定から最小・最大を求めて書き戻し、全体の最小・最大を
/// 出力する。形状が無いサンプルは 0 で扱う。
pub fn compute_projection_range(
    container: &dyn ProjectionContainer,
    direction: [f32; 4],
    samples: &mut [ProjectionSample],
    min_out: &mut f32,
    max_out: &mut f32,
) {
    let mut min_proj = 0.0f32;
    let mut max_proj = 0.0f32;
    for i in 0..samples.len() {
        let key = samples[i].key;
        let (f_min, f_max) = if let Some(shape) = container.shape_for_key(key) {
            let max = shape.maximum_projection(direction);
            let neg = [-direction[0], -direction[1], -direction[2], -direction[3]];
            (-shape.maximum_projection(neg), max)
        } else {
            (0.0, 0.0)
        };
        samples[i].min_corner = f_min;
        samples[i].max_corner = f_max;
        if i == 0 {
            max_proj = f_max;
            min_proj = f_min;
        } else {
            if f_min < min_proj {
                min_proj = f_min;
            }
            if f_max > max_proj {
                max_proj = f_max;
            }
        }
    }
    *min_out = min_proj;
    *max_out = max_proj;
}

/// 割当て解除のシーム。
pub trait CpuAllocator {
    /// オブジェクトを解放する。
    fn deallocate(&mut self, size: usize);
}

/// 破棄処理本体のシーム呼出し後に、フラグ bit0 が立っていれば割当て元へ
/// 解放を依頼する。
pub struct CpuObjectModel {
    /// オブジェクトサイズ。
    pub size: usize,
}

/// 破棄手順。まず破棄本体シームを呼び、フラグ bit0 があれば解放する。
/// 自身の識別値をそのまま返す。
pub fn destroy_cpu_object(
    obj: &CpuObjectModel,
    self_id: u64,
    flags: u32,
    dtor: &mut dyn FnMut(),
    allocator: &mut dyn CpuAllocator,
) -> u64 {
    dtor();
    if flags & 1 != 0 {
        allocator.deallocate(obj.size);
    }
    self_id
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_field_at_plus4() {
        let mut b = [0u8; 8];
        b[4..8].copy_from_slice(&(-123i32).to_le_bytes());
        let mut out = 0;
        assert_eq!(read_int_field(&b, &mut out), 1);
        assert_eq!(out, -123);
    }

    struct Seq(i32);
    impl ValueSource for Seq {
        fn get_value(&mut self) -> i32 {
            self.0
        }
        fn use_value(&mut self, v: i32) -> i32 {
            self.0 = v + 10;
            self.0
        }
    }

    #[test]
    fn fill_records_sequence() {
        let mut src = Seq(5);
        let mut recs = [FillRecord::default(); 3];
        fill_records(&mut src, 3, &mut recs);
        assert_eq!(recs[0].value, 5);
        assert_eq!(recs[1].value, 15);
        assert_eq!(recs[2].value, 25);
        assert!(recs.iter().all(|r| r.reserved == 0));
    }

    struct Flat(f32);
    impl MaxProjectionShape for Flat {
        fn maximum_projection(&self, _d: [f32; 4]) -> f32 {
            self.0
        }
    }
    struct OneShape(Flat);
    impl ProjectionContainer for OneShape {
        fn shape_for_key(&self, key: u32) -> Option<&dyn MaxProjectionShape> {
            if key == 1 {
                Some(&self.0)
            } else {
                None
            }
        }
    }

    #[test]
    fn projection_range_with_missing_shape() {
        let c = OneShape(Flat(3.0));
        let mut samples = [
            ProjectionSample { key: 1, min_corner: 0.0, max_corner: 0.0 },
            ProjectionSample { key: 9, min_corner: 0.0, max_corner: 0.0 },
        ];
        let (mut mn, mut mx) = (0.0, 0.0);
        compute_projection_range(&c, [1.0, 0.0, 0.0, 0.0], &mut samples, &mut mn, &mut mx);
        assert_eq!(samples[0].max_corner, 3.0);
        assert_eq!(samples[0].min_corner, -3.0);
        assert_eq!(samples[1].max_corner, 0.0);
        assert_eq!(mn, -3.0);
        assert_eq!(mx, 3.0);
    }
}
