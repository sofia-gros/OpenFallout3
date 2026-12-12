# S2-VV-198 STATUS — 004f8e60 専任レーン (f3blk_004e0000_o2.cpp 巨大本文)
- 開始: 2026-12-08 16:07 JST
- 対象: 004f8e60、正典本文756行 (VV-189 canon_segments.tsv: 47940-48695)、下書き reatk-b1-e0000f m03::replace_model
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (work/p3/Fallout3.exe 等5コピーで自分で md5sum 確認、期待値一致)
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp (読み取り専用)
- 作業: ~/workspace/openfallout3/vv-198/ 後継コピー: vv-198/crate
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。
- 段階: [x] バイナリ確認・所在確認 [x] 正典切り出し・通読 [x] 下書き要素比較 [x] 修正 [x] テスト+mutant [x] 最終報告

## 修正 (後継コピー vv-198/crate/reatk-b1-e0000f、 下書きツリー無編集)
- m03.rs: D1=build_skin_path で 260 バイトバッファ+strcpy_s 意味論を再現 (第2コピー超過時は prefix のみ、境界は残量 260-slash-1)。D2=ModelState.scale 入力 + clone_scales 出力を追加し、ロード成功 skin ごとに morpher 判定前に記録。D3=has_skinned_geometry / find_bone イベントを全 clone について clone 直後に無条件記録。D4=Skin.clone_present を追加し、clone 失敗時は skinned 扱いせず attach_node 経路 (HasSkinnedGeometry(null)=false のバイナリ実証に基づく)。D5=skins.get(idx) 化し不足エントリは未ロード扱い (panic 回避)。
- tests/reatk_b1_e0000f_t03.rs: 既存8件を新イベント列/新フィールドで更新 + 新規7件 (境界 fit/超過、第1コピー超過、scale 記録、無条件クエリ、clone 失敗、skins 不足) = 計15件。

## テスト実測 (flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み)
- 修正形: 15 passed / 0 failed (vv-198/test-fixed.log で実ログ確認)。
- mutant (スクラッチ vv-198/mutant/ でのみ実施、成果物ツリー未適用、各 run 後に修正形へ復元確認済み):
  - M1 (D1 を旧無制限 format! に戻す): 13 passed / 2 failed (item_one_byte_over_boundary, overlong_model_path) ✓弁別
  - M2 (D2 の scale 記録を除去): 13 passed / 2 failed (clone_scales_recorded, file_loop) ✓弁別
  - M3 (D3 のクエリ記録を skinned&&skeleton 時のみに): 12 passed / 3 failed (file_loop, failed_clone, unskinned_clone) ✓弁別
  - M4 (D4 の clone_present を無視): 14 passed / 1 failed (failed_clone) ✓弁別
  - M5 (D5 を直接索引に戻す): 14 passed / 1 failed (missing_skin_entries、panic) ✓弁別
- hold: なし (UB 3件は対象外として注記記録: '\\' なし / モデルパス >=260 / モデルなし)。台帳フリップなし。再照合は別 RA レーン担当。

