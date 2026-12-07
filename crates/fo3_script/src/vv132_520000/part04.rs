//! 第4群: 委譲・加算・遅延生成・対数・表示コマンド群。

use crate::vv132_520000::part01::Slots;

/// 第3引数と大域プレイヤーと第7引数を評価 worker へ
/// (対象, プレイヤー, 0, 第7引数) の順で渡し結果を返す (int 戻り)。
pub fn evaluate_subject_with_player(
    subject: usize,
    player: usize,
    arg: usize,
    evaluate: &mut dyn FnMut(usize, usize, usize, usize) -> i32,
) -> i32 {
    evaluate(subject, player, 0, arg)
}

/// パスへ名前をコピー (無ければ先頭 0) し、開く worker を真で
/// 呼び、成功したら処理 worker の結果で成否を上書きし、閉じる
/// worker を呼ぶ。最終的な成否を返す。
pub fn open_process_close_owner(
    source: Option<&str>,
    path: &mut [u8; 260],
    open: &mut dyn FnMut(bool) -> bool,
    process: &mut dyn FnMut() -> bool,
    close: &mut dyn FnMut(),
) -> bool {
    match source {
        Some(source) => {
            let bytes = source.as_bytes();
            let n = bytes.len().min(259);
            path[..n].copy_from_slice(&bytes[..n]);
            path[n] = 0;
        }
        None => path[0] = 0,
    }
    let mut success = open(true);
    if success {
        success = process();
        close();
    }
    success
}

/// int を抽出し、プレイヤーのカウンタへ加算する。抽出失敗時は false。
pub fn add_extracted_amount_to_player_counter(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut i32) -> bool,
    counter: &mut i32,
) -> bool {
    let mut amount: i32 = 0;
    if !extract(args, &mut amount) {
        return false;
    }
    *counter += amount;
    true
}

/// float を初期値 1 で抽出し、遅延生成される単一対象を取得して
/// (対象, 値, 0) で worker を呼ぶ。生成は有効フラグが無ければ
/// 対象なし、既にあれば再生成しない。抽出失敗時は false。
pub fn apply_float_to_singleton(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut f32) -> bool,
    enabled: bool,
    slot: &mut Option<usize>,
    create: &mut dyn FnMut() -> usize,
    apply: &mut dyn FnMut(usize, f32, i32),
) -> bool {
    let mut value: f32 = 1.0;
    if !extract(args, &mut value) {
        return false;
    }
    let target = if !enabled {
        0
    } else {
        match *slot {
            Some(existing) => existing,
            None => {
                let created = create();
                *slot = Some(created);
                created
            }
        }
    };
    apply(target, value, 0);
    true
}

/// 結果オブジェクトを抽出し、変換 worker の戻りへ確定 worker を
/// 無条件で呼ぶ (空チェックなし)。抽出失敗時は false。
pub fn run_extracted_result_operation(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut usize) -> bool,
    convert: &mut dyn FnMut(usize) -> usize,
    run: &mut dyn FnMut(usize),
) -> bool {
    let mut result: usize = 0;
    if !extract(args, &mut result) {
        return false;
    }
    let operation = convert(result);
    run(operation);
    true
}

/// オブジェクトとキーを抽出し、オブジェクトがあれば情報取得
/// worker を呼び、情報があれば (件数 > 1 なら 1.0 そうでなければ
/// 0.0) を結果へ書き、デバッグフラグ時はその値をログ出力する。
pub fn result_from_info_count(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut u32, &mut u32) -> bool,
    info_count: &mut dyn FnMut(usize, u32) -> Option<i32>,
    result: &mut f64,
    tls_debug: bool,
    log: &mut dyn FnMut(f64),
) -> bool {
    let mut object: Option<usize> = None;
    let mut key: u32 = 0;
    let mut unused: u32 = 0;
    if !extract(args, &mut object, &mut key, &mut unused) {
        return false;
    }
    if let Some(object) = object {
        if let Some(count) = info_count(object, key) {
            let value = if count > 1 { 1.0 } else { 0.0 };
            *result = value;
            if tls_debug {
                log(value);
            }
        }
    }
    true
}

/// float 値と底を抽出する (底の初期値は大域定数)。底が 1.0 なら
/// 結果は 0.0、そうでなければ logf(値) / logf(底) を結果へ書く。
/// 演算は f32 のまま行い、結果格納時に double 化する。
pub fn logarithm_of_extracted_values(
    args: &Slots,
    default_base: f32,
    extract: &mut dyn FnMut(&Slots, &mut f32, &mut f32) -> bool,
    result: &mut f64,
) -> bool {
    let mut value: f32 = 0.0;
    let mut base: f32 = default_base;
    if !extract(args, &mut value, &mut base) {
        return false;
    }
    if base == 1.0 {
        *result = 0.0;
    } else {
        *result = (value.ln() / base.ln()) as f64;
    }
    true
}

