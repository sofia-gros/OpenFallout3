# S2-CPARENT-FIN STATUS (統合担当レーン)

対象: C-PARENT 下書き 180件 (drafted.tsv 正本, ヘッダ除き180行を実測)
- モジュール: be_a/be_b (50件), f54_a/f54_b (42件), f56 (25件), aa (25件), f62 (11件), rest (27件)
- named_holds: 12件 (配置対象外)
- スクラッチ側テスト: 59 passed / 0 failed (引き継ぎ情報)

## 着手時実測
- 統合クローン ~/workspace/openfallout3/vm-drafts/cparent: HEAD da77641cf698fe9289a6333d83c8ab726a6182ca, ブランチ cparent, clean (git status 空) — 想定どおり
- drafted.tsv: 181行 (ヘッダ+180) 実測一致

## PLACEMENT 照合 (配置前 grep 実測)
1. 配置先クレート群は BASE に実在 (crates/ 14クレート目視一致)。
2. PLACEMENT 主張「モジュールは be_a::Log を共有するのみ、be_a 以外の相互参照なし」→ **実測一致**。
   スクラッチ src の `crate::` 使用は7件全て `use crate::be_a::Log;` (be_b/f54_a/f54_b/f56/aa/f62/rest)。
   クレート内テストは super::* のみ。
3. **集約判断**: PLACEMENT の分割案は対象を8クレート (fo3_gamebryo_core/fo3_nif/fo3_ui/fo3_esm/
   fo3_script/fo3_combat/fo3_physics/fo3_render/fo3_save) に分散させるが、全モジュールが
   be_a の単一 Log シーム型を共有するため、分割すると `crate::be_a::Log` が解決できず
   バイト同一配置と両立しない。→ 手順3の確立済み先例に従い **fo3_esm へ1クレート集約**する。
   理由: PLACEMENT 自身が最大群 (0054/0055/0056/0057 ゲームオブジェクト群と 004a/004b フォーム群) の
   配置先として fo3_esm を挙げており、fo3_esm/src に同名ファイルなし (衝突0件を実測)。
   ファイル名は原名保持 (be_a/be_b/f54_a/f54_b/f56/aa/f62/rest) → src 8ファイル完全バイト同一が可能。
4. FIN 照合事項5点は PLACEMENT.md で全て読み、該当は実コードで確認:
   (1) 0050d490 演算子表16件 = f54 系のモデルパラメータ (MAPPING 明記、値は発明されていない)。
   (2) ストリームシームのバイト順 = 値渡しのため未確定のまま配置 (書き換えなし)。
   (3) 相互呼び出しの実配線 = 全てデータモデル化のまま。統合先に呼び出し可能な実シーム
       (入力を保持する実体) は存在しないため**配線しない** (捏造禁止、手順4どおり)。
       検証フェーズへ個別申し送り。
   (4) 00563e80 fall-off-end UB / (5) 00beb840 null deref UB = モデルの None/未定義回避形のまま配置。

## 禁止識別子 grep (配置前)
- スクラッチ src 8ファイル: FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = **0件** (実測)

## マーカー: 配置 (完了)
- 配置先: crates/fo3_esm/src/ へ8ファイルを**バイト同一**配置 (cmp 全件一致, sha256 先頭16桁):
  be_a.rs (179行, f129faa6f88433a5), be_b.rs (244行, 938047edd85396c6), f54_a.rs (178行, 76692e2899e13b61),
  f54_b.rs (181行, d98290f2132040f5), f56.rs (229行, ac09d118e3ca4830), aa.rs (203行, a6d7effadfe31461),
  f62.rs (126行, fc2aa733c77b5e1b), rest.rs (356行, fd1932e9a9582581)。全ファイル400行上限内。
- lib.rs 末尾に pub mod be_a/be_b/f54_a/f54_b/f56/aa/f62/rest の8登録行を追加。
- 書き換え: **なし** (パス書き換え不要 — 集約により crate::be_a::Log がそのまま解決。
  クレート内テストは super::* のまま維持)。調整コミットなし。
