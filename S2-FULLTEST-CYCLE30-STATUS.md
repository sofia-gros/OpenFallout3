# S2 FULLTEST CYCLE30 STATUS

担当: FULLTEST-CYCLE30（30分全体テストサイクル第30回）
開始: 2026-12-07 02:21 JST

## 開始時 PC 状態（実測）
- C: 空き 32.72 GB（下限30GB以上、安全な掃除不要）
- A: 空き 82.33 GB
- メモリ使用率 33.8%
- ステージング: A:\Project\openfo3-staging26 / branch staging26 / HEAD 49d5024（ブリーフ値、実測は転送後に確認）
- 取り込み済み累計（CYCLE29終了時点）: 22,831

## 走査（VM vm-drafts 実測）
対象10件は全てブリーフ記載どおりの tip を実測確認:
- reatk-b1-600000 024f5b1 / 600000a 5f62ade / 600000b 45f1919 / 600000c 0f6a579 / 600000d 0bca12f
- reatk-b1-560000 f0a0ea8 / 560000a cab98a7 / 560000b 811c24a / 560000c 75aa8da / 560000b2 f0ce07a
- tip 不一致のクローン: なし

追加着地分（走査で発見）:
- reatk-b1-5a0000 tip 56e38b8（2026-12-06 17:19 UTC 着地、10件の最新 17:15 UTC より後）。da77641..HEAD で 69 files / +3,818行、全て新規ファイル（reatk_b1_5a0000/ 配下）＋ lib.rs 登録行 ＋ fo3_script/Cargo.toml 1行。取り込み対象に含める。
- 580000系・5c0000系は着地時刻が 13:33–14:36 UTC で CYCLE29 以前の取り込み範囲と判断し対象外。

見込み累計: 23,062（10件分 +231）＋ 5a0000 分（台帳行数は下書き側台帳で別途確定が必要、本サイクルでは実ファイル取り込みを記録）。

## bundle 作成（~/workspace/openfallout3/fulltest-cycle30/）
SHA-256 は同ディレクトリ sha256.txt に記録（11件）。
- reatk-b1-560000: 1fc0ee48636a284cf3701e7ffe06af8608531ec7f895ca98a022f9491ac15f07
- reatk-b1-560000a: 20fac89871a4764f9f48124dd05f0623c3aa1e368a00ba5d1b8468a796b335bb
- reatk-b1-560000b: 90274b3ea28af25254b88fff2782e355249e88474e6d84037c033c6bad07c7fd
- reatk-b1-560000b2: d6bb85faa8dd01ece5b87c215a6c138bdf95406ba116241522aeb084de9211d9
- reatk-b1-560000c: 63cbab95200fded9ed131b9f5285ba4deb4c99fd5adae2fa5bed53b660cc33c4
- reatk-b1-5a0000: 5fef61d7ac44cdffda7f9c0b2805752810c8aa167b029b367263d3a309800d31
- reatk-b1-600000: 412f14e7c372b2de58fd6036f3da7c6db38cb86f154b961346a4bd824e9340d5
- reatk-b1-600000a: 229c6e64840939aceb6accb79917569cedf6851a657837d39701ec5aef2e90a2
- reatk-b1-600000b: 9b8743b37661b7d60ee04bf66efdbe9e14fca84cad549298bd3e8706323c71eb
- reatk-b1-600000c: 9a7d4ab9ab8c62d143de00ea127d803142f2f1204a0be742be0e844340cdd4b1
- reatk-b1-600000d: 3eb7de240d4a6d61c800e2a4d46a3eef4fc122eac630799819e4be8a36628d25

## 差分構造（da77641..HEAD 実測）
- 600000: 8A+3M (+546) / 600000a: 16A+1M (+5,189) / 600000b: 16A+1M (+3,650) / 600000c: 9A+3M (+1,507) / 600000d: 8A+3M (+1,124)
- 560000: 15A+4M (+274) / 560000a: 74A+4M (+2,743) / 560000b: 35A+5M (+1,275) / 560000c: 6A+2M (+1,243) / 560000b2: 2A+1M (+601)
- 5a0000: 63A+6M (+3,818)
- 変更は lib.rs/Cargo.toml 登録行、新規ファイル、共有 measured_*/tests_* への追記が中心。削除なし。

