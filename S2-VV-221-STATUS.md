# S2-VV-221 STATUS

- 対象: f3blk_004e0000_o2.cpp 行 004ef680 = Walker::FUN_004ef680(Obj3D* object, bool stop)
  - 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp
    本体 54776–54819 行、プリアンブル（n4ef680 名前空間: Ptr/SoundExtra/Obj3D 等）54656–54775 行
  - 下書き: vm-drafts/reatk-b1-e0000c/crates/fo3_gamebryo_core/src/reatk_b1_e0000c/m04.rs::walk_sounds（実在確認済み）
- バイナリ md5: cca1519163124089e768cfe336c416a5（一致、自分で確認）
- バイナリ実地確認（objdump 0x004ef680–0x004ef8e0）: 正典本文と一致。
  - null 検査 → GetAppCulled inline（testb $1, +0x30）→ GetRTTI 仮想（vtable+8）+ RTTI 走査（cmp $0x116d6ec、base は +4）
  - GetValue inline（+0xb0）→ FUN_0043c570(this=[0x0106cdcc]) → record null / record+0x54 の sound null で打ち切り
  - FUN_00824a50(object, [0x010701b0]) → 非 null なら InterlockedIncrement（Ptr 構築）
  - stop 分岐: FUN_00824b10 → handle(=extra+0xc) の FUN_00bd0140 → FUN_00bd03b0
  - 生成分岐: alloc 0x18 バイト（FUN_0089eb90）+ ctor 0x4a38c0 → Ptr 代入 FUN_008e9650 →
    GetData 複写（rep movsl 9 語、sound+0x44、flags は +4）して FUN_00541960 を評価、
    非 0 なら GetData を再複写して FUN_00541960 を再評価し |2、0 なら 0x102 →
    GetFormID（sound+0xc）を再読して FUN_00bcfbb0(this=[0x011790c8]) → handle を extra->handle へ複写代入 →
    FUN_00bd0470(object) → 世界座標（+0x8c/0x90/0x94 を fld/fstp で素通し）FUN_00bd0290 → FUN_00bd00c0(false) → FUN_00824920(extra)
  - ブロック出口で Ptr デストラクタ FUN_00424aa0（全経路）
  - IsNode 仮想（vtable+0xc）→ node の childCount（+0xa6、unsigned short、jbe/jb の符号なし比較）を
    毎反復再読し、子配列（+0xa0）から GetAt、null 子はスキップ、再帰は (child, 現在の stop)

## 差異（下書き walk_sounds vs 正典/バイナリ）— VV-189 の mismatch を自分で裏付け
イベント列の大枠は一致するが、以下の呼出が入力値へ snapshot 化され、正典位置で呼ばれていない:
1. IsKindOf（RTTI 走査）が `is_sound: bool` 入力に snapshot 化。
2. FUN_0043c570（+ その引数 GetValue）が `record: Option<SoundRecord>` 入力に snapshot 化（呼出自体が無い）。
3. record->GetSound() が `has_sound: bool` に snapshot 化。正典は guard の他、生成分岐で GetData 評価ごとに
   2 回、GetFormID 取得で 1 回、計最大 4 回再呼出する（バイナリは毎回 +0x54 を再読）。
4. FUN_00824a50 が `extra_present: bool` に snapshot 化。あわせて Ptr<SoundExtra> の意味論
   （構築時 inc、代入 dec旧→格納→inc新・同値 no-op、ブロック出口 dec）が丸ごと欠落。
5. FUN_00541960 が `mapped_flags: i32` 入力に snapshot 化。正典は条件により 1 回または 2 回評価し、
   各評価の前に GetSound()->GetData().flags を再読する。下書きは「2回評価して同じ結果」と誤って注記。
6. IsNode（仮想）が `is_node: bool` に snapshot 化。GetArrayCount は正典では毎反復再読されるが
   下書きは Vec の長さで固定。GetAt の null 子も Vec<SoundNode> では表現不能（正典は null 子をスキップ）。
