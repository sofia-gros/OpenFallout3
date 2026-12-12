# S2-REATK-A5 状態 (波A5: callee 006195d0 の同定+下書き)

開始: 2026-12-06 18:43 JST / VM側のみ / PCアクセスなし

## 対象
- 006195d0: cluster_a2.tsv で関与75行／単独阻害24行 (カテゴリA保留行への関与)。辺ベース (cluster_a_edges.tsv) でも44行関与。それ自身も保留中 (台帳 ledger-S013: 関数がない未実装)。
- 解放に近づく行数: 上限75行／下限24行 (依存行そのものの再下書きは対象外)。

## 同定 (済・証拠)
- 正体: **コンソール出力関数** `void __cdecl (const char* format, ...)` (printf形式・可変長引数)。
  - 呼び出し側の宣言が複数ファイルで `(const char*, ...)` (f3blk_00440000:42558 / 004e0000:25548 / 00500000:1781 ほか多数)。
  - 呼び出し例: `FUN_006195d0("Script processing %s", ...)`、`FUN_006195d0("Command removed. Use TDT and switch to COMBAT INFO page.")` — コンソールコマンドハンドラ群からの書式付き出力。
  - 台帳 SIG の `(int a, int b)` は固定引数ビューで、実体は a=書式ポインタ、&b=可変引数ブロック先頭へのポインタ (va_list 転送)。
- 本体 (f3_decomp src/f3staging/f3blk_00600000_o2.cpp:13086、units.json で同ファイル所属・size 67 を確認):
  `if (mgr && mgr->enabled && (get(1)->state > 0 || flag)) get(1)->method(a, &b);`
- バイナリ照合 (p12-3-scratch/Fallout3.exe を objdump、0x6195d0-0x619612、67バイト):
  - mov eax,[0x1075b24]; test→null なら ret
  - cmp byte [eax+0],0 → enabled バイト (+0x00) が 0 なら ret
  - push 1; call 0x62b5d0 (getter・1回目); cmp byte [eax+0x38],0; jg → 符号付きで state(+0x38) > 0 なら転送へ
  - cmp byte [0x108c66c],0 → 大域フラグが 0 なら ret
  - 転送: ecx=[esp+4] (=a)、lea eax,[esp+8] (=&b)、push &b / push a / push 1; call 0x62b5d0 (2回目); mov ecx,eax; call 0x62b190 (__thiscall)
  - 台帳トレース (ledger-S013 canon_trace) と完全一致。食い違いなし。
- 依存先 (両方とも未実装のため named seam):
  - getter 0x62b5d0: FUNCTION-INVENTORY で Singleton246 の Owner246* を返す関数として記録、ui_menus 分類・未実装。
  - method 0x62b190: 同 inventory で ConsoleText90 のメソッド `(const char*, char*)` thiscall・695バイト、ui_menus 分類・未実装 — 書式+va_list を受けるコンソールテキスト出力メソッドという同定と整合。
  - 大域ポインタ 0x1075b24: 0061xxxx UI ブロック全体で共有されるシングルトン (enabled バイト +0)。他ユニットの局所再解釈 (movie メンバ等) はファイル毎の仮型であり、本関数では +0 バイトのみ使用。
- 未定義動作の記録: getter の戻り値ポインタは null チェックなしで +0x38 を読む。戻り値が null の場合は原典でも未定義 (クラッシュ) であり、100%一致の対象外 (オーナー規則)。下書きでは seam 側がオブジェクト実体を保持する前提でモデル化し、この前提をコード内コメントと PLACEMENT 相当箇所に明記する。

## 配置先
- crates/fo3_ui/src/console_print.rs (新規モジュール、≤400行)。根拠: 依存先2件とも台帳分類 ui_menus、対象自身もコンソール/UI 出力であり、BASE 実在クレート fo3_ui が対応する (台帳の探索対象14クレートにも含まれる)。

## フォールバック発動 (2026-12-06)
- clone の exec 結果に実行リスク通知が付着。brief のフォールバック条項に従い、クローン (vm-drafts/reatk-a5) 内では一切作業せず、独立 scratch クレート step2-scratch-reatk-a5/crate/ で完成させる。PLACEMENT.md / MAPPING.md を残す。コミットはフォールバックのため無し (配置はコーディネーター側で実施)。
- 配置先の事前確認 (fo3_ui 実在・モジュール一覧) は clone 前の読み取りで完了済み。

## 進捗
- [x] 関与行・台帳行・原典ファイル確認
- [x] 同定・バイナリ照合
- [x] テスト期待値 (トレースのみから) -> scratch TEST-EXPECTATIONS.md
- [x] 下書き実装+テスト (scratch クレート) / cargo check+test (flock, --offline)
- [x] 禁止識別子 grep 0件 / PLACEMENT.md / MAPPING.md

## 結果 (完了)
- 同定: 006195d0 = printf 形式コンソール出力関数 `(const char*, ...)`。台帳トレースとバイナリ (0x6195d0–0x619612、67バイト) が完全一致。CRT/Win32 サンクではない。
- 下書き: step2-scratch-reatk-a5/crate/ (console_print.rs 86行 / tests 8件)。依存先2件 (取得 0x0062b5d0・出力メソッド 0x0062b190、共に未実装) と大域2件は named seam (ConsoleHost トレイト)。
- テスト実測: test.log の出力行で確認 — "running 8 tests" / "8 passed; 0 failed"、ok行8件。cargo check --offline --tests も通過。flock 待ち実質なし (全体で約1秒)。
- 禁止識別子 grep: 自分の .rs 内で FUN_/DAT_/Cls_/GlobalObjectO2 (小文字形含む) は 0件 (16進アドレスのコメント記載のみで、これは識別子ではないと判定し記録)。
- フォールバックのためコミット無し。配置は PLACEMENT.md / MAPPING.md 参照 (配置先 crates/fo3_ui/src/console_print.rs)。
- 解放に近づく行数: 上限75行／下限24行 (本着地のみでは flip しない。seam 実体化＋依存行側の再照合が別途必要)。
- プライベート CARGO_TARGET_DIR (scratch/target) は使用後削除済み。
