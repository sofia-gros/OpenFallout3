# S2-RA-100 状態 (独立再照合: 行 007ed3c0 cparent make_command, VV-90 flags 修正の再判定) — 完了
- 実施: 2026-12-07 23:08–23:2x JST / VM 内のみ (PC 未使用)
- 判定者≠実装者: RA-100 は VV-90 のコード・他レーン記録を根拠に使わず、正典本文とバイナリを自分のトレースで再判定した (INV-15 の結論とはバイナリ解読経路まで独立に一致)。
- 原典同一性: VM 解析コピー Fallout3.exe (work/p3) md5 = cca1519163124089e768cfe336c416a5 (課題指定値と一致, v1.7.0.3)
- 対象修正: vm-drafts/cparent ローカルコミット 77cc806 (crates/fo3_esm/src/rest.rs, make_command 戻り値末尾に flags: u32 を追加)

## 判定: **PASS** (行 007ed3c0)

## 要素トレース (正典 = f3blk_007e0000_o2.cpp:13367-13383 + バイナリ 0x007ed3c0 / 下書き = rest.rs make_command 修正後)
1. **flags 初期値 = 0**: ctor 冒頭 0x7ed3eb call 0x5a8440 (基底構築) → 内部 0x5a84c2 call 0x5a7740 → 0x5a776d `mov %edi,0x1c(%esi)` (edi=0) で flags(+0x1C) へ 0 を無条件代入。後段の条件付き `andl $0xfffff7ff,0x1c` (0x5a77cc) は 0 に対し無変化。下書きの `let mut flags: u32 = 0` はこの初期値に対応する。
2. **seam(22) は flags を変えない**: 0x7ed408 push $0x16 / 0x7ed411 call 0x5a85f0。FUN_005a85f0 全体で +0x1C 書込みは 0x5a8955 `orl $0x800000,0x1c` の1か所のみ。ジャンプ表を実バイトで解読 (索引表 0x5a8b70 / 宛先表 0x5a8b44, ra-100/decode2.py): 当該書込みは idx 9 = case 16 専用で、引数 22 は idx 10 → 0x5a8a97 共通末尾へ直行 (書込みは +0x28=0 / +0x24=0 / +0x20=22 のみ)。下書きの log "seam(22)" が先頭にあり flags に触れない点と一致。
3. **flags |= 6 の位置・意味**: 復帰直後 0x7ed41a `orl $0x6,0x1c(%esi)` は ctor 内唯一の +0x1C 書込み (disasm 全文 grep で1件) で、ret (0x7ed587) まで後続書込みなし → 最終 flags = 0|6 = **6**。下書きは seam(22) ログの直後・use_form 処理より前に `flags |= 6` を置いており、計算順序 (0 → seam(22) 無変化 → |=6) が正典通り。
4. **戻り値の既存要素は不変**: git diff (77cc806) を自分で確認 — 変更は型への `, u32` 追加・flags 計算2行・末尾要素追加・コメント・テスト追加のみ。(19, use_form, -1.0, true) の順序・型 (i32, bool, f32, bool) は修正前と同一。
5. **use_form の導出**: バイナリ分岐 — ref=0 かつ owner=0 → 0x5acd90(form) かつ useForm=true (0x7ed468-470) / owner≠0 → 0x5acd90(owner) (0x7ed47d-480) / ref≠0 かつ owner=0 → 0x5acdb0(ref) (0x7ed487-48a)、後二者は useForm=false (0x7ed48f)。下書きの `!has_ref &&!has_owner → arg_set(form)` (true 維持) / `has_owner → arg_set(owner)` (false) / else `arg_set2(reference)` (false) と、分割・owner 優先・use_form 値が全て一致。初期値 useForm=true は 0x7ed420 `movb $1,0x80(%esi)` (flags|=6 の直後) と一致。
6. **form ブロックの呼出順**: 正典/バイナリ順 = arg A 生成 (alloc 0xc, 0x5acc50) → set/set2 → attach 0x5a3bc0 → delete A → arg B 生成 (alloc 0x10, 0x5ad690) → attach 0x5a40f0 → delete B → [+0x18]=19 (0x7ed500 movl $0x13) → param 0x5ad700(0) → param 0x5ad730(form)。下書きログ順 (arg_set* → attach(first) → delete(first) → attach(second) → delete(second) → param(0) → param(form)) と一致。
7. **末尾要素**: seam(true) = 0x7ed515 push $1 / call 0x5a49b0 (form ブロック後) — 下書き log "seam(true)" の位置と一致。scale = DAT_00db38b8 の実バイト 000080bf = **-1.0f** を自分で読み確認 (0x7ed51e fld → +0x90 へ格納) — 下書き第3要素 -1.0 と一致。enabled=true は 0x7ed56b `movb $1,0x81(%esi)` で無条件 — 下書き第4要素 true と一致。position/flag94/unka0/unka4/flaga8/flaga9 は正典でも既定値 (大域点コピー / false / 0) で、下書きが担わない抽象範囲は修正前と同一 (本件の争点要素ではない)。

## タプル末尾追加の切り分け (RA-100 自身の言葉)
正典にタプルは存在せず、flags はオブジェクトのフィールド (+0x1C) である。下書きの戻りタプルは「この行が担う計算結果の表現」であり、既存要素の並び自体が正典のフィールド順 (type +0x18, flags +0x1C, useForm +0x80, scale +0x90, enabled +0x81) とも一致していない既存の表現規約である。したがって flags を末尾に置くことは計算トレースの要素ではなく統合側の表現規約の範囲であり、行の判定は関数内部の計算順序 (初期値0 → seam(22) → |=6 → 最終6) で決まる。その順序は下書き本体の中で正典通り再現されている。さらに RA-100 自身の grep で cparent クレート内に make_command の呼び出しは **0件** (定義とテストのみ) を確認したため、末尾追加で既存の消費側が壊れることもない。

## 注記 (判定を変えない観察)
- 正典の type=19 代入 ([+0x18]=19) は if(form) ブロック内にあるが、下書きは第1要素 19 を全分岐で返す。これは VV-90 が変更していない修正前からの下書き表現であり、本レーンの再判定対象である flags 要素および上記各要素の一致には影響しない。統合時に最終フィールド値として読む場合は form 無し経路で +0x18=-1 のままである点に留意されたい。

## テスト結果 (RA-100 が自分の手で実行し、実際のログを読んで確認)
- 対象テスト: `cargo test -p fo3_esm t_vv90_make_command_flags` → exit 0、`rest::tests::t_vv90_make_command_flags... ok`、1 passed / 0 failed (他バイナリはフィルタで 0 件)。ログ: ra-100/test-t_vv90.log
- 回帰確認: `cargo test -p fo3_esm` 全体 → exit 0、全バイナリ合計 **457 passed / 0 failed** (420+9+1+6+8+5+6+2+0、各 "test result: ok" をログで直接確認)。ログ: ra-100/test-fo3_esm-full.log
- 実行条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (ra-100/target、終了後削除済み)。cargo は ~/.rustup/toolchains/1.99.1 のバイナリを使用。

## 成果物
- 本ファイル (判定・要素根拠)
- ra-100/disasm_007ed3c0.txt / disasm_005a8440_base.txt / disasm_005a7740.txt / disasm_005a85f0_full.txt (objdump 全文)
- ra-100/decode_switch.py / decode2.py (ジャンプ表解読) / check_const.py (定数実読)
- ra-100/test-t_vv90.log / test-fo3_esm-full.log
