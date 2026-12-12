# S2-RA-225 状態 — 独立再照合 004ef9b0 (f3blk_004e0000_o2.cpp)

- 開始: 2026-12-08 16:58 JST / レーン RA-225（判定者≠実装者 VV-222）
- バイナリ md5 自測: cca1519163124089e768cfe336c416a5（指定値と一致）`~/workspace/openfallout3/work/p3/Fallout3.exe`
- 正典: 自分で sed 43069-43217 行を切り出し（ra-225/canon_self.txt）、VV-222 の canon_004ef9b0.txt と diff 一致（149行）
- バイナリ逆アセンブル: ra-225/disasm.txt（0x004ef9b0–0x004efb2d）

## 要素トレース（バイナリ主、正典併記）— 済
- GetFirstPos 内蔵 (0x4ef9b0): hashSize=[0xf50140]、i=0 から table=[0xf50144][i] を走査、比較は jb/jbe（符号なし）。正典 unsigned int と一致。
- GetNext 内蔵 (0x4ef9f4): item+0=next, +4=key(esi), +8=val(ebx,[esp+0x14]へ保存)。next 有→pos=next。本体前に前進。正典通り。
  チェーン切れ→ KeyToHashIndex 仮想呼出（map vtable+4、引数 key=esi、this=0xf5013c）、++i から table 走査、比較 jae/jb（符号なし）、無ければ pos=0。
