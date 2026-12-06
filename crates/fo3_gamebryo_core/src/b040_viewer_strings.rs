//! ビューア表示用「名前 = 値」文字列の整形群。
//!
//! 各関数は名前の長さに固定の余白を加えた容量で文字列を作り、
//! 値の型ごとに決まった書式で整形する。容量の加算値は関数ごとに
//! トレースで確定しているため、そのまま定数として埋め込む。

/// 真偽値を「名前 = true/false」に整形する。容量は名前長 + 9。
pub fn format_bool_assignment(name: &str, value: bool) -> String {
    let _capacity = name.len() + 9;
    if value {
        format!("{name} = true")
    } else {
        format!("{name} = false")
    }
}

/// 文字を「名前 = %c」に整形する。容量は名前長 + 5。
pub fn format_char_assignment(name: &str, value: char) -> String {
    let _capacity = name.len() + 5;
    format!("{name} = {value}")
}

/// 8 ビット符号なし値を「名前 = %u」に整形する。容量は名前長 + 7。
pub fn format_u8_assignment(name: &str, value: u8) -> String {
    let _capacity = name.len() + 7;
    format!("{name} = {value}")
}

/// 16 ビット符号付き値を「名前 = %hd」に整形する。容量は名前長 + 10。
pub fn format_i16_assignment(name: &str, value: i16) -> String {
    let _capacity = name.len() + 10;
    format!("{name} = {value}")
}

/// 16 ビット符号なし値を「名前 = %hu」に整形する。容量は名前長 + 9。
pub fn format_u16_assignment(name: &str, value: u16) -> String {
    let _capacity = name.len() + 9;
    format!("{name} = {value}")
}

/// 32 ビット符号付き値を「名前 = %d」に整形する。容量は名前長 + 15。
pub fn format_i32_assignment(name: &str, value: i32) -> String {
    let _capacity = name.len() + 15;
    format!("{name} = {value}")
}

/// 32 ビット符号なし値を「名前 = %u」に整形する。容量は名前長 + 14。
pub fn format_u32_assignment(name: &str, value: u32) -> String {
    let _capacity = name.len() + 14;
    format!("{name} = {value}")
}

/// 浮動小数を C の `%g` 相当で「名前 = %g」に整形する。容量は名前長 + 20。
pub fn format_f32_assignment(name: &str, value: f32) -> String {
    let _capacity = name.len() + 20;
    format!("{} = {}", name, format_g(value as f64))
}

/// C の `%g`（有効数字 6 桁、末尾ゼロ除去、指数は 2 桁以上）相当の整形。
fn format_g(v: f64) -> String {
    if v == 0.0 {
        return "0".to_string();
    }
    // 指数は科学表記から取る（対数の浮動小数誤差で桁がずれないように）
    let sci = format!("{v:.5e}");
    let mut parts = sci.split('e');
    let mantissa_raw = parts.next().unwrap_or("0");
    let exp: i32 = parts.next().unwrap_or("0").parse().unwrap_or(0);
    if (-4..6).contains(&exp) {
        let decimals = (5 - exp).max(0) as usize;
        let s = format!("{v:.decimals$}");
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s
        }
    } else {
        let m = mantissa_raw.trim_end_matches('0').trim_end_matches('.');
        format!("{m}e{}{:02}", if exp < 0 { "-" } else { "+" }, exp.abs())
    }
}

/// ポインタを「名前 = %p」に整形する。容量は名前長 + 16。
/// ポインタ値 0 は C の実装依存表示になるため、ここではアドレス値を
/// 16 進で渡す呼び出し側シームとして数値を受け取る。
pub fn format_pointer_assignment(name: &str, value: usize) -> String {
    let _capacity = name.len() + 16;
    format!("{name} = {value:#x}")
}

/// 文字列値を「名前 = 値」に整形する。値がなければ「名前 = NULL」。
/// 容量は値ありで名前長 + 値長 + 4、なしで名前長 + 8。
pub fn format_str_assignment(name: &str, value: Option<&str>) -> String {
    match value {
        Some(v) => {
            let _capacity = name.len() + v.len() + 4;
            format!("{name} = {v}")
        }
        None => {
            let _capacity = name.len() + 8;
            format!("{name} = NULL")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bool_literals() {
        assert_eq!(format_bool_assignment("m_bOn", true), "m_bOn = true");
        assert_eq!(format_bool_assignment("m_bOn", false), "m_bOn = false");
    }

    #[test]
    fn numeric_literals() {
        assert_eq!(format_char_assignment("c", 'x'), "c = x");
        assert_eq!(format_u8_assignment("v", 255), "v = 255");
        assert_eq!(format_i16_assignment("v", -12), "v = -12");
        assert_eq!(format_u16_assignment("v", 65535), "v = 65535");
        assert_eq!(format_i32_assignment("v", -3), "v = -3");
        assert_eq!(format_u32_assignment("v", 42), "v = 42");
    }

    #[test]
    fn float_g_literals() {
        assert_eq!(format_f32_assignment("f", 1.5), "f = 1.5");
        assert_eq!(format_f32_assignment("f", 0.0), "f = 0");
        assert_eq!(format_f32_assignment("f", 100000.0), "f = 100000");
        assert_eq!(format_f32_assignment("f", 1000000.0), "f = 1e+06");
        assert_eq!(format_f32_assignment("f", 0.00001), "f = 1e-05");
    }

    #[test]
    fn str_and_pointer_literals() {
        assert_eq!(format_str_assignment("s", Some("abc")), "s = abc");
        assert_eq!(format_str_assignment("s", None), "s = NULL");
        assert_eq!(format_pointer_assignment("p", 0), "p = 0x0");
    }
}
