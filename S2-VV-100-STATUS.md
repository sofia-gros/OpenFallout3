# S2-VV-100 STATUS — VV-98 不一致24行修正 (f3blk_004a0000_o2.cpp)

開始: 2026-12-08 01:20 JST 指示
仕様出典: vv-98/classification.tsv 不一致24行 / S2-VV-98-STATUS.md
正典: f3_decomp/src/f3staging/f3blk_004a0000_o2.cpp (自己確認必須、仕様と食い違えば正典優先)
作業dir: ~/workspace/openfallout3/vv-100/ (canon/extract.txt = vv-98 bodies 抽出)

## 行単位進捗
(随時更新)
- 004a3ab0 B136 setters clear_global_slot: 修正済: delete副作用シーム (条件付きdec→free→零化) +判別テスト
- 004a4340 B136 compare debris_differs: 修正済: CountItems同士+相手側駆動へ +判別テスト
- 004a4e40 records proj: 修正済: records/load_body.rs 共通シーム新設 + ExplosionLoadState::load_body (型0x51→Clear→共通→フラグfalse→チャンクループ, DATA後 endian 変換) +判別テスト
- 004a57c0 records clas: 修正済: ClassLoadState::load_body。正典優先で仕様と相違: 型チェックは戻り値判定なし・Clear/フラグ設定なし (正典ボディに存在しない) +判別テスト
- 004a6830 B136 random chance_roll: 修正済: u32剰余 +判別テスト (0xFFFFFFFF→95)
- 004a7a30 B136 compare form_is_type_with_flag: 修正済: 単一フラグ版を新設 (2フラグ版は004a7a50専用として温存) +判別テスト
- 004a8bb0 BASE fo3_ui hacking difficulty_tier: 修正済: 切捨て0.25/上限4はleveled内のみ/符号付きベース+負フォールバック/modifier出所切替。golden TSV tier行3件を正典側へ再生成 (旧round期待値)。doc内識別子 (当該行+004a8c50) 除去
- 004aa580 records equipment Ammo: 修正済: AmmoLoadState::load_body (型41→共通→フラグfalse→ループ, Clearは正典に無し) +判別テスト
- 004aad20 cparent rest make_ammo: 修正済: memset0(0x9c,8) ログ追加 (SetFormType→memset→Clear順) +判別テスト
- 004ab460 records csty: 修正済: CombatStyleLoadState::load_body (型0x4a→Reset→共通→フラグfalse→ループ→version<12 後処理) +判別テスト
- 004aee40 records lvli: 修正済: LvliLoadState::load_body (型45→共通→do-whileループ (LVLO/COED入れ子)→フラグfalseはループ後) +判別テスト
- 004af300 records lvlc: 修正済: LvlcLoadState::load_body (型44, 同構造, LVLFは chance_none フィールドへ) +判別テスト
- 004b0410 records light: 修正済: LightLoadState::load_body (型30→共通→フラグ0→fov/falloff零化→ループ, DATA後処理: 変換/fov前提定数/falloff 1.0) +判別テスト
- 004b1140 wv-d und_4b1140: 修正済: 先頭null時は登録する (register=falseは先頭存在かつ空判定偽のみ) +判別テスト
- 004b21a0 B136 setters ShortTriple: 修正済: フィールド i16 化 (符号拡張) +判別テスト
- 004b21e0 B136 setters ShortTripleAlt: 修正済: フィールド i16 化 (符号拡張) +判別テスト
- 004b5a40 B136 resets PackedReset: 修正済: パック値 u16 化, reset後 0xff00 +判別テスト
- 004b5ae0 records misc_items Book: 修正済: BookLoadState::load_body (型0x19→共通→フラグ0→先読みループ) +判別テスト
- 004b7010 records items Cont: 修正済: ContLoadState::load_body (型0x1b→共通→フラグ0→ループ, CNTO/COED入れ子+endian swap) +判別テスト
- 004b92b0 reatk-scratch g1g activate_door: 修正済: アニメイベントを has_anim_part でゲート / door:load を2呼出へ分割 (正典順) +判別テスト
- 004ba470 B136 random build_billboard_path: 修正済: 終端0を常時書込み +判別テスト (旧期待値を正典側へ)
- 004ba520 B136 random range_within: 修正済: NOR構造へ書換 +判別テスト (旧AND期待値を正典側へ)
- 004bdef0 B136 compare body_forward: 修正済: Body比較チェーン全体を compare モジュール内に実装 (キャストnull→true, 基底, part 18c/1bc/1a4, 1d4/1f8/1fc, 名前stricmp, memcmp 0x88/0x10, 1d8..1f4, 208) +判別テスト
- 004bff00 records lgtm: 修正済: LgtmLoadState::load_body (型0x65→共通→ループ→後段 data swap, フラグ設定は正典に無し) +判別テスト