- key/val ガード (0x4efa46/4efa4e): GetNext 後 test esi / test ebx 個別、零なら次組（pos 前進済）。
- Call1D0 (vtable+0x1d0) 出現5箇所: #1 0x4efa60 判定(je→lookupへ) / #2 0x4efa8f 比較 cmp edi,[eax+0x18] / #3 0x4efaaf o1=[eax+0x18] / #4 0x4efac6 e8引数(push eax) / #5 0x4efae4 dc引数(push eax)。最大5回再評価を確認。
- 0x004d5230 (0x4efa69, this=key->[+0x3c]): #1成功時のみ。戻り零→edi(v)=0、非零→[eax+0xa0]→[+0x10]。正典 y ? y->unkA0->unk10 : 0 と一致。
- 0x004da900 (0x4efa9a, this=key->[+0x3c], 引数 push ebx=val): skip判定後。戻り ebp 零→次組。
- e8 (0x4efacd): 受け手 ecx=ebx=o1(#3のunk18)、vtable+0xe8、引数=#4戻り自体。dc (0x4efaeb): 受け手 ecx=ebp(検索結果)、vtable+0xdc、引数=#5戻り自体と定数1(push 0x1)。
- kind (0x4efaf4/0x4efafc): val->[+0x1c] を [0x107164c] と比較、一致すれば第2を読まず (je)、不一致時のみ [0x1071654] と比較。組ごとに再読。両アドレスは .data の BSS 域（raw 終端 VA 0x106c800 < 0x107164c、仮想終端 0x117b79c 内）＝ファイルバイト無し・実行時値を確認。key!=val (cmp esi,ecx) 時のみ 0x0040d9a0 (this=key+0x40, 引数 val)。
- 終端 (0x4efb20): ループ終了後・空マップ時とも無条件に ecx=map で 0x006bd950 へ jmp（map_clear）。

## テスト再実行 — 済（実ログ ra-225/test-rerun.log）
- 修正形を自分で再実行 (flock -w 1800 ~/workspace/.cargo-build.lock, CARGO_BUILD_JOBS=2, 専用 CARGO_TARGET_DIR=ra-225/target-225、終了後削除済): **19 passed / 0 failed**。VV-222 の主張と一致。
- 独自 mutant（ra-225/ スクラッチコピーのみ）:
  - mutX1: #4/#5 を #3 の戻りで代用 (e8/dc 引数の snapshot 化) → 16 passed / **3 failed** (full_path, kind_reread, null_first)。D2/D5 の再評価を弁別。
  - mutX2: kind_b を無条件に読む (短絡 OR 除去) → 16 passed / **3 failed** (full_path, kind_reread, no_link)。D6 の短絡を弁別。
- 判定根拠はテストではなく下記要素トレースに置く。

## D1〜D8 の照合結果（最終形 vv-222/crate/src/reatk_b1_e0000c/m04.rs sweep_map）
- D1 一致: get_first_pos はバケット 0..hash_size (u32) 符号なし順に最初の非空を返す。get_next は key/val 取得後に位置を前進（チェーン→next、切れ→hash_index(key)+1 から符号なし順に次バケット、無ければ None）。バイナリの jb/jae と正典 unsigned int 宣言の両方で符号なしを確認。KeyToHashIndex 仮想呼出はチェーンが切れた時のみ — 最終形・バイナリ・正典一致。
- D2 一致: Call1D0 は最大5回、各回が独立再評価。#1 判定 / #2 比較 (v vs #2.unk18) / #3 o1 取得 / #4 e8 引数 / #5 dc 引数。最終形は5回とも env.call1d0 を正典位置で呼ぶ。
- D3 一致: get_y は #1 成功時のみ呼出。y 有→a0_unk10、y 無→0 (バイナリ 0x4efa70 je→edi=0)。
- D4 一致: lookup は skip 判定後に (key, val) で呼出、None→continue (バイナリ push ebx=val, ebp 零→次組)。
- D5 一致: e8 受け手 = #3 の unk18 (o1)、引数 = #4 戻り自体。dc 受け手 = 検索結果 ebp、引数 = #5 戻り自体 + 定数 1。最終形 call_e8(o1, res4) / call_dc(ebp, res5, 1) と一致。
- D6 一致: kind_a/kind_b は組ごとに seam 経由で再読され、Rust の || 短絡で一致時は kind_b を読まない。対象アドレス 0x107164c/0x1071654 が .data の BSS 域（ファイルバイト無し）であることをセクション表から自分で確認 — 静的値ではなく実行時値として扱う形が正しい。
- D7 一致: GetNext 後に key/val を個別に null 判定し、どちらか欠ければ次組（位置は前進済）。バイナリ test esi/test ebx 個別判定と一致。
- D8 一致: ループ後 (空マップ含む) 無条件に map_clear。バイナリは 0x4efb20 から 0x006bd950 へ tail jmp。

## UB モデル化の判定 — 妥当
- #2 の ->unk18: #1 が非 null でも再評価の #2 は null になり得る。その場合バイナリは [0+0x18] を読む (0x4efa91 cmp edi,[eax+0x18], eax=0) ＝未定義動作経路で定義済みトレースは存在しない。#3 も同様 (0x4efab1 mov ebx,[eax+0x18])。
- 0 モデル化は定義済み経路に影響しない: 定義済み経路では #2/#3 は非 null でなければならず、その場合 res_unk18 は実値を返しトレースは同一。null 経路は一致対象外 (UB 除外の standing rule) で、hold ではなくモデル化明記で正しい。
- 補足: y->unkA0 が null の場合の ->unk10 も同種の UB だが、最終形では get_y seam の内部 (YInfo が解決済み a0_unk10 を運ぶ) に閉じており、sweep 本体のトレースには現れない。差異とはしない。

## 訂正（判定とは別）
- VV-222 STATUS の「ef9b0 新規9件」は実測 10 件の誤り (traversal/empty/matching_inner/y_none/full_path/null_first/lookup_none/no_link/kind_reread/null_key_or_val)。総数 19 passed は正しい。判定に影響なし。
- VV-222 の mutant A〜D の計数は同レーン主張として扱い、本レーンでは独自 mutant X1/X2 で弁別性を独立に確認した。

## 判定 — **PASS**
- 全要素 (走査順序・前進位置、Call1D0 最大5回の再評価と各回の使われ方、呼出位置・引数・短絡、戻り値、kind 大域値の BSS 性と組ごと再読＋短絡、符号なし比較) が正典本文とバイナリの両方と一致。バイナリと正典の食い違いは無かった。
- 台帳フリップなし、PC 未接触、鍵素材未接触。作業物: ~/workspace/openfallout3/ra-225/ (canon_self.txt, disasm.txt, test-rerun.log, test-mutX1.log, test-mutX2.log, mutX1/, mutX2/)、target は全て削除済。

