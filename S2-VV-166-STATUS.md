# S2-VV-166-STATUS — f3blk_00420000_o2.cpp 一次監査 MISMATCH 修正（VA >= 00430000、49行）

開始: 2026-12-08 12:53 JST
バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5（~/workspace/openfallout3/work/p3/Fallout3.exe）

## 対象 VA 一覧（49行）
00430ae0, 00430df0, 00430fa0, 004320f0, 00432230, 004322d0, 00432380, 004332e0, 00433340,
004334a0, 004336d0, 00433980, 00433bc0, 00433f00, 00434430, 00434490, 004348e0, 00435070,
00435310, 00435550, 004365d0, 00436770, 00436b40, 00437150, 004371b0, 00437290, 004374e0,
00437500, 004375a0, 00437650, 004377c0, 00437dc0, 00438510, 00438ae0, 00438c80, 00439030,
00439720, 0043a670, 0043b8a0, 0043b950, 0043ba00, 0043bbe0, 0043bc30, 0043bc90, 0043c140,
0043c300, 0043c730, 0043e5c0, 0043ec60

除外済み（他レーン）: 精度系12行（VV-164）、0043ede0（VV-167）。

## 正典セグメント行数と hold 判定（700行超は hold）
- 004348e0: 850行 → HOLD（正典セグメント850行、700行超）
- 00438510: 1053行 → HOLD（正典セグメント1053行、700行超）
- 0043a670: 931行 → HOLD（正典セグメント931行、700行超）
- 残り46行は全て700行以下（最大 00437dc0=629行）→ 修正対象

## 進捗
- [x] 対象特定・バイナリ md5 照合・セグメント行数測定
- [x] 正典本文46行分を全件精読（scratch/canon/ に抽出）
- [x] バイナリ機械照合: DAT_00db88e8 = 6.999040126800537（fileoff 0x9b72e8）、
      レート f32 = 1.0（VA 0xf75448）、制限定数 double 100000.0 @0xdb8678 / 5.0 @0xdb8670、
      RTTI トークン文字列（TESForm/TESClass/TESTopic/TESActorBase/TESWorldSpace/TESObject/TESNPC）
- [x] VV-163 主張の反証2件: (1) 004365d0 の終了ログはバイナリでも空白2個
      （fileoff 0x9b75ca / 0x9b7622）で下書きと一致。(2) 00430ae0 / 00430df0 の
      反復ごと DecRef はバイナリにも存在（0x430b87〜、0x430eec の InterlockedDecrement
      呼出）し正典トレース内。下書きの実差異は 00430df0 の f32 演算のみ等に限定される。
- [x] 新規クレート vv-166/crate に46行分を実装、cargo build 成功
- [ ] 弁別テスト作成・実行・旧形ミューテーション確認

- [x] 弁別テスト作成・実行: 本体 45件全合格（t1=28, t2=17、実ログで確認）
- [x] 旧形ミューテーション確認: scratch/mutant に12種の旧形欠陥を再導入し、
      対応する12テスト全てが失敗することを確認（詳細は下記）
- [x] target ディレクトリ削除済み

## 結果の閉合
49行 = 修正済み 46行 + hold 3行（004348e0 / 00438510 / 0043a670、正典700行超）

## 弁別確認（ミュータントで失敗したテスト）
f32演算化→t_00430df0、Dispatch引数付け替え→t_00430fa0、holder snapshot化→t_00433340、
マスク更新への kind>=0 ガード追加→t_00435550、ログ空白1個化→t_004365d0、
判定呼出の除去→t_00434430、GetWorld snapshot化→t_00438ae0、Add(0) 化→t_0043b8a0、
process 引数を結果へ付け替え→t_0043bbe0、cast の基底トークン脱落→t_0043c730、
file_exists の -1 脱落→t_0043e5c0、name_cmp の第2引数重複→t_0043ec60。
注: 00437150 の定数 6.999040126800537 は f32 値の f64 昇格とビット一致するため
乗算精度の弁別は原理的にほぼ起きず、弁別点は判定呼出の有無で担保した。

## 行ごとの結果（修正済み46行、全て新規クレート vv-166/crate に実装）
根拠の正典位置は scratch/canon/<VA>.cpp（f3blk_00420000_o2.cpp の該当セグメント抽出）。

- 00430ae0 (a.rs notify_refs_for_cell): VV-163 の「DecRef 追加」主張はバイナリ反証
  （0x430b87〜 の InterlockedDecrement＋DeleteThis が原典にも存在）。正典通りの
  do-while＋一致時のみ notify＋反復ごとの DecRef で実装。
- 00430df0 (a.rs poll_queue): 制限値を f64 昇格演算へ修正（バイナリ flds+fmull
  double 定数 100000.0@0xdb8678 / 5.0@0xdb8670 を確認）。DecRef は正典内。
- 00430fa0 (a.rs tls_dispatch): Get を1呼出に戻し、Dispatch(first,first,second) を復元。
- 004320f0 (a.rs raw_vec_reset): erase() を Begin()/End() 評価＋範囲引数付き呼出へ復元。
- 00432230 (a.rs name_transform): v08(buf,buf,arg2) の重複引数とバイト単位変換を復元。
- 004322d0 (a.rs insert_named_value): Get 1呼出に戻し (hash,lower,value,overwrite) を復元。
- 00432380 (a.rs lookup_and_set): Get 1呼出に戻し Lookup(lower,lower) を復元。
- 004332e0 (b.rs outdoor_refresh): finish(true,true) の引数を復元。
- 00433340 (b.rs notify_inner): v116 の複数回評価（最大3回）を復元。
- 004334a0 (b.rs update_controller): 判定呼出を復元（pred 入力化を排除）。
- 004336d0 (b.rs grid_compact): GetCell の境界を正典の DAT_0106cb70-1 に戻し、
  座標2呼出と memmove 圧縮・i=last+1 後の ++i まで正典通りに復元。
