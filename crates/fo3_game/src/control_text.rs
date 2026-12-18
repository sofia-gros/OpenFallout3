//! メッセージ本文の操作名置換 (`&sUActn...;` トークン)。
//!
//! 出荷 MESG の DESC には操作名トークンが埋め込まれている
//! (実測: Fallout3.esm の CGTutorialMovement 0x0007E126 =
//! "Use &-sUActnForward;&-sUActnBack;&-sUActnSldleft;
//! &-sUActnSldright; to move. The mouse turns you."、
//! CGTutorialFireWeapon 0x00098748 = "To fire your weapon,
//! &sUActnUse;." 等、全チュートリアル系 46 件中 17 件に出現)。
//!
//! 原典は表示時にトークンを「現在バインドされているキーの表示名」
//! へ置換する。根拠: 逆コンパイルの操作定義登録
//! (f3blk_00cc0000_o2.cpp の FUN_00cd94a0 が
//! FUN_00403100("sUActnForward", "Forward") の形で 28 操作を
//! 登録する)。文法は `&` + 任意の `-` + `sUActn<操作名>` + `;`。
//! `-` 付き形は移動 4 キーの連続表記にのみ現れ、置換結果は
//! 同じキー名 (区切りは DESC 側に無いため WASD と連結する)。
//!
//! 表示名は本移植の InputManager 既定バインド
//! (input.rs の bind_game 実測) に従う。原典は再バインドに
//! 追随するが、本移植に再バインド UI は無いため固定表で等価。
//! マウスボタンの表示名 ("Left Mouse Button" 等) は原典の
//! 完全な文字列をローカル正典で確定できていない (CG00-FPVIEW
//! レポートのシーム注記参照)。

/// 操作名 (sUActn 接頭辞を除いた残り) → 現在バインドの表示名。
fn control_display_name(action: &str) -> Option<&'static str> {
    Some(match action {
        "Forward" => "W",
        "Back" => "S",
        "Sldleft" => "A",
        "Sldright" => "D",
        "Use" => "Left Mouse Button",
        "Activate" => "E",
        "Block" => "Right Mouse Button",
        "Rdyitem" => "R",
        "Crouch" => "Left Ctrl",
        "Run" => "Left Shift",
        "Togglerun" => "Caps Lock",
        "Automove" => "Q",
        "Jump" => "Space",
        "Togglepov" => "F",
        "Menumode" => "Tab",
        "Restmenu" => "T",
        "Vats" => "V",
        "Grab" => "Z",
        "HotKey1" => "1",
        "HotKey2" => "2",
        "HotKey3" => "3",
        "HotKey4" => "4",
        "HotKey5" => "5",
        "HotKey6" => "6",
        "HotKey7" => "7",
        "HotKey8" => "8",
        "Quicksave" => "F5",
        "Quickload" => "F9",
        _ => return None,
    })
}

/// 本文中の `&[-]sUActn<操作名>;` トークンをキー表示名へ置換する。
/// 未知のトークンと `&` 単体は原文のまま残す (情報の欠落防止)。
pub fn substitute_control_names(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b'-' {
                j += 1;
            }
            if text[j..].starts_with("sUActn") {
                if let Some(semi) = text[j..].find(';') {
                    let name = &text[j + 6..j + semi];
                    if let Some(display) = control_display_name(name) {
                        out.push_str(display);
                        i = j + semi + 1;
                        continue;
                    }
                }
            }
        }
        // マルチバイト文字を壊さないよう char 単位で進める。
        let ch_len = text[i..].chars().next().map_or(1, |c| c.len_utf8());
        out.push_str(&text[i..i + ch_len]);
        i += ch_len;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::substitute_control_names;

    /// 実データ (CGTutorialMovement 0x0007E126 の DESC そのまま)。
    /// トークン順は Forward / Back / Sldleft / Sldright で、区切りは
    /// DESC 側に無いため、置換結果は出現順に連結した "WSAD" になる
    /// (原典の機械的置換も同順)。
    #[test]
    fn movement_tutorial_uses_wsad() {
        let src = "Use &-sUActnForward;&-sUActnBack;&-sUActnSldleft;&-sUActnSldright; to move. The mouse turns you.";
        assert_eq!(
            substitute_control_names(src),
            "Use WSAD to move. The mouse turns you."
        );
    }

    /// 実データ (CGTutorialPipboyLight 0x000ACD94 / CGTutorialFireWeapon)。
    #[test]
    fn single_tokens() {
        assert_eq!(
            substitute_control_names("Press and hold &sUActnMenumode; to activate your Pip-Boy light."),
            "Press and hold Tab to activate your Pip-Boy light."
        );
        assert_eq!(
            substitute_control_names("To fire your weapon, &sUActnUse;."),
            "To fire your weapon, Left Mouse Button."
        );
        assert_eq!(
            substitute_control_names("To sneak or crouch, &sUActnCrouch;."),
            "To sneak or crouch, Left Ctrl."
        );
    }

    /// トークンを含まない文と未知トークンは不変。
    #[test]
    fn plain_and_unknown_unchanged() {
        let plain = "Your health is low. You may want to use a stimpak.";
        assert_eq!(substitute_control_names(plain), plain);
        let unknown = "Use &sUActnNoSuchAction; now.";
        assert_eq!(substitute_control_names(unknown), unknown);
    }
}
