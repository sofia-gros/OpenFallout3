# S2-VV-211 STATUS — 004f8e60 S1-S6 修正レーン
- 開始: 2026-12-08 16:32 JST
- 対象: f3blk_004e0000_o2.cpp 004f8e60 (756行), ベース VV-198 m03.rs::replace_model (D1-D5 は RA-211 確認済み)
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (自分で md5sum 確認、期待値一致)
- 段階: [x] バイナリ確認 [x] 正典/RA裏付け [ ] 後継クレート作成 [ ] テスト+mutant [ ] 最終報告
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。

## 自分で裏付けた事実 (objdump, vv-211/disasm_main.txt / disasm_45cd20.txt)
- S1: ループ先頭 0x4f8f75 call 0x4f2df0 (模型取得) + 0x4f8f82 vtbl+0x14 呼出が反復内にある。
- S2: 0x4f8eac vtbl+0x1e8 → 0x4f8eba vtbl+0x1e4 → (非null時 0x45dca0) → TLS 3D取得 0x4f8ec7-0x4f8ef8、switch (0x4f8eff) より前・無条件・この順。
- S3: 3D ポインタ格納スロット [esp+0x18] が FindBone (0x4f9081, オフセット補正後同スロット) / AttachToSkeleton (0x4f9106) / AttachNode (0x4f9122) の第1引数。
- S4: 0x4f906c-0x4f906d で clone 結果 (edi) を push して 0x45cd20 を呼ぶ。0x45cd20 本体: 先頭で引数 null チェック→false (45cd28-45cd30)、非null時は対象オブジェクト自身の vtbl+0x18 結果の +0xbc チェック、次に vtbl+0xc の子リスト (+0xa0 配列, +0xa6 件数 u16) を再帰問合せ。原 skin への問合せではない。
- S5: 反復末 0x4f9182 で [ebx+4] (next) を再読して次ノードへ。ループ条件 0x4f8f64: next(+4) を先に評価し非nullなら item(+0) を読まない短絡。
- S6: Increment は deep-copy 結果が非nullの時のみ 0x4f9050 (引数 clone+4)。NiPtr 破棄は 0x4f9137-0x4f914d: Decrement (0xd9b064) を呼び戻り値 0 の時のみ vtbl+0x4 を呼ぶ。対象は deep-copy 用スマートポインタのみ (通常 clone 反復ではポインタ null で無発火)。固定文字列: 追加 0x4f909d call 0x8242a0 (引数 0xdc01d0) は skinned 分岐内のみ、名前検索の後にハンドルが null 文字列でない場合のみ Decrement 0x4f90dc。クローン過程破棄: 0x4f9162/0x4f9178 に DeleteThis(true) x2 (各 map が非nullの場合のみ、clone map → process map の順)、スマートポインタ破棄の後。

## 修正 (後継クレート ~/workspace/openfallout3/vv-211/crate, 単独クレートで自筆)
- m03.rs を seam 作り替え: イベントは Vec<String> (恒等性トークン付き)、取得系は供給キュー (VecDeque) を呼出ごとに消費。
- S1: model_supply を反復ごとに消費し get_tes_model/get_model イベントを反復内発行。
- S2: get_biped → get_animation → (reset_transforms) → get_3d を switch 前に無条件・正典順で発行。
- S3: three_d トークン (u32) を find_bone / attach_to_skeleton / attach_node のイベントに埋め込み。
- S4: Skin.source_skinned は分岐に使わず、CloneOutcome.skinned (clone 結果への問合せ) が支配。null clone は false。
- S5: ListNode { item: Option, next: Option<usize> } の連結リストを辿り、反復末に get_next で次リンク再読。IsEmpty は next 先行・短絡 (list_check_next / 条件付き list_check_item)。
- S6: 反復ごとに smart_ptr_increment (deep+非null時のみ) / smart_ptr_decrement+条件付き decref (deep 経路の破棄時のみ) / cloning_delete_clone_map・process_map (各 map 存在時のみ、この順、スマートポインタ破棄の後) / add_fixed_string+fixed_string_decrement (skinned 分岐内、名前検索の後) を発行。
- D1-D5 (VV-198) は維持: 260 バイト有界コピー、clone_scales、無条件の問合せ/骨検索、null clone → attach_node、skins 不足で panic なし。

## テスト実測 (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み)
- 修正形: 27 passed / 0 failed (vv-211/test-fixed.log、復元後再確認も 27/0: test-final.log)。内訳 = VV-198 の 15 件相当を新 seam で再構成 + S1x2, S2x2, S3, S4, S5x2, S6x4 = 12 件。
- mutant (後継クレート内の小規模書換え、各 run 後に修正形へ復元確認済み):
  - S1 (モデルパスをループ前凍結): s1_ 2件とも FAILED (0 passed/2 failed) ✓
  - S2 (biped/animation 順序入替): s2_getters FAILED (1 passed/1 failed) ✓
  - S3 (3D トークンを痕跡から除去): s3 FAILED (0/1) ✓
  - S4 (問合せ対象を原 skin に戻す): s4 FAILED (0/1) ✓
  - S5 (格納順の逐次走査に戻す): s5_traversal FAILED (0/1) ✓
  - S6 (副作用イベントを除去): s6_ 4件とも FAILED (0/4) ✓
  - ログ: vv-211/mutant-s1.log 〜 mutant-s6.log
- 途中経過: mutant 一括スクリプト実行中にサービス再起動で 1 回中断 (m03.rs が S1 mutant 状態で残存)。バックアップから復元し、mutant を 1 件ずつ再実行して全件完走した。
- hold: なし。UB 3 経路 (バックスラッシュ無し / モデルパス >=260 / モデルなし) は従来どおり対象外としてフォールバック維持。
- 台帳フリップなし。PC未接触。再照合は別 RA レーン担当。
- 段階: [x] 全完了
