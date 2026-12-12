# S2-VV-202 STATUS — 004f9c50 (f3blk_004e0000_o2.cpp) 専任照合

- 開始: 2026-12-08 16:07 JST
- バイナリ md5: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/playercam-work/Fallout3.exe を自分で md5sum、期待値と一致)
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp の @f3 0x004f9c50 区間 = ファイル行 27518–28572、自分で切り出し・計数して **1055 行** ✓ (vv-202/canon_004f9c50.txt)。プリアンブル (Get3DInline / GetModelPathInline / SetLights / Sequence・ControllerManager の inline 定義、Anim の operator new 等) も同区間内で読了。
- 下書き (実在確認済): step2-scratch-reatk-b1-e0000f/crate/src/m07.rs::set_animation + tests/t07.rs (reatk-b1-e0000f の m07、VV-189 verdicts.tsv 行362 で hold・専任レーン推奨と記録済)
- バイナリ裏付け (自分で実施、読み取りのみ): 関数 0x004f9c50–0x004fa540 (0x8F0 バイト) を objdump で逆アセンブルし正典本文と突合 (vv-202/scratch/disasm.txt)。正典とバイナリの食い違いは検出されなかった (下記詳細)。
  - DAT_00f5aca0 のポインタ先 = "Idle" (0x00de249c)、DAT_00f5ace8 のポインタ先 = "SpecialIdle" (0x00de2fac) — シーケンス検索名。
  - DAT_00db7260 (.rdata オフセット: VA 0x00db7260) = LE ffff7fff = f32 -3.4028235e38 (-FLT_MAX) — Sequence::SetOffset の引数。
  - 0x00db38b8 = LE 000080bf = -1.0f — tail の FUN_00462020 第3引数。第2引数は 0.0f (fldz)。
  - 0x00eaad58 = 0.0f — FUN_004e7230() > 0.0f の比較相手。
  - Anim の operator new サイズ = push 0x130 = **304 バイト** (バイナリ 0x004f9dc4 / 0x004f9fa2 で確認。Anim 構造体フィールド末尾 unk12c + 4 = 0x130 と一致)。
  - buffer サイズ 260 (push 0x104、strcpy_s) ✓。SetLights の文字列 "##LightOff" (0x00dce418) / "##LightOn" (0x00dce40c)、"Skeleton" (0x00db4ab4) も .rdata で確認。
  - バイナリ順序の確認点: Get3DInline (TLS 判定) → IsNode (vtbl+0x0c) → GetBiped (vtbl+0x1e8) → FUN_004e8150(0) → root 判定 → IsDeleted (flags08>>5 &1) → IsActor (vtbl+0x100) → 型42/43 でのモデル名検査 (strrchr '\\' が null ならログなし、_strnicmp 8文字) → race 取得 FUN_006f6cc0 は **actor が null でも無条件呼出** (thiscall ecx=actor ローカル、そのまま) → switch。case43 のみ FUN_00550110(object)。tail: State() 無条件 → SetDrawn は FUN_006f7110 が真の時のみ → Equip の第3引数は (this==player && biped==player->FUN_0076cd20(1)) で player 側 FUN_0076cce0(1) / 他は FUN_006f8f30 に分岐し、その後に FUN_006f6c70 を評価 → controller 取得 (FUN_00825200) は actor 内・process レベル条件の外 → saved 取得 FUN_0040a980 は無条件、更新は FUN_00424eb0() の **再取得結果へ直接** FUN_008264c0 (IsNode も null 判定もなし)。
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。
- 段階: [x] 開始 [x] 正典切出・読解 [x] バイナリ突合 [x] 下書き要素比較 (差異あり、下記) [x] 後継コピー修正 (vv-202/crate の m07.rs + t07.rs) [x] テスト+mutant — **完了**

## テスト実測 (実ログ vv-202/test.log から計数)
- 修正形 (後継コピー全体): cargo test --offline = **130 passed / 0 failed** (exit 0)。内訳 t07 = **31 passed / 0 failed**、他モジュール t01–t06, t08–t10 = 99 passed / 0 failed (下書きから無変更で回帰なし)。初回実行では自作テスト側の期待列に find_manager の付け忘れで t07 が 29/31 だったが、実装側ではなくテスト期待値の誤りと切り分け (失敗2件とも left に find_manager があり right に無い形) のうえテスト側のみ修正して全通過。
- mutant (スクラッチ側コピーのみで実施、成果物ツリーには未適用。各 mutant ログ = vv-202/scratch/mutant*.log):
  - A: SetDrawn を無条件化 (D3 逆戻し) → t07 **30 passed / 1 failed** (set_drawn_only_when_drawn_check_true が失敗) ✓ 弁別
  - B: race 取得を is_actor でガード化 (D2 逆戻し = 旧下書き形) → **28 passed / 3 failed** (race_fetch_is_unconditional_for_non_actor_creature, npc_without_biped_breaks_to_tail, no_backslash_no_skeleton_log) ✓ 弁別
  - C: virtual/node 更新を圧縮 (D4 逆戻し) → **28 passed / 3 failed** (plain_type_no_controllers_updates_zero_virtual, manager_missing_updates_zero_virtual, type40_lights_then_default_block) ✓ 弁別
  - D: SetOffset 定数を 0.0 に変更 (D5 逆戻し) → **29 passed / 2 failed** (manager_sequence_plays_and_updates_end_via_node, manager_no_sequence_not_activated_plays_first) ✓ 弁別
