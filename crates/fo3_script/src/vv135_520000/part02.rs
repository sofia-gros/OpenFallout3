//! 第2群: 設定参照・書式出力・切替系。正典本文の行範囲は行ごとメモに記載。

/// 8 本の引数スロット。
pub type Slots = [usize; 8];

/// C の atoi と同じ意味論で先頭部分を int へ変換する: 先行する空白類
/// (space, \t, \n, \x0b, \x0c, \r) を読み飛ばし、任意の符号の後に続く
/// 10 進数字の接頭辞だけを解析する。数字が無ければ 0。範囲外の値は
/// 元の変換関数 (基数 10 の strtol) と同じく、正側は 2147483647、
/// 負側は -2147483648 へ飽和する (切捨てや回し込みはしない)。ちょうど
/// 境界の値 (-2147483648 を含む) はそのまま実値として返る。
pub fn parse_c_int(text: &str) -> i32 {
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && matches!(bytes[index], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        index += 1;
    }
    let mut negative = false;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        negative = bytes[index] == b'-';
        index += 1;
    }
    // 大きさ (符号なし) を蓄積する。上限 (負側の 2147483648) を超えたら
    // 元の変換関数が溢れを記録して蓄積を止めるのと同じく、それ以上は
    // 蓄積せず数字だけを読み進める (結果は上限で飽和する)。
    let mut magnitude: u64 = 0;
    let mut any_digit = false;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        any_digit = true;
        if magnitude <= 2_147_483_648 {
            magnitude = magnitude * 10 + (bytes[index] - b'0') as u64;
        }
        index += 1;
    }
    if !any_digit {
        return 0;
    }
    let limit: u64 = if negative { 2_147_483_648 } else { 2_147_483_647 };
    let clamped = magnitude.min(limit);
    if negative {
        (-(clamped as i64)) as i32
    } else {
        clamped as i32
    }
}

/// C の atof と同じ意味論で先頭部分を double へ変換する: 先行する空白
/// 類を読み飛ばし、符号・整数部・小数部・指数部からなる変換可能な
/// 接頭辞だけを解析する。変換不能なら 0.0。指数部は数字が続く場合
/// のみ接頭辞に含める。指数の標識は元の変換関数の状態機械と同じく
/// 'e'/'E' に加えて 'd'/'D' も受理し、意味は 'e' と完全に同じ
/// (標識の後に符号だけがあって数字が無ければ標識ごと接頭辞から
/// 外れる。指数部の先行ゼロはそのまま指数 0 として消費される)。
pub fn parse_c_double(text: &str) -> f64 {
    let bytes = text.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() && matches!(bytes[index], b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r') {
        index += 1;
    }
    let start = index;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        index += 1;
    }
    let mut mantissa_digits = 0usize;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        mantissa_digits += 1;
        index += 1;
    }
    if index < bytes.len() && bytes[index] == b'.' {
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            mantissa_digits += 1;
            index += 1;
        }
    }
    if mantissa_digits == 0 {
        return 0.0;
    }
    let mut end = index;
    let mut exponent_marker: Option<usize> = None;
    if index < bytes.len() && matches!(bytes[index], b'e' | b'E' | b'd' | b'D') {
        let mut probe = index + 1;
        if probe < bytes.len() && (bytes[probe] == b'+' || bytes[probe] == b'-') {
            probe += 1;
        }
        let exponent_start = probe;
        while probe < bytes.len() && bytes[probe].is_ascii_digit() {
            probe += 1;
        }
        if probe > exponent_start {
            end = probe;
            exponent_marker = Some(index);
        }
    }
    let prefix = &text[start..end];
    match exponent_marker {
        // 'd'/'D' 標識は Rust の数値解析が受け付けないため、意味の同じ
        // 'e' に置き換えた文字列を解析する (標識の位置以外は不変)。
        Some(marker) if matches!(bytes[marker], b'd' | b'D') => {
            let mut normalized = prefix.to_string();
            let offset = marker - start;
            normalized.replace_range(offset..=offset, "e");
            normalized.parse::<f64>().unwrap_or(0.0)
        }
        _ => prefix.parse::<f64>().unwrap_or(0.0),
    }
}

