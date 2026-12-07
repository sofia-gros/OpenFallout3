//! 第3群: 抽出委譲・トグル・三角関数・所有者開閉コマンド群。

use crate::vv132_520000::part01::Slots;

/// 符号なし値を抽出し、対象へ (対象スロット, 値, 0, 結果スロット)
/// で worker を呼び、その結果をそのまま返す。抽出失敗時は false。
pub fn forward_extracted_unsigned(
    args: &Slots,
    subject: usize,
    result_slot: usize,
    extract: &mut dyn FnMut(&Slots, &mut u32) -> bool,
    forward: &mut dyn FnMut(usize, u32, i32, usize) -> bool,
) -> bool {
    let mut value: u32 = 0;
    if !extract(args, &mut value) {
        return false;
    }
    forward(subject, value, 0, result_slot)
}

/// 結果オブジェクトを抽出し、あればプレイヤーの適用 worker へ
/// 渡し、その後コンソールフラグ時は名前 (空名は既定文字列へ
/// フォールバック) をログ出力する。印字は結果の有無によらない。
pub fn give_extracted_result_to_player(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<(usize, Option<String>)>) -> bool,
    give: &mut dyn FnMut(usize),
    console: bool,
    log: &mut dyn FnMut(&str),
) -> bool {
    let mut result: Option<(usize, Option<String>)> = None;
    if !extract(args, &mut result) {
        return false;
    }
    if let Some((id, _)) = result {
        give(id);
    }
    if console {
        let name = result
            .as_ref()
            .and_then(|(_, name)| name.as_deref())
            .unwrap_or("");
        log(name);
    }
    true
}

/// TLS のモード値を 9 に差し替えて開き、成功したら通知と終了を
/// 順に呼び、最後に TLS を元の値へ戻す。名前があればパスへ
/// 最大 260 文字でコピーし、無ければ先頭を 0 にする。開いた
/// 結果を返す。
pub fn open_owner_with_scoped_mode(
    name: Option<&str>,
    path: &mut [u8; 260],
    mode_slot: &mut i32,
    open: &mut dyn FnMut(i32) -> bool,
    notify: &mut dyn FnMut(),
    finish: &mut dyn FnMut(),
) -> bool {
    let old = *mode_slot;
    *mode_slot = 9;
    match name {
        Some(name) => {
            let bytes = name.as_bytes();
            let n = bytes.len().min(259);
            path[..n].copy_from_slice(&bytes[..n]);
            path[n] = 0;
        }
        None => path[0] = 0,
    }
    let opened = open(0);
    if opened {
        notify();
        finish();
    }
    *mode_slot = old;
    opened
}

/// float と反転フラグを抽出する。反転時は値を [下限定数, 1.0f]
/// へクランプしてから acos を float で取り、double 定数を
/// 掛けて結果へ書く。非反転時は値へ double 定数を掛けた
/// 角度の cos を float で取り結果へ書く。抽出失敗時は false。
pub fn trig_convert_extracted_float(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32, &mut i32) -> bool,
    lower_bound: f32,
    acos_scale: f64,
    deg_scale: f64,
    result: &mut f64,
) -> bool {
    let mut value: f32 = 0.0;
    let mut inverse: i32 = 0;
    if !extract(args, &mut value, &mut inverse) {
        return false;
    }
    if inverse != 0 {
        if lower_bound > value {
            value = lower_bound;
        } else if value > 1.0 {
            value = 1.0;
        }
        let angle = (value as f64).acos() as f32;
        *result = angle as f64 * acos_scale;
    } else {
        let angle = (value as f64 * deg_scale) as f32;
        let answer = (angle as f64).cos() as f32;
        *result = answer as f64;
    }
    true
}

/// 大域 bool を反転し、デバッグフラグ時はログ出力し、反転後の
/// 値が偽なら管理 worker を呼ぶ。常時 true。
pub fn toggle_bool_log_and_stop_when_off(
    flag: &mut bool,
    tls_debug: bool,
    log: &mut dyn FnMut(bool),
    stop: &mut dyn FnMut(),
) -> bool {
    *flag = !*flag;
    if tls_debug {
        log(*flag);
    }
    if !*flag {
        stop();
    }
    true
}

