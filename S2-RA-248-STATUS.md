# S2-RA-248 STATUS (f3blk_004e0000_o2.cpp, VV-239 修正6行の独立再照合 / 判定者≠実装者)

- 開始: 2026-12-08 17:18 JST
- 対象: VV-239 が修正した6行 (004ed2c0 / 004ef030 / 004ef3e0 / 004ef470 / 004ef8f0 / 004f1750)。実装者の主張は信用せず、正典本文とバイナリ逆アセンブルで自測。
- 正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp (自分で該当セグメントを抽出・通読)
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe、課題指定値と一致)。objdump 逆アセンブルのみ (バイナリ実行なし)。
- 台帳フリップなし。PC 未使用。鍵素材未接触。/tmp 不使用。

## 実行リスク停止の記録 (本レーン)
- 冒頭で vv-192/crate と vv-239/crate のツリー一覧を取得した exec 結果が実行リスクチェックでフラグされた。
- そのため本レーンでは両ツリーのコピー・ビルド・テスト・git 操作・mutant 適用を行わない。実施したのは実行を伴わないテキスト閲覧 (muse.read / grep) とバイナリの逆アセンブルのみ。
- 影響: 「テスト再実行」と「mutant 探査」は本レーンでは未実施 (下記)。判定6行は正典+バイナリ+成果物テキストの自測で完結させた。再実行が必要なら、フラグ対象ツリーのビルド/テストに対する明示承認のうえで別途実施のこと。

## 判定: PASS 6 / MISMATCH 0

1. 004ed2c0 link_child (vv-239 m05.rs) — PASS
   - 正典 L10986: `child && parent && parent != DAT_0107a104 && !child->FUN_004eb8f0() && !child->IsLocked()` — IsLocked は eb8f0 が false の後の && 連鎖内でのみ評価。
   - バイナリ自測: call 0x4eb8f0 @4ed2dc → test al/jne 退出 @4ed2e1-4ed2e3 → 仮想呼出 call edx @4ed2ef → test al/jne 退出。順序と短絡を確認。
   - 成果物: `child_present && parent_present && !parent_is_global && !child_excluded() && !child_locked()` — Rust の && は左から短絡するため child_locked() は !child_excluded() の後でのみ評価される。正典一致。

2. 004ef030 count_caps (vv-239 m03.rs) — PASS
   - 正典 L14383-14388: container 分岐内で `changes = FUN_0047e090(this)` → `caps = FUN_00455190(0xF)` の順。count は `changes->FUN_0047e4f0(caps)` (caps があるときのみ)、entries の IsEmpty 判定は同一 changes に対して無条件に評価。
   - バイナリ自測: call 0x47e090 @4ef05c → 戻り eax を `mov esi,eax` @4ef063 で保持 → call 0x455190 @4ef065 (push 0xf @4ef061) → count 呼出 0x47e4f0 は `mov ecx,esi` @4ef072 で同一 changes を this に使用 → entries は `mov esi,[esi]` @4ef07b 以降で同一オブジェクトを辿る。同一性を確認。
   - 成果物: `get_changes` seam が container 分岐内に実在し、その戻りトークン `changes` が `count_for_caps(changes)` と `entries_empty(changes)` の両方へ渡る。caps 無しでも entries 判定が走る構造も正典どおり。一致。

3. 004ef3e0 set_controller_values (vv-239 refops.rs) — PASS
   - 正典 L44893 (1行): own controller 鎖を書く → `extra = object->FUN_00826590(5)` → extra 鎖を書く → `c = object->children()` → `for i in 0..count` の順に再帰。
   - バイナリ自測: own 鎖ループ (@4ef3f4-4ef400) の後に push 0x5 @4ef402 → call 0x826590 @4ef408。extra 鎖ループの後に children 仮想呼出 call edx @4ef430。再帰 call 0x4ef3e0 @4ef455。位置を確認。
   - 成果物: own 書込の後に `get_extra_chain(5)`、extra 書込の後に `get_children()` を呼び、返った Vec の順序どおりに child_recurse へ渡す。一致。

