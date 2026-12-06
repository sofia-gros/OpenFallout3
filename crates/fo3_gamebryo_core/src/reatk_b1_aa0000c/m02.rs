//! 第二群: レジストリ設定読み取りと INI 設定読み取り。
//! 未同定の呼び先は全て seam として受け取る。値は発明しない。

/// 設定項目 (0x00ab5aa0)。
#[derive(Clone, Debug, Default)]
pub struct RegSetting {
    pub value: i32,
    pub name: Option<String>,
}

/// 状態コードから結果種別への変換 (本体に含まれる補助関数)。
/// 状態取得 seam の結果が 0 なら 3、6 なら 1、それ以外は 4。
pub fn state_result(state: i32) -> i32 {
    match state {
        0 => 3,
        6 => 1,
        _ => 4,
    }
}

/// レジストリ照会 seam の結果。
#[derive(Clone, Debug, Default)]
pub struct RegOutcome {
    /// 0 が成功。
    pub status: i32,
    /// 照会後に上書きされる種別値。
    pub reg_type: u32,
    /// 文字列モードで書き込まれる文字列。
    pub text: String,
    /// 値モードで書き込まれる値。
    pub value: i32,
}

/// 0x00ab5aa0: 名前がなければ false。キーが無ければ開く seam を呼び
/// (引数 0)、その場合だけ最後に閉じる seam を呼ぶ。キーがある場合のみ
/// 照会する: サイズ seam、状態種別の順に取得し、種別が 1 なら名前を
/// 64 バイトバッファへコピーして先頭を 's' に変え、データ先を文字列
/// バッファ (サイズ 0x104) に切り替える。照会 seam の成否が結果となり、
/// 成功かつ照会後種別が 1 なら文字列設定 seam へバッファを渡す。
#[allow(clippy::too_many_arguments)]
pub fn read_reg_setting(
    setting: &mut RegSetting,
    key: &mut Option<u32>,
    open: &mut dyn FnMut(&mut Option<u32>, i32),
    close: &mut dyn FnMut(),
    size_of: &mut dyn FnMut() -> u32,
    state_of: &mut dyn FnMut(&str) -> i32,
    query: &mut dyn FnMut(&str, bool, &mut u32) -> RegOutcome,
    set_string: &mut dyn FnMut(&str),
) -> bool {
    let mut result = false;
    if let Some(name) = setting.name.clone() {
        let opened = key.is_none();
        if opened {
            open(key, 0);
        }
        if key.is_some() {
            let mut size = size_of();
            let type_code = state_result(state_of(&name));
            let string_mode = type_code == 1;
            let mut query_name = name.clone();
            if string_mode {
                let mut short: Vec<u8> = name.bytes().take(63).collect();
                if !short.is_empty() {
                    short[0] = b's';
                }
                query_name = String::from_utf8_lossy(&short).into_owned();
                size = 0x104;
            }
            let outcome = query(&query_name, string_mode, &mut size);
            result = outcome.status == 0;
            if !string_mode && result {
                setting.value = outcome.value;
            }
            if result && outcome.reg_type == 1 {
                set_string(&outcome.text);
            }
        }
        if opened {
            close();
        }
    }
    result
}

/// INI 設定項目 (0x00aa7740)。
#[derive(Clone, Debug, Default)]
pub struct IniSetting {
    /// 値フィールド。種別によりバイト単位で書かれる場合がある。
    pub value: u32,
    pub name: Option<String>,
    /// 整数ポインタ先の値 (既定値として読まれる)。
    pub int_value: i32,
    /// 浮動小数ポインタ先の値。
    pub float_value: f32,
    /// 真偽ポインタ先の値。
    pub bool_value: i8,
    /// 文字列種別の既定文字列。
    pub text_default: String,
}