/// char 大域を反転し、TLS フラグが立っていれば新しい真偽を
/// ログ出力する。常時 true。
pub fn toggle_char_flag_with_log(
    flag: &mut i8,
    tls_flag: bool,
    log: &mut dyn FnMut(bool),
) -> bool {
    *flag = if *flag == 0 { 1 } else { 0 };
    if tls_flag {
        log(*flag != 0);
    }
    true
}

/// 結果へ先に 0.0 を書き、フォームと int を抽出する。フォームが
/// あればそのフラグ worker を (2, 値 > 0, true) で呼ぶ。
/// 抽出失敗時は false (結果の 0.0 は残る)。
pub fn set_extracted_form_flag(
    args: &Slots,
    result: &mut f64,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut i32) -> bool,
    set_flag: &mut dyn FnMut(usize, u32, bool, bool),
) -> bool {
    *result = 0.0;
    let mut form: Option<usize> = None;
    let mut value: i32 = 0;
    if !extract(args, &mut form, &mut value) {
        return false;
    }
    if let Some(form) = form {
        set_flag(form, 2, value > 0, true);
    }
    true
}

/// 参照があり、その基礎フォームの種別が 0x17 なら参照付きで、
/// そうでなければ参照なし (0) で、worker を (2, 参照, 0, 0, 1)
/// の形で呼ぶ。常時 true。
pub fn call_with_reference_when_type_matches(
    reference: Option<(usize, u8)>, // (reference, base type)
    call: &mut dyn FnMut(i32, usize, i32, i32, i32),
) -> bool {
    match reference {
        Some((id, 0x17)) => call(2, id, 0, 0, 1),
        _ => call(2, 0, 0, 0, 1),
    }
    true
}

/// int を抽出し、要求が真なら状態が無効な時だけ有効化 worker を、
/// 要求が偽なら状態が有効な時だけ無効化 worker を呼ぶ。
pub fn set_toggle_state_from_extracted_int(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    enabled: bool,
    set_enabled: &mut dyn FnMut(bool),
) -> bool {
    let mut requested: i32 = 0;
    if !extract(args, &mut requested) {
        return false;
    }
    if requested != 0 {
        if !enabled {
            set_enabled(true);
        }
    } else if enabled {
        set_enabled(false);
    }
    true
}

/// 先に worker を無引数で呼び、TLS フラグ時はその戻り値の
/// 真偽をログ出力する。常時 true。
pub fn call_and_log_state(
    query: &mut dyn FnMut() -> bool,
    first: &mut dyn FnMut(),
    tls_flag: bool,
    log: &mut dyn FnMut(bool),
) -> bool {
    first();
    if tls_flag {
        log(query());
    }
    true
}

/// 所有者を解決し、あれば有効フラグを反転し、デバッグフラグ時
/// は名前と新しい真偽をログ出力する。常時 true。
pub fn toggle_owner_enabled_with_log(
    owner: Option<(&mut bool, String)>,
    tls_debug: bool,
    log: &mut dyn FnMut(&str, bool),
) -> bool {
    if let Some((enabled, name)) = owner {
        *enabled = !*enabled;
        if tls_debug {
            log(&name, *enabled);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trig_inverse_clamps() {
        let mut result = 0.0;
        let ok = trig_convert_extracted_float(
            &[0; 8],
            &mut |_, v, i| {
                *v = 2.0;
                *i = 1;
                true
            },
            -1.0,
            57.29577951308232,
            0.017453292519943295,
            &mut result,
        );
        assert!(ok);
        assert_eq!(result, 0.0); // acos(1.0)=0
    }

    #[test]
    fn scoped_mode_restores() {
        let mut path = [0u8; 260];
        let mut mode = 59;
        let opened = open_owner_with_scoped_mode(
            Some("abc"),
            &mut path,
            &mut mode,
            &mut |_| true,
            &mut || {},
            &mut || {},
        );
        assert!(opened);
        assert_eq!(mode, 59);
        assert_eq!(&path[..3], b"abc");
    }
}