4. 004ef470 action_for case 0x2b (vv-239 m05b.rs) — PASS
   - 正典 L33329 付近 (case 0x2b ブロック): `Actor* actor = 0; if (IsActor()) actor = (Actor*)this;` の後に `Vfn22C(0)` 評価 — 0x16/0x2a と同形に IsActor が再評価される。
   - 成果物: 0x2b 分岐冒頭で `let _actor = is_actor();` を評価してから `vfn22c()` を呼ぶ (束縛が未使用でも呼出自体は実行される)。冒頭の入口判定でも is_actor は呼ばれるため、この行で2回目になる。正典一致。
   - 注: バイナリ側の switch 個別 case への IsActor 帰属は逆アセンブルだけでは切り分けが困難なため、本行の判定根拠は正典本文+成果物テキスト (課題の自測点4はこの再評価の有無が対象)。

5. 004ef8f0 compute_result (vv-239 m05b.rs) — PASS
   - 正典: L12087 で `bool FUN_004ec800(...)` と宣言、格納先は構造体の `bool result`、L12105 で `result = FUN_004ec800(n, a, true, true)`。
   - バイナリ自測 (VV-239 の根拠を自分でも確認): call 0x4ec800 @4ef934 → `mov BYTE PTR [esi+0x24],al` @4ef93c — 戻りは al のバイト格納、すなわち bool。
   - 成果物: `call_compute: impl FnMut() -> bool`、戻り `Option<bool>`。Some(false) と None が区別できる形で、正典の bool 格納と一致。

6. 004f1750 ref_check case 8/9 (vv-239 m06.rs) — PASS
   - 正典 L19403-19404: `(void*)cell != 0 && (void*)sub.v00() == (void*)cell` — 短絡で cell が null なら v00 は呼ばれない。
   - バイナリ自測: cell 結果を ebp に保持し `test ebp,ebp` @4f17a2 → `je` 退出 @4f17a4、その後にのみ v00 呼出 call eax @4f17ae。確認。
   - 成果物: `get_sub_obj()` は `if let Some(cell_id) = lookup_cell()` の内側でのみ呼ばれる。default 分岐の無条件呼出は正典どおり維持。一致。

## 7. RA-216 PASS 47行への変更混入チェック — 収録範囲レベルでは混入なし (vv-192 とのファイル差分は未実施)
- vv-239/crate/src/lib.rs は対象5モジュール (m03 / m05 / m05b / m06 / refops) のみを宣言し、全5ファイルを全文通読した結果、収録関数は対象6行の関数だけ (link_child / count_caps / set_controller_values / action_for / compute_result / ref_check)。47行の関数は vv-239 クレート内に存在しないため、このクレート経由で47行へ変更が混入する余地はない。
- ただし課題指定の「vv-192/crate の該当ファイルとの差分」そのものは、上記実行リスク停止のため未実施。差分確認が必要なら承認のうえで別途。

## テスト再実行 / mutant 探査 — 本レーンでは未実施 (実行リスク停止のため)
- 自分で実行したテスト件数: 0件 (実行していないので他者の数字を自分の実測として報告しない)。
- 参考として成果物側の記録をテキストで読んだ範囲: vv-239/test-fixed.log には tests/t239.rs 21件全 ok の実行ログがあり、t239.rs 本文を通読したところ6行それぞれに弁別テストが実在する (locked の短絡 / トークン 77・42 の同一性 / kind 引数 5 と呼出順 / 0x2b で is_actor 呼出回数 2 / Some(false) と None の区別 / cell 無しで sub 無呼出)。これは VV-239 のログの閲覧確認であって、本レーンの再実行ではない。
- mutant 探査: 未実施 (mutant は成果物コードのコピー+ビルドを伴うため停止対象)。VV-239 の mutant-summary 等の自己申告は本レーンでは裏付けていない。

## 過去レーン記録への訂正
- VV-238 の 004ef030 正典行番号 (L14371-14378) はずれている。実際の取得箇所は L14383 (`changes = FUN_0047e090(this)`) 〜 L14388、関数開始は L14364。内容 (呼出順・同一性) の指摘自体は正しく、実質訂正ではない。
- RA-216 / VV-239 の6件の指摘内容そのものへの訂正はなし。本レーンの自測でも6件全て実在した相違であり、VV-239 の修正は6件全て正典+バイナリに一致する。
