# S2-VV-95 STATUS — f3blk_00680000_o2 行 0069a010 (pick_screen_uv) 残存不一致の修正 (RA-105 仕様)

開始: 2026-12-07 23:53 JST。VM 内のみ。編集先は VV-94 と同じ 680000 系統
スクラッチ (step2-scratch-reatk-b1-680000b/crate)。PC ツリー・凍結ペイ
ロード・vm-drafts には触らない。

## 自己確認 (適用前に正典本文で確認済み)
- 正典本文 (f3_decomp/src/f3staging/f3blk_00680000_o2.cpp, 0069a010 本体):
  `float scaled = uv.x * DAT_00e090d8; uv.x = scaled + DAT_00e01030;`
  y 側も同型 (DAT_00e090d0 / DAT_00e090c8)。中間の float 変数 scaled への
  格納で積が f32 へ丸まる2段丸め ✓ RA-105 仕様と一致。
  (f32 同士の積は f64 で正確に表せるため「f64 積→f32 丸め」と「f32 乗算」は等価。
  修正形 `((uv * mul) as f64 + add as f64) as f32` はバイナリの
  fmull → fstps → faddl → fstps と一致する。)
- 数値検証 (Python, f32 丸め再現):
  - VV-94 テスト入力 (uv=0.8383864760398865, mul=0.7124422788619995,
    add=0.45258384943008423): 正典形 = 1.0498857498168945、旧単一丸め形 =
    1.049885869026184 (現行テストの固定値 = 誤値) ✓
  - 分岐入力 (uv.x=0.1603579968214035、実定数 mul=0.63 / add=0.37):
    正典形 = 0.4710255265235901、旧形 = 0.4710255563259125 ✓ RA-105 と一致。

## 修正内容 (適用完了)
- step2-scratch-reatk-b1-680000b/crate/src/m08.rs `pick_screen_uv_69a010`:
  ゲート 0x40c 時の補正を単一丸め f64 形から2段丸め形へ変更 (x/y 両方)。
  `uv.0 = ((uv.0 * adj.mul_x) as f64 + adj.add_x as f64) as f32`
  (uv*mul は f32 演算 = 積の f32 丸め、加算は f64、格納で f32 化)。
  コメントも正典の2段丸めに合わせて訂正。x_scale 側は現行一致のため不変更。
- 同 crate/tests/vv94_fixes.rs:
  - `vv94_pick_uv_correction_uses_double` の期待値を誤値 1.049885869026184
    から正典値 1.0498857498168945 へ訂正 (RA-105 指示どおり)。
  - 判別テスト `vv95_pick_uv_two_stage_rounding_real_consts` を追加:
    実定数 (mul_x=0.63, add_x=0.37) × 分岐入力 uv.x=0.1603579968214035 で
    正典値 0.4710255265235901 を固定。

## テスト (実ログ裏付け済み)
- 実行: 2026-12-08 00:0x JST、VM 内。flock -w 1800 ~/workspace/.cargo-build.lock、
  CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (vv-95/test-target、終了後削除済み)、
  cargo test --offline、対象は関係クレート 680000b のみ (vv-95/run-tests.sh)。
- 判別性の事前確認 (test-before-fix.log): テストだけ先に直した状態で旧実装を
  実行 → exit=101、対象2件が予測どおりの誤値で失敗
  (left 1.0498859 / right 1.0498857、left 0.47102556 / right 0.47102553)。
- 修正後 (test-after-fix.log): **exit=0、82 passed / 0 failed** (全6ターゲット ok)。
  VV-94 時点の同クレート 81 件 + 新規判別テスト 1 件 = 82 件で整合。
- FULLTEST は実行していない (オーナー停止指示中)。

完了: 2026-12-08
