//! メニュー横断カノンの読み込み: UI 文字列テーブルと
//! systemcolor パレットを、提示器がそのまま評価環境へ渡せる
//! 形で組み立てる。
//!
//! - 文字列テーブル: Fallout3.exe 内蔵テーブルの転写
//!   (`fo3_render::menu_tile::StringTable::canonical`)。出荷
//!   データ側に実体は無い (STRING-TABLE-REPORT.md)。
//! - systemcolor: exe の INI 既定値 [Interface]
//!   `iSystemColor*` (`fo3_ui::ini_registry::INI_DEFAULTS`、
//!   exe 実測転写) から構築する。従来提示器が使っていた
//!   暫定緑 [0.2, 1.0, 0.4] は正規値 (26,255,128)/255 と
//!   食い違っていた (S-GUI-9 解消)。
//! - ユーザー設定上書き: 原典は FalloutPrefs.ini の
//!   `uHUDColor` / `uPipboyColor` (色選択設定) が hudmain /
//!   pipboy を上書きする。本モジュールは出荷既定値のみを
//!   返し、上書きの接続は設定読み込み側の担当とする。

use std::collections::HashMap;

use fo3_render::menu_tile::{StringTable, SystemPalette};

/// 正規の UI 文字列テーブルを返す。
pub fn load_string_table() -> StringTable {
    StringTable::canonical()
}

/// INI 既定値の systemcolor スロット (INI キー接尾辞)。
const COLOR_SLOTS: [&str; 6] = [
    "HUDMain",
    "HUDAlt",
    "Pipboy",
    "System",
    "Terminal",
    "MainMenu",
];

/// INI 既定値から systemcolor パレットを構築する。
/// キーは XML 側の実体名に合わせた小文字 (評価器は小文字で引く)。
pub fn load_system_palette() -> SystemPalette {
    let mut colors: HashMap<String, [f32; 3]> = HashMap::new();
    for slot in COLOR_SLOTS {
        let channel = |name: &str| -> Option<f32> {
            let key = format!("iSystemColor{slot}{name}");
            fo3_ui::ini_registry::INI_DEFAULTS
                .iter()
                .find(|(sec, k, _)| *sec == "Interface" && *k == key)
                .and_then(|(_, _, v)| v.parse::<f32>().ok())
                .map(|v| v / 255.0)
        };
        if let (Some(r), Some(g), Some(b)) = (channel("Red"), channel("Green"), channel("Blue")) {
            colors.insert(slot.to_lowercase(), [r, g, b]);
        }
    }
    // `&main;` の接続: exe の色スロットは上記 6 種のみであり
    // (INI 既定値の全数)、出荷 XML が systemcolor に使う
    // `&main;` は MainMenu スロットを指すと解釈する。名前族と
    // スロット数の両方が根拠だが、exe 側の名前対応そのものの
    // 直接確認は未了 (STRING-TABLE-REPORT.md に残件として明記)。
    if let Some(mainmenu) = colors.get("mainmenu").copied() {
        colors.insert("main".to_string(), mainmenu);
    }
    SystemPalette::from_map(colors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_matches_ini_defaults() {
        let p = load_system_palette();
        // iSystemColor* の exe 既定値 (0-255 を /255 した値)。
        assert_eq!(p.get("hudmain"), Some([26.0 / 255.0, 1.0, 128.0 / 255.0]));
        assert_eq!(p.get("HUDMain"), Some([26.0 / 255.0, 1.0, 128.0 / 255.0]));
        assert_eq!(p.get("hudalt"), Some([1.0, 67.0 / 255.0, 42.0 / 255.0]));
        assert_eq!(p.get("pipboy"), Some([26.0 / 255.0, 1.0, 128.0 / 255.0]));
        assert_eq!(p.get("system"), Some([26.0 / 255.0, 1.0, 128.0 / 255.0]));
        assert_eq!(
            p.get("terminal"),
            Some([33.0 / 255.0, 231.0 / 255.0, 121.0 / 255.0])
        );
        assert_eq!(
            p.get("mainmenu"),
            Some([199.0 / 255.0, 1.0, 165.0 / 255.0])
        );
        assert_eq!(p.get("main"), p.get("mainmenu"));
        // 従来の暫定緑 [0.2, 1.0, 0.4] は正規値ではない。
        assert_ne!(p.get("hudmain"), Some([0.2, 1.0, 0.4]));
    }

    #[test]
    fn string_table_loads_canonical() {
        let t = load_string_table();
        assert_eq!(t.len(), 1079);
        assert_eq!(t.get("sEnterName"), Some("Enter character name."));
    }
}
