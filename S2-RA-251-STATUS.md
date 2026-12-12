# S2-RA-251 STATUS (VV-193 修正74行の独立再照合: f3blk_004e0000_o2.cpp Q4, VA 004f1e90..004ff770)

- 担当: RA-251 (判定者≠実装者 VV-193)。実装者の主張を信用せず、正典本文＋バイナリで全74行を要素単位 (呼出回数・順序・引数・戻り値の使われ方・再読込点) で再照合。
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 ✓ (work/p3/Fallout3.exe)。定数は .rdata file offset＋LE 復号で自測、符号性・丸めは比較/変換命令で確認。
- 台帳フリップなし、PC 不使用、鍵素材不可触。mutant は ra-251/mutants/ スクラッチのみで実施し確認後に削除済 (成果物ツリー無編集)。専用 CARGO_TARGET_DIR は全て削除済。

## 集計: PASS 64 / MISMATCH 10 (全74行)

## MISMATCH 9行 (差異詳細・根拠位置付き)

1. **004f2a30** (e0000d/m06 rebuild_lights) — 部分 seam 残存＋精度。
   - v1d0() 仮想呼出が seam 化されず結果が欠落。正典 f3blk 26097: `kDesc.m28 = v1d0()` で戻り値は DescX に格納され FUN_0046ad40 へ渡る (消費される)。「ログ観測不能」は不成立。バイナリでも仮想呼出 (4f2ad5 call *%edx) を確認。
   - v90(0,&spGeom) は無条件の仮想呼出 (4f2b01)、else 側 v98()/v94() は符号なし整数除算 (バイナリ 4f2cdf `div %ecx`)。実装は geom_ratio: f32 フィールドに折り畳み (同じ計算を行う実在の生産者なし)。GetScale の型式別乗算も scale フィールドに折り畳み。
   - 精度: else 側 DAT_00dcc598 は double 128.0 (file offset 0x9caf98 で自測)、バイナリ 4f2d37 `fmull 0xdcc598`。実装は global_const: f32 で f32 演算 → 中間精度が正典と異なる。
   - ※色正規化 (byte/255.0) の f64→f32 格納点自体は正しい (バイナリ: fildl＋fldl 255.0 (0xdbeb78)＋fdivr で確認)。
