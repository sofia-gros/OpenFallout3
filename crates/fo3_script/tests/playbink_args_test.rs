//! PlayBink 引数解析の回帰テスト (Step 19 / CG01 入場連鎖)。
//!
//! オーナー実機セッション (2026-12-16, build f28adcd) で、CG01
//! ステージ 5 の Result Script `playBink "1 year later.bik" 0 0 1 0`
//! がファイル名 "0" を開こうとして即死した実測の再現。
//!
//! 正典: exe ScriptFunction テーブル idx 276 = playbink、引数は
//! [Str, Op, Op, Op, Op] (scda_table.rs)。第 1 引数はファイル名の
//! 文字列であり、SCDA 経路 (scda.rs idx 276) は Str として正しく
//! 受け取る。一方テキスト経路 (Result Script は execute_block の
//! AST 経由) では、AST の Call フォールバックが引数を数値評価して
//! コマンド文字列へ再構成するため、文字列リテラル "1 year later.bik"
//! が 0.0 へ化け、後段の数値引数と並んで `playBink 0 0 0 1 0` に
//! なり、vm.rs の playbink アームが parts[1] = "0" を拾っていた。

use fo3_script::ScriptVm;

fn run_line(line: &str) -> ScriptVm {
    let mut vm = ScriptVm::new();
    let lines: Vec<String> = vec![line.to_string()];
    vm.execute_block(&lines, None).expect("execute_block");
    vm
}

#[test]
fn playbink_takes_quoted_filename_as_first_argument() {
    // CG01 ステージ 5 Result Script の実文 (コメント除き)。
    let vm = run_line("playBink \"1 year later.bik\" 0 0 1 0");
    assert_eq!(
        vm.play_bink_queue,
        vec!["1 year later.bik".to_string()],
        "引用符付きファイル名がそのまま再生キューへ入ること"
    );
}

#[test]
fn playbink_with_comment_suffix() {
    // 実文は末尾に `; don't interrupt, don't mute audio` のコメントが付く。
    let vm = run_line("playBink \"1 year later.bik\" 0 0 1 0; don't interrupt, don't mute audio");
    assert_eq!(vm.play_bink_queue, vec!["1 year later.bik".to_string()]);
}

#[test]
fn string_arguments_survive_ast_fallback_serialization() {
    // 同じ失敗形状の監査: 文字列引数を持つコマンドが AST フォールバックで
    // 数値化されないこと。PlaySound は SOUN の EDID を文字列で受ける
    // 経路 (functions 側で処理される場合はそちら、フォールバックでも
    // 文字列が保持されること)。
    let vm = run_line("playBink \"2 years later.bik\" 1 1 0 1");
    assert_eq!(vm.play_bink_queue, vec!["2 years later.bik".to_string()]);
}