/// INI 読み取り seam 群。
pub struct IniIo<'a> {
    /// 種別取得 seam。
    pub type_of: &'a mut dyn FnMut(&str) -> u32,
    /// セクション名取得 seam (書き込み先バッファ相当)。
    pub section_of: &'a mut dyn FnMut() -> String,
    /// キー名取得 seam。
    pub key_of: &'a mut dyn FnMut() -> String,
    /// 整数取得 seam (セクション, キー, 既定値)。
    pub get_int: &'a mut dyn FnMut(&str, &str, i32) -> i32,
    /// 文字列取得 seam (セクション, キー, 既定値, 最大長)。戻り値は書き込み長。
    pub get_string: &'a mut dyn FnMut(&str, &str, &str, u32) -> (u32, String),
    /// 浮動小数書式化 seam (%f 相当)。
    pub format_float: &'a mut dyn FnMut(f32) -> String,
    /// 数値列解析 seam。戻り値は (変換件数, 値列)。
    pub parse_numbers: &'a mut dyn FnMut(&str, u8) -> (i32, [u32; 4]),
    /// 4 値パック seam (種別 8 用)。
    pub pack4: &'a mut dyn FnMut(u32, u32, u32, u32) -> u32,
    /// 文字列設定 seam (種別 6 用)。
    pub set_string: &'a mut dyn FnMut(&str),
    /// 言語既定文字列 (大域 seam 値)。
    pub language_default: String,
}

/// 0x00aa7740: 名前がなければ false。ハンドルが 0 なら開く seam (引数 1)
/// を呼び、その場合だけ最後に閉じる。ハンドルがある場合のみ、種別に
/// 応じて読み取る。戻り値は浮動小数・ベクトル種別でのみ解析成否が入り、
/// それ以外は false のまま。
/// 種別 7 で解析件数が 3 でない場合、原典は未初期化の値列を読む
/// (未定義動作)。下書きでは seam が返す値列 (失敗時は 0 埋めが seam の
/// 契約) をそのまま使うものとして記録する。
pub fn read_ini_setting(
    setting: &mut IniSetting,
    handle: &mut u32,
    open: &mut dyn FnMut(&mut u32, i32),
    close: &mut dyn FnMut(),
    io: &mut IniIo,
) -> bool {
    let mut result = false;
    if let Some(name) = setting.name.clone() {
        let opened = *handle == 0;
        if opened {
            open(handle, 1);
        }
        if *handle != 0 {
            let mut section = (io.section_of)();
            let key = (io.key_of)();
            let type_code = (io.type_of)(&name);
            match type_code {
                6 => {
                    if section == "LANGUAGE" {
                        let (_n, tmp) =
                            (io.get_string)("General", "sLanguage", &io.language_default.clone(), 0x100);
                        section = tmp;
                    }
                    let (_n, out) =
                        (io.get_string)(&section, &key, &setting.text_default.clone(), 0x100);
                    (io.set_string)(&out);
                }
                1 => {
                    let v = (io.get_int)(&section, &key, setting.int_value);
                    setting.value = (setting.value & !0xff) | ((v as u8) as u32);
                }
                3 => {
                    let v = (io.get_int)(&section, &key, setting.int_value);
                    setting.value = v as u32;
                }
                5 => {
                    let fbuf = (io.format_float)(setting.float_value);
                    let (n, buf) = (io.get_string)(&section, &key, &fbuf, 0x100);
                    if n != 0 {
                        let (count, vals) = (io.parse_numbers)(&buf, 1);
                        result = count == 1;
                        if count == 1 {
                            setting.value = vals[0];
                        }
                    }
                }
                7 => {
                    let (n, buf) = (io.get_string)(&section, &key, "", 0x100);
                    if n != 0 {
                        let (count, v) = (io.parse_numbers)(&buf, 3);
                        result = count == 3;
                        setting.value =
                            (v[1] << 24) | ((v[0] & 0xff) << 16) | ((v[2] & 0xff) << 8) | 0xff;
                    }
                }
                8 => {
                    let (n, buf) = (io.get_string)(&section, &key, "", 0x100);
                    if n != 0 {
                        let (count, v) = (io.parse_numbers)(&buf, 4);
                        result = count == 4;
                        setting.value = (io.pack4)(v[3], v[0], v[1], v[2]);
                    }
                }
                0 => {
                    let def = (setting.bool_value != 0) as i32;
                    let v = (io.get_int)(&section, &key, def);
                    let byte = (v != 0) as u32;
                    setting.value = (setting.value & !0xff) | byte;
                }
                _ => {
                    let v = (io.get_int)(&section, &key, setting.value as i32);
                    setting.value = v as u32;
                }
            }
        }
        if opened {
            close();
        }
    }
    result
}
