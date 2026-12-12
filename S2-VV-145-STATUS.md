# S2-VV-145 STATUS — f3blk_006e0000_o2 MISMATCH 2行修正 (006fa160 / 006fdb80)

開始: 2026-12-08 09:03 JST / レーン: VV-145 (VV-143 の後継)
対象: RA-154 MISMATCH 2行。正典: f3_decomp/src/f3staging/f3blk_006e0000_o2.cpp
バイナリ: work/p3/Fallout3.exe md5 cca1519163124089e768cfe336c416a5 (自分で確認済)
作業コピー: vv-145/b-crate (vv-143/b-crate のコピー。対象2行は両方とも b-crate)

## 自分で確定した証拠 (正典テキスト + 自分の objdump、証拠ファイルは vv-145/dis_*.txt)
### 006fa160 末尾呼出列 (vv-145/dis_006fa160_tail.txt)
- 6fa2f0: ecx=[edi+0x60] (child), call [vtable+0x28] = child slot 10, 引数なし
- 6fa2fa: ecx=child, call [vtable+0x704] = child slot 449 (0x704/4), push edi (=this) → child->v449(this)
- 6fa308: call [this vtable+0x2f4] = owner slot 189, ecx=edi(this), push 1, push 0, push esi(pkg) → this->v189(pkg,0,1)
- 6fa319: ecx=[0x107a104], call 0x76dc50
- 正典テキストも同順序: child->v10(); child->v449(this); v189(pkg,0,1); global->FUN_0076dc50();
- 下書き apply_package (b-crate m09) の末尾は ChildCall(10)/ChildCall(189)/FinalCall の3件のみ → v449 欠落を確定。

### 006fdb80 (vv-145/dis_006fdb80_head.txt / dis_006fdb80_full.txt)
- 6fdbc8 call 0x564bf0 (response 取得) → 6fdbd3 call 0x765ee0 (ecx=this) → 6fdbdb call 0x4e9050 (ecx=this, push topic) → 6fdbe0-6fdbe6 で初めて response の null 判定 (cmp/je 終了)。両呼出は無条件・null判定前で確定。
- flag78 = [esi+0x78]: 関数全体で書込は 6fdd32 の `mov BYTE PTR [esi+0x78], bl` (bl=0) の1箇所のみで、名前分岐内 (bd00c0 の後、process 呼出の前)。初期化書込なし → 入力フィールド値が保持される。正典も unk78 フィールドで代入は名前分岐の `unk78 = false` のみ。
- 下書き play_sound_on_object (b-crate m10): Notify(0x765ee0)/Notify(0x4e9050) は Some(response) 内のみ、flag78 は true 固定 → 両差異を確定。

## 修正方針
- 006fa160: 末尾に ChildCall(449) を ChildCall(10) と ChildCall(189) の間へ挿入 (既存の ChildCall(slot) 抽象に一致)。
- 006fdb80: (a) Notify(0x765ee0)/Notify(0x4e9050) を response 判定の前へ移動。(b) flag78 を関数引数 (フィールド入力) にし、名前分岐でのみ false にする。
- 差分は対象2行の関数/テスト内に限定。PASS 行は不変。

## 修正内容 (vv-145/b-crate、vv-143 との diff は対象3ファイルのみ)
- m09.rs apply_package (006fa160): 末尾に ChildCall(449) を ChildCall(10) と ChildCall(189) の間に挿入。末尾は ChildCall(10)/ChildCall(449)/ChildCall(189)/FinalCall の4呼出・正典順序になった。
- m10.rs play_sound_on_object (006fdb80): (a) Notify(0x765ee0)/Notify(0x4e9050) を response 判定の前 (関数冒頭) へ移動し、None 経路でも両呼出が残る。(b) flag78 を引数 (フィールド入力) 化し `let mut flag78 = flag78;` に変更。名前分岐でのみ false になる従来の代入はそのまま。
- tests/trace_expectations.rs: 既存 vv_play_sound_order_and_flags の呼出を新シグネチャに更新し 0x765ee0<0x4e9050 の順序主張を追加。新規3件: vv_apply_package_tail_four_calls_in_order (末尾4呼出の順序)、vv_play_sound_none_still_calls_unconditional_pair (None で両呼出発生+flag78 保持、true/false 両入力)、vv_play_sound_flag78_preserved_without_name_branch (名前なし応答で flag78 保持)。

## テスト実測 (VM、flock -w 1800 直列化、CARGO_BUILD_JOBS=2、専用 target vv-145/target-b、実行後削除済)
- b-crate: ok 22 passed; 0 failed (vv-145/test-b-crate.log 自分で実読)。RA-154 時点の19件 + 新規3件 = 22件で一致。
- ※ テストの緑は一致の証拠としてではなく回帰確認としてのみ報告する。判定根拠は上記の正典+バイナリ照合。

## 進捗
- [x] 証拠確定 (上記)
- [x] コード修正
- [x] テスト追加/更新 + VM 実測
完了: 2026-12-08。台帳フリップなし。PC 未接触。元ツリー (vv-143) 無編集。
