# S2-RA-213 STATUS — 独立再照合 004e1370 (VV-209 最終形)

- 開始: 2026-12-08 16:34 JST。レーン RA-213、判定者≠実装者 (VV-209)。台帳フリップなし、PC未接触、鍵素材未接触。
- バイナリ md5 自ら確認: cca1519163124089e768cfe336c416a5 (work/p3/Fallout3.exe) — 一致。
- 正典区間: f3blk_004e0000_o2.cpp 行 50133–50919 = 787行を自ら切り出し・計数 (次マーカー 50920 = 0x004edf90) — 主張と一致。
- 段階: [x] 基礎確認 [x] 正典/バイナリ要素トレース [x] 被呼出 004e0e30 の n 書戻し検証 [x] テスト再実行 [x] 自作 mutant [x] 最終判定
- 判定: **MISMATCH** (差異は R7 の1件のみ)。詳細は ~/workspace/openfallout3/ra-213/verdict.md。
- テスト再実行 (自ら): 27 passed / 0 failed (実ログ ra-213/test-rerun.log) — VV-209 の実測主張と一致。ただし R7 テストが正典と逆の意味論を符号化しており全緑は一致の証拠にならない。
- R7' 根拠: 被呼出 FUN_004e0e30 は *attached へ **true を条件付きで書くのみ** (正典本文の書込み2経路、バイナリのストアは 0x4e0f9f / 0x4e12e6 の2箇所とも movb $1、false ストア無し、無書戻し経路では n は旧値を保持)。VV-209 の「全 try 無条件書戻し・枯渇時 false」は到達可能な反例で食い違う (linked 走査継続時の書戻し無し try)。
- 弁別実測: 自作の保持意味論テストは VV-209 最終形で FAILED、保持 mutant では ok になり代わりに VV-209 の n_rewrite テストのみ FAILED (実ログ ra-213/mutant-ra213.log / mutant-retention.log)。
- R1〜R6・補足・D1〜D3 は正典行とバイナリアドレスで自ら裏付け、一致を確認 (Parent 再読 0x4e18b6/0x4e18f8、IsActor 0x4e18ca/0x4e18de/内側 else 0x4e1925、queue 0x4e16f5、nodeTmp 減算 0x4e1787 他、VisitMap 破棄 0x4e19da→object 破棄 0x4e19eb→末尾再読 0x4e19f5)。
- 訂正 (判定とは別): RA-203 の R8 の前提「被呼出が毎回書く」は誤り。VV-200 の条件付き書戻しは枯渇時保持の点で正典に近かった。台帳フリップなし、PC未接触、鍵素材未接触。target は削除済み、vv-209 ツリーは無編集。
