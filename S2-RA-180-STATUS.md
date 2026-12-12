# S2-RA-180 STATUS (f3blk_00420000_o2.cpp 3行 独立再照合) — 完了

- 開始 2026-12-08 13:06 JST / 完了 同日。判定のみ、コード編集なし、台帳フリップなし、PC未接触、/tmp不使用。
- 対象: 0042fa80 / 004346d0 / 004353f0（VV-168 修正形）。VV-168・RA-177 の記録は主張として扱い、全て正典本文＋バイナリで独立に裏付けた。
- バイナリ md5 自分で確認: cca1519163124089e768cfe336c416a5（課題値と一致）。
- 自分の逆アセンブル証跡: ~/workspace/openfallout3/ra-180/dis_42fa80_mine.txt / dis_4346d0_mine.txt / dis_4353f0_mine.txt / dis_8e9650_mine.txt（objdump で自ら生成）。

## 判定: 3 PASS / 0 MISMATCH / 0 HOLD
詳細は ~/workspace/openfallout3/ra-180/verdicts.tsv。

### 1. 0042fa80 — PASS
- 正典 行37073-37090（Owner::FUN_0042fa80）: `related && !asset.value` で `asset.FUN_00424a00(related->asset)` を無条件呼出。なお FUN_00424a00 の実体（行2428-2438）は相異なる場合のみ dec旧→格納→inc新 のスマート代入。
- バイナリ: 0x42fab5 related(+0x2c) null検査 → 0x42fabc asset.value(+0x30) 0検査 → 0x42fac5 `mov eax,[related+0x30]; push eax` → 0x42fac9 `call 0x424a00`。引数の null 検査は無し。
- 修正形 route.rs: has_related／related_asset 分離、条件成立時に assign_asset(related_asset) を無条件1回（null 可）、asset へ反映。related なし／asset 有では0回。
- 述語順序・短絡: バイナリ 0x42fad1-0x42fb16（asset→ref!=DAT_0107a104→FUN_00433170→FUN_004333c0→!FUN_00424eb0）と 0x42fb18-0x42fb3c（special +0x224 先行、真で +0x220 短絡）が修正形の && 連鎖と一致。早期 return 3件の順序・tasks=null を空扱いする点（0x42fa8d-0x42faa5）も一致。他要素に未指摘の差異なし。

### 2. 004346d0 — PASS
- 正典 行32216-32270: 入口で DAT_01071564 を読み、走査後に sent2 として再読。
- バイナリ: DAT_01071564 の読取はちょうど2箇所（0x4346e3 / 0x43477a、grep 計数2）。第2読取値で FUN_008d6240(0)／FUN_008d91e0(0) を分岐。
- 修正形 cells.rs: sentinel クロージャを入口＋走査後の計2回評価（管理大域なしでは0回）。走査中に大域が書き換わる反例経路（0化・設定の両方向）で正典に追随することを自分のテスト実行でも確認。
- VV-168 の追加発見（格子サイズの反復再読）もバイナリで裏付け: DAT_0106e9cc の読取は 0x434700（初回）＋0x434740／0x43476b（各内側反復末尾の再読）の3箇所。修正形は条件評価のたびに grid_size() を読み直し、判定に古い値を使わない（バイナリ外側条件は最終内側再読値の再利用だが、間に呼出がなく観測差異なし）。
- 他要素（管理大域なしで return、状態6/3 の分岐と呼出順序、!flag の FUN_0078db90、child flags30 ±1→FUN_00615510(!flag)、FUN_008264c0(UpdateData(0.0f))）も正典・バイナリ 0x434795-0x4347e3 と一致。

### 3. 004353f0 — PASS
- 正典 行17661-17690。代入定義は行6928-6940 の SmartPtr operator=（相異なる場合のみ dec旧→格納→inc新、dec は 0 で DeleteThis）。
- バイナリ: 生成呼出 0x4354da の直後 0x4354e5 で代入演算子 0x8e9650 を呼出。実体 0x8e9650-0x8e968f: old==new で即 return（自己代入は無操作）／old 非 null で InterlockedDecrement（0 で DeleteThis）→0x8e967c 格納→new 非 null で InterlockedIncrement。順序まで一致。
- 修正形 texture.rs の assign_smart はこの意味論と完全一致。冒頭の 0 代入（バイナリ 0x435418-0x435439 の inline dec→0格納）にも同じヘルパを使用し等価。
- 他要素（キャッシュ引きで return、種別6、存在確認 && quiet で return（0x435479-0x435482）、一時停止／再開、FUN_00829410、!quiet でログ）も一致。

## テスト（補助証拠、自分で実行）
- 方式: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 target（ra-180/target、使用後削除済み）。
- 結果: 21 passed / 0 failed（route 7・cells 7・texture 7）をログ実読で確認。判定の主根拠は正典本文＋バイナリであり、テストは行動面の補助裏付け。

## 成果物
- ~/workspace/openfallout3/ra-180/verdicts.tsv（3行分）
- ~/workspace/openfallout3/ra-180/dis_*_mine.txt（自分の逆アセンブル4件）