/// 設定名を抽出し (失敗時 false)、第1集合で検索し、無ければ第2集合で
/// 検索する。見つかれば名前の種別判定で分岐し、種別 3 は int getter、
/// 5 は float getter、6 は文字列 getter (int getter 経由のポインタ)、
/// 0 は bool getter の非ゼロ、他は不明種別としてログ出力する。
/// 見つからなければ未発見としてログ出力する。ログは常時行う。true。
#[allow(clippy::too_many_arguments)]
pub fn show_ini_setting(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String) -> bool,
    lookup_first: &mut dyn FnMut(&str) -> Option<usize>,
    lookup_second: &mut dyn FnMut(&str) -> Option<usize>,
    type_of: &mut dyn FnMut(&str) -> i32,
    setting_name: &mut dyn FnMut(usize) -> String,
    get_int: &mut dyn FnMut(usize) -> i32,
    get_float: &mut dyn FnMut(usize) -> f32,
    get_string: &mut dyn FnMut(usize) -> String,
    get_bool: &mut dyn FnMut(usize) -> bool,
    log: &mut dyn FnMut(&str, &str),
) -> bool {
    let mut name = String::new();
    if !extract(args, &mut name) {
        return false;
    }
    let mut setting = lookup_first(&name);
    if setting.is_none() {
        setting = lookup_second(&name);
    }
    match setting {
        Some(found) => {
            let kind_name = setting_name(found);
            match type_of(&kind_name) {
                3 => log(&name, &get_int(found).to_string()),
                5 => log(&name, &get_float(found).to_string()),
                6 => log(&name, &get_string(found)),
                0 => log(&name, &(get_bool(found) as i32).to_string()),
                _ => log(&name, "UNKNOWN TYPE"),
            }
        }
        None => log(&name, "NOT FOUND"),
    }
    true
}

/// 設定名を抽出し (失敗時 false)、単一集合で検索する。見つかれば
/// 種別で分岐: 3 は結果へ int 値を書き、5 は結果へ float 値を書き、
/// 6 は結果へ書かず、他は書かない。コンソール状態なら対応する読みを
/// ログ出力する (6 は名前と文字列値、他種別は不明種別)。見つから
/// なければコンソール状態なら未発見をログ出力する。結果は先に 0。
/// 常時 true (抽出失敗時のみ false)。
#[allow(clippy::too_many_arguments)]
pub fn get_game_setting_value(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String) -> bool,
    lookup: &mut dyn FnMut(&str) -> Option<(i32, i32, f32, String, String)>,
    console_mode: bool,
    result: &mut f64,
    log: &mut dyn FnMut(&str, &str),
) -> bool {
    *result = 0.0;
    let mut name = String::new();
    if !extract(args, &mut name) {
        return false;
    }
    match lookup(&name) {
        Some((kind, int_value, float_value, string_value, found_name)) => match kind {
            3 => {
                *result = int_value as f64;
                if console_mode {
                    log(&found_name, &int_value.to_string());
                }
            }
            5 => {
                *result = float_value as f64;
                if console_mode {
                    log(&found_name, &float_value.to_string());
                }
            }
            6 => {
                if console_mode {
                    log(&found_name, &string_value);
                }
            }
            _ => {
                if console_mode {
                    log(&found_name, "UNKNOWN TYPE");
                }
            }
        },
        None => {
            if console_mode {
                log(&name, "NOT FOUND");
            }
        }
    }
    true
}