- 禁止識別子 grep (配置後, 新規8ファイル): 0件。
- 相互呼び出し: 配線せず (データモデル化のまま)。検証フェーズへ申し送り。

## マーカー: コミット前 (完了)
- 配置コミット: ee21f112875050e46e8ec585fba1d19b9e78400d (コミット後にテスト実行 — コミット前テストなし)
- コミット後 git status: clean

## マーカー: テスト (完了)
- flock: cparent-fin-flock.log — 試行2で要求 2026-12-06T21:08:24Z / 取得 同時刻 / 解放 21:09:13Z。
  **1回の取得**の中で check+test を順に実行。CARGO_BUILD_JOBS=2, PATH は flock 内側で export
  (rustup toolchain 1.99.1), 私有 CARGO_TARGET_DIR=.target-cparent (使用後削除済み)。
  Cargo.lock は cargo が新規生成 (yanked pin-project-lite 0.2.17 問題は発生せず、
  兄弟クローンからのコピーは不要だった)。生成された Cargo.lock は使用後削除しクローンは clean。
- 試行1 (失敗): cargo: command not found (CHECK_EXIT=127/TEST_EXIT=127)。
  原因: flock 内 PATH に誤った候補 ($HOME/.cargo/bin 等) を書いたため。実在 PATH
  (/home/hatch/.rustup/toolchains/1.99.1-.../bin) に修正して試行2へ。コード側の問題ではない。
- 試行2 (成功): cargo check --offline --tests -p fo3_esm = CHECK_EXIT 0 (警告4件, 既存由来含む)。
  cargo test --offline -p fo3_esm = TEST_EXIT 0。
  - lib ユニットテスト: **417 passed / 0 failed**
  - うち自レーン新規モジュール分 (be_a/be_b/f54_a/f54_b/f56/aa/f62/rest のテスト名で実測): **59 passed / 0 failed**
    — スクラッチ側 59 passed と完全一致。
  - その他テストターゲット: 9+1+6+8+5+6+2+0 passed / 0 failed。
  - ログ根拠: ~/workspace/openfallout3/vm-drafts/cparent-fin-test.log, cparent-fin-flock.log
- hk_string_ptr テスト: スクラッチ内に該当テストなし (grep 0件) のため対象外。

## 申し送り (検証フェーズへ)
- FIN 照合事項 (PLACEMENT 由来5点): (1) 0050d490 演算子表16件の実値とアドレス差分比較の意味論は
  モデルパラメータのまま未同定。(2) バイナリストリームシームのバイト順は未確定。
  (3) 相互呼び出しは全てデータモデル化のまま未配線 (実配線は検証フェーズのシーム接続工程で)。
  (4) 00563e80 fall-off-end は正典 UB として対象外にした記録。(5) 00beb840 null deref は
  モデルで None を返す形 (正典 UB の回避形)。
- UB 記録: 00563e80 (fall-off-end), 00beb840 (null deref) — どちらもモデルでは None/未定義回避形で配置済み。
- named_holds 12件 (配置対象外): VA付き5件 = 004e0000・00760000 (疑似VA), 0076ceb0 (既着地済み,
  IDENT146-rel と重複・照合メモのみ), 00827d20 (正典内に本体なし), 009b0560 (宣言のみ)。
  VA無し7件は台帳行に VA が無く同定不能 — 台帳修復ラウンドの候補。
- 集約の申し送り: 本180件は fo3_esm に集約配置された。将来 PLACEMENT 本来のクレート分割
  (fo3_ui/fo3_gamebryo_core 等) へ再配置する場合は be_a::Log シームの共有方法を先に決めること。

## 完了サマリ
- 配置コミット: ee21f112875050e46e8ec585fba1d19b9e78400d (調整コミットなし、書き換えゼロ)
- テスト: fo3_esm 417+37 passed / 0 failed (自レーン分 59/59)
- クローン最終状態: clean, ブランチ cparent, HEAD ee21f11
