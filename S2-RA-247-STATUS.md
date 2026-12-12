# S2-RA-247 STATUS — VV-240 修正4行 (f3blk_004e0000_o2.cpp) の独立再照合

- 実施: 2026-12-08 JST。判定者 RA-247 ≠ 実装者 VV-240。VV-240 の主張は一切信用せず、正典・バイナリ・VV-207 旧形ソースから自測。
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 (要求値と一致) ~/workspace/openfallout3/work/p3/Fallout3.exe
- 結果: **PASS 4行 / MISMATCH 0行**。テスト3件群 (fixes.rs 9件) は正典由来と判定。
- テスト再実行 (自測、flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 target、toolchain 1.99.1 直接パス): **9 passed / 0 failed**。終了後 target 削除済み。
- 作業物: ~/workspace/openfallout3/ra-247/ (dis_*.txt 逆アセンブル、mutant スクラッチ6種。成果物ツリー vv-240 は無編集・mutant 状態なし)
- 台帳フリップなし、PC 不使用、鍵素材不可触。

## 行別判定

### 1. 004e5650 (d_m03.rs distribute_refs) — PASS
- 正典: `fnv_FloatToInt(ref->GetPos()->x) >> 12` (同 y)。ヘルパ定義 include/fnv_asm_helpers.h:25-33 は `fld fValue / fistp iValue` = 現在の FPU 丸めモード (最近傍・偶数優先) での値変換。
- バイナリ自測: 0x004e56ba fld [eax] → **0x004e56c4 fistp** → 0x004e56d6 sar edi,0xc。y 側 0x004e56db fld [eax+4] → **0x004e56e6 fistp** → 0x004e56ee sar ebx,0xc。値変換+符号付き算術シフトで確定。ビット再解釈ではない。
- float_to_int 境界を自分で検証: round_ties_even 後、範囲外・NaN は i32::MIN (fistp 不定値 0x80000000)。2.5→2 / 3.5→4 / -2.5→-2 / -0.5→0 は偶数丸めと一致。
- テスト期待値列 [(2,-1),(3,0),(1,-1)] を正典トレースから再導出: (8192,-4096)→(2,-1)、(12288.5,2048.5)→偶数丸めで (12288,2048)→(3,0)、(4095.6,-4095.6)→(4096,-4096)→(1,-1)。一致。
- 観測 (判定外、親判断用): バイナリ/正典は GetPos を成分ごとに2回呼ぶが、seam は (x,y) を1回で返す。純粋ゲッタであり値・副作用に差は出ないため PASS を妨げないと判断したが、評価回数を厳密対象とするなら別途裁定が要る。

### 2. 004e31d0 (d_m02.rs build_cell_root) — PASS
- 正典: `bool old = DAT_01079858->Set(false); … FUN_006d11a0 … FUN_006cf2b0(false) … Set(old);` Set の呼出2回、old は無否定で復元に使用。Set 本体は IsSet() を返し TLS flags27c のビットを書き換える (正典同ファイル内定義)。
- バイナリ自測 (インライン展開2箇所): 0x004e3c70 mov bl,[edi+0x27c] / not bl / and bl,1 で old=IsSet() を作り、or [edi+0x27c],1 で Set(false) → 0x004e3c87 call 0x6d11a0 → 0x004e3c9f/0x004e3ca1 call 0x6cf2b0 (push 0) → 0x004e3caa〜0x004e3cb2 で old に応じ or/and ビット復元 = Set(old)。計2回の Set 評価、否定なしで確定。
- テスト引数列 [false, true] (戻り値モック true のとき) は正典どおり。旧形 (VV-207 ソースで直接確認: `let old = !settings_set(false);` + ログ `settings_set:{old}` 代用・呼出1回) との差も確認。

### 3. 004e25e0 (d_m01.rs compute_cell_bounds) — PASS
- 正典本文を自分でトレースし v1f4 (位置取得) の評価箇所を数えた: 中央判定1 + xy 判定 (x→短絡 y) 最大2 + bad 再計算1 (bad のときのみ、修正後に取り直し) + 再チェック (x→短絡 y) 最大2 + low/high 更新6 (各成分個別) = **1参照あたり最大12**。
- バイナリ自測: スロット 0x1f4 の呼出箇所は **12箇所** (0x004e26a9〜0x004e2a49、ra-247/dis_25e0.txt)。正典・実装と一致。
- テスト期待値17回を独立に再計算: 参照1 (count=0) = xy2 + 更新6 = 8、参照2 (count>0) = 中央1 + xy2 + 更新6 = 9、合計 **17**。RA-219 の oracle・VV-240 の主張と独立に一致。
- 修正経路シナリオ19回も再計算一致 (参照2: 中央1 + xy xのみ1 + bad再計算1 + 再チェック2 + 更新6 = 11、参照1の8と計19、out=[5,10,15])。xy 短絡、bad 再計算・再チェックの取り直し (修正位置を使わない)、low/high 各成分取り直しを実装コードでも確認。

### 4. 004e0160 (c_m09.rs render_test) — PASS
- 正典: `if (ref->Get3D()) pos = ref->Get3D()->GetBoundCenter();`
- バイナリ自測: スロット 0x1d0 の呼出が **0x004e040d** (条件、test eax,eax / je で分岐) と **0x004e041d** (取得) の2箇所、続いて 0x004e041f で [eax+0x20] の境界中心読み (null 時 DAT_0108edc8 代替も正典 GetBoundCenter と一致)。よって真のとき2回・偽のとき1回で確定。なお 0x004e047f の同スロット呼出は else 分岐の全域 Get3D で別物。
- 実装 `ref_get_3d(i) && ref_get_3d(i)` の短絡で真2回・偽1回、境界中心は2回目の結果に1回。テスト呼出列 [0,0,1] と一致。

## テスト3件群の正典由来性 — 正典由来 (適合テストではない) と判定
根拠は下記 mutant 探査 (全て ra-247 スクラッチのみで実施、自分の実行ログで計数):
- **旧形 mutant** (VV-207 旧形を自分の手で再現: d_m03 ビット再解釈 / d_m02 否定+ログ代用 / d_m01 位置再利用): 新テスト **5件失敗 / 4件合格**。失敗は t004e5650 値変換、t004e31d0 ×2、t004e25e0 ×2 で弁別どおり。合格4件は float_to_int 単体 (旧形再現側にもヘルパを残したため)、xy 短絡 (旧形も x 超過時は1呼出)、004e0160 ×2 (モジュール無変更) で、いずれも説明可能。VV-240 の「5失敗」主張を独立に再現。
- **正典形へ寄せた変異でも落ちる** (実装追随でないことの確認):
  - trunc mutant (float_to_int を C キャスト切捨て+飽和に変更): t004e5650 ×2 失敗 → 偶数丸め含む fistp 意味論をピンしている。
  - halfaway mutant (round() = 四捨五入方向丸め): edges 失敗 (2.5→3 等) → .5 の偶数丸めをピンしている。
  - single3d mutant (Get3D を1回評価に畳む): t004e0160_get3d_evaluated_twice 失敗。
  - negrestore mutant (復元を settings_set(!old) に変更): t004e31d0 ×2 失敗。
  - eagerxy mutant (xy 判定を短絡なし両評価に変更): xy_shortcircuit と fix_path の2件失敗 → 短絡評価回数をピンしている。

## 過去レーン記録への訂正
- なし。VV-240 の STATUS の主張 (バイナリ位置、17回再計算、mutant 5失敗/4合格、9 passed) は全て自測と一致した。RA-219 の MISMATCH 4行判定も正典・バイナリで再確認でき、誤りなし。