2. **004f31a0** (e0000e/m09 on_physics_move) — 部分 seam 残存。正典 55816-55953 と対照し、後段の実呼出がフィールドに折り畳まれ生産者なし: FUN_004e1a70→center_out、FUN_004e9080→threshold_z、FUN_00b35640＋FUN_0043eda0→current_kind、Body->FUN_004e6160→body_val、GetWorldRotate().DecomposeToEulerAngles→src_euler。また ref->UpdateLight(false) は正典では無条件呼出だが実装は light_present でゲート。復元呼出は正典では Set(old) と FUN_0043c350(old) の2種だが実装は toggle_set に統一。頭部 seam 化 (GetSource/FUN_004e7b90/GetParentCell/GetWorldTranslate/FUN_00c01895/FUN_00c018aa/IsInterior/FUN_00434490/GetWorldBound/GetPosition/FUN_004d5270×2) 自体は正典どおり。
3. **004f9500** (e0000e/m06 disable_ref) — 再帰の無力化。正典 43899-43992: linked->FUN_004f9500() と子 (FUN_0040c510 偽側) の再帰は完全な自己呼出。実装は default_dis_seams() (can_process=false, is_actor=false, next_child2=None, get_linked=None) で再帰するため、再帰先の process ブロック・actor 分岐・children2 走査が一切実行されない。
4. **004fa540** (e0000e/m10 create_water_body) — 非 Box 側の折り畳み。正典 56378-56463: S4fa540_FindInfo(vf1d0()) 呼出が coll_present フィールドに、quat.FUN_00837260(root3D->rotate) の計算が quat フィールドに、*vf1f4() 呼出が ref_pos フィールドに折り畳まれ生産者なし。副次: holder/hk が null のとき正典は collidable=0 のまま cdShape を逆参照 (クラッシュ経路) だが実装は ErrorNoShape で正常復帰する。
5. **004fcbb0** (e0000e/m03 generate_grass/g_sample) — Sample 内 FloatToInt の丸め。正典 S004fcbb0_Sample (57939-57958) の fnv_FloatToInt はバイナリでは fistpl (4fce0a/4fce12、周囲 CW＝最近接丸め) で、実装 g_sample は `as i32` 切捨て。標本座標の小数部 ≥0.5 で ix/iy と density が変わる。※VV-193 の canPlace seam 化と Sample 引数の double 化 ((float)j*(3.0/n)) 自体は正しい。mutant: 最近接丸め版でも既存テスト 1176 件全通過 → テストは丸め方式を弁別しない。
6. **004f6b40** (e0000e/m13 copy_from) — 精度リグレッション (VV-193 の「修正」が下書きの正しい形を壊した)。バイナリ: FUN_004e73d0 の戻りを fstps で f32 格納 (4f6c20/4f6c2b) → fsubrp/fsubp (4f6c40/4f6c44) → `fcompl 0xdbbcb0` (double 閾値 0.0010000000474974513、file offset 0x9ba6b0 で自測)。差は f32 に丸められずに比較される。実装は float 減算→f64 化で先に丸める。弁別値: a=f32 bits 0x3aa3126f (0.0012441406724974513)、b=bits 0x39800001 (0.00024414065410383046): 厳密差 0.0010000000183936208 < 閾値 (バイナリ: changed にならない) だが f32 丸め差は閾値と一致 (実装: changed になる)。oracle テスト実測: VV-193 実装で FAIL、f64 減算 mutant で PASS、VV-193 自身の t07 テストは両形で全通過 (弁別不能)。副次: val73 seam は2回の FUN_004e73d0 を1回の seam 呼出に統合。
7. **004f5b60** (e0000d/m07 play_dialogue) — slot1D0 評価回数。正典 47870-47939: node-present 経路では (1) a4||!slot1D0()、(2) !a4&&slot1D0()、(3) slot1D0()->GetPos()、(4) FUN_00bd0470(slot1D0()) の4回。バイナリでも vtable slot 0x1d0 呼出を 4f5dc2/4f5dd2/4f5e3a＋冒頭条件で確認。実装は (3)(4) を1回の seam 呼出に統合し計3回。※未生成時ハンドル既定 -1 自体は正しい (正典 SoundHandle() : unk00(-1))。
8. **004f4e30** (e0000b/m07 load_ref) — 軽微: FUN_0040deb0 の seam 呼出が getobj_none の短絡で抑止される。正典 19849-19854: Holder 構築 (FUN_0040deb0 呼出) は GetObj ゲートより前に無条件。
9. **004f7570** (e0000b/m07 toggle_sequence) — 軽微: FUN_00424d50 の seam (get_obj) が無条件に呼ばれる。正典 19725-19727: rec && rec->unk0C のときだけ呼出。モデルに rec/unk0C 入力自体が無い。
10. **004f7b70** (e0000e/m08 create_phantom) — 軽微 (精度): NI2HK 換算の乗算が f32。バイナリは DAT_00dbe7c0 の double 定数で計算する (4f7d4a `fldl 0xdbe7c0` + `fmul`)。定数値 0.1428767293691635 自体は .rdata の f64 (0xdbe7c0) と一致を自測で確認したが、f32 乗算 vs double 乗算→float 格納では最終 ulp が変わり得る (004f8140 側は (f64 乗算) as f32 で正しく実装されている)。副次: FUN_004e7c10 の評価点が正典 (GetPos より前) と異なり GetPos/GetLayer の後。

## 部分 seam 化4行への個別判定
- 004f2a30: MISMATCH (上記1)。「観測不能」は v1d0 については誤り (戻り値が提出先へ流れる)。
- 004f31a0: MISMATCH (上記2)。頭部のみ seam 化で後段に生産者なき折り畳みが残る。
- 004f9500: MISMATCH (上記3)。既定 seam 群での再帰は正典の自己呼出と等価でない。
- 004fa540: MISMATCH (上記4)。「フィールドのまま」は FindInfo/quat/vf1f4 について残存差異。

## 精度行への個別判定
- 004fca60: PASS。比較は double (バイナリ 4fcac3 `faddl 0xdb7de8` = double 0.5)。実装 (a as f64) >= (b as f64)+0.5 で一致。
- 004fdb90: PASS。同上 (バイナリ 4fdc45 faddl 0xdb7de8)。
- 004fd4e0: PASS。fFactorB=0.75/(fW/fH) (fW/fH は float 除算→double 除算→float 格納)、fTheta の積和 double→float 格納、afFov *= 2.0f (float) が先行 — 全て正典 29781-29789 と一致。
- 004fcbb0: MISMATCH (上記5)。引数 double 化は正しいが Sample 本体の丸めが違う。
- 004f6b40: MISMATCH (上記6)。VV-193 自申の「弱いテスト」どころか実装自体がバイナリと異なる。
- 004f2a30 色正規化: 格納点は正しい (行自体は上記1で MISMATCH)。

## テスト是正 (slot1D0) への判定
- d t07 f5b60_voice_path_a5_not_a4_no_node の期待値 1→2 は **正しい** (正典: フラグ条件＋位置ゲートの2回、両方偽で停止。バイナリでも整合)。適合テスト化ではない。
- ただし対の node-present テスト f5b60_positional_when_node_and_not_a4 の期待値 3 は **適合テスト** (実装に合わせて書かれ、正典は4回)。mutant 実測: 正典方向 (4回評価) に変えると同テストだけが FAILED、no-node テストは通過。

