# S2-RA-245 STATUS — 独立再照合 004ef270 update_tree 差異1要素修正 (f3blk_004e0000_o2.cpp)

開始: 2026-12-08 17:15 JST / 完了: 2026-12-08
判定者: RA-245（実装者 VV-241、過去レーン VV-220／RA-222 とは独立。全記録を主張として扱い、正典＋バイナリで自己裏付け）

## 判定: **PASS**（通常の合格として数える。バグ修正済み特殊扱いではない）

## バイナリ md5（自己確認）
- cca1519163124089e768cfe336c416a5（md5sum 自分で実行、期待値と一致）

## 正典（自分で切り出し、プリアンブル込みで読了）
- f3blk_004e0000_o2.cpp 行45200–45344。Length は `len38 == 0xffff ? strlen(str34) : len38`（無ガード）。関数本体 45319–45343: 入口 null ガード → IsKindOf → detach → lookup → `form && form->Length() && countA8` 短絡 → v150(0) → FUN_004e92b0 → result=true → 子走査（sizeA6／childrenA0 を反復ごとに再読、非 null 子ごとに IsNode、再帰結果は破棄）。

## バイナリ自己検証（ra-245/probe_binary.py、PE セクション変換 .text VA 0x1000／raw 0x400）
- 0x4ef270: `test esi,esi` → null なら `xor al,al` で即 false、呼出なし（入口ガード）。
- GetRTTI: vtable+0x08 を1回呼出（8b 50 08 / ff d2）、null なら子走査へ。base は +0x04 を辿る。
- 訂正1（比較先）: **正しい**。cmp eax,imm32 @0x4ef290、opcode はファイルオフセット 0xee690、即値 LE バイト ec d6 16 01 は 0xee691–0xee694 → **0x0116d6ec**（正典本文の DAT_0126a0a8 ではない）。実装の TARGET_RTTI_ID=0x0116d6ec と一致。
- 訂正2（detach 先）: **正しい**。call @0x4ef2a5 の rel32 先 = **0x008d7720**、先頭バイト 83 ec 1c（sub esp,0x1c のプロローグ）。正典本文の 0x00c69ee0 は関数途中バイト列であり呼出先ではない。
- フォーム解決: detach の後、[esi+0xb0] を読み、大域 [0x0106cdcc]（参照 @0x4ef2b2）を ecx に call 0x0043c570 @0x4ef2ba を1回。
- Length: 0x4ef2c3 から `0f b7 48 38 66 81 f9 ff ff 75 13 8b 50 34 8d 7a 01 8a 0a 83 c2 01 84 c9 75 f7`（ファイルオフセット 0xee6c3–）— len38==0xffff のとき str34(+0x34) を無ガードで読み NUL までバイト走査。str34==null ならこの場でクラッシュし、後続の countA8 照合（66 83 be a8…）、v150（vtable+0x150, push 0）、call 0x004e92b0 @0x4ef302、子走査のいずれにも到達しない。
- IsNode: 非 null 子ごとに vtable+0x0c を1回（8b 42 0c / ff d0 @0x4ef321 付近）、再帰 call 0x4ef270 @0x4ef32d、結果は破棄。子走査は sizeA6 を反復末尾で再読（0f b7 8e a6…）、childrenA0 は反復頭で再読。

## 要素単位の判定
1. **panic の位置と後続遮断（本修正要素）: 一致**。自己プローブ（ra-245/probe-new.rs、catch_unwind で捕捉）: 親 key=3 の form が text=None・len38=0xffff、子は走査されれば更新まで進む形で配置。結果は panic（メッセージ "form text is missing for the string-length path"）、panic 時点のログは正確に `["get_rtti", "detach", "lookup:3"]` — detach／lookup は正典でも Length 評価より前に走る分だけが残り、is_node・子の get_rtti／detach／lookup:5・form_clear・update は一切なし、戻り値もなし（test-probe.log）。正典のクラッシュ位置（Length 評価時点＝countA8 照合・v150・更新・子走査より前）と一致。
   - 対照プローブ: 同一シナリオを修正前形（VV-220）で実行すると `result=false log=["get_rtti", "detach", "lookup:3", "is_node", "get_rtti", "detach", "lookup:5", "form_clear", "update"]`（test-probe-old.log）— RA-222 のプローブ記録と同一で、修正により後続が遮断されたことを直接比較で実証。
2. **diff 範囲: 主張通り（下記記録訂正1を除く）**。自分で `diff -ru vv-220/crate vv-241/crate` を実行（ra-245/diff-vv220-vv241.txt）。変更は Cargo.toml／Cargo.lock のパッケージ名、m03.rs のヘッダ注記＋form_length の None 分岐（`None => 0` → panic）とコメント置換、t03.rs の import 追随＋新規 should_panic テスト1件のみ。RA-222 が一致確認済みの他の全要素（入口 null ガード、IsKindOf/GetRTTI、フォーム解決、IsNode、子走査の再読、訂正2件）はコード上保存されており、上記バイナリ検証とも一致。
3. **len38!=0xffff で text に触れない: 維持**。自己プローブ2: text=None・len38=3 で panic せず更新まで通過、len38=0 で panic せず未更新（test-probe.log、2 passed）。既存テスト ef270_kind_head_match_full_sequence（text=None・len38=3）も緑。
4. **テスト再実行（自己実測）**: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR、toolchain 1.99.1。t03 は **26 passed / 0 failed**（test-main.log、ok 行実計数26＝従来25＋新規 should_panic 1）。VV-241 の申告と一致。自作プローブ2件も別途 2 passed。
5. **自作 mutant 弁別**: スクラッチコピーのみで panic を `None => 0` に戻すと **25 passed / 1 failed**、失敗は新規 should_panic テストのみ（"test did not panic as expected"、test-mutant.log）。VV-241 の申告と一致し、弁別成立。

## 記録訂正
1. VV-241 STATUS の「diff は m03.rs のヘッダ注記＋form_length 箇所のみ（他はパッケージ名とテスト import の追随）」は僅かに不正確: t03.rs では新規テスト追加に加え、既存テストの説明コメント3件（ef270_kind_match_in_base_of_chain、ef270_kind_head_match_full_sequence 内、ef270_is_node_called… の各冒頭コメント）が削除されている。いずれもコメントのみで挙動・期待値への影響はなく、判定には影響しない。
2. RA-222 の裁定（特殊扱い不成立・panic で再現可能）は本再照合でも正典＋バイナリ＋プローブで裏付けられた。VV-220 STATUS の「strlen(NULL) はバグ修正済み特殊扱い」は引き続き誤りであり、本行は**バグ修正済みではなく通常の合格**として数える。

## 規則遵守
- 台帳フリップなし。PC 未使用。鍵素材未接触。/tmp 不使用。作業ファイルは ~/workspace/openfallout3/ra-245/ 配下（diff・プローブソース・ログ・バイナリ検証スクリプトを残置、crate コピーと target 類は全て削除済み）。実行リスクによる停止なし。
