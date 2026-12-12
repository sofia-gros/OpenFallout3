# S2-RA-253 STATUS (VV-245 修正10行の独立再照合: f3blk_004e0000_o2.cpp)

- 担当: RA-253 (判定者≠実装者 VV-245)。実装者の主張を信用せず、正典本文＋バイナリで10行を独立に再照合。
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 ✓ (work/p3/Fallout3.exe)。定数は .rdata file offset＋LE 復号で自測。
- 台帳フリップなし、PC 不使用、鍵素材不可触。検証コピー・mutant は ra-253/ スクラッチのみ、mutant は復元後にスクラッチごと削除済。専用 target は全て削除済。成果物ツリー (vv-245) は無編集。

## 集計: PASS 10 / MISMATCH 0 (全10行)

## 行ごとの判定

1. **004f6b40 (copy_from) — PASS (最重点・リグレッション回復を確認)**
   - バイナリ自測: call 0x4e73d0 が 4f6c1b (self) と 4f6c26 (src) の2回、各 fstps で f32 格納 → flds×2 → fsubrp/fsubp (絶対差) → fcompl 0xdbbcb0。閾値は file offset 0x9ba6b0 で double 0.0010000000474974513 と復号。
   - 弁別値 a=bits 0x3aa3126f / b=bits 0x39800001: 厳密差 0.0010000000183936208 < 閾値 (無変更)、f32 丸め差は閾値と一致 (VV-193 形では変更扱い) を自測。
   - 自作 x87 アセンブリ複製 (バイナリと同一命令列) で実測: 弁別値ペア (両順) → 無変更、diff == 閾値ちょうど → 変更、閾値の上下1ulp → 変更/無変更。実装の `!(d < thr)` 形は等号境界でもバイナリと一致する (この境界は RA-251/VV-245 とも未検証だった点)。
   - 自作 oracle (ra-253/ra253_oracle.rs, 5件): 修正形で全 PASS。mutant (f32 減算へ差戻し) では弁別ペア2件のみ FAILED → 弁別成立。
   - val73 seam の2分割 (val73_self/val73_src) もバイナリの2呼出に対応。
2. **004f2a30 (rebuild_lights) — PASS**
   - バイナリ自測: v1d0 仮想呼出 (slot 0x1d0, 4f2acd)、戻り値は DescX.m28 経由で FUN_0046ad40 へ (正典 26097)。実装は seam 戻りを submit ログへ流す。
   - else 側: v98/v94 仮想呼出＋4f2cdf `div %ecx` (符号なし除算)、fildl＋負数補正 (符号なし→double 変換) → fstps が fRatio、4f2d37 `fmull 0xdcc598` (double 128.0, offset 0x9caf98 で復号)。実装の u32 除算→f32 化、f64 演算 (ratio×const×scale、左結合でバイナリ順序一致) →f32 格納は一致。
   - GetScale: バイナリ 4f2d07-4f2d2f で型式 0x2a→[+0x1d4]、0x2b→[+0x13c] の f32 乗算を確認。実装の get_scale と一致。v90 の無条件呼出も実装どおり。
3. **004f31a0 (on_physics_move) — PASS**
   - バイナリで実呼出の存在を自測: FUN_004e1a70 (4f33dd)、Body->FUN_004e6160 (4f349a)、FUN_004e9080 (4f35a7)、FUN_00b35640 (4f3603)、FUN_0043eda0 (4f3661)、FUN_0043c350 (4f36a5)。実装は全て実 seam 化済 (フィールド折り畳み解消)。
   - 正典対照: center 初期値 DAT_0108ec68 は .data 仮想範囲外＝ロード時ゼロ初期化 → (0,0,0) で VV-245 の seam 初期値と一致。UpdateLight(false) は正典で無条件 (light ゲートなし) ✓。復元2種の分離: 1回目は Set(old)、current 経路内は FUN_0043c350(old) — 正典行 81-83 / 103-105 と実装が一致。
4. **004f9500 (disable_ref) — PASS**
   - 正典: linked->FUN_004f9500() と子 (FUN_0040c510 偽側) は完全な自己呼出。実装は default_dis_seams を廃止し、再帰先ノード自身の DisLocal から seam を組み立てる disable_ref_recurse に置換。再帰先でも process 分岐・children2 走査がそのノードの回答で実行される構造を確認。linked 再帰の base 抑制条件 (正典: base != DAT_01071698/9c) は base_suppressed seam で維持。
5. **004fa540 (create_water_body) — PASS**
   - 正典 56378-56463: FindInfo (vf1d0())、quat.FUN_00837260(root3D->rotate)、*vf1f4() が全て実呼出。実装は find_info/fun_837260/vf1f4 の実 seam 化済。
   - null 経路: 正典は collidable=0 のまま `collidable->cdShape` を無条件逆参照 (クラッシュ)。実装の panic はその逆参照位置 (find_info 後・shape 判定前) にあり、正常復帰 ErrorNoShape は shape 存在時のみ — 位置一致。
