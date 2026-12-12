# S2-VV-245 STATUS (RA-251 指摘10行の修正: f3blk_004e0000_o2.cpp)

- 担当: VV-245。RA-251 の指摘も VV-189/VV-193 の記録も主張として扱い、全行を正典本文＋バイナリで自測してから修正した。
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 ✓ (work/p3/Fallout3.exe)
- 成果物: ~/workspace/openfallout3/vv-245/crate/ に対象18ファイル (src 9 + tests 9) を相対パスで配置。土台 vv-193/crate は無編集。テストは vv-245/scratch のオーバーレイで実行し、終了後に scratch と専用 target を削除済。
- 台帳フリップなし、PC 不使用、鍵素材不可触。

## 自測したバイナリ根拠
- 004f6b40: 4f6c1b/4f6c26 の2回の call 0x4e73d0、各 fstps (f32 格納)、flds×2 → fsubrp/fsubp → fcompl 0xdbbcb0。0xdbbcb0 = double 0.0010000000474974513 (file offset 0x9ba6b0 で復号)。
- 004fcbb0: 4fce0a/4fce12 fistpl (最近接丸め)。
- 004f2a30: 4f2cbd-4f2ce1 v98/v94 仮想呼出＋`div %ecx` (符号なし除算) → fildl→fstps が fRatio。4f2d37 `fmull 0xdcc598`、0xdcc598 = double 128.0 (offset 0x9caf98)。GetScale は 0x2a→[+0x1d4]、0x2b→[+0x13c] の f32 乗算 (4f2d07-4f2d2f)。
- 004f7b70: 4f7d4a `fldl 0xdbe7c0` + fmul (double)。0xdbe7c0 = 0.1428767293691635 (offset 0x9bd1c0)。
- 色正規化用 255.0 (0xdbeb78) も double で自測一致 (格納点は従来どおり正しいため不変)。

## 行ごとの修正内容

1. **004f2a30** (e0000d/m06 rebuild_lights): seam 群 LightSeams を新設。v1d0() seam の戻りを DescX.m28 として submit ログへ流す (提出先 FUN_0046ad40 へ渡る値)。v90 seam を全エントリ無条件呼出に。else 側は v98()/v94() seam の符号なし u32 除算で ratio を求め、GetScale (型式別乗算 0x2b creature / 0x2a NPC) を関数内に復元。global_const を f64 化し m38/m3c = (ratio * const * scale) を double 計算→f32 格納に是正。色正規化は不変。
2. **004f31a0** (e0000e/m09 on_physics_move): 後段を実 seam へ復元 — FUN_004e1a70 (center 初期値 (0,0,0)=DAT_0108ec68 を受け書き換えを返す)、FUN_004e9080、FUN_00b35640 (world トークン)＋FUN_0043eda0(x, y, world) (current_kind フィールド廃止)、Body->FUN_004e6160、DecomposeToEulerAngles。UpdateLight(false) の light_present ゲートを撤廃 (無条件)。復元呼出は Toggle::Set (toggle_set) と FUN_0043c350 (fun_43c350 seam) を別々に維持し、current なし経路の復元は FUN_0043c350 側へ是正。
3. **004f9500** (e0000e/m06 disable_ref): default_dis_seams (全て偽/なし) を廃止。DisCtx に DisLocal (そのノード自身の linked/base_suppressed/can_process/is_actor/proc_has228/proc_owner/children2) を追加し、再帰は disable_ref_recurse がノード自身の回答から seam を組み立てて行う。正典の完全な自己呼出と等価に、再帰先でも process 分岐・children2 走査が実行される。
4. **004fa540** (e0000e/m10 create_water_body): 非 Box 側を実 seam へ復元 — find_info (FindInfo{holder_present, hk_present, shape_type})、fun_837260 (quat)、vf1f4 (位置)。coll_present/shape/quat/ref_pos フィールド廃止。holder/hk が無い場合は正典の null collidable 逆参照クラッシュ経路として panic で再現 (正常復帰 ErrorNoShape は廃止。RA-212/RA-222 先例)。
5. **004fcbb0** (e0000e/m03 g_sample): fnv_float_to_int を新設し fistp 最近接丸め (round_ties_even、範囲外・NaN は i32::MIN) に是正。`as i32` 切捨て廃止。Sample 引数の double 化は維持。
6. **004f6b40** (e0000e/m13 copy_from): リグレッション回復。d を f32→f64 正確変換後の減算に是正 (f32 減算→f64 化を廃止)。副次指摘の val73 seam 統合も解消し、val73_self / val73_src の2呼出に分離 (バイナリの2回の call に対応)。
7. **004f5b60** (e0000d/m07 play_dialogue): 位置付けブロック内で slot1D0 を GetPos 用と FUN_00bd0470 引数用に別々に再評価し、node-present かつ !a4 経路の評価回数を正典の4回に是正。適合テスト化していた t07 の node-present テスト期待値を 3→4 に正典トレースから書直し (内訳コメント付き)。ハンドル既定 -1 と no-node 期待値2は維持。
8. **004f4e30** (e0000b/m07 load_ref): get_holder seam 呼出を bit28 && !IsActor ブロック内で無条件化 (getobj_none 短絡を解消)。
9. **004f7570** (e0000b/m07 toggle_sequence): rec_present / rec_unk0c 入力を追加し、FUN_00424d50 (get_obj) を rec && rec->unk0C のときだけ呼ぶよう是正。
10. **004f7b70** (e0000e/m08 create_phantom): NI2HK_K を f64 化し乗算を double 演算→f32 格納に是正 (CreateSphere も同様)。副次: FUN_004e7c10 (rotate_is_identity seam) の評価点を正典どおり GetPos/GetLayer より前・無条件へ移動。