/// 設定名と値テキストを抽出し (失敗時 false)、第1集合→第2集合の順で
/// 検索する。見つかれば種別で分岐: 0 は値フィールドへ atoi 結果を書き
/// bool getter の非ゼロをログ、3 は atoi 結果を書き int getter をログ、
/// 5 は atof 結果を float 化して書き float getter をログ、6 は文字列
/// 設定 worker を呼び int getter 経由の文字列をログ、他は不明種別を
/// ログ。ログはコンソール出力状態の時のみ (種別外分岐と未発見の
/// ログは無条件)。見つからなければ未発見をログ。
#[allow(clippy::too_many_arguments)]
pub fn set_ini_setting_from_text(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String, &mut String) -> bool,
    lookup_first: &mut dyn FnMut(&str) -> Option<usize>,
    lookup_second: &mut dyn FnMut(&str) -> Option<usize>,
    type_of: &mut dyn FnMut(usize) -> i32,
    set_int: &mut dyn FnMut(usize, i32),
    set_float: &mut dyn FnMut(usize, f32),
    set_string: &mut dyn FnMut(usize, &str),
    get_bool: &mut dyn FnMut(usize) -> bool,
    get_int: &mut dyn FnMut(usize) -> i32,
    get_float: &mut dyn FnMut(usize) -> f32,
    get_string: &mut dyn FnMut(usize) -> String,
    console_output: bool,
    log: &mut dyn FnMut(&str, &str),
) -> bool {
    let mut name = String::new();
    let mut text = String::new();
    if !extract(args, &mut name, &mut text) {
        return false;
    }
    let mut setting = lookup_first(&name);
    if setting.is_none() {
        setting = lookup_second(&name);
    }
    match setting {
        Some(found) => match type_of(found) {
            0 => {
                set_int(found, parse_c_int(&text));
                if console_output {
                    log(&name, &(get_bool(found) as i32).to_string());
                }
            }
            3 => {
                set_int(found, parse_c_int(&text));
                if console_output {
                    log(&name, &get_int(found).to_string());
                }
            }
            5 => {
                let parsed = parse_c_double(&text) as f32;
                set_float(found, parsed);
                if console_output {
                    log(&name, &get_float(found).to_string());
                }
            }
            6 => {
                set_string(found, &text);
                if console_output {
                    log(&name, &get_string(found));
                }
            }
            _ => log(&name, "UNKNOWN TYPE"),
        },
        None => log(&name, "NOT FOUND"),
    }
    true
}

/// 設定名と値テキストを抽出し (失敗時 false)、大域マップ初期化 worker
/// を呼び、マップ検索する。見つかれば種別で分岐: 6 は文字列設定
/// worker、5 は double 化パース結果を float 化して値フィールドへ、
/// 3 は int パース結果を値フィールドへ、他は無効名ログ。書き込み後の
/// ログは TLS フラグ時のみ (種別 6/5/3)。見つからなければ無効名ログ
/// (書式は種別外分岐と別の文字列)。常時 true (抽出失敗時のみ false)。
#[allow(clippy::too_many_arguments)]
pub fn set_game_setting_from_text(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String, &mut String) -> bool,
    init_map: &mut dyn FnMut(),
    lookup: &mut dyn FnMut(&str) -> Option<usize>,
    type_of: &mut dyn FnMut(usize) -> i32,
    set_string: &mut dyn FnMut(usize, &str),
    set_float: &mut dyn FnMut(usize, f32),
    set_int: &mut dyn FnMut(usize, i32),
    get_float: &mut dyn FnMut(usize) -> f32,
    get_int: &mut dyn FnMut(usize) -> i32,
    get_string: &mut dyn FnMut(usize) -> String,
    tls_debug: bool,
    log_invalid: &mut dyn FnMut(&str),
    log_not_found: &mut dyn FnMut(&str),
    log_value: &mut dyn FnMut(usize, &str),
) -> bool {
    let mut name = String::new();
    let mut value = String::new();
    if !extract(args, &mut name, &mut value) {
        return false;
    }
    init_map();
    match lookup(&name) {
        Some(found) => match type_of(found) {
            6 => {
                set_string(found, &value);
                if tls_debug {
                    let text = get_string(found);
                    log_value(found, &text);
                }
            }
            5 => {
                let parsed = parse_c_double(&value) as f32;
                set_float(found, parsed);
                if tls_debug {
                    let shown = get_float(found).to_string();
                    log_value(found, &shown);
                }
            }
            3 => {
                set_int(found, parse_c_int(&value));
                if tls_debug {
                    let shown = get_int(found).to_string();
                    log_value(found, &shown);
                }
            }
            _ => log_invalid(&name),
        },
        None => log_not_found(&name),
    }
    true
}

