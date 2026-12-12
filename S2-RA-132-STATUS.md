# S2-RA-132 状態 — VV-123 修正 8 行 (f3blk_00660000_o2.cpp) の独立再照合

- レーン: RA-132 (独立再照合専任。実装はしない。台帳フリップはしない)
- 作業場所: ~/workspace/openfallout3/ra-132/ (verdicts.tsv、test.log)
- 対象: VV-123 が RA-130 の MISMATCH 8 行に対して行った修正
- 方法: RA-130 の指摘も VV-123 の FIX-NOTES も全て主張として扱い、正典
  (vv-120/canon の VA 別抜粋 = f3_decomp 本体) とバイナリ
  (playercam-work/Fallout3.exe) の機械語で各行を独立に要素トレース検証した。

## 判定結果: PASS 8 / MISMATCH 0

| VA | 判定 | 根拠の要点 |
|---|---|---|
| 00660980 | PASS | 前方走査の項目NULL終了条件と float == (float)current 判定、逆走査の仮想呼出 GetAt シーム (バイナリ 0x660b95/0x660bce の call *%edx 2箇所) と後置増減が正典どおり |
| 00664660 | PASS | 後方コピー要素数 (size-1) をバイナリ 0x664710-0x664724 で確認。コピー順序も一致。留保 (確保スロット書込) は観測可能性を検証のうえ認めた (下記) |
| 006673f0 | PASS | 前提ガード、先頭2タイル書込、非英語タイトル書込列 (5件+選択/刷新、4件+選択/刷新、子タイル 0x20、見出し)、末尾呼出まで本体全体が正典の順序どおり |
| 0066a3a0 | PASS | バイナリ 0x66a3a7-0x66a3fe で別大域の代入順 (current=件数→刷新→saved=source→source=0) と刷新後の再読条件、通知 (7,0,0,0,1) を確認 |
| 0066a700 | PASS | 取り付け呼出 (0x66a777 call 0xbfc570, 引数 false)、alpha の flds→fmul QWORD→fstp DWORD と定数 0xdbeb78 の LE デコード = double 255.0、失敗時 delete の条件付き化を全てバイナリで確認 |
| 0066ad10 | PASS | バイナリ 0x66ad5c-0x66ad73 で通知呼出後の trait 再取得→保持フィールド格納を確認 |
| 0066c6d0 | PASS | バイナリ 0x66c794-0x66c79a で末尾呼出 0xbf1eb0 (引数 0) とその後の unk20=0 を確認 |
| 00674eb0 | PASS | バイナリ 0x674f49-0x674f7e で短絡ジャンプ列 (NULL / type<7 / type>11 で失敗側へ、全通過時のみ4回目採用) を確認。留保 (2・3回目 NULL) は検証のうえ認めた (下記) |

## 留保の検証 (VV-123 の記録 2 件)

- 00664660: 正典の後方コピーは論理末尾を越えた確保スロットへ書くが、その
  書込先は常に新論理サイズ以上の位置であり、本関数のコピーでは書込先が
  論理内 (< 新size-1) のとき読出元は必ず旧論理内にあるため、確保スロットの
  値が論理要素列へ移行する経路は存在しない。モデルの (0,0) 読出は
  truncate で捨てられる範囲にのみ影響する。観測不能を確認し留保を認めた。
- 00674eb0: 2・3回目の子取得が NULL の場合、バイナリは NULL チェックなしに
  結果の +0x1c を解参照する (0x674f5c / 0x674f6c の cmpl 0x1c(%eax)) ため
  クラッシュ経路であり定義された結果は存在しない。モデルの None 扱いは
  定義動作の範囲外として認めた (RA-130 の 0066a540 における同種判定と同基準)。

## 差分の範囲確認

- vv-123/diff-vs-vv121.patch の変更ファイルは array_ops.rs / menus.rs /
  misc.rs / nav.rs と lib.rs のコメントのみで、変更された関数は対象 8 行の
  もの (remove_at / create_quantity_menu / ValueTile / PipBoyHeader 新設 /
  ChildResolver / DisplayToggle / float_compare_update / navigation_move)
  に限られる。対象外の行への影響は無い。

## テスト実測 (自分で実行)

- 実行: flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 +
  専用 CARGO_TARGET_DIR (ra-132/target、テスト後削除済み)、ツールチェーン
  1.99.1 の cargo を直接使用し、ログ (ra-132/test.log) で確認:
  **31 passed / 0 failed** (単体テスト)、doc-tests 0 件。
  VV-123 の申告 (31 passed) と一致。ただし判定の根拠はテストではなく
  上記の正典・バイナリ要素トレースである。

## 備考

- 本レーンは PC に触れていない。鍵素材には触れていない。/tmp は使っていない。
- 台帳フリップはしていない。
