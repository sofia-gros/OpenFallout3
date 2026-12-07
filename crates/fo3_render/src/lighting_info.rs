//! ライティング情報のトークン列パーサ。コードで始まり、
//! コード 0x1f41 で終わるトークン列を読み、モード、13要素の
//! 配列3つ、個数、スケール、座標を設定する。未知のコードは
//! "malformed lighting information" エラーになる。

/// トークン読み取りの継ぎ目。コード読み取り (整数) と
/// スカラー読み取り (浮動小数点) の2種類。
pub trait LightingInfoReader {
    /// コード/整数1個の読み取り。
    fn read_code(&mut self) -> i32;
    /// スカラー1個の読み取り。
    fn read_scalar(&mut self) -> f32;
}

/// パース済みライティング情報。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LightingInfo {
    pub mode: i32,
    pub first: [f32; 13],
    pub count: i32,
    pub second: [f32; 13],
    pub scale: f32,
    pub x: i32,
    pub y: i32,
    pub third: [f32; 13],
}

/// ライティング情報のパース。最初のコードを読み、コードが
/// 0x1f41 になるまで処理と読み取りを繰り返す (do-while)。
/// 未知コードではエラーを返す。
pub fn parse_lighting_info(
    reader: &mut impl LightingInfoReader,
) -> Result<LightingInfo, &'static str> {
    let mut info = LightingInfo::default();
    let mut token = reader.read_code();
    loop {
        match token {
            0x1f42 => info.mode = reader.read_code(),
            0x1f43 => {
                for slot in info.first.iter_mut() {
                    *slot = reader.read_scalar();
                }
            }
            0x1f44 => info.count = reader.read_code(),
            0x1f45 => {
                for slot in info.second.iter_mut() {
                    *slot = reader.read_scalar();
                }
            }
            0x1f46 => info.scale = reader.read_scalar(),
            0x1f47 => info.x = reader.read_code(),
            0x1f48 => info.y = reader.read_code(),
            0x1f49 => {
                for slot in info.third.iter_mut() {
                    *slot = reader.read_scalar();
                }
            }
            _ => return Err("malformed lighting information"),
        }
        token = reader.read_code();
        if token == 0x1f41 {
            break;
        }
    }
    Ok(info)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeReader {
        codes: Vec<i32>,
        scalars: Vec<f32>,
    }

    impl LightingInfoReader for FakeReader {
        fn read_code(&mut self) -> i32 {
            self.codes.remove(0)
        }
        fn read_scalar(&mut self) -> f32 {
            self.scalars.remove(0)
        }
    }

    #[test]
    fn parses_all_token_kinds() {
        let mut reader = FakeReader {
            codes: vec![0x1f42, 7, 0x1f44, 3, 0x1f47, 11, 0x1f48, 12, 0x1f46, 0x1f41],
            scalars: vec![2.5],
        };
        let info = parse_lighting_info(&mut reader).unwrap();
        assert_eq!(info.mode, 7);
        assert_eq!(info.count, 3);
        assert_eq!(info.x, 11);
        assert_eq!(info.y, 12);
        assert_eq!(info.scale, 2.5);
    }

    #[test]
    fn array_tokens_read_thirteen_scalars() {
        let mut scalars: Vec<f32> = (0..13).map(|i| i as f32).collect();
        scalars.extend((0..13).map(|i| 100.0 + i as f32));
        let mut reader = FakeReader {
            codes: vec![0x1f43, 0x1f49, 0x1f41],
            scalars,
        };
        let info = parse_lighting_info(&mut reader).unwrap();
        assert_eq!(info.first[0], 0.0);
        assert_eq!(info.first[12], 12.0);
        assert_eq!(info.third[0], 100.0);
        assert_eq!(info.third[12], 112.0);
    }

    #[test]
    fn unknown_token_is_malformed() {
        let mut reader = FakeReader {
            codes: vec![0x2222],
            scalars: vec![],
        };
        assert_eq!(
            parse_lighting_info(&mut reader),
            Err("malformed lighting information")
        );
    }
}
