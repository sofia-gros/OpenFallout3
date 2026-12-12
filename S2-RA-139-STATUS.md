# S2-RA-139 STATUS — f3blk_00520000_o2.cpp 2行 (0052db10 / 0052dc00) の「バグ修正済み」特殊扱い確定判定

- 実施: 2026-12-08 (JST)。独立再照合レーン (判定のみ、実装なし・台帳フリップなし)
- 対象: VV-128 が切り分けた2行 — 0x0052db10 / 0x0052dc00
- 結論: **2行とも「バグ修正済みとして確定可」**。ただし特殊扱いの範囲は **null-form/quest の else 分岐のみ**。それ以外の全要素は通常の実装対象であり、本判定は行全体の免除ではない (実装レーンは残りの計算を正典どおり実装し、null 節だけを安全な処理に置き換えること)
- 証拠源: 正典テキスト `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp` と実バイナリ `Fallout3.exe` (md5 `cca1519163124089e768cfe336c416a5`、p12-3-scratch / playercam-work の両コピーで md5 一致を確認) の objdump 逆アセンブル (`ra-139/disasm.txt`)。VV-128 の所見は主張として扱い、下記はすべて自分で再検証した結果
- 台帳の現行ラベル (着手時に実測): `audit/chunks/ledger-S008.tsv` 行457 で 0x0052db10 は「関数あるが中身が違う」、行458 で 0x0052dc00 は「関数あるが中身が違う」。フリップはしていない (MG レーンの仕事)
- テスト: **未実測** (判定は正典テキスト＋機械語の静的トレースで完結するため実行していない。テストの緑は証拠として使っていない)

## 共通の構造

両行とも ScriptFunction ハンドラ (台帳記録: 0052db10 = index 418 SetObjectiveCompleted、0052dc00 = index 419 SetObjectiveDisplayed)。引数抽出 FUN_00517950 で quest/form (type 14)、objective index (type 1)、state (type 1) を取り、quest の objective エントリ (FUN_0055c7d0) の状態を FUN_00547860 で書き換える。エラー印字は2書式:

- DAT_00dd741c = `"Script error: objective %d does not exist in quest %s (%08X)"` (バイナリ .rdata で実文字列を確認) — objective が無い場合。quest は非null なので安全に印字できる
- DAT_00dd73ec = `"Script error: quest %s (%08X) does not exist."` (同上) — quest が無い場合の報告用書式。ところが引数がその null quest 自身の名称・id で、印字前にクラッシュする

## 0052db10 — 確定可

### 要素トレース (クラッシュ経路以外の要素は全て実装可能であることの確認)

正典 `f3blk_00520000_o2.cpp:54777-54900` (VV-128 canon 抜粋 `vv-128/canon/0052db10.txt` と原本で一致を確認) とバイナリ 0x0052db10 の対応:

| 正典要素 | バイナリ |
|---|---|
| 抽出失敗→false | 0x52db45 `call 0x517950`、0x52db4d `test al,al`、失敗時は al=0 のまま ret |
| `entry = form->FUN_0055c7d0(stage)` | 0x52db60-61 stage を push し `call 0x55c7d0` |
| `!(form->flags & 2)` ゲート | 0x52db6f `test byte [eax+0x3c],0x2` (flags は +0x3c) |
| enabled かつ `entry->state <= 1` で `FUN_00547860(((unsigned char)state&1)\|2)` | 0x52db75 enabled 検査、0x52db7c `cmp [ecx+0x20],1` / `jg` で回避 (state は +0x20)、0x52db82-89 `movzx`/`and 1`/`or 2`、0x52db8d `call 0x547860` |
| 非enabled で `FUN_00547860(0)` | 0x52db98 `push 0` / `call 0x547860` |
| entry==null 時の内側印字 (DAT_00dd741c、stage、name()、id) | 0x52dba8 `mov eax,[ecx+0xc]` (id)、0x52dbac-b4 vtable+0x138 (slot 78 = name()) 仮想呼出、0x52dbc1 `call 0x887da0`。form 非null なので安全 |
| 常時 true | 各経路末尾 `mov al,0x1` → ret |

### クラッシュの正典由来証拠 (種別3: クラッシュ)