6. **004fcbb0 (generate_grass / Sample) — PASS**
   - バイナリ自測: Sample 内 fistpl が 4fce0a/4fce12、その経路に fldcw なし (周囲 CW＝最近接)。fnv_float_to_int の round_ties_even＋範囲外/NaN→i32::MIN を自作境界テストで検証 (0.5→0、1.5→2、2.5→2、-1.5→-2、NaN→MIN、±3e9→MIN、2^31→MIN、-2^31→MIN): 全 PASS。mutant (切捨て差戻し) では境界テスト2件＋grass テストが FAILED → 弁別成立。
   - VV-245 の弁別構成を正典 Sample 式から再計算: n=4・(i=1,j=0)・X=0.75 は最近接で ix=1・frac=-0.25・density=0.8×1.25=1.0・threshold 32768、切捨てで ix=0・density=0.6・threshold 19660。dice=25000 は最近接でのみ通過 — 導出は正しい。
7. **004f5b60 (play_dialogue) — PASS**
   - slot1D0 評価回数を正典＋バイナリで独立に数え直し: node-present かつ !a4 経路で (1) a4||!slot1D0() (2) !a4&&slot1D0() (3) slot1D0()->GetPos() (4) FUN_00bd0470(slot1D0()) の4回。バイナリでも slot 0x1d0 呼出サイト 4f5d25/4f5dc2/4f5dd2/4f5e3a を確認。no-node 経路は (1)(2) の2回で停止。
   - 実装は (3)(4) を別々の seam 呼出に分離し計4回。書き直された t07 期待値 4 は正典トレース由来 (内訳コメント付き) で適合テストではない。no-node 期待値2も正典と一致。
8. **004f4e30 (load_ref) — PASS**
   - 正典: Holder 構築 (FUN_0040deb0) は GetObj ゲートより前に無条件。バイナリでもブロック内 (IsActor 仮想呼出の後) で call 0x40deb0 (4f4ebb) が GetObj より前に位置することを確認。実装は get_holder を無条件化済。
9. **004f7570 (toggle_sequence) — PASS**
   - 正典: `rec && rec->unk0C` のときだけ FUN_00424d50。バイナリでも rec の null 検査→unk0C (mov 0xc(%eax)) の null 検査→call 0x424d50 (4f75d0) の順序を確認。実装は rec_present/rec_unk0c 入力で同条件化済。
10. **004f7b70 (create_phantom) — PASS**
    - バイナリ自測: 4f7d4a `fldl 0xdbe7c0`＋fmul (double 演算)。定数は offset 0x9bd1c0 で 0.1428767293691635 と復号。実装は NI2HK_K を f64 化し double 乗算→f32 格納 (CreateSphere も同様)。
    - FUN_004e7c10 の評価点: 正典では GetPos/GetLayer より前・無条件。バイナリでも call 0x4e7c10 (4f7c4a) が FUN_0040ced0 (4f7c94) より前。実装は rotate_is_identity を get_pos/get_layer より前に無条件評価へ移動済。
    - 数値弁別が存在しないこと (定数が f32 で正確に表現可能) は VV-245 の留保どおりで、形と評価点で判定した。

## 変更範囲の確認
- vv-245/crate は18ファイル (src 9 + tests 9) の部分オーバーレイで、全ファイルが土台 vv-193 と相違し、相違は対象10行の関数とそのテストのみ (関数単位で分割比較: m07=load_ref/toggle_sequence、d/m06=rebuild_lights+get_scale 新設、d/m07=play_dialogue、m03=g_sample+fnv_float_to_int 新設、e/m06=disable_ref 系、m08=create_phantom/ni2hk、m09=on_physics_move、m10=create_water_body、m13=copy_from)。
- RA-251 が PASS した64行への混入なし。他ツリー (e0000/e0000a/e0000c) は未変更。

## テスト再実行の実測値 (flock + CARGO_BUILD_JOBS=2 + 専用 target、実行ログから集計)
- fo3_gamebryo_core スコープ (RA-251/VV-245 と同じ集計範囲): reatk-b1-e0000b: 1111 passed / 0 failed、reatk-b1-e0000d: 1110 passed / 0 failed、reatk-b1-e0000e: 1184 passed / 0 failed — VV-245 の申告と完全一致。
- 自作 oracle 5件 (ra253_oracle) と自作 fnv 境界テスト2件も上記とは別に全 PASS (e ツリーの lib 1015 件には境界テスト2件を含む)。
- ワークスペース全体実行では fo3_vfs の dump_dialog_menu テスト3件が FAILED (4 passed/3 failed) だが、原因は実 BSA ファイル不在 (open bsa: NotFound) という環境要因で、3ツリー共通・対象外クレートの既存失敗。fo3_gamebryo_core には無関係。

## mutant 探査結果 (スクラッチのみ、実施後復元・削除済)
- 004f6b40 f32 減算 mutant: 自作 oracle の弁別ペア2件のみ FAILED (等号・上下境界は両形一致)。
- 004fcbb0 切捨て mutant: 自作 fnv 境界テスト2件 FAILED、VV-245 の grass_sample_uses_fistp_nearest_rounding も FAILED。

## 過去レーン記録への訂正
- なし (RA-251 の判定・VV-245 の申告は今回の自測範囲では全て正確だった)。補足として、テスト件数の申告は fo3_gamebryo_core パッケージスコープの値であること、ワークスペース全体では fo3_vfs に環境要因の既存失敗3件があることを明記する。
- 新規知見: 004f6b40 の diff == 閾値ちょうどの境界は、バイナリ (x87 複製で実測) では「変更」扱いであり、実装の `!(d < thr)` はこの境界でも一致する。