- 00433980 (b.rs cell_action): セル呼出へ (object,arg1,arg2,arg3) を全て渡す形へ復元。
- 00433bc0 (b.rs forward_virtual): 仮想呼出へ (p1, pt) を渡す形へ復元。
- 00433f00 (b.rs world_unload): unload(0) の引数 0 を復元。
- 00434430 (b.rs matrix_refresh): 判定呼出を復元。
- 00434490 (b.rs result_array_value): 取得呼出を本体へ復元（Option 入力化を排除）。
- 00435070 (c.rs sweep_cells): 末尾を get_sub 2回評価＋引数なし sub_clear へ復元。
- 00435310 (c.rs refcount_check): load(name) の name 引数と GetRC 呼出、終了時 DecRef
  （バイナリ 0x43537d〜 でも確認）を復元。
- 00435550 (c.rs update_cell_flags): マスク更新の kind>=0 ガードを除去（無条件化）。
- 004365d0 (c.rs move_to_cell_test): VV-163 の文字列主張はバイナリ反証（空白2個が
  正典・バイナリ・下書きで一致）。書式文字列はバイナリのバイト列で実装し、
  GetTickCount 3回・呼出順序を正典通りに復元。
- 00436770 (c.rs report_names): report(name,5,0,0,1,1,0) の7引数を復元。
- 00436b40 (e.rs reset_cull_results): GetMultiBound→GetShape→SetCullResult(0) の
  3呼出チェーン、InGrid(x)/InGrid(y) の個別述語、地形取得呼出を復元。
- 00437150 (c.rs camera_vector): 判定呼出を復元。定数は fileoff 0x9b72e8 の
  LE double 6.999040126800537 で機械照合済み。
- 004371b0 (c.rs form_name): 名前取得呼出を復元（&str 入力化を排除）。
- 00437290 (c.rs tick_scene): 単例取得と単例 tick を2呼出へ分離復元。
- 004374e0 (c.rs flag_dispatch): 呼出へ item 引数を復元。
- 00437500 (c.rs path_dispatch): 対象取得を部分オブジェクト get() 呼出へ復元。
- 004375a0 (c.rs toggle_flag): 同上（get() 呼出を復元）。
- 00437650 (d.rs load_entries_grid): 5引数キャスト (form,0,TESForm,TESActorBase,0) を復元。
- 004377c0 (d.rs cell_test): "Running Cell Test" 直後の呼出 FUN_006194f0 相当を復元。
- 00437dc0 (e2.rs collect_scene_objects): 世界取得の2回評価、候補への v108 呼出、
  InGrid 個別述語、Pop 消費型反復を復元。
- 00438ae0 (d.rs place_cell): GetWorld の4回評価と単一 add_cell 呼出を復元。
- 00438c80 (d.rs refresh_grid_cells): 角の算出を中心 −(格子数>>1) の単一値源へ復元、
  判定呼出の2回評価・二相走査を正典通りに復元。
- 00439030 (d.rs register_names): 後続7名を直接 Add へ戻し (0,1,0,0,0) 引数を復元。
- 00439720 (d.rs update_world): 地形クリア列の3呼出と地面高さ呼出（out 書戻し）を復元。
- 0043b8a0 (e.rs listener_ctor2): Add の対象を定数 0 から自オブジェクトへ復元。
- 0043b950 (e.rs listener_ctor): 同上。
- 0043ba00 (e.rs destroy_setting): 本体を破棄呼出のみへ戻した（生成・登録を除去）。
- 0043bbe0 (e.rs stream_iter): 5引数キャストと process(0) の定数引数を復元。
- 0043bc30 (e.rs lookup_and_cast_class): cast (obj,0,TESForm,TESClass,0) を復元。
- 0043bc90 (e.rs lookup_and_cast_topic): cast (obj,0,TESForm,TESTopic,0) を復元。
- 0043c140 (e.rs process_dispatch): 両呼出へ6引数 (a,b,c,d,e,f) を全て渡す形へ復元。
- 0043c300 (e.rs element_ref): null_ref(0) の引数 0 を復元。
- 0043c730 (e2.rs find_cell_by_name): 5引数キャスト (form,0,TESForm,TESWorldSpace,0)
  と第1走査の打ち切り・レコード走査を正典通りに復元。
- 0043e5c0 (e2.rs validate_forms): sprintf_s の 0x104 上限（259バイト切詰め）と
  file_exists(buf,0,0,-1) の引数を復元。
- 0043ec60 (e.rs sort_entries): name_cmp(best名, cand名) の2引数を復元。

## hold 3行
- 004348e0: 正典セグメント850行（700行超）のため hold。
- 00438510: 正典セグメント1053行（700行超）のため hold。
- 0043a670: 正典セグメント931行（700行超）のため hold。

## テスト実測
- 本体クレート: cargo test で t1=28件・t2=17件、計45件全合格（実ログ確認）。
  実行は flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、
  専用 CARGO_TARGET_DIR を使用し、終了後に target を削除した。
- 台帳フリップはしていない。再照合は別 RA レーンの担当。