- 実行条件: flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR (vv-202/target と scratch/mtarget は終了後に削除済み)。cargo は rustup toolchain 1.99.1 の絶対パスを使用 (PATH に cargo が無い環境のため)。
- 命名 grep: 後継 m07.rs / t07.rs に逆コンパイラ由来識別子 (FUN_/DAT_/Cls_) は **0件**。
- 台帳フリップなし。PC未接触。鍵素材未接触。/tmp不使用。下書きツリー (step2-scratch-reatk-b1-e0000f) は無編集。再照合は別 RA レーン担当。

## 要素単位比較結果 — 差異あり (下書き m07::set_animation)

構造 (早期 return、switch の fallthrough、case 42 の biped break、case 43/42 の root喪失 return、tail の大枠順序) は保存されていた。差異:

- D1 呼出の snapshot 化 (位置・回数の喪失): Get3DInline (冒頭)、GetBiped (FUN_004e8150 より **前** に呼ばれる)、IsActor (deleted 判定の後)、GetModelPathInline、FUN_00424d50 (manager 検索)、extra の FUN_0040baf0(8)、FUN_004e6810、GameManager::FUN_006ce610 (Flags 0x800000)、FUN_0044dc70 (open, 1)、シーケンス検索 FUN_0044dbf0 ×2、FUN_00424eb0 再取得 (case 42/43 と saved 復元の計最大2回)、FUN_004e7230、model list の FUN_00451310 / FUN_00bd8090、GetProcess (初回 + SetAnimation 時 + Equip 時の再取得で最大3回)、FUN_00825200 (controller 検索)、extra の FUN_0040a980 (無条件呼出) が下書きでは事前計算フィールドに畳まれ、呼出位置・回数が観測不能だった。
- D2 無条件呼出のガード化: race 取得 actor->FUN_006f6cc0 は正典/バイナリで **actor の有無にかかわらず無条件**。下書きは `if s.is_actor { race_present = true }` とガード化していた (非 actor の 42/43 で呼出自体が消える)。
- D3 tail の equip ブロックの条件喪失: 正典は State() 無条件の後、SetDrawn は FUN_006f7110 が真の時のみ、Equip の第3引数は (this==player && biped==player biped slot1) で player 側取得 / 他は actor 側取得に分岐し、equip フラグ FUN_006f6c70 を評価する。下書きは proc_state / proc_equip の2イベントへ無条件に圧縮し、SetDrawn・分岐・フラグが欠落。
- D4 被呼出の取り違え可能性 (callee 圧縮): manager 不在/コントローラ無しの更新は virtual Update (vtbl+0xa4)、シーケンス系の更新は NiNode の FUN_008264c0 で別物。下書きは両者を同一の "update_root" イベントに圧縮。
- D5 値・定数の欠落: シーケンス検索名 "Idle"/"SpecialIdle" (バイナリ裏付け)、SetOffset 定数 -FLT_MAX (bits ff7fffff)、Anim 割当サイズ 304、FUN_00462020 の引数 (0.0, -1.0)、SetAnimation の引数 (anim+0xd8, anim+0x08) と条件 (field08 != 0 の整数判定; 下書きは bool 化)、SetLights の中身 (##LightOff は cull 解除 / ##LightOn は cull 設定)、case43 の FUN_00550110(object) の引数 (再取得した object) が下書きに無い/曖昧。
- D6 短絡評価の観測不能: scale ブロックは FUN_004e7230() > 0.0f 評価が先、models 述語が後 (下書きは bool の && で順序自体は一致するが呼出位置なし)。型40述語 FUN_0047cb00 も同様。

## 修正内容 (後継コピー vv-202/crate のみ、下書きツリー無編集)
m07.rs を書き換え: 全呼出 seam を正典位置のイベントとして発行 (get_3d/get_biped/call_8150/is_actor/get_model_path/get_race/find_manager/extra_has_type8/is_open_check/cell_changed_check/activate_check/lookup_idle/lookup_special_idle/get_3d_again/anim_scale/models_any/model_list/get_process ×再取得込み/find_time_controller/get_saved_anim 等)。D2 は get_race を無条件化 (null actor は正典 UB としてコメント明記)。D3 は drawn_check / is_player_ref / biped_is_player_biped / equip_flag フィールドと proc_set_drawn:1 / player_biped_item / actor_item_source / proc_equip:{flag} を追加し正典順序で発行。D4 は update_virtual:0:0 と update_node:{time}:1 に分離。D5 は seq_offset:ff7fffff、alloc_anim:304、anim_attach:0:-1、proc_set_anim:{d8}:{field08} (条件は field08 != 0)、light_off_clear/light_on_set、base_set_object を明示。t07.rs は期待値を新イベント列に更新し弁別テストを追加 (全31件)。

## hold (正直に一致させられない部分)
- H1: race 取得で actor が null の場合、正典は null thiscall で未定義動作 (バイナリでも無条件呼出を確認)。Rust seam では呼出位置の記録のみで crash は再現しない (UB は一致対象外のオーナー規則)。
- H2: saved 復元で FUN_00424eb0() が null を返した場合、正典は null へ FUN_008264c0 を呼ぶ UB。下書き seam は root_after 等の結果フィールドで供給されるため再現しない。
- H3: モデルパスが null (FUN_004f2df0 が null を返す) の場合、正典は strrchr(null) の UB。seam の model は String で null を表現できない。
- H4: シーケンス無し分岐で GetSequenceAt(0) が null の場合、正典は SetOffset で null 書込み UB。後継でも seq0 が無い場合は play を記録しない (mgr_play0 / flag8 の呼出列自体は正典どおり記録)。
- H5: FUN_004f5730() の文字列が 260 バイト以上の場合の strcpy_s 失敗挙動は再現しない (seam は文字列長を制限しない)。