## 転送
- bundle 11件を A:\tmp\fulltest-cycle30\ へ scp（オプションはインライン引用符付き、鍵素材には接触なし）。PC 側 SHA-256 は全件 VM 側と一致。
- ステージング実測: HEAD 49d5024 / branch staging26 / clean（ブリーフ値と一致）。
- bundle を refs/cycle30/* へ fetch、全 tip がブリーフ値＋5a0000 56e38b8 と一致。

## transplant（snap-driver 方式・自作スクリプトで実施）
- 新規ファイルはそのまま配置、lib.rs/Cargo.toml は追加行のみ登録（Cargo.toml の依存行は [dependencies] 直下へ挿入）、共有ファイルの変更は今回全て lib.rs/Cargo.toml のみで REPLACE/APPLY 対象は発生せず。
- 同名衝突（帯サフィックス付きリネーム、CYCLE27 以来の方式）5件:
  - fo3_gamebryo_core tests_c.rs（600000）→ tests_c_600000.rs
  - fo3_gamebryo_core tests_c.rs（600000b）→ tests_c_600000b.rs
  - fo3_navigation tests_b.rs（600000a）→ tests_b_600000a.rs
  - fo3_navigation tests_c.rs（600000a）→ tests_c_600000a.rs
  - fo3_navigation tests_a.rs（600000d）→ tests_a_600000d.rs
  - リネーム分の登録行は lib.rs へ #[cfg(test)] 付きで追加済み。
- APPLY-FAIL／未解決衝突: なし。
- transplant コミット: **abb5d1f6**（260 files changed, +21,927 / -1）。push なし。
- 全ファイル（.git/target 除外）の mtime を現在時刻へリセット済み。

## ビルド／テスト
- schtasks（/IT なし・セッション0）fulltest-cycle30 で driver.cmd を実行（cargo build --offline --all-targets → cargo test --offline --no-fail-fast、CARGO_BUILD_JOBS=6、cmd.exe 経由）。タスクは実行後に削除済み。
- 1回目: **ビルド失敗 E0583** — fo3_navigation/src/lib.rs に `mod tests_c_600000;` という誤登録（transplant スクリプトのリネーム置換がクレート境界を越えて gamebryo 用のリネームを navigation の登録行にも適用したマージ起因の不具合）。実ファイルは navigation 側 tests_c.rs が正本で登録行も既存だったため、誤登録行を削除する最小修正をステージング側で実施し、別コミット **aaaff126**（1 file, 1 deletion）として透明に記録。下書き正本側への申し送り: なし（下書き側の lib.rs は正しく、本不具合は本サイクルの transplant スクリプト起因）。
- 2回目: **ビルド成功**（BUILD_EXIT=0、Finished dev profile in 1m 15s）。
- **テスト: 11,710 passed / 0 failed / 2 ignored**（TEST_EXIT=0、CYCLE29 の 11,362 から +348）。
- 失敗一覧: なし（コンパイルエラー解消後は全件通過）。

## 観測項目（全て ok）
- playercam_probe::probe_megaton_runtime_sim … ok（60秒超の長時間実行表示あり、最終的に ok）
- hk_string_ptr::tests::assign_returns_the_holder_itself … ok
- fo3_vfs test_dump_dialog_menu … ok

## 終了時 PC 状態（実測）
- C: 空き 32.72 GB（開始時 32.72 GB）
- A: 空き 80.61 GB（開始時 82.33 GB、ビルド成果物で -1.72 GB）
- メモリ使用率: 開始 33.8% / 観測最大 47.8%（安全ライン内）
- ステージング HEAD: **aaaff126**（transplant abb5d1f6 ＋ 登録修正 aaaff126）、clean、push なし。
- int6・ショートカット先 exe には接触なし。

## 累計
- 取り込み済み累計: **23,062**（ブリーフ確定分 10件 +231）＋ reatk-b1-5a0000 分。5a0000 の台帳行数は下書き台帳側での確定が必要（本サイクルでは 69 files / +3,818行の実ファイル取り込みを完了し全テスト通過で確認）。


