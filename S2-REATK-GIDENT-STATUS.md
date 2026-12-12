# S2-REATK-GIDENT STATUS — 完了 (2026-12-06)

VM 側のみで完遂（PC アクセスなし、台帳編集なし、コード下書きなし＝データ行該当0件のため）。

## 結果サマリ
- 注記93行の原典本体から大域参照を全件抽出: 70行が参照、ユニーク **122アドレス**（行×アドレス対応 151組、検証済み）
- **122アドレス全件を実測同定**（Fallout3.exe の PE 解析＋実バイト、原典 extern 宣言、原典ツリー全体の書き込み側走査）
  - DATA_ZERO_STATE（.data ゼロ初期化の状態）86 / RDATA_VTABLE 16 / DATA_INIT（実初期値あり）7
  - RDATA_STRING 6 / IAT_IMPORT 3（KERNEL32!TlsGetValue、InterlockedCompareExchange、InterlockedDecrement）
  - RDATA_CONST 2（f32 50.0、4194304.0）/ TLS_STATE 2（テンプレート実測: bool=0、int=59＝原典初期化子と一致）
- **解放される注記行: 66行**（F単独注記で参照大域値が全件同定済みの行）
- 大域値阻害なしと判明した行: 12行（B140、保留記録が「大域 0種」明示＋本体参照0件。解放数には数えない）
- 未確定: 1行（0067a7d0、理由文が曖昧で大域／callee の切り分け不能。解放に数えない）
- 複合注記 00bce3e0（F＋D）は大域4件同定済みでも D 要素が残るため解放に数えない
- データ行の下書き: **0件**（122アドレス全件を FUNCTION-INVENTORY と突合し台帳行は0件 → クローン不使用）

## 成果物（~/workspace/openfallout3/step2-scratch-gident/）
- GLOBALS-SPEC.md（分類別の表現形＋アドレス別仕様＋解放台帳）
- identification.tsv（122アドレスの実測記録）
- 再実行可能スクリプト: extract_globals.py / writers_scan.py / measure_tables.py / imports_parse.py / assemble_spec.py / gen_spec.py
- 中間結果 JSON: extract_result.json / writers_result.json / measure_result.json / imports_result.json / gident_summary.json

## 部分同定の正直な残件
- vtable 16件のエントリ数は連続 .text ポインタ数の下限値
- 0x00e207a8 はバイト列実測済みだがオブジェクト全体のレイアウト未確定
- 0x00e27ed4 は u32=4 と +4 の文字列の二重使用（移植では分離定義が必要）
- DATA_ZERO_STATE の埋め込みオブジェクト型は内部レイアウトが C 要素側の管轄