1. **null 分岐の最初の命令で確定クラッシュ**: form==null 時 0x52db5a `je 0x52dbcf`。分岐先 0x52dbcf は `mov eax,ds:0xc` = `mov eax,[0x0000000C]` — コンパイラが form==0 を定数折り畳みし、`form->id` 読取り ([form+0xC]) を絶対アドレス VA **0x0000000C** の読取りに変えている。ここでアクセス違反が確定する。
2. 後続も全て null 解参照: 0x52dbd4 `mov edx,[ecx]` (=[0x00000000])、0x52dbd7 `mov eax,[edx+0x138]` (vtable slot 78)、0x52dbdd `xor ecx,ecx` (this=null で仮想呼出)、0x52dbdf `call eax`。FUN_00887da0 (0x52dbe7) の印字・return true には到達しない。「does not exist」の報告が成立したことは一度もありえない構造。
3. **null 状態の実在性**: 本関数自身が `if(form)` で null を検査し、else 節と「quest … does not exist.」書式をその状態専用に用意している — 正典が想定した入力状態である。生産側 FUN_00517950 (`f3blk_00500000_o2.cpp:32943-`、case 14 は :33272-33280 で GetType()==71 のとき `*formOutput = pForm`、valid は非null 時のみ。バイナリ側スポット確認: 0x517c1f `cmp byte [eax+4],0x47` = 71) については、通常のコンパイル済みスクリプト経路では valid ゲート (`if (!valid) return false`) により抽出成功は非null を含意するが、抽出は bytecode の count がパラメータを覆わない場合にその出力を書かずに末尾 `return true` へ抜ける (ループは count 回のみ)。本関数の局所変数はバイナリ上も未初期化 (0x52db10 `sub esp,0xc` のみ、[esp] をそのまま `test ecx,ecx`) で、0 が null 検査に到達しうる。RA-127 / RA-135 の先例と同じ基準 (正典が想定した状態＋バイナリで確定するクラッシュ経路) を満たす。
4. 差異になりうるのはこの null else 節のみで、安全な Rust では VA 0xC 読取りによるアクセス違反を再現できない (意図的な unsafe UB が必要)。オーナー条件「そのバグが本当に正典由来であることを正典側の証拠で確認してから適用する」「再現が Rust／環境の仕様でできない場合は特殊扱いとする」を満たす。

## 0052dc00 — 確定可

### 要素トレース

正典 `f3blk_00520000_o2.cpp:27859-27958` (VV-128 canon 抜粋と原本で一致を確認) とバイナリ 0x0052dc00 の対応:

| 正典要素 | バイナリ |
|---|---|
| 抽出失敗→false | 0x52dc35 `call 0x517950`、失敗時は al=0 のまま ret |
| `objective = quest->FUN_0055c7d0(objectiveIndex)` | 0x52dc50-51 `call 0x55c7d0` |
| `!(quest->unk3c & 2)` ゲート | 0x52dc5f `test byte [eax+0x3c],0x2` |
| state!=0 かつ `!(objective->unk20 & 1)` で `FUN_00547860(1)` | 0x52dc65 state 検査、0x52dc6c `test byte [ecx+0x20],0x1`、0x52dc72-74 `push 1` / `call 0x547860` |
| state==0 で `FUN_00547860(0)` | 0x52dc7f `push 0` / `call 0x547860` |
| objective==null 時の内側印字 (DAT_00dd741c、objectiveIndex、GetEditorID()、GetID()) | 0x52dc8f `mov eax,[ecx+0xc]` (GetID = formID +0xC)、0x52dc92-9b vtable+0x138 (slot 78 = GetEditorID()) 仮想呼出、0x52dca8 `call 0x887da0`。quest 非null なので安全 |
| 常時 true | 各経路末尾 `mov al,0x1` → ret |

### クラッシュの正典由来証拠 (種別3: クラッシュ)

1. quest==null 時 0x52dc4a `je 0x52dcb6`。分岐先 0x52dcb6 は 0052db10 と同形で `mov eax,[0x0000000C]` (GetID() の [quest+0xC] 読取りが quest==0 で絶対アドレス化) — VA **0x0000000C** 読取りでアクセス違反確定。
2. 後続 0x52dcbb `mov edx,[ecx]` (=[0])、0x52dcbe `mov eax,[edx+0x138]`、0x52dcc4 `xor ecx,ecx` (this=null)、0x52dcc6 `call eax` も null 解参照。FUN_00887da0 (0x52dcce) には到達しない。
3. null の実在性・生産側の事情は 0052db10 と同一 (本関数自身の `if(quest)` 検査と専用書式、抽出の count 不足時の未書込み＋未初期化局所変数)。
4. 差異になりうるのは null else 節のみで、安全な Rust では再現不能。オーナー条件を満たす。

## 判定まとめ

| VA | 判定 | 差異として許容される範囲 |
|---|---|---|
| 0052db10 | バグ修正済みとして確定可 | null-form else 節のみ (正典は VA 0x0000000C 読取りでクラッシュ)。他の全要素は通常実装が必須 |
| 0052dc00 | バグ修正済みとして確定可 | null-quest else 節のみ (正典は VA 0x0000000C 読取りでクラッシュ)。他の全要素は通常実装が必須 |

- 実装レーンへの指定: null 節は安全な処理に置き換えること (印字を省略する、または名称・id のプレースホルダで本来の「does not exist」報告を行う)。それ以外の要素 (抽出、FUN_0055c7d0 検索、flags&2 ゲート、状態遷移値、内側エラー印字、true/false 返し) は正典どおり実装しなければ本判定の前提 (差異が1点だけ) が崩れる。
- 台帳フリップはしていない (MG レーンの仕事)。MG 側は着手時に台帳の現行ラベルを実測すること (本判定時点では S008 行457・行458 とも「関数あるが中身が違う」)。
- 成果物: `ra-139/verdicts.tsv`、`ra-139/disasm.txt` (両関数の objdump 逆アセンブル)、本ファイル。
- PC には触っていない。鍵素材には触っていない。/tmp は使っていない (作業は全て ra-139/ 内)。
