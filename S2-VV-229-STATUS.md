# S2-VV-229 STATUS — f3blk_004e0000_o2.cpp 行 004ed800 (refresh_actor)

- 開始: 2026-12-08 16:46 JST
- バイナリ md5: cca1519163124089e768cfe336c416a5（自分で md5sum 確認済み、指定値と一致）
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp
  - プリアンブル（f3m_004ed800 名前空間）: 53234行〜53560行 = 327行
  - 関数本体 S4ed8_Ref::FUN_004ed800(): 53561行〜53677行 = 117行
- 下書き（実在確認済み）: vm-drafts/reatk-b1-e0000e/crates/fo3_gamebryo_core/src/reatk_b1_e0000e/m03.rs::refresh_actor
- VV-189 根拠: verdicts.tsv の 004ed800 行（mismatch、snapshot 化）
- 注意: exec 結果1件（call_01a2549…）が実行リスクで停止。当該結果の内容は実行・複製せず、別途 sed で読み取った正典本文で照合した。
- バイナリ裏付け（objdump 0x004ed800〜）:
  - 0x76cd20 呼出3回、0x6f9660 呼出2回、0x404050 は第1ループ、strcmp は第2ループで inline cmpsb
  - ループ回数比較は jb（符号なし）×2、count は movzwl 0xa6（u16 ゼロ拡張）
  - "Backpack" = .rdata VA 0x9bfb64（ファイルオフセット 0x9be564、push $0xdbfb64 = 画像ベース 0x400000 差引で一致）、"Bow" = VA 0x9ce63c（オフセット 0x9cd03c）
  - 末尾で TLS 比較 0x24c を再評価（GetNode 2回目）、active は cmpw 0xa8、game flag は cmpb 0x5a9、process は 0x60(%esi) 再読
- 段階: 完了（再照合は別 RA レーン担当、台帳フリップなし）

## 差異（下書きの snapshot 化、正典との不一致）
1. GetNode: 正典は冒頭＋末尾で2回評価。下書きは has_node 1回のみ。
2. リスト取得・extra 検索呼出が list_present/extra_found に snapshot 化。obj も extra_obj bool で、後段のデータ取得呼出と分離。
3. プレイヤー確認呼出: 正典2回評価。下書き player_check 1回。
4. プレイヤースクリプト取得呼出: 正典は true×2＋false×1 の計3回で各回結果が別。下書きは script_first を冒頭分と first 分で再利用（snapshot）。
5. 仮想スクリプト取得・IsActor・仮想ノード取得・"Backpack" 検索呼出が入力 bool 化。
6. seq A/B 取得呼出: 正典は else 分岐と後段ブロックで各2回評価。下書きは present bool の再利用。
7. 2つのループの名前一致が match_a/match_b の別入力。正典は両方とも実文字列 "Bow" との比較（第1ループは比較関数呼出、第2ループは strcmp inline、バイナリ cmpsb で確認）。
8. 音声 ID: 正典は obj の sub 仮想呼出でその場で取得。下書きは obj_id 入力。
9. process: 正典は actor->process60 の読取り＋末尾で2回再読。下書きは process_present の独立 bool（actor と無関係に真にできる）。
10. データ取得呼出は obj を引数に無条件（process がある場合）。下書きは data_present/data_unk04 の独立入力。

## 修正（後継コピー vv-229/crate、下書きツリー無編集）
- 全呼出を Seams トレイトとして正典位置・回数・順序で呼ぶ形に書き起こし。
  player_script は (true, true, false) の3回、player_check と GetNode と
  seq A/B は各2回評価、process60 は末尾で2回再読、名前比較は実文字列。
- テスト実測: 修正形 10 passed / 0 failed（実ログ確認）。
- mutant（scratch コピーのみ）: A=player_script snapshot 化 → player_script_three_distinct_calls FAILED、
  B=GetNode 再評価省略 → get_node_reevaluated_at_tail FAILED、
  C=player_check snapshot 化 → player_check_reevaluated FAILED（各 9 passed / 1 failed）。
- target は削除済み。

## hold（正直に一致させられない部分）
- 非アクター時、正典は actor(=null) の process60 読取りと actor 経由の呼出を行う
  未定義動作域。後継では actor=None のとき process=None として末尾呼出を省略する。
  この領域は正典でも定義された結果を持たないため一致対象外として記録する。
- GetNode の末尾呼出は actor が無い場合、正典では引数評価として呼ばれるが
  直後に null 参照で未定義動作に入るため、同様に対象外。
