//! 第5群: 範囲判定・参照 ID・生成装着・フラグ組立コマンド群。

use crate::vv132_520000::part01::Slots;

/// 2 つの符号なし値を抽出し、a が [0x20, 0x2d] かつ b が 3 以下
/// の時だけ、プレイヤー取得 worker (b, a) の戻りへ実行 worker を
/// 呼ぶ。抽出失敗時は false、それ以外は true。
pub fn run_player_action_in_range(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32, &mut u32) -> bool,
    get: &mut dyn FnMut(u32, u32) -> usize,
    run: &mut dyn FnMut(usize),
) -> bool {
    let mut a: u32 = 0xffff_ffff;
    let mut b: u32 = 0;
    if !extract(args, &mut a, &mut b) {
        return false;
    }
    if (0x20..=0x2d).contains(&a) && b <= 3 {
        let action = get(b, a);
        run(action);
    }
    true
}

/// 大域フラグがあり、対象の判定 worker が -1 で真なら確定
/// worker を呼ぶ。常時 true。
pub fn run_when_global_and_check_pass(
    global_flag: i8,
    check: &mut dyn FnMut(i32) -> bool,
    target_present: bool,
    run: &mut dyn FnMut(),
) -> bool {
    if global_flag != 0 && target_present {
        if check(-1) {
            run();
        }
    }
    true
}

/// 状態 getter の否定を setter へ渡し、デバッグフラグ時は getter
/// を再評価してその否定で表示文字列を選ぶ。常時 true。
pub fn toggle_via_getter_setter(
    get: &mut dyn FnMut() -> bool,
    set: &mut dyn FnMut(bool),
    tls_debug: bool,
    log: &mut dyn FnMut(bool),
) -> bool {
    set(!get());
    if tls_debug {
        log(!get());
    }
    true
}

/// 結果へ 0.0 を書き、自分がありリンク取得が成功すればリンクを
/// 2 回評価して ID を取り、評価 worker へ渡す。コンソール
/// フラグ時は ID (未設定なら 0) をログ出力する。常時 true。
pub fn result_from_linked_id(
    link_id: Option<u32>,
    evaluate: &mut dyn FnMut(&mut u32, &mut f64),
    result: &mut f64,
    console: bool,
    log: &mut dyn FnMut(u32),
) -> bool {
    *result = 0.0;
    let mut id: u32 = 0;
    if let Some(found) = link_id {
        id = found;
        evaluate(&mut id, result);
    }
    if console {
        log(id);
    }
    true
}

/// 対象と期間を抽出する (期間の初期値は大域 float 定数で、抽出
/// 本体では使われない)。参照が無ければプレイヤーに差し替え、
/// 管理 worker を (参照, 対象) で呼び、参照の名前があれば
/// 名前付き、無ければ名前なしでログ出力する (ログは無条件)。
pub fn start_with_reference_or_player(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut f32) -> bool,
    default_duration: f32,
    reference: Option<usize>,
    player: usize,
    reference_name: &mut dyn FnMut(usize) -> Option<String>,
    start: &mut dyn FnMut(usize, usize),
    log_named: &mut dyn FnMut(&str),
    log_plain: &mut dyn FnMut(),
) -> bool {
    let mut target: Option<usize> = None;
    let mut duration: f32 = default_duration;
    if !extract(args, &mut target, &mut duration) {
        return false;
    }
    let reference = reference.unwrap_or(player);
    start(reference, target.unwrap_or(0));
    match reference_name(reference) {
        Some(name) => log_named(&name),
        None => log_plain(),
    }
    true
}

/// 大域オブジェクトからファクトリ (-1) を取り、あれば生成し、
/// 生成物へ (0,0) 初期化、(オブジェクト) 設定を呼び、オブジェ
/// クトの更新と装着を順に呼ぶ。常時 true。
pub fn create_and_attach_via_factory(
    factory: Option<usize>,
    create: &mut dyn FnMut(usize) -> usize,
    init: &mut dyn FnMut(usize, i32, i32),
    set_object: &mut dyn FnMut(usize, usize),
    object: usize,
    refresh: &mut dyn FnMut(usize),
    attach: &mut dyn FnMut(usize, usize),
) -> bool {
    if let Some(factory) = factory {
        let created = create(factory);
        init(created, 0, 0);
        set_object(created, object);
        refresh(object);
        attach(object, created);
    }
    true
}

/// 2 つの int をゼロ初期化構造体へ (第2出力→後方フィールド、
/// 第1出力→前方フィールドの順で抽出が書く) 抽出し、成功したら
/// 評価 worker へ (対象, 後方, 前方, 結果) で渡し結果を返す。
/// 戻り型は char 相当の i8。
pub fn evaluate_two_extracted_ints(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32, &mut i32) -> i8,
    subject: usize,
    evaluate: &mut dyn FnMut(usize, i32, i32, &mut f64) -> i8,
    result: &mut f64,
) -> i8 {
    let mut back: i32 = 0;
    let mut front: i32 = 0;
    let extracted = extract(args, &mut back, &mut front);
    if extracted == 0 {
        return extracted;
    }
    evaluate(subject, back, front, result)
}

/// 7 つの int フラグ (全て初期値 1) を抽出し、順に
/// 1→ビット0、2→ビット2、3→ビット3、4→ビット4、5→ビット1、
/// 6→ビット5、7→ビット6 を立てて、worker へ (0, flags, 0,
/// 結果スロット) で渡す。抽出失敗時は false。
pub fn assemble_flags_from_seven_ints(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut [i32; 7]) -> bool,
    result_slot: usize,
    apply: &mut dyn FnMut(i32, u32, i32, usize),
) -> bool {
    let mut values: [i32; 7] = [1; 7];
    if !extract(args, &mut values) {
        return false;
    }
    let mut flags: u32 = 0;
    if values[0] != 0 {
        flags = 1;
    }
    if values[1] != 0 {
        flags |= 4;
    }
    if values[2] != 0 {
        flags |= 8;
    }
    if values[3] != 0 {
        flags |= 16;
    }
    if values[4] != 0 {
        flags |= 2;
    }
    if values[5] != 0 {
        flags |= 32;
    }
    if values[6] != 0 {
        flags |= 64;
    }
    apply(0, flags, 0, result_slot);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_bit_order() {
        let mut seen = Vec::new();
        assert!(assemble_flags_from_seven_ints(
            &[0; 8],
            &mut |_, v| {
                *v = [0, 1, 0, 0, 1, 0, 0];
                true
            },
            5,
            &mut |a, f, b, s| seen.push((a, f, b, s)),
        ));
        assert_eq!(seen, vec![(0, 4 | 2, 0, 5)]);
    }

    #[test]
    fn range_gate() {
        let mut calls = 0;
        let run_case = |a: u32, b: u32, calls: &mut i32| {
            run_player_action_in_range(
                &[0; 8],
                &mut |_, x, y| {
                    *x = a;
                    *y = b;
                    true
                },
                &mut |_, _| 1,
                &mut |_| *calls += 1,
            );
        };
        run_case(0x20, 3, &mut calls);
        run_case(0x2e, 0, &mut calls);
        run_case(0x25, 4, &mut calls);
        assert_eq!(calls, 1);
    }
}
