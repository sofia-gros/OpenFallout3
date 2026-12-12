# RA-223 独立再照合 — f3blk_004e0000_o2.cpp 行 004eef20 (dispatch_item)

## 判定: PASS
- 開始: 2026-12-08 16:57 JST / 完了: 2026-12-08 17:0x JST
- 判定者: RA-223 (実装者 VV-219 と別。VV-189/VV-192/VV-219 の記録は主張として扱い、正典とバイナリで自己裏付け)
- バイナリ: ~/workspace/openfallout3/work/p3/Fallout3.exe md5 = cca1519163124089e768cfe336c416a5 (期待値と一致、自分で md5sum 確認)
- 最終形: ~/workspace/openfallout3/vv-219/crate (src/m09b.rs の dispatch_item)
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp ns_4eef20 (行46290–46521、自分で切り出し、プリアンブル含む構造定義まで読了)
- バイナリ: objdump で 0x004eef20–0x004eef82 を自分で逆アセンブル。正典とバイナリの食い違いなし (バイナリ優先の出番なし)

## 正典トレース (ns_4eef20)
- GetCurrentTarget(): `this == DAT_tls.owner24c` なら `DAT_tls.target248` を返し、そうでなければ GetTarget() を呼ぶ。
- GetTarget(): `inner` があれば `inner->target`、無ければ 0。
- 本体: GetCurrentTarget() が真 → item が無ければ `item = unk40.FUN_0040c2e0()` → item があれば `item->FUN_0048f530(this)`。偽 → item があれば `unk40.FUN_00411a50(item)`。

## バイナリトレース (0x004eef20, __thiscall, ret 4)
- 0x4eef20: TLS index [0x01179af4] + fs:[0x2c] で TLS ブロック取得。`cmp esi(this), [eax+0x24c]` / jne 0x4eef42。
  - 一致時: `mov eax, [eax+0x248]` (target248) → 0x4eef50 へ。GetTarget 本体は実行されない。
  - 不一致時 (0x4eef42, GetTarget のインライン展開): `mov eax,[esi+0x5c]` (inner) / test / je で 0、`mov eax,[eax+0x14]` (inner->target)。この位置で1回だけ。
- 0x4eef50: `test eax,eax` (has_target)。引数 item は [esp+0x8]。
  - has_target かつ item!=0 → そのまま送出へ (0x40c2e0 は呼ばれない)。
  - has_target かつ item==0 → `lea ecx,[esi+0x40]` / `call 0x40c2e0` (この位置で1回だけ) → 結果 0 なら ret、非0 なら送出へ。
  - 送出 (0x4eef68): `push esi` (owner=this を引数) / `mov ecx,eax` (item を this) / `call 0x48f530`。
  - has_target でない (0x4eef74): item==0 なら ret、item!=0 なら `push eax` (item) / `lea ecx,[esi+0x40]` / `call 0x411a50`。0x40c2e0 は呼ばれない。
- 定数/符号性: この関数に .rdata 定数参照は無く、jg/ja 等の符号付き・なし比較も無い。全比較はポインタの null/一致 (test/cmp + je/jne)。即値は構造体オフセット 0x248/0x24c/0x5c/0x14/0x40 のみで、正典の宣言 (ThreadData: unk244 の次が target248→0x248、owner24c→0x24c / Owner: unk40@0x40 の後 unk44..unk58 を経て inner@0x5c / Inner: 5 int の後 target@0x14) と全て一致。

## 差異2件の裏付け (いずれも VV-219 の主張どおり実在し、修正形で解消)
1. GetTarget の snapshot 化: 正典/バイナリでは TLS 所有者一致時に GetTarget 本体 (inner 読取) は評価されず、不一致時にだけその位置で1回評価される。最終形は `if inp.tls_owner { inp.tls_target } else { get_target() }` で、seam は不一致分岐でのみ1回呼ばれる。一致。
2. リスト現在アイテム (0x40c2e0) の snapshot 化: 正典/バイナリでは「ターゲット有り かつ item 無し」のときだけ、その位置で1回呼ばれる (item 有り時・ターゲット無し時は呼ばれない)。最終形は `match item { Some => そのまま, None => list_current() }` を has_target 分岐内でのみ実行。一致。

## 一致要素の自己確認 (VV-219 が一致と主張した要素)
- TLS テーブル比較 (+0x24c) と +0x248 の返却: バイナリ・正典・最終形 (tls_owner/tls_target) 全て一致。
- inner 経由のターゲット取得 (+0x5c → +0x14、null 時 0): バイナリ・正典一致。最終形では get_target seam の bool 戻り (非null⇔true) として抽象化され、呼出条件・回数・位置は一致。
- 送出 0x48f530: 呼出先、引数 (ecx=item、スタック引数=owner this)、順序 (item 確定後) 一致。最終形の `item_call:{it}` に対応。
- キュー投入 0x411a50: 呼出先、引数 (ecx=this+0x40 の unk40、スタック引数=item)、条件 (ターゲット無し かつ item 有り) 一致。最終形の `list_add:{it}` に対応。
- 分岐構造・GetCurrentTarget の1回評価 (結果を保持して分岐): 最終形は has_target を1回評価し保持。一致。
- 入力構造体から inner_target/list_item が除去され seam 化された点も確認 (TargetInput は tls_owner/tls_target のみ)。

## テスト再実行 (自分で実測、ログは ra-223/ 配下)
- 修正形: flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR で `cargo test` → **6 passed / 0 failed** (test_fixed_rerun.log)。VV-219 の主張と一致。
- 自作 mutant (ra-223/mutant、スクラッチ側コピーのみ改変: 入口で get_target/list_current を無条件評価する旧 snapshot 形) → **3 passed / 3 failed** (失敗は tls_owner_skips_get_target_and_uses_tls_target / no_target_queues_item_without_list_call / no_target_and_no_item_does_nothing、test_mutant_rerun.log)。弁別性を確認。VV-219 の mutant 主張 (3/3) と一致。
- target ディレクトリは終了後に削除済み。台帳フリップなし、PC 未接触。

## 訂正事項
- 過去レーンの根拠記述に誤りは見つからなかった (訂正なし)。なお本関数のバイナリでは GetTarget は独立呼出ではなくインライン展開だが、意味トレース (評価条件・回数・位置) は正典の関数形と同一であり、差異には当たらない。
