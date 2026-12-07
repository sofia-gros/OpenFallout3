//! 第8群: 範囲評価・勢力反応・影種別トグルコマンド群。

use crate::vv132_520000::part01::Slots;

/// 結果へ先に 0.0 を書き、開始・終了インデックス (初期値 0 と
/// 0xFFFFFFFF) を抽出し、参照があれば評価 worker の結果を
/// 返し、無ければ true。抽出失敗時は false (結果の 0.0 は残る)。
pub fn evaluate_index_range(
    args: &Slots,
    result: &mut f64,
    extract: &mut dyn FnMut(&Slots, &mut u32, &mut u32) -> bool,
    reference: Option<usize>,
    evaluate: &mut dyn FnMut(usize, u32, u32, &mut f64) -> bool,
) -> bool {
    *result = 0.0;
    let mut first: u32 = 0;
    let mut last: u32 = 0xffff_ffff;
    if !extract(args, &mut first, &mut last) {
        return false;
    }
    match reference {
        Some(reference) => evaluate(reference, first, last, result),
        None => true,
    }
}

/// 参照値を抽出し、対象へ (対象, 参照, 0, 結果) で評価 worker
/// を無条件に呼び、戻り値は捨てて常時 true。
pub fn pass_extracted_reference_to_evaluator(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut usize) -> bool,
    this_object: usize,
    evaluate: &mut dyn FnMut(usize, usize, u32, &mut f64),
    result: &mut f64,
) -> bool {
    let mut value: usize = 0;
    if !extract(args, &mut value) {
        return false;
    }
    evaluate(this_object, value, 0, result);
    true
}

/// 草の状態があれば、フラグのビット 0 の否定を新しい有効値と
/// し、ビットを立て/落とし、大域 bool へその否定を書き、有効
/// になったらキャッシュ消去、そうでなければ対象があれば
/// (対象位置, 大域ベクトル, 0.0f) で worker を呼び、最後に
/// 新状態をログ出力する。常時 true。
pub fn toggle_grass_state(
    state_flags: Option<&mut u32>,
    global_bool: &mut bool,
    clear_caches: &mut dyn FnMut(),
    target_position: Option<[f32; 3]>,
    global_vector: [f32; 3],
    apply: &mut dyn FnMut([f32; 3], [f32; 3], f32),
    log: &mut dyn FnMut(bool),
) -> bool {
    if let Some(flags) = state_flags {
        let enabled = (!*flags) & 1;
        if enabled != 0 {
            *flags |= 1;
        } else {
            *flags &= !1;
        }
        let enabled = enabled != 0;
        *global_bool = !enabled;
        if enabled {
            clear_caches();
        } else if let Some(position) = target_position {
            apply(position, global_vector, 0.0);
        }
        log(!enabled);
    }
    true
}

/// プレイヤーの対象フィールドがあればその実行 worker を呼ぶ。
pub fn run_player_target_if_present(
    target: Option<usize>,
    run: &mut dyn FnMut(usize),
) -> bool {
    if let Some(target) = target {
        run(target);
    }
    true
}

/// フォームを抽出し、あれば種別判定 (呪文 / 本) を行い、本で
/// なければ呪文として、本なら本としてプレイヤーへ渡す。
/// デバッグフラグ時は、呪文が無ければ固定文字列、あれば
/// その名前 (空名は既定文字列) をログ出力する。
pub fn learn_extracted_form(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>) -> bool,
    classify: &mut dyn FnMut(usize) -> (Option<usize>, Option<usize>, Option<String>),
    learn_spell: &mut dyn FnMut(Option<usize>),
    learn_book: &mut dyn FnMut(usize),
    tls_debug: bool,
    log: &mut dyn FnMut(Option<&str>),
) -> bool {
    let mut form: Option<usize> = None;
    if !extract(args, &mut form) {
        return false;
    }
    if let Some(form) = form {
        let (spell, book, spell_name) = classify(form);
        match book {
            None => learn_spell(spell),
            Some(book) => learn_book(book),
        }
        if tls_debug {
            log(spell.map(|_| spell_name.as_deref()).unwrap_or(None));
        }
    }
    true
}

/// 結果へ 0.0 を書き、対象と値を抽出し、対象がありその判定
/// worker が真なら結果を 1.0 にする。抽出失敗時は false。
pub fn result_from_target_check(
    args: &Slots,
    result: &mut f64,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut u32) -> bool,
    check: &mut dyn FnMut(usize, u32) -> bool,
) -> bool {
    *result = 0.0;
    let mut target: Option<usize> = None;
    let mut value: u32 = 0;
    if !extract(args, &mut target, &mut value) {
        return false;
    }
    if let Some(target) = target {
        if check(target, value) {
            *result = 1.0;
        }
    }
    true
}