## テスト
未実施 (FULLTEST はオーナー停止指示により実行しない)

## テスト結果 (全て flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR (終了後削除済み)・cargo test --offline・ログ実読)
- vm-drafts/b136 fo3_esm: exit 0, 420 passed / 0 failed (logs/test-b136.log)
- vm-drafts/wv-d fo3_gamebryo_core: exit 0, 1200 passed / 0 failed (logs/test-wvd.log)
- vm-drafts/BASE fo3_ui: exit 0, 453 passed / 0 failed (golden_formulas_differential 含む) (logs/test-base-ui.log)
- step2-scratch-cparent crate: exit 0, 65 passed / 0 failed (新規 t_ammo 含む) (logs/test-cparent.log)
- step2-scratch-reatk-b1-4a0000: exit 0, 15 passed / 0 failed (新規 door_canon_fixes_vv100 含む) (logs/test-reatk-scratch.log)
- vm-drafts/reatk-b1-4a0000 fo3_esm: exit 0, 419 passed / 0 failed (新規 load_body テスト10件含む) (logs/test-reatk-records.log)
- FULLTEST は未実施 (オーナー停止指示)
- 途中経過: lvli/lvlc の do-while シームで終端 0 の無限ループを検出し、タグ列枯渇時の終端条件を追加して解消 (実ログで確認後に再実行し合格)

## 仕様と正典の食い違い (正典優先・適用済み)
- 004a57c0 (CLAS): VV-98 仕様の「型チェック [0x41]・Clear/Reset・FUN_00454240」は正典ボディに存在しない。正典は型チェック呼出 (戻り値判定なし) → Fn454410 → チャンクループのみ。
- 004aa580 (AMMO): Clear は正典ボディに無い (型41 → 454410 → 454240(false) → ループ)。
- 004bff00 (LGTM): FUN_00454240 は正典ボディに無い (型0x65 → 454410 → ループ → 後段 swap)。
- 004aee40/004af300: フラグ設定 (454240) はループ前ではなく do-while ループの後。
- 004a7a50 の第2条件は正典では別関数呼出 (FUN_004b3a80) であり、既存の flag_b シーム値はその呼出結果として妥当なため 2フラグ版は温存し、004a7a30 専用の単一フラグ版を新設した。

## 既存テストを正典側へ直したもの
- B136 expectations: range_within (AND→NOR で期待値反転), billboard 拡張子なし終端 0, chance_roll の符号なし化, form 単一フラグ判別, PackedState 0xff00
- BASE golden: golden_formulas.tsv の tier 行 80件中3件を切捨て形へ再生成 (golden_gen.py も正典形へ更新)

## コミット (push なし)
- vm-drafts/b136: bdca75a
- vm-drafts/wv-d: c6b6272
- vm-drafts/BASE: 7e54659
- vm-drafts/reatk-b1-4a0000: 41d514c
- step2-scratch-cparent / step2-scratch-reatk-b1-4a0000 は git 管理外のためファイル編集のみ

## 残件・分離記録
- records ロードボディの呼出側配線 (実ファイル先頭との対応付け) は行のトレース外として未実施 (各 load_body は LoadFile シームに対する実装)
- 004a8bb0 の同一コピーが他クローンにもある旨 VV-98 に記録あり。本レーンでは所在として特定された BASE のみ修正
- LIGH DATA の fov/falloff オフセット (+20/+16) は同ファイル既存の実データレイアウトに基づく
