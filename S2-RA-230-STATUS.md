# S2-RA-230 STATUS — 判定: PASS
対象: f3blk_004e0000_o2.cpp 行 004ed420 (m05.rs::update_ref)、VV-227 修正の独立再照合。判定者≠実装者。

## バイナリ
- md5 自分で確認: cca1519163124089e768cfe336c416a5 = 期待値一致 (15038976 bytes)。
- objdump 0x004ed420–0x004ed612 を自分で読了。正典との食い違いなし (バイナリ優先の出番なし)。

## 正典 (自分で切り出し: f3blk_004e0000_o2.cpp 40810–41190 付近、プリアンブル含む)
- GetRec は __forceinline: TLS 一致時 tdata.rec (+0x248)、obj は +0x24c、不一致時 holder unk5C->rec (+0x14)。
- skip: f=unk1C; f && f->IsX() && unk1C(再読) && unk1C->typeID != 0x1e。typeID は Form の unsigned char (+4)。
- ゲート: (!GetRec() || flags&0x80000) && !FUN_004298f0(this) && !((uchar)(flags>>5)&1) && !skip。
- bit11 偽: HasAI なら Do240+FUN_0078f2d0、その後 key=unk3C で FUN_00433c10(key,0,1)→FUN_00428e90。bit11 真: !((uchar)(mgr->flags244>>1)&1) なら FUN_005166a0 / FUN_00518df0(...,0x1000)。
- 第2ブロック: GetRec() 真なら Upd ゼロ初期化 (t=0.0f, a–e=false) 後 GetRec()->FUN_008264c0(&u)、bool ai=HasAI() を変数化し両分岐で再利用。偽なら else if unk40.FUN_0040cdd0() で Update1C4。

## バイナリ裏付け (即値・符号性含む)
- 0x4ed428: mov 0x1c(%esi); test/je。IsX は vtable+0x154 間接呼出、test %al/je (短絡)。
- 0x4ed43f: unk1C 再読 mov 0x1c(%esi)、test、cmpb $0x1e,0x4(%eax) — typeID は +4 のバイト等値比較 (符号性無関係、宣言 unsigned char と整合)。
- GetRec 展開1 (0x4ed44e–47b): rec 無し→0x4ed48c へ、rec 有り時は testl $0x80000,0x8(%esi) で不成立なら 0x4ed532 へ直行 = FUN_004298f0 (call 0x4298f0, ecx=[0x106ca70]) は呼ばれない (D3 短絡をバイナリで確認)。
- bit5: shr $0x5 (論理) + test $1,%dl。bit11: shr $0xb + test $1,%al。どちらも論理シフトで Rust u32>> と等価。
- bit11 真側 0x4ed505: [0x1079858]+0x244 を shr $1 + test $1 (mgr244 bit1 読取位置は第1ブロック内 else 節のみ)。collect 側 push $0x1000 → call 0x518df0。
- GetRec 展開2 (0x4ed532–552)、展開3 (0x4ed55a–593、FUN_008264c0 call 0x4ed59a の this 取得; TLS ポインタの一部は再利用されるが holder/rec 経路は再評価される)。計3展開を確認。
- Upd ゼロ化: fldz/fstps (t) + movb $0 ×5 (a–e)。
- HasAI 展開 (第2ブロック): vcall +0x100 (0x4ed5a9) → mov %al,%bl で変数化、test %bl を 0x4ed5ad と 0x4ed5cd の2箇所で再利用。順序も 717b40→e010→Update1C4(vcall +0x1c4)→6f6d20/70a7a0 or e010 で正典通り。
- else 節 0x4ed5f6: call 0x40cdd0 は第2ブロック else でのみ出現、test %eax,%eax / je (int 戻りのゼロ判定、jg/ja の順序比較は関数内に存在しない)。

## 差異5件の判定 (全て VV-227 主張通りで、最終形で解消を確認)
- D1 IsX: 最終形 `form_present && is_x() && form_present(再読) && form_type_id() != 0x1e` — 位置・短絡・再読・+4 読取 (トレイト越し) 全て正典/バイナリ通り。
- D2 GetRec: get_rec() を ゲート/第2条件/更新呼出直前 の3回、正典位置で呼ぶ。評価間で変わるケースもテストで再現。
- D3 mgr 述語: && 鎖の第2節に配置され、第1節が偽なら呼ばれない。
- D4 HasAI: 第1ブロック内1回 + 第2ブロックで `let ai = has_ai()` 変数化して両分岐再利用 = 最大2回評価、正典通り。
- D5 リスト取得: else if list_len() != 0 でのみ呼ぶ。i32 戻り・ゼロ判定は正典 int / バイナリ test %eax と一致。
- 一致要素も再確認: イベント列と順序、flags ビット演算 (u32 論理シフト = (uchar)(flags>>n)&1 と &1 で等価)、mgr244 bit1 の位置、0x1000 (=collect2:4096)、Upd ゼロ初期化、0x80000、定数 0x1e。

## diff 範囲 (自分で diff: 下書き = vv-192/crate/reatk-b1-e0000d の m05.rs / t05 と比較)
- m05.rs のコード差分は update_ref 本体・UpdateRefCalls トレイト新設・UpdateRefState の snapshot 6フィールド (form_is_x, form_type, has_rec, mgr_pred, has_ai, list_nonempty) 除去のみ。他関数 (set_scale/write_report/read_report) のコードは同一。
- 訂正 (判定に影響なし): 他関数の doc コメントは英→日に翻訳されており「他関数は下書きと同一」はコメント文面までは厳密には成り立たない。コード同一は確認済み。
- テスト: t05 は下書き14件→21件 (ebb30 4 + f2280 2 + f2340 3 = 9件は無変更、ed420 は 5件書換+7件追加 = 12件)。VV-227 の「既存9+新規12」はこの内訳と整合。

## テスト再実行 (自分の実測、flock + CARGO_BUILD_JOBS=2 + 専用 target、終了後削除済み)
- 修正形: 21 passed / 0 failed (ra-230/test-fixed.log)。
- 自作 mutant (ra-230 スクラッチコピーのみ、全て弁別失敗を確認):
  - mutA GetRec 3回目を畳み込み → 19 passed / 2 failed (rec_appears_between_evaluations, rec_present_gate_short_circuits_mgr)
  - mutB mgr 述語を無条件先行評価 → 19/2 failed (skip_by_form, rec_present_gate_short_circuits_mgr)
  - mutC 第2ブロック has_ai を変数化せず2回評価 → 18/3 failed
  - mutD type 読取を IsX より先行 → 19/2 failed (is_x_false_never_reads_type, skip_by_form)
- 判定根拠は要素トレース (正典+バイナリ) に置き、テスト全緑は補助証拠に留める。

## 判定: PASS
- 台帳フリップなし、PC 未接触、鍵素材未接触。
