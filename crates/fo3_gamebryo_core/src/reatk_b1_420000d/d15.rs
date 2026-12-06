//! d15: 種別によるフォーム生成の下書き。
//! 根拠: 原典本体 0x0043cda0 の計算トレース（分岐表は原典の並び順）。

/// 生成結果モデル。
pub struct CreatedForm {
    pub ty: u8,
    /// 種別 89 のみ (-1, 0) の引数。
    pub args: Option<(i32, u32)>,
}

/// 原典の分岐表にある種別（並び順は原典どおり）。
const KNOWN: &[u8] = &[
    21, 22, 23, 24, 96, 25, 26, 27, 28, 29, 30, 31, 50, 46, 32, 33, 34, 35, 36, 72, 92, 48, 73,
    37, 38, 39, 40, 41, 42, 43, 44, 45, 20, 19, 47, 52, 58, 49, 5, 85, 9, 10, 11, 12, 97, 7, 8,
    13, 14, 6, 93, 94, 95, 16, 54, 83, 84, 53, 65, 57, 15, 18, 91, 71, 55, 17, 74, 75, 78, 76,
    77, 66, 79, 51, 81, 82, 4, 67, 86, 87, 88, 89, 90, 98, 99, 101, 102,
];

/// 0x0043cda0: 種別からフォームを生成する。割当文脈タグは 0x30。
/// `type_name` は種別名表シーム、`fallback_name` は範囲外の名前シーム。
pub fn create_form_by_type(
    ty: u8,
    events: &mut Vec<String>,
    type_name: &mut dyn FnMut(u8) -> String,
    fallback_name: &str,
) -> Option<CreatedForm> {
    events.push("ctx:0x30".to_string());
    if KNOWN.contains(&ty) {
        return Some(CreatedForm {
            ty,
            args: if ty == 89 { Some((-1, 0)) } else { None },
        });
    }
    let name = if ty < 0x67 {
        type_name(ty)
    } else {
        fallback_name.to_string()
    };
    events.push(format!("log:{name}"));
    None
}

#[cfg(test)]
#[path = "d15_tests.rs"]
mod tests;