/// 対象と結果ポインタを抽出し (失敗時 false)、対象と結果の両方が
/// あれば、結果のテキスト (無ければ空文字列) を対象の文字列へ設定し、
/// テーブル 0x48 番の worker を引数 4 で呼ぶ。常時 true
/// (抽出失敗時のみ false)。
pub fn set_target_name_from_result(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut Option<Option<String>>) -> bool,
    set_text: &mut dyn FnMut(usize, &str),
    notify: &mut dyn FnMut(usize, i32),
) -> bool {
    let mut target: Option<usize> = None;
    let mut result: Option<Option<String>> = None;
    if !extract(args, &mut target, &mut result) {
        return false;
    }
    if let (Some(target), Some(result)) = (target, result) {
        let name = result.as_deref().unwrap_or("");
        set_text(target, name);
        notify(target, 4);
    }
    true
}

/// フォームを抽出し (失敗時 false)、フォームがあれば種別が
/// 0x3a..=0x40 の範囲の時だけ: 表示文字列を組み立て、スタック数から
/// y = (int)(スロット float を double 化して 3.0 (double) を加えた値)
/// - 5 を計算し、表示 worker
/// (文字列, 640.0f, (float)y, 2, -1, -1.0f, 0, 0) を呼び、最後に
/// フォームの後処理 worker を呼ぶ。常時 true (抽出失敗時のみ false)。
#[allow(clippy::too_many_arguments)]
pub fn show_form_on_message_stack(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>) -> bool,
    form_type: &mut dyn FnMut(usize) -> i32,
    form_text: &mut dyn FnMut(usize) -> String,
    stack_count: i32,
    slot_value: &mut dyn FnMut(i32) -> f32,
    show: &mut dyn FnMut(&str, f32, f32, i32, i32, f32, i32, i32),
    finish: &mut dyn FnMut(usize),
) -> bool {
    let mut form: Option<usize> = None;
    if !extract(args, &mut form) {
        return false;
    }
    if let Some(form) = form {
        match form_type(form) {
            0x3a..=0x40 => {
                let text = form_text(form);
                let index = stack_count;
                let t = (slot_value(index - 1) as f64 + 3.0) as i32;
                let y = t - 5;
                show(&text, 640.0, y as f32, 2, -1, -1.0, 0, 0);
                finish(form);
            }
            _ => {}
        }
    }
    true
}

/// 2 つの float 大域 (local, lod) を初期値として読み、抽出で上書きし
/// (失敗時 false)、大域を再読して旧値とし、旧値の表示文字列を出力
/// worker へ渡し、大域へ新しい local と lod を書き、新値の表示文字列
/// を出力 worker へ渡す。常時 true (抽出失敗時のみ false)。
/// 表示文字列の組み立ては出力 seam が行う (順序と値の受け渡しが本体)。
pub fn set_tree_density_values(
    globals: &mut [f32; 2], // [local, lod]
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32, &mut f32) -> bool,
    output: &mut dyn FnMut(f32, f32),
) -> bool {
    let mut local = globals[0];
    let mut lod = globals[1];
    if !extract(args, &mut lod, &mut local) {
        return false;
    }
    let old_local = globals[0];
    let old_lod = globals[1];
    output(old_lod, old_local);
    globals[0] = local;
    globals[1] = lod;
    output(globals[1], globals[0]);
    true
}

/// 大域ポインタが無ければ何もせず true。フラグ dword の bit0 が立って
/// いれば "On" 文字列をログ出力し、大域を再読して bit0 を消し、
/// 通知対象へ大域ポインタを渡して呼び、true を返す。bit0 が無ければ
/// "Off" 文字列をログ出力し、大域を再読して bit0 を立て、末尾の
/// true へ落ちる。
pub fn toggle_vats_lighting(
    holder: Option<usize>,
    flags: &mut u32,
    holder_again: &mut dyn FnMut() -> Option<usize>,
    notify: &mut dyn FnMut(usize),
    log: &mut dyn FnMut(bool),
) -> bool {
    // フラグ dword は保持オブジェクト経由で毎回読み直されるが、値の
    // 読み→変更の順序はここに写す (再読は seam 側の責務)。
    if holder.is_some() {
        if *flags & 1 != 0 {
            log(true);
            *flags &= !1;
            if let Some(subject) = holder_again() {
                notify(subject);
            }
            return true;
        }
        log(false);
        *flags |= 1;
    }
    true
}