/// TLS フラグが立っていれば固定文字列をログ出力する。常時 true。
pub fn log_fixed_text_when_tls_set(
    tls_flag: bool,
    log: &mut dyn FnMut(),
) -> bool {
    if tls_flag {
        log();
    }
    true
}

/// 固定順序の表示コマンド: 書式なし文字列 3 件、データの
/// フィールド 1 件、ペア 1 件、書式なし 1 件、大域ペア 1 件、
/// 書式なし 1 件、データペア 1 件、大域ペア 1 件、データペア
/// 1 件を順に出力する。常時 true。フィールド読みは各出力の
/// 時点で評価される。
pub fn print_status_report(
    data: &[f32; 8],
    globals: [f32; 4],
    log: &mut dyn FnMut(&[f32]),
) -> bool {
    log(&[]);
    log(&[]);
    log(&[data[1]]);
    log(&[data[7], data[6]]);
    log(&[]);
    log(&[globals[1], globals[0]]);
    log(&[]);
    log(&[data[0], data[3]]);
    log(&[globals[3], globals[2]]);
    log(&[data[5], data[4]]);
    true
}

/// 特典追加: 特典本体を抽出し、特典があり対象の可否 worker が
/// (対象) で真で、対象と特典本体から得た現在ランクが特典の
/// 最大ランク未満なら、(対象, 特典本体, ランク + 1) で追加
/// worker を呼び、デバッグフラグ時は名前付きでログ出力する。
/// ランクは u8 のまま +1 する。
pub fn add_perk_rank_if_below_max(
    args: &Slots,
    actor: usize,
    extract: &mut dyn FnMut(&Slots, &mut Option<(usize, u8, String)>) -> bool,
    can_add: &mut dyn FnMut(usize) -> bool,
    current_rank: &mut dyn FnMut(usize, usize) -> u8,
    add: &mut dyn FnMut(usize, usize, u8),
    tls_debug: bool,
    actor_name: &str,
    log: &mut dyn FnMut(&str, &str, i32),
) -> bool {
    let mut perk: Option<(usize, u8, String)> = None;
    if !extract(args, &mut perk) {
        return false;
    }
    if let Some((perk_id, max_rank, name)) = perk {
        if can_add(actor) {
            let rank = current_rank(actor, perk_id);
            if max_rank > rank {
                add(actor, perk_id, rank.wrapping_add(1));
                if tls_debug {
                    log(&name, actor_name, rank as i32 + 1);
                }
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perk_rank_uses_actor_and_perk_bodies() {
        let mut rank_args = Vec::new();
        let mut added = Vec::new();
        let mut logged = Vec::new();
        assert!(add_perk_rank_if_below_max(
            &[0; 8],
            42,
            &mut |_, perk| {
                *perk = Some((77, 3, "perk".to_string()));
                true
            },
            &mut |actor| actor == 42,
            &mut |actor, perk| {
                rank_args.push((actor, perk));
                1
            },
            &mut |actor, perk, rank| added.push((actor, perk, rank)),
            true,
            "actor",
            &mut |name, actor_name, rank| {
                logged.push((name.to_string(), actor_name.to_string(), rank))
            },
        ));
        assert_eq!(rank_args, vec![(42, 77)]);
        assert_eq!(added, vec![(42, 77, 2)]);
        assert_eq!(logged, vec![("perk".to_string(), "actor".to_string(), 2)]);
    }

    #[test]
    fn logarithm_base_one_is_zero() {
        let mut result = 9.0;
        assert!(logarithm_of_extracted_values(
            &[0; 8],
            2.0,
            &mut |_, v, b| {
                *v = 8.0;
                *b = 1.0;
                true
            },
            &mut result,
        ));
        assert_eq!(result, 0.0);
    }

    #[test]
    fn singleton_created_once() {
        let mut slot = None;
        let mut creates = 0;
        let mut applied = Vec::new();
        for _ in 0..2 {
            assert!(apply_float_to_singleton(
                &[0; 8],
                &mut |_, v| {
                    *v = 3.0;
                    true
                },
                true,
                &mut slot,
                &mut || {
                    creates += 1;
                    77
                },
                &mut |t, v, z| applied.push((t, v, z)),
            ));
        }
        assert_eq!(creates, 1);
        assert_eq!(applied, vec![(77, 3.0, 0), (77, 3.0, 0)]);
    }
}