/// int を抽出し、自分があれば有効時系列 (数 > 2 なら有効化
/// worker、データ文字列設定、追加データ worker) と無効時系列
/// (数 < 3 なら有効化 worker、別データ文字列設定、追加データ
/// worker) を実行する。有効時は早期 return、無効時は後段へ
/// 進んで true。
pub fn set_self_state_with_thresholds(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    self_present: bool,
    count: &mut dyn FnMut() -> i32,
    enable: &mut dyn FnMut(i32, i32, i32, i32),
    set_data: &mut dyn FnMut(bool),
    extra: &mut dyn FnMut(),
) -> bool {
    let mut enabled: i32 = 0;
    if !extract(args, &mut enabled) {
        return false;
    }
    if self_present {
        if enabled != 0 {
            if count() > 2 {
                enable(0, 0, 0, 1);
            }
            set_data(true);
            extra();
            return true;
        }
        if count() < 3 {
            enable(0, 0, 0, 1);
        }
        set_data(false);
        extra();
    }
    true
}

/// 種別を抽出し、6 以下なら大域マスクの該当ビットを反転し、
/// コンソールフラグ時は種別名と新状態をログ出力する。7 以上
/// ならコンソールフラグ時に範囲外メッセージをログ出力する。
pub fn toggle_shadow_type_bit(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut u32) -> bool,
    mask: &mut u32,
    console: bool,
    log_state: &mut dyn FnMut(u32, bool),
    log_range_error: &mut dyn FnMut(),
) -> bool {
    let mut kind: u32 = 0;
    if !extract(args, &mut kind) {
        return false;
    }
    if kind <= 6 {
        let bit = 1u32 << kind;
        if *mask & bit != 0 {
            *mask &= !bit;
        } else {
            *mask |= bit;
        }
        if console {
            log_state(kind, *mask & bit != 0);
        }
    } else if console {
        log_range_error();
    }
    true
}

/// 敵・勢力・味方・友軍の 4 勢力を抽出し、結果へ 0.0 を書く
/// (抽出の後)。勢力と敵の両方があれば、味方が無ければ敵→勢力
/// を反応 1、あれば反応 0 で設定し、次に友軍が無ければ
/// 勢力→敵を反応 1、あれば反応 0 で設定する。
pub fn set_faction_reactions(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut Option<usize>, &mut Option<usize>, &mut Option<usize>) -> bool,
    result: &mut f64,
    set_reaction: &mut dyn FnMut(usize, usize, i32),
) -> bool {
    let mut enemy: Option<usize> = None;
    let mut faction: Option<usize> = None;
    let mut ally: Option<usize> = None;
    let mut friend: Option<usize> = None;
    if !extract(args, &mut enemy, &mut faction, &mut ally, &mut friend) {
        return false;
    }
    *result = 0.0;
    if let (Some(faction), Some(enemy)) = (faction, enemy) {
        if ally.is_none() {
            set_reaction(enemy, faction, 1);
        } else {
            set_reaction(enemy, faction, 0);
        }
        if friend.is_none() {
            set_reaction(faction, enemy, 1);
        } else {
            set_reaction(faction, enemy, 0);
        }
    }
    true
}

/// 結果へ 0.0 を書き、対象が対象種別でそのフラグが立ってい
/// れば 1.0 にし、デバッグフラグ時は結果をログ出力する。
pub fn result_from_actor_flag(
    is_actor_with_flag: bool,
    result: &mut f64,
    debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    *result = 0.0;
    if is_actor_with_flag {
        *result = 1.0;
    }
    if debug {
        log(*result);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadow_bit_toggle() {
        let mut mask = 0u32;
        let mut states = Vec::new();
        toggle_shadow_type_bit(
            &[0; 8],
            &mut |_, kind| {
                *kind = 3;
                true
            },
            &mut mask,
            true,
            &mut |kind, on| states.push((kind, on)),
            &mut || {},
        );
        assert_eq!(mask, 8);
        assert_eq!(states, vec![(3, true)]);
    }

    #[test]
    fn faction_reaction_order() {
        let mut result = 9.0;
        let mut calls = Vec::new();
        assert!(set_faction_reactions(
            &[0; 8],
            &mut |_, e, f, a, fr| {
                *e = Some(1);
                *f = Some(2);
                *a = None;
                *fr = Some(3);
                true
            },
            &mut result,
            &mut |from, to, reaction| calls.push((from, to, reaction)),
        ));
        assert_eq!(result, 0.0);
        assert_eq!(calls, vec![(1, 2, 1), (2, 1, 0)]);
    }
}