/// プレイヤーが三人称なら: false 取得のモデルがカリングされていれば
/// 一人称へ戻しログ、されていなければ true 取得のモデルがカリング
/// されていなければそれをカリングしてログ、されていればカリングを
/// 解いてログ。一人称なら三人称へ切り替えてログ。ログはデバッグ
/// フラグ時のみ。常時 true。分岐ごとに取得 worker の引数が違う
/// (false 取得と true 取得) ことに注意。true 取得は条件判定と
/// カリング設定とで別々に 2 回呼ばれる (結果は使い回さない)。
#[allow(clippy::too_many_arguments)]
pub fn toggle_person_view_models(
    is_third_person: bool,
    set_third_person: &mut dyn FnMut(bool),
    model: &mut dyn FnMut(bool) -> usize,
    is_culled: &mut dyn FnMut(usize) -> bool,
    set_culled: &mut dyn FnMut(usize, bool),
    tls_debug: bool,
    log: &mut dyn FnMut(u8),
) -> bool {
    if is_third_person {
        let first_model = model(false);
        if is_culled(first_model) {
            set_third_person(false);
            if tls_debug {
                log(0);
            }
        } else {
            let checked_model = model(true);
            if !is_culled(checked_model) {
                let third_model = model(true);
                set_culled(third_model, true);
                if tls_debug {
                    log(1);
                }
            } else {
                let third_model = model(true);
                set_culled(third_model, false);
                if tls_debug {
                    log(2);
                }
            }
        }
    } else {
        set_third_person(true);
        if tls_debug {
            log(3);
        }
    }
    true
}

/// 入力文字列を抽出し参照も抽出する (失敗時 false)。先頭文字が '1'
/// か、"enable" と一致するか、大域文字列と一致すれば無線有効化
/// worker (true) と参照 worker (参照, true) を呼ぶ。そうでなく先頭
/// 文字が '0' か "disable" か "off" と一致すれば無線有効化 worker
/// (false) のみ呼ぶ。そうでなく "tune" と一致すれば参照 worker
/// (参照, true) のみ呼ぶ。文字列比較は短絡順序どおり。常時 true
/// (抽出失敗時のみ false)。
pub fn set_radio_state_from_text(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String, &mut Option<usize>) -> bool,
    enable_text: &str,
    set_enabled: &mut dyn FnMut(bool),
    apply_reference: &mut dyn FnMut(Option<usize>, bool),
) -> bool {
    let mut input = String::new();
    let mut reference: Option<usize> = None;
    if !extract(args, &mut input, &mut reference) {
        return false;
    }
    let first = input.chars().next();
    let fast_on = first == Some('1');
    let fast_off = first == Some('0');
    if fast_on || input == "enable" || input == enable_text {
        set_enabled(true);
        apply_reference(reference, true);
    } else if fast_off || input == "disable" || input == "off" {
        set_enabled(false);
    } else if input == "tune" {
        apply_reference(reference, true);
    }
    true
}