## 正典切り出し (自分で計測)
- @f3 0x004f8e60 区間 = ファイル行 47940–48695 = 756行 ✓ (vv-198/canon_004f8e60.cpp に切り出し)。本文関数自体は末尾 (TESObjectREFR::FUN_004f8e60)、前段はプリアンブル (TlsCtx +0x248/+0x24c、NiPtr 代入/デストラクタ、NiFixedString、BSCloningProcess ctor Init(0x101)+scale xyz、NiAVObject vtbl GetObjectByName+0x9c / AttachChild+0xdc、TESCreature +0x114 ファイルリスト、Get3D の TLS インライン、GetLoaded3D = pRenderState(+0x5c)->p3D(+0x14))。
- バイナリ照合 (objdump 0x4f8e60–0x4f91d9): 正典本文とバイナリの食い違いなし。全呼出順・vtable オフセット (GetBiped +0x1e8 → GetAnimation +0x1e4 → ResetTransforms 0x45dca0、IsActor +0x100、GetCurrentPackage 0x766020、PrepareWornItems 0x54e7d0、GetHead 0xbd8090、GetTESModel 0x4f2df0、GetModel +0x14、strcpy_s 0xc007fc size 0x104=260、strrchr 0xc010d0 引数 0x5c、LoadFile 0x429eb0 引数 (path,3,1,0,0,0)、GetScale 0x4e6d80 (f32 で spill)、Init 0x471430 引数 0x101、HasMorpherController 0x478250、CreateDeepCopy 0x435e70 (非null時のみ refcount+4 を InterlockedIncrement = NiPtr 代入、旧値 dec なし)、Clone 0x8257a0、HasSkinnedGeometry 0x45cd20、FindBoneByName 0xaab440 (recurse=1)、AddFixedString 0x8242a0、GetObjectByName +0x9c、AttachChild +0xdc (firstAvail=1)、AttachToSkeleton 0x472750 (false,true)、AttachNode 0x471830 (0,0,-1,0)、ReplaceRefModel 0x559900、基底 ReplaceModel +0x160) を実命令で確認。
- .rdata 裏付け: VA 0xdc01d0 の文字列 = "SkinAttachment" (ファイルオフセット換算で直接読取)。g_strBip01 (0x106e7c4) は .data の BSS 領域でファイル内に初期値なし (実行時初期化される char* 全域変数)、"Bip01" 文字列自体は .rdata VA 0xdc0348 に実在。
- FileNode: バイナリのループ条件は +4 (next) を先に、+0 (item) を後に評価 = IsEmpty = !next && !item の評価順まで正典と一致。ループ末尾は next(+4) を読み null で終了。
- HasSkinnedGeometry (0x45cd20) は先頭で引数 null チェック → null なら false を返すことを実命令で確認 (deep copy が null を返した場合も定義済み動作で AttachNode 経路)。

## 差異 (下書き m03::replace_model vs 正典/バイナリ)
- D1 [修正] パス構築が無制限: 正典は char[260] への strcpy_s ×2。第2コピーは残量 260-(slash位置)-1 を超える item では失敗し dest[0]=0 → パスはスラッシュまでの prefix のみで LoadFile が呼ばれる。下書きは format! で全 item を連結。
- D2 [修正] GetScale / クローン過程の scale が欠落: 正典はロード成功した skin ごとに GetScale() を1回呼び、BSCloningProcess を Init(0x101) + scaleX=scaleY=scaleZ=scale (f32) で構築 (HasMorpherController 判定より前)。下書きに scale の入力も記録もない。
- D3 [修正] 無条件呼出の欠落: 正典は clone/deep-copy の後に HasSkinnedGeometry(clone) と FindBoneByName(p3D, Bip01, true) を skinned の真偽によらず毎回呼ぶ。下書きは skinned&&skeleton の短絡条件に畳み込み、呼出自体の痕跡がない。
- D4 [修正] clone 結果が null の場合を表現できない: 正典は CreateDeepCopy/Clone が null でも HasSkinnedGeometry(null)=false (バイナリ実証) で AttachNode 経路に進む。下書きは skin の skinned 等の入力 bool がそのまま効き、clone 失敗時も attach_child 経路を取りうる。
- D5 [修正] skins 配列不足で panic: 正典は反復ごとに LoadFile の戻り (null 可) が必ずある。下書きは s.skins[idx] 直接索引で、files より skins が短いと panic する (正典に panic 相当なし)。
- snapshot 注記 (seam 設計として保持、痕跡差なし): has_biped (GetBiped は全型で無条件・GetAnimation より先)、has_anim、has_3d (TLS Get3D)、is_actor、model_path (反復ごとの GetTESModel+GetModel)、skinned/skeleton/parent (HasSkinnedGeometry/FindBoneByName/GetObjectByName の結果) は入力 seam。値が与えられれば分岐・順序・戻り値は正典と一致。
- UB 注記 (対象外、既存下書き注記を継承+拡張): モデルパスに '\\' がない場合と、モデルパス長 >=260 で第1 strcpy_s が失敗しバッファが空になる場合は、正典は strrchr の null 結果を deref する UB。モデルなし (NULL src の strcpy_s) も同類。下書き/後継の「item 名のみ」フォールバックを維持し hold ではなく UB 注記として記録。
- 一致確認済み要素: 0x2a は biped 有無によらず true、0x2b は 3D なしでも true、基底 ReplaceModel は breturn=false のときのみ呼出、current_package は prepare_worn より前、empty エントリでループ停止、未ロード skin はパス構築のみ、attach_child_parent / skel_parent の分岐と attach_to_skeleton の順序、複数反復の順序。
