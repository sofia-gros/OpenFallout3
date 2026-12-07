//! 第6群: モード通知・委譲・ファイル名設定コマンド群。

use crate::vv132_520000::part01::Slots;

/// 大域オブジェクトがあれば、TLS デバッグフラグ時はモード 0、
/// そうでなければモード 1 で通知 worker を呼ぶ。常時 true。
pub fn notify_mode_by_tls(
    global_present: bool,
    tls_debug: bool,
    notify: &mut dyn FnMut(i32),
) -> bool {
    if global_present {
        if tls_debug {
            notify(0);
            return true;
        }
        notify(1);
    }
    true
}

/// 種別が 0x17 の参照はそのまま、そうでなければ空で、worker を
/// (3, 参照, 0, 0, 1) で呼ぶ。常時 true。
pub fn call_mode3_with_reference_when_type_matches(
    reference: Option<(usize, u8)>,
    call: &mut dyn FnMut(i32, usize, usize, usize, i32),
) -> bool {
    match reference {
        Some((id, 0x17)) => call(3, id, 0, 0, 1),
        _ => call(3, 0, 0, 0, 1),
    }
    true
}

/// フォーム ID を抽出し、対象へ (対象, ID をポインタ相当値として,
/// 0, 結果) で評価 worker を呼び、その結果をそのまま返す。
pub fn evaluate_object_with_extracted_form_id(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32) -> bool,
    this_object: usize,
    evaluate: &mut dyn FnMut(usize, usize, usize, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    let mut form_id: u32 = 0;
    if !extract(args, &mut form_id) {
        return false;
    }
    evaluate(this_object, form_id as usize, 0, result)
}

/// 4 つの符号なし値 (初期値 0, 1, 0, 0) を抽出し、生成 worker へ
/// (所有者, 第1, 第2, 第3, 第4, 1.0f) を渡し、生成物があれば
/// その ID を評価 worker へ渡して出力へ書く。常時 true
/// (抽出失敗時は false)。
pub fn create_form_and_evaluate_id(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32, &mut u32, &mut u32, &mut u32) -> bool,
    owner: usize,
    create: &mut dyn FnMut(usize, u32, u32, u32, u32, f32) -> Option<u32>,
    evaluate: &mut dyn FnMut(&mut u32, &mut f64),
    output: &mut f64,
) -> bool {
    *output = 0.0;
    let mut first: u32 = 0;
    let mut second: u32 = 1;
    let mut third: u32 = 0;
    let mut made: u32 = 0;
    if !extract(args, &mut first, &mut second, &mut third, &mut made) {
        return false;
    }
    if let Some(mut id) = create(owner, first, second, third, made, 1.0) {
        evaluate(&mut id, output);
    }
    true
}

/// 2 つのポインタ値を抽出し、対象へ (対象, 第1, 第2, 結果) で
/// 評価 worker を呼び、その結果をそのまま返す。
pub fn evaluate_object_with_two_extracted_pointers(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut usize, &mut usize) -> bool,
    this_object: usize,
    evaluate: &mut dyn FnMut(usize, usize, usize, &mut f64) -> bool,
    result: &mut f64,
) -> bool {
    let mut a: usize = 0;
    let mut b: usize = 0;
    if !extract(args, &mut a, &mut b) {
        return false;
    }
    evaluate(this_object, a, b, result)
}

/// ポインタ値を抽出し、あればプレイヤーの worker へ
/// (値, コンソールフラグ) で渡す。抽出失敗時は false。
pub fn pass_extracted_value_to_player(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut usize) -> bool,
    console: bool,
    pass: &mut dyn FnMut(usize, bool),
) -> bool {
    let mut value: usize = 0;
    if !extract(args, &mut value) {
        return false;
    }
    if value != 0 {
        pass(value, console);
    }
    true
}

/// ファイル名を抽出する。先頭が 0 または文字 '0' なら、デバッグ
/// フラグ時に無効化をログ出力し、保持オブジェクトへ空を渡す。
/// そうでなければ保持オブジェクトへファイル名を渡し、デバッグ
/// フラグ時にファイル名をログ出力する。保持オブジェクトは
/// 毎回 (true) で取得する。抽出失敗時は false。
pub fn set_console_output_filename(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut String) -> bool,
    acquire: &mut dyn FnMut(bool) -> usize,
    set_name: &mut dyn FnMut(usize, Option<&str>),
    tls_debug: bool,
    log_disabled: &mut dyn FnMut(),
    log_name: &mut dyn FnMut(&str),
) -> bool {
    let mut filename = String::new();
    if !extract(args, &mut filename) {
        return false;
    }
    let first = filename.as_bytes().first().copied().unwrap_or(0);
    if first == 0 || first == b'0' {
        if tls_debug {
            log_disabled();
        }
        let holder = acquire(true);
        set_name(holder, None);
    } else {
        let holder = acquire(true);
        set_name(holder, Some(&filename));
        if tls_debug {
            log_name(&filename);
        }
    }
    true
}

/// 取得 worker を 0x421 で呼び、あればその子取得を呼び、子が
/// あれば子の実行 worker を呼ぶ。常時 true。
pub fn run_nested_target(
    acquire: &mut dyn FnMut(i32) -> Option<usize>,
    child_of: &mut dyn FnMut(usize) -> Option<usize>,
    run: &mut dyn FnMut(usize),
) -> bool {
    if let Some(object) = acquire(0x421) {
        if let Some(child) = child_of(object) {
            run(child);
        }
    }
    true
}

/// フラグポインタを抽出し、参照とその基礎があり種別が 0x1c
/// なら、基礎へ (フラグ != 0) で設定し、プレイヤー worker を
/// プレイヤー自身で呼び true。それ以外は名前付きで警告文字列
/// を出力し true (名前取得は警告側でのみ評価される)。
pub fn set_minimal_use_on_door(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut usize) -> bool,
    reference: Option<(usize, u8)>, // (base, type id)
    set_minimal: &mut dyn FnMut(usize, bool),
    player_self_call: &mut dyn FnMut(),
    named_name: &mut dyn FnMut() -> String,
    warn: &mut dyn FnMut(&str),
) -> bool {
    let mut flag: usize = 0;
    if !extract(args, &mut flag) {
        return false;
    }
    if let Some((base, 0x1c)) = reference {
        set_minimal(base, flag != 0);
        player_self_call();
        return true;
    }
    let name = named_name();
    warn(&name);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filename_zero_disables() {
        let mut set: Vec<Option<String>> = Vec::new();
        assert!(set_console_output_filename(
            &[0; 8],
            &mut |_, name| {
                *name = "0".to_string();
                true
            },
            &mut |_| 9,
            &mut |_, value| set.push(value.map(|s| s.to_string())),
            false,
            &mut || {},
            &mut |_| {},
        ));
        assert_eq!(set, vec![None]);
    }

    #[test]
    fn notify_modes() {
        let mut modes = Vec::new();
        notify_mode_by_tls(true, true, &mut |m| modes.push(m));
        notify_mode_by_tls(true, false, &mut |m| modes.push(m));
        notify_mode_by_tls(false, false, &mut |m| modes.push(m));
        assert_eq!(modes, vec![0, 1]);
    }
}
