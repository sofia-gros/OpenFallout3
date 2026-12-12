# S2-RA-191 STATUS — 独立再照合 f3blk_00420000_o2.cpp 3行 (00435310 / 004365d0 / 0043ec60)

開始: 2026-12-08 13:21 JST
判定者: RA-191（実装者 VV-166/VV-177 とは別人）

## 段階
- [x] 1. バイナリ md5 確認 — cca1519163124089e768cfe336c416a5 一致（work/p3/Fallout3.exe）
- [x] 2. vv-166 → vv-177 diff 確認 — 変更は src/c.rs（00435310・004365d0 の2関数）、src/e.rs（0043ec60 の sort_entries＋SortSeams）、tests/t1.rs・t2.rs のみ。他ファイル不変＝RA-181 PASS 43行は不変。共通シーム delete_this(obj,true) の他行使用（a.rs×2、d.rs×1、e.rs 別関数×1）も不変
- [x] 3. 正典本文読解（3行）— f3blk_00420000_o2.cpp: 00435310 @11489、004365d0 @21547、0043ec60 @41594
- [x] 4. バイナリ逆アセンブル検証（3行、要素単位）— 下記記録参照
- [x] 5. 004365d0 独立モデル突合 — 独立 C モデル（厳密整数演算）で全 u32（0〜0xFFFFFFFF）を走査: 二重丸め差異 0件、hours 魔数除算の不一致 0件、minutes（剰余域 [0,3600000)）0件、seconds（剰余域 [0,60000)）0件（ra-191/check_out.txt）
- [x] 6. テスト自前実行 — t1=31合格、t2=18合格、計49・失敗0（flock＋専用 target で実測、target は削除済み）
- [x] 7. 全経路走査 — 下記記録参照。3行の全経路で未指摘の差異なし
- [x] 8. 最終判定 — **3行とも PASS**（詳細は最終報告）

## 記録
### 定数（.rdata、VA→fileoff = VA-0x401600 で自前デコード）
- 1000.0: 0xdb8c48 / fileoff 0x9b7648、8バイト double（00 00 00 00 00 40 8f 40）→ fdivl の相手は double 幅で確定
- 2^32 補正定数: 0xdb5744 / fileoff 0x9b4144、f32 4294967296.0（00 00 80 4f）、fadds で使用
- 120.0f: 0xdb8b8c = 120.0
- 書式文字列: 内側終了 0xdb8bf0 / fileoff 0x9b75f0、外側終了 0xdb8b90 / fileoff 0x9b7590、ともに "seconds.␣␣Total"（空白2個、不変を確認）。開始側: 内側 0xdb8c78、外側 0xdb8c50
- 空文字列大域: 0xdb3438 / fileoff 0x9b1e38、先頭バイト 0x00

### 00435310（バイナリ 0x435310〜）
- FUN_00829350(name, &obj) @0x435346、obj==0 で処理呼出なし
- GetRC = [obj+4] 読み、extra+2 と unsigned cmp（ja で不成立）→ 条件 GetRC <= extra+2
- 成立時 FUN_00829710(obj) @0x435365（push は obj のみ）
- 終了時デストラクタ（成立・不成立の両経路にインライン展開）: InterlockedDecrement（import [0xd9b064]）→ 0 なら vtable[+4]（DeleteThis）を ecx=this のみで呼出、**引数 push なし**＝無引数
- 実装: delete_this_no_arg(obj) 専用シームに変更済み、呼出条件（obj!=0 && dec_ref==0、両経路）も一致

### 004365d0（バイナリ 0x4365d0〜0x43675f）
- cell==0 で即 ret、interior = [cell+0x24] & 1
- 開始ログ: 内側 = (id=[cell+0xc], name=[cell+0x1c] or 0xdb3438)。外側 = name 解決後 FUN_004d3450（=y、正典16518行で iBaseY）→ FUN_004d3430（=x、iWorldX）の順に評価、値の並びは (id, x, y, name)
- GetTickCount×3: begin → FUN_00783100(0, cell) → FUN_00aa4b30(5) → end → total = tick3 - start
- hours/minutes/seconds は魔数除算（0x95217cb1>>21、0x45e7b273>>14、0x10624dd3>>6）＝ /3600000、/60000、/1000（モデルで等価検証中）
- elapsed = end - begin。経過秒: fildl（符号付き）@0x4366ad/0x4366da、負なら fadds [0xdb5744]=2^32、fdivl [0xdb8c48]=1000.0 (double)、fstpl で double 格納。**f32 経由なし**。内側・外側の両経路に同一列
- 終了ログ外側: double を先に計算・格納後、FUN_004d3450 → FUN_004d3430 の順に評価
- 後段: FUN_006e28b0(120.0f)、FUN_0078ed50、FUN_007932d0、FUN_0078ed50、type∈{4,5} のみ FUN_006e02f0(type)。実装と全て一致

### 0043ec60（バイナリ 0x43ec60〜0x43ed97）
- arr = this+0x168、FUN_00553fe0 呼出後に used（movzwl [this+0x174]）を読む
- 外側 i<count-1、内側 j=i+1..count-1、cur=data[i]、best=cur、bestIdx=i
- best==0 → 無条件で best=cand（比較呼出なし）。cand==0 → スキップ。それ以外のみ FUN_00c009eb @0x43ecdf、引数は **push 0xdb3438 を2回**（同一大域・空文字列）、結果 <0 で best 更新。関数内に名前取得に相当する呼出は他に存在しない
- 交換時 SetAt(i, best) → SetAt(bestIdx, cur) のインライン展開も正典 SetAt の used/size 更新規則と一致（自前トレース済み）
- 実装: name_cmp(EMPTY_GLOBAL, EMPTY_GLOBAL)、entry_name はクレート全体から除去済み（grep 0件）