7. new SoundExtra の確保がイベント列に無い。正典では flags 評価より前に確保+Ptr 代入が起きる。
8. object の null 検査が表現不能（&SoundNode 参照渡し）。正典は入口で null を return。
- 差異なしと確認した点: GetAppCulled の inline 読取（culled 入力はフィールド読取の構造保存）、
  stop の伝播と再帰引数、stop/生成の分岐条件、各 handle 呼出の順序（0140→03b0、0470→0290→00c0→4920）、
  定数 0x102 と |2、座標の受け渡し順（x,y,z）。

## 修正方針
後継 m04.rs で walk_sounds を seam トレイト方式に書き換え、全呼出を正典位置で実行する。
他の関数（register_helper 等）は下書きのまま引き継ぐ（本行の対象外）。

## 修正内容（後継: vv-221/crate/reatk-b1-e0000c/crates/fo3_gamebryo_core/）
- src/reatk_b1_e0000c/m04.rs の walk_sounds 節だけを書き換え。他の関数は下書きのまま引き継ぎ。
  下書きツリーは無編集。スキャフォールド（lib.rs / mod.rs / Cargo.toml）は最小構成を自作。
- 新 walk_sounds は seam トレイト SoundWorld 経由で全呼出を正典位置で実行:
  - 入口 null 検査（Option<ObjId>）、app_culled（inline 読取）→ stop 更新
  - is_kind_of_sound → obj_value をキーに lookup_record → record_sound（guard）
  - get_extra を ExtraPtr で包む: 構築時 inc、ブロック出口で必ず dec
  - stop 分岐: remove_extra → handle_stop_first → handle_stop_second
  - 生成分岐: new_extra → ExtraPtr::assign（dec旧→格納→inc新、同値 no-op）→
    record_sound + sound_data_flags を評価ごとにやり直して map_sound_flags を
    1 回（結果 0 → 0x102）または 2 回（2 回目に |2）評価 →
    record_sound 再取得で sound_form_id → audio_create → handle_assign →
    handle_attach → world_translate → handle_set_position → handle_set_flag(false) →
    add_extra
  - is_node → while i < array_count(node)（毎反復再評価）で get_at、null 子スキップ、
    (child, 現在の stop) で再帰
- テスト: tests/reatk_b1_e0000c_t04.rs の ef680 節を seam 記録モックによる
  呼出列の完全一致テスト 10 件に置換（他関数の既存テストは維持）。
  ExtraPtr の意味論は m04.rs 内の単体テスト 3 件で検証。

## テスト実測（実ログから計数）
- 修正形（vv-221/test-fixed.log）: 単体 3 passed / 統合 19 passed / 失敗 0。
  実行は flock -w 1800 ~/workspace/.cargo-build.lock、CARGO_BUILD_JOBS=2、
  専用 CARGO_TARGET_DIR=~/workspace/openfallout3/vv-221/target（終了後削除済み）。
- mutant（scratch 側コピーのみ、成果物ツリーには未適用）:
  - A: map_sound_flags を 1 回評価に snapshot 化 → ef680_create_when_mapped_nonzero_evaluates_map_twice が FAILED（18 passed / 1 failed）
  - B: array_count をループ前に snapshot → ef680_culled_parent_stops_children_and_count_is_reread が FAILED（18 passed / 1 failed）
  - C: ExtraPtr の inc/dec を無効化 → ptr 単体テスト 3 件全て FAILED（cargo がそこで停止し統合側は未実行）
  - D: new_extra を flags 評価の後へ移動 → create 系 2 件 FAILED（17 passed / 2 failed）

## hold 残件
- なし。本行の差異は全て修正し、弁別テストで裏付けた。
  被呼出側（0x0043c570 等）の内部意味論は各関数の自レーン担当で、本行では seam 呼出として扱った。
- 台帳フリップはしていない。再照合は別 RA レーンの担当。