## テスト再実行の実測値 (flock + CARGO_BUILD_JOBS=2 + 専用 target、実行ログから集計)
- reatk-b1-e0000: 1045 passed / 0 failed
- reatk-b1-e0000a: 1033 passed / 0 failed
- reatk-b1-e0000b: 1109 passed / 0 failed
- reatk-b1-e0000c: 1150 passed / 0 failed
- reatk-b1-e0000d: 1108 passed / 0 failed
- reatk-b1-e0000e: 1176 passed / 0 failed
- VV-193 の申告値と全ツリー一致 (テスト件数の申告は正確だった)。

## mutant 探査結果 (スクラッチのみ、実施後削除)
- 004f6b40 oracle (正典/バイナリ由来の弁別値): VV-193 実装 FAIL / f64 減算 mutant PASS / VV-193 既存テストは両形で通過。
- 004fcbb0 最近接丸め mutant: 既存 1176 件全通過 (テストは丸めを弁別しない)。
- 004f5b60 4回評価 mutant (正典方向): t07 node-present テストのみ FAILED、no-node は通過。
- 004fdf00 全ワード swap mutant: fdf00_swap FAILED (弁別あり、VV-193 の fix は本物)。
- 004fca10 格納点を take() 順へ戻す mutant: release_counter_releases_both_slots_at_zero FAILED (弁別あり、fix は本物)。

## PASS 64行 (根拠は各行で正典本文と照合済)
e0000: 004f5730, 004fca10 / e0000a: 004f2140, 004f2550, 004f2df0, 004f2e80, 004f3ae0, 004f3de0, 004f4000, 004f5600, 004f9880 (注: add_entry へ渡るのは wrapper e でなく data d — 同一性は本モデルでは観測不能), 004fca60, 004fc970, 004fe610, 004fea70 / e0000b: 004f1e90, 004f1fa0 (注: count==5 で append_count5 という正典にないログ分岐あり、呼出列自体は一致), 004f2040, 004f21d0, 004f27c0 (注: holder_next 2回目に inner の FUN_0040ac00 を畳む), 004f2840, 004f2970, 004f3090, 004f3150, 004f3990 (注: GetValue が ebd80 seam に統合され評価点が早い。ただし戻り値は結果に影響しない), 004f41c0, 004f4970, 004f4c30 (注: 戻り値のサイズが u16 切捨てされていない／デバッグ出力の rec 条件なし), 004f5ac0, 004f6460, 004fdb90, 004fdf00, 004fe8d0, 004ff4a0 / e0000c: 004f25d0, 004f26c0, 004f2760, 004f37d0, 004f3a60, 004f3e40, 004f4f40, 004f50a0 (注: GetProcess の2回目は FUN_0056fdc0 の引数として畳まれる), 004f5430 (注: GetSequenceCount は正典では毎回再読、FUN_007cf120 は vats_scale 入力に畳まれる), 004fac30, 004fe690, 004f2ef0 / e0000d: 004f2280, 004f2340, 004f3b80, 004f4af0, 004f5a00, 004f73e0, 004f76d0 (注: claim 範囲は頭部。末尾は下書き保存部), 004f91e0 (注: FUN_0040c570 は結果破棄のため未モデル、proc_unk28 は複製時点の値), 004face0 (注: GetList は new_list イベントに畳まれる), 004fd4e0, 004fe520, 004ff770 / e0000e: 004f4350 (注: Deleted 分岐で extras.FUN_0040c2c0() の評価点が正典 (FUN_004e7a90・FUN_0040a250 より前) と異なり後ろにある。チャンク列のペイロード読取は next_chunk seam の戻り値に畳まれる), 004f5f00 (注: case 35 の IsFlag30 は GetBaseForm 再評価でなくフィールド、disable 分岐では GetBaseForm の再評価なし), 004f6570, 004f8140 (注: (void)GetPos() は pos フィールドに畳まれる。quality は 5+2=7 で正典 SetQuality(5) との一致は未確認), 004f89a0, 004fafd0 (注: GetScene と FUN_00477d90 の seam 呼出順が正典と逆。FUN_004e69d0 は pred フィールドに畳まれる。node->Unk_03() は lookup_root seam に畳まれる)。

## 過去レーン記録への訂正
- VV-189 の 004f6b40 claim (「d は float 減算してから double 化」) はバイナリと食い違う。差は f32 に丸められない (fcompl が double 閾値と直接比較)。VV-193 の修正はこの誤った claim に従い、下書きの正しい f64 減算を退行させた。
- VV-193 STATUS の 004f6b40 注記 (「val73 精度テストは値チェックのみで弱い」) は過小: テストでなく実装がバイナリと異なる。
- VV-193 の t07 コメント (「slot1D0 は条件・位置ゲート・GetPos/引数で3回評価」) は誤り: GetPos 用と FUN_00bd0470 引数は別評価で計4回。
- VV-193 STATUS の 004f2a30 注記 (「v1d0/GetLight はログ上観測不能」) のうち GetLight は inline キャストで正しいが、v1d0 は戻り値が DescX.m28 経由で提出先へ流れるため観測不能ではない。
