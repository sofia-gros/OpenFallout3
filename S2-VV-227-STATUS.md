# VV-227 STATUS
- Target: f3blk_004e0000_o2.cpp row 004ed420, draft m05.rs::update_ref
- Binary md5 verified: cca1519163124089e768cfe336c416a5 MATCH
- Stage: investigation started 2026-12-08 16:46 JST

## 段階1 正典切り出し（完了）
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、@f3 0x004ed420 区間。関数本体 Ref::FUN_004ed420 は約60行。プリアンブル読了: GetRec は __forceinline（TLS 一致時は TLS 側 rec、他は holder(unk5C)->rec(+0x14)）、Form::IsX は仮想 (vtable+0x154)、HasAI 仮想 (+0x100)、Do240 仮想 (+0x240)、Update1C4 仮想 (+0x1c4)、List40::FUN_0040e010 / FUN_0040cdd0、Upd{t=0.0f, 全 bool false}。
- バイナリ裏付け (objdump 0x004ed420-0x004ed612): 正典と一致、食い違いなし。
  - IsX: [esi+0x1c] 読取→vtable+0x154 呼出→[esi+0x1c] 再読→cmpb [eax+4],0x1e (typeID は +4、等値比較 je)。
  - GetRec inline は3回展開: ゲート(4ed44e)、第2ブロック条件(4ed532)、FUN_008264c0 の this 取得(4ed55a)。
  - ゲート短絡: rec 非null 時は testl flags,0x80000 で je なら mgr 呼出 (call 0x4298f0) をスキップ。
  - HasAI は2回 (4ed4bc 第1ブロック / 4ed59f 第2ブロック、結果は bl に保持し両分岐で再利用 = ai 変数化と一致)。
  - 定数: 0x80000, bit5 (shr 5), bit11 (shr 0xb), flags244 (shr 1), 0x1000 (push, FUN_00518df0), key=unk3C(+0x3c) で FUN_00433c10(key,0,1) → FUN_00428e90。
  - else 分岐: FUN_0040cdd0 (call 0x40cdd0) の eax を test し非0で Update1C4 へ tail jmp。

## 段階2 差異（全て snapshot 化）
- D1 IsX: 下書き form_is_x 入力。呼出位置・短絡 (form 無し/IsX 偽で typeID を読まない) と IsX 後の unk1C 再読+typeID 読取が消失。
- D2 GetRec: 下書き has_rec 入力。3回評価が1値に畳み込み。評価間で rec が変わる場合を表現不能。
- D3 FUN_004298f0 (mgr 述語): 下書き mgr_pred 入力。ゲート第1節が偽のとき呼ばれない短絡も消失。
- D4 HasAI: 下書き has_ai 入力。2回評価 (第1ブロック内 / 第2ブロック冒頭で変数化) が1値に畳み込み。
- D5 FUN_0040cdd0: 下書き list_nonempty 入力。第2ブロック else でのみ呼ばれる int 戻り呼出が消失。
- 一致要素: イベント列と順序 (do240/tbl_f2d0/mgr_28e90_key, collect1/collect2:4096, rec_update/717b40/list_e010/update1c4/6f6d20/70a7a0)、flags ビット演算 (u32 論理シフト = 正典 (unsigned char)(flags>>n)&1 と等価)、mgr244 bit1 の読取位置、0x1000、Upd ゼロ初期化 (rec_update イベントに内包)。

## 段階3 後継修正（完了）
- 後継: ~/workspace/openfallout3/vv-227/crate（最小クレート、自分で書き起こし。差分は m05.rs の update_ref と新規テスト t05 のみ。他関数は下書きと同一。下書きツリー無編集、台帳フリップなし、PC 未接触。）
- 修正: UpdateRefCalls トレイトを新設し、is_x / form_type_id（IsX 後の再読）/ get_rec / mgr_blocks / has_ai / list_len を正典位置で呼ぶ。UpdateRefState から snapshot 入力 form_is_x/form_type/has_rec/mgr_pred/has_ai/list_nonempty を除去（form_present/flags/mgr244_bit1 はフィールド読取として残置）。
- get_rec はゲート・第2ブロック条件・rec_update 直前の3回、has_ai は最大2回、list_len は else 分岐のみ、mgr_blocks はゲート第1節が真のときのみ、form_type_id は is_x 真のときのみ呼ばれる（短絡を && 連鎖で再現）。

## 段階4 テスト実測（完了、flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み）
- 修正形: cargo test → 21 passed / 0 failed（実ログ test-fixed.log で計数。内訳: 既存 ebb30/f2280/f2340 の 9件 + ed420 新規12件）。
- mutant（scratch/ 配下のコピーのみ、成果物ツリーには未適用）:
  - mutA get_rec を1回キャッシュ化 → 17 passed / 4 failed (ed420_ai_path, ed420_rec_appears_between_evaluations, ed420_rec_present_gate_short_circuits_mgr, ed420_skip_by_form)
  - mutB has_ai を1回キャッシュ化 → 19 passed / 2 failed (ed420_rec_appears_between_evaluations, ed420_rec_with_ai)
  - mutC is_x 呼出を除去 → 19 passed / 2 failed (ed420_is_x_false_never_reads_type, ed420_skip_by_form)
  - mutD list_len を呼ばない → 19 passed / 2 failed (ed420_no_rec_list_nonempty_updates, ed420_skip_by_form)
  - いずれも弁別性あり。
- hold: なし。再照合は別 RA レーン担当。