## 弁別テストの結果

### Stage 1 (旧形 VV-193 に対する失敗確認、スクラッチで実測)
旧 API のまま書ける弁別テストを先に入れ、全て旧形で FAIL を確認:
- grass_sample_uses_fistp_nearest_rounding: stored 0 (期待1) で FAIL
- copy_val73_oracle_f64_subtraction: NotifyChange 2回 (期待1回) で FAIL
- f5b60_positional_when_node_and_not_a4: slot1D0 3回 (期待4回) で FAIL
- f4e30_holder_built_unconditionally: get_holder 0回 (期待1回) で FAIL
- f2a30_else_precision_double: submit 251.07306 (f32 演算; double 演算の期待 251.07304…) で FAIL
API 形自体が旧形に存在しない行 (004f9500 の再帰先 seam、004fa540 の holder、004f7570 の rec 入力、004f31a0 の後段 seam) は旧形ではテストを表現できず (構造的欠落)、RA-251 の mutant 実測と正典対照で裏付けた。

### 004f6b40 oracle (弁別値 a=bits 0x3aa3126f / b=bits 0x39800001)
数値自測: 厳密差 0.0010000000183936208 < 閾値 0.0010000000474974513 (無変更)、f32 丸め差は閾値と一致 (変更あり)。旧形 FAIL (上記)、修正形 PASS。加えて copy_val73_two_separate_calls で self/src 各1回の呼出を確認。

### 004fcbb0 丸め弁別テスト
grass_sample_uses_fistp_nearest_rounding: n=4 で Sample 引数 0.75 刻み、(i=1,j=0) の X=0.75 が最近接では ix=1・density 1.0 (threshold 32768)、切捨てでは ix=0・density 0.6 (threshold 19660) となり、dice=25000 が最近接でのみ通過する構成。正典 Sample の式から導出。修正形 PASS。

### 004f7b70 の精度について (正直な留保)
定数 0.1428767293691635 は f32 でも正確に表せる値であることを自測した (f32 化→f64 復元が恒等、ランダム 2×10^9 件でも f32 乗算と double 乗算→f32 の結果は常に一致)。したがって最終 ulp の差は発生せず、数値弁別テストは存在しない。演算形はバイナリ (fldl+fmul) に合わせて double 化し、期待値を double 演算から導出する形テストと、FUN_004e7c10 評価点の弁別テスト (phan_rotate_evaluated_unconditionally_before_pos) で担保した。

## テスト実測値 (修正形、flock + CARGO_BUILD_JOBS=2 + 専用 target、実行ログから集計)
- reatk-b1-e0000b: 1111 passed / 0 failed (VV-193 の 1109 から +2: f4e30 holder 無条件、f7570 rec 条件)
- reatk-b1-e0000d: 1110 passed / 0 failed (1108 から +2: f2a30 精度、f2a30 GetScale 型式別)
- reatk-b1-e0000e: 1184 passed / 0 failed (1176 から +8: grass 丸め、copy val73 2呼出、dis 再帰、phan 評価点、mv 43c350、water null holder、water null hk、water seam 順序)
- ログ: vv-245/test-reatk-b1-e0000{b,d,e}.log、Stage 1 は vv-245/stage1-*.log

## 変更範囲の確認
diff で確認した変更は対象10行の関数とそのテストのみ (src 9ファイル: e0000b/m07、e0000d/m06・m07、e0000e/m03・m06・m08・m09・m10・m13／tests 9ファイル: e0000b/t07、e0000d/t06・t07、e0000e/t03・t06・t07・t08・t09・t10)。RA-251 で PASS した64行には触れていない。他ツリー (e0000/e0000a/e0000c) は対象行を含まないため未変更。

## 保留
なし。