/// int 値を抽出し (失敗時 false)、-1 でなければ値で分岐して対応する
/// ビット (1,2,4,8,16,32) を切替し、状態文字列をログ出力する。
/// 値 5 の時だけ追加の大域 bool もビットと連動させる。値が範囲外
/// なら何もしない。常時 true (抽出失敗時のみ false)。
pub fn toggle_decal_debug_flag(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    flags: &mut u32,
    wireframe_decals: &mut bool,
    log: &mut dyn FnMut(u8, bool),
) -> bool {
    let mut value: i32 = -1;
    if !extract(args, &mut value) {
        return false;
    }
    if value != -1 {
        let bit: u32 = match value {
            0 => 1,
            1 => 2,
            2 => 4,
            3 => 8,
            4 => 16,
            5 => 32,
            _ => 0,
        };
        if bit != 0 {
            let enabling = *flags & bit == 0;
            if enabling {
                *flags |= bit;
            } else {
                *flags &= !bit;
            }
            if value == 5 {
                *wireframe_decals = enabling;
            }
            log(value as u8, enabling);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radio_enable_by_first_char() {
        let events = std::cell::RefCell::new(Vec::new());
        assert!(set_radio_state_from_text(
            &[0; 8],
            &mut |_, s, r| {
                *s = "1anything".to_string();
                *r = Some(4);
                true
            },
            "on",
            &mut |v| {
                assert!(v);
                events.borrow_mut().push("enable");
            },
            &mut |r, v| {
                assert_eq!(r, Some(4));
                assert!(v);
                events.borrow_mut().push("ref");
            },
        ));
        assert_eq!(*events.borrow(), vec!["enable", "ref"]);
    }

    #[test]
    fn radio_tune_only_reference() {
        let mut enabled_called = false;
        let mut ref_called = false;
        assert!(set_radio_state_from_text(
            &[0; 8],
            &mut |_, s, r| {
                *s = "tune".to_string();
                *r = None;
                true
            },
            "on",
            &mut |_| enabled_called = true,
            &mut |_, _| ref_called = true,
        ));
        assert!(!enabled_called);
        assert!(ref_called);
    }

    #[test]
    fn decal_flag_five_links_bool() {
        let mut flags = 0u32;
        let mut linked = false;
        let mut logs = Vec::new();
        assert!(toggle_decal_debug_flag(
            &[0; 8],
            &mut |_, v| {
                *v = 5;
                true
            },
            &mut flags,
            &mut linked,
            &mut |c, e| logs.push((c, e)),
        ));
        assert_eq!(flags, 32);
        assert!(linked);
        assert_eq!(logs, vec![(5, true)]);
    }

    #[test]
    fn tree_density_writes_local_then_lod_from_extract_order() {
        let mut globals = [1.0f32, 2.0];
        let mut outputs = Vec::new();
        assert!(set_tree_density_values(
            &mut globals,
            &[0; 8],
            &mut |_, lod, local| {
                *lod = 20.0;
                *local = 10.0;
                true
            },
            &mut |lod, local| outputs.push((lod, local)),
        ));
        assert_eq!(outputs, vec![(2.0, 1.0), (20.0, 10.0)]);
        assert_eq!(globals, [10.0, 20.0]);
    }

    #[test]
    fn c_int_parse_prefix_and_whitespace() {
        assert_eq!(parse_c_int("5x"), 5);
        assert_eq!(parse_c_int(" 5"), 5);
        assert_eq!(parse_c_int("\t-42abc"), -42);
        assert_eq!(parse_c_int("+17"), 17);
        assert_eq!(parse_c_int("x5"), 0);
        assert_eq!(parse_c_int(""), 0);
        assert_eq!(parse_c_int("-"), 0);
        assert_eq!(parse_c_int("  -0036 rest"), -36);
    }

    #[test]
    fn c_int_parse_overflow_clamps_to_limits() {
        // ちょうど境界の値は実値のまま返る。
        assert_eq!(parse_c_int("2147483647"), 2_147_483_647);
        assert_eq!(parse_c_int("2147483646"), 2_147_483_646);
        assert_eq!(parse_c_int("-2147483648"), -2_147_483_648);
        assert_eq!(parse_c_int("-2147483647"), -2_147_483_647);
        // 正側の溢れは上限へ飽和する (切捨て・回し込みではない)。
        assert_eq!(parse_c_int("2147483648"), 2_147_483_647);
        assert_eq!(parse_c_int("+2147483648"), 2_147_483_647);
        assert_eq!(parse_c_int("9999999999"), 2_147_483_647);
        assert_eq!(parse_c_int("99999999999999999999999999999"), 2_147_483_647);
        assert_eq!(parse_c_int("  21474836470 rest"), 2_147_483_647);
        // 負側の溢れは下限へ飽和する。
        assert_eq!(parse_c_int("-2147483649"), -2_147_483_648);
        assert_eq!(parse_c_int("-9999999999"), -2_147_483_648);
        assert_eq!(parse_c_int("-99999999999999999999999999999"), -2_147_483_648);
        assert_eq!(parse_c_int("\t-2147483649x"), -2_147_483_648);
    }

    #[test]
    fn c_double_parse_d_exponent_marker() {
        // 'd'/'D' は 'e'/'E' と同じ指数標識。
        assert_eq!(parse_c_double("1d3"), 1000.0);
        assert_eq!(parse_c_double("1D3"), 1000.0);
        assert_eq!(parse_c_double("1d+3"), 1000.0);
        assert_eq!(parse_c_double("1d-3"), 0.001);
        assert_eq!(parse_c_double("-2D+1"), -20.0);
        assert_eq!(parse_c_double("2d-2"), 0.02);
        assert_eq!(parse_c_double("1.5d2"), 150.0);
        assert_eq!(parse_c_double(".5d1"), 5.0);
        assert_eq!(parse_c_double("3.d2"), 300.0);
        assert_eq!(parse_c_double("0d3"), 0.0);
        // 標識の後に数字が無ければ標識ごと接頭辞から外れる。
        assert_eq!(parse_c_double("1d"), 1.0);
        assert_eq!(parse_c_double("1d+"), 1.0);
        assert_eq!(parse_c_double("1d-"), 1.0);
        assert_eq!(parse_c_double("1dd3"), 1.0);
        assert_eq!(parse_c_double("1dx"), 1.0);
        // 指数部の先行ゼロは指数として消費される。
        assert_eq!(parse_c_double("1d0"), 1.0);
        assert_eq!(parse_c_double("1d007"), 10_000_000.0);
        assert_eq!(parse_c_double("1d-0"), 1.0);
        // 大きな指数は 'e' の場合と同じく飽和する。
        assert_eq!(parse_c_double("1d9999"), f64::INFINITY);
        assert_eq!(parse_c_double("1d-9999"), 0.0);
        // 仮数部が無ければ標識があっても変換不能。
        assert_eq!(parse_c_double(".d2"), 0.0);
        assert_eq!(parse_c_double("d2"), 0.0);
    }

    #[test]
    fn c_double_parse_rejects_hex_and_named_values() {
        // 元の変換関数の状態機械に 16 進浮動小数や inf/nan の振分は
        // 無く、いずれも 0.0 になる (従来どおり壊さない)。
        assert_eq!(parse_c_double("0x1p3"), 0.0);
        assert_eq!(parse_c_double("inf"), 0.0);
        assert_eq!(parse_c_double("nan"), 0.0);
        assert_eq!(parse_c_double("1e3"), 1000.0);
    }

    #[test]
    fn c_double_parse_prefix_and_whitespace() {
        assert_eq!(parse_c_double("1.5x"), 1.5);
        assert_eq!(parse_c_double(" 2.25"), 2.25);
        assert_eq!(parse_c_double("-.5"), -0.5);
        assert_eq!(parse_c_double("3."), 3.0);
        assert_eq!(parse_c_double("1e3x"), 1000.0);
        assert_eq!(parse_c_double("1e"), 1.0);
        assert_eq!(parse_c_double("1e+"), 1.0);
        assert_eq!(parse_c_double("abc"), 0.0);
        assert_eq!(parse_c_double("."), 0.0);
        assert_eq!(parse_c_double(""), 0.0);
    }

    #[test]
    fn form_slot_addition_is_double_precision() {
        // 2^24 の float に 3.0 を double で加えると 16777219 のまま int 化
        // される (f32 加算では 16777220 へ丸まる)。y = t - 5。
        let mut shown_y = 0.0f32;
        assert!(show_form_on_message_stack(
            &[0; 8],
            &mut |_, f| {
                *f = Some(1);
                true
            },
            &mut |_| 0x3a,
            &mut |_| "x".to_string(),
            1,
            &mut |_| 16_777_216.0f32,
            &mut |_, _, y, _, _, _, _, _| shown_y = y,
            &mut |_| {},
        ));
        assert_eq!(shown_y, 16_777_214.0f32);
    }

    #[test]
    fn third_person_model_fetched_twice_in_else_branch() {
        let mut true_calls = 0;
        let culled_state = std::cell::Cell::new(false);
        assert!(toggle_person_view_models(
            true,
            &mut |_| {},
            &mut |third| {
                if third {
                    true_calls += 1;
                    20
                } else {
                    10
                }
            },
            &mut |_| culled_state.get(),
            &mut |_, v| culled_state.set(v),
            false,
            &mut |_| {},
        ));
        assert_eq!(true_calls, 2);
        assert!(culled_state.get());
    }

    #[test]
    fn form_type_out_of_range_does_nothing() {
        let mut shown = false;
        assert!(show_form_on_message_stack(
            &[0; 8],
            &mut |_, f| {
                *f = Some(1);
                true
            },
            &mut |_| 0x41,
            &mut |_| "x".to_string(),
            3,
            &mut |_| 0.0,
            &mut |_, _, _, _, _, _, _, _| shown = true,
            &mut |_| {},
        ));
        assert!(!shown);
    }
}
