# RA-249 独立再照合 STATUS — 最終
対象: f3blk_004e0000_o2.cpp 2行 — 004e5c20 normalize_quat (VV-242 の NaN 伝播修正) / 004fe240 get_water (無変更確認)
対象実装: VV-242 最終形 ~/workspace/openfallout3/vv-242/crate、土台 VV-210
判定者≠実装者。RA-215/VV-242 の記録は全て主張として扱い、正典+バイナリ+自作テストで裏付けた。

## 判定
- **004e5c20: PASS** — RA-215 が指摘した NaN 伝播の差異1件は修正形で解消。有限値・Inf のみの挙動は無変更 (下記)。
- **004fe240: 無変更を確認** — m08.rs は VV-210 とバイト同一 (cmp 一致)。RA-215 の PASS を壊していない。

## 基礎確認
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 ✓
- 正典 004e5c20 (行44770-44781) 自ら読了: len = y*y + x*x + z*z + w*w、inv = (len != 0.0) ? (float)(1.0/sqrt(len)) : 0.0f、全成分へ乗算。C++ では len=NaN のとき len != 0.0 が真 → sqrt 経路。

## 1. バイナリ自測 (objdump、ra-249/dis_4e5c20.txt, dis_sqrt.txt)
- 積和: 0x4e5c31 fmulp から ((y²+x²)+z²)+w² を拡張レジスタ内で累積、f32 丸めは fstps 0x4e5c43 の1回のみ。
- 分岐: len を再ロード (0x4e5c4b flds) し 0 と fucom (0x4e5c4f fucom %st(1))、fnstsw (0x4e5c51) → test ah,0x44 (0x4e5c55) → jnp 0x4e5c6f (0x4e5c58)。条件コード解釈を自ら検証:
  - len==0: C3=1,C2=0 → ah&0x44=0x40 (1ビット→PF=0) → jnp 成立 → 0x4e5c6f の inv=0 経路。**inv=0 は len==0 のときだけ** ✓
  - len=NaN (unordered): C3=1,C2=1,C0=1 → ah&0x44=0x44 (2ビット→PF=1) → jnp 不成立 → sqrt 経路へ落下 ✓
  - len>0: C3=0,C2=0 → ah&0x44=0 (PF=1) → jnp 不成立 → sqrt 経路 ✓
- sqrt 経路: call 0xbff9a0 (0x4e5c5c) → ヘルパ 0xbff9bd 内 **0xbff9dc fsqrt** が実体 (自ら確認)。結果は fstps 0x4e5c61 で f32 化 → 再ロード → fld1 (0x4e5c69) / **0x4e5c6b バイト列 DE F1 = FDIVRP** (objdump の AT&T 表示は "fdivp" だが符号化は逆除算 1/root) → fstps 0x4e5c71 に inv 格納。成分乗算は x,y,z,w 順。
- よって NaN 時: sqrt(NaN)=NaN → inv=NaN → 全成分 ×NaN = NaN (0 や Inf の成分でも)。VV-242 の主張する分岐対応は正しい。

## 2. diff 自測 (vv-210/crate vs vv-242/crate、diff -ru + ファイル毎 cmp)
- 差分は **src/math.rs のみ**: quat_len_squared 冒頭の NaN ガード (`if q.iter().any(|v| v.is_nan()) { return f32::NAN; }`) + 説明コメント2箇所。加えて tests/nan_propagation.rs が新規追加 (実装コードではない)。
- バイト同一を確認: Cargo.toml / Cargo.lock / src/lib.rs / **src/m08.rs (004fe240)** / src/x87.rs / tests/t210.rs / tests/xcheck.rs。
- 有限値経路への非干渉 (コード確認): ガードは Ext 計算の前にあり、有限値・Inf 成分では is_nan が全て偽で素通りし、以降の計算は VV-210 とバイト同一のコード。x87.rs (mul/add_nonneg/to_f32) も無変更。RA-215 の有限値ビット一致検証 (任意精度モデル全数走査) は前提として有効なまま。

## 3. テスト再実行 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み、ログ実読)
- 修正形スクラッチ複写 (ra-249/scratch-crate、ログ test-ra249.log): **全15件合格**
  - nan_propagation 3件 (VV-242 の新規テスト) ok
  - 自作 ra_cases 5件 ok (下記)
  - t210 6件 ok / xcheck 1件 (200ケース) ok / lib 0件・doc 0件
- 自作弁別テスト (ra_cases.rs、期待値はバイナリトレース由来):
  - NaN 位置: 4成分 × ビットパターン4種 (正 0x7fc00000 / 負 0xffc00000 / ペイロード付き 0x7f800001 / 0xffbfffff) = 全て len=NaN かつ全成分 NaN ✓
  - 複数 NaN・NaN+0.0 混在・全成分 NaN ✓ / Inf+NaN 混在 (正負 Inf、NaN が x/w 等) 全て全成分 NaN ✓
  - **Inf のみ (NaN なし) は従来どおり**: len=Inf、inv=0、有限成分は 0、Inf 成分自体は Inf*0=NaN (x87 でも同じ) — ガードで変更されていない ✓
  - 有限値スポット: [0,0,0,0]→0、[2,0,0,0]→[1,0,0,0]、[0,0,0,-3]→[0,0,0,-1]、[1,1,1,1]→各0.5、len([1,2,3,4])=30.0 ビット一致 ✓
- 弁別 (ra-249/mutant-crate = 旧形 math.rs に差し替えたスクラッチのみ、ログ test-mutant.log / test-mutant-racases.log): nan_propagation 3件全 FAILED、自作 ra_cases は NaN 系3件 FAILED・**Inf のみ/有限値の2件は合格**。弁別は NaN 伝播だけに効いており、テスト自体が Inf/有限値を誤検出していないことも確認。

## 過去レーン記録への訂正
- なし。RA-215 の差異指摘・修正指示、VV-242 の分岐解釈 (fucom/jnp、FSQRT 位置、FDIVRP) と「diff は math.rs のガード+コメントのみ」の主張は、いずれも自測と一致した。VV-242 のテスト実測 (10件合格) も自分の再実行 (自作5件を加え15件) と矛盾しない。

## 成果物
- 作業: ~/workspace/openfallout3/ra-249/ (dis_4e5c20.txt, dis_sqrt.txt, scratch-crate/, mutant-crate/, test-ra249.log, test-mutant.log, test-mutant-racases.log)
- 台帳フリップなし、PC 未使用、鍵素材未接触。対象ツリー (vv-242/vv-210) は無編集。
