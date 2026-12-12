# S2-RA-135 STATUS — f3blk_00520000_o2.cpp 保留1行 (0052aa40) の「バグ修正済み」特殊扱い確定判定

- 実施: 2026-12-08 (JST)。独立再照合レーン (判定のみ、実装なし・台帳フリップなし)
- 対象: VV-125 保留1行 — 0x0052aa40
- 結論: **「バグ修正済みとして確定可」**
- 証拠源: 正典テキスト `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp` と実バイナリ `Fallout3.exe` (md5 `cca1519163124089e768cfe336c416a5`、p12-3-scratch / playercam-work の両コピーで md5 一致を確認) の objdump 逆アセンブル。VV-125 の所見は主張として扱い、下記はすべて自分で再検証した結果
- 台帳の現行ラベル (着手時に実測): `audit/chunks/ledger-S008.tsv` 行348 で 0x0052aa40 は「関数あるが中身が違う」。フリップはしていない (MG レーンの仕事)
- テスト: **未実測** (判定は正典テキスト＋機械語の静的トレースで完結するため実行していない。テストの緑は証拠として使っていない)

## 要素トレース (差異が1点だけであることの確認)

正典 (`f3blk_00520000_o2.cpp:50142-50157`):

```cpp
int value = 0;
ActorView* actor = reinterpret_cast<ActorView*>(dynamic_cast<Actor*>(self));
if (actor && !FUN_00517950(p, s, offset, self, owner, script, events, &value)) return false;
if (t_bConsole52aae0) FUN_006195d0(DAT_00dd6d88, actor->FUN_006f57f0());
return true;
```

バイナリ 0x0052aa40 の対応:

| 正典要素 | バイナリ |
|---|---|
| `value = 0` 初期化 | 0x52aa56 `movl $0, 0x1c(%esp)` |
| `dynamic_cast<Actor*>(self)` | 0x52aa47-0x52aa5e: push 0 / 0x00f47ac4 (Actor RTTI) / 0x00f47aa8 (TESObjectREFR RTTI) / 0 / self、`call 0xc0050a` (__RTDynamicCast)、結果を esi に保持 |
| actor 有時のみ抽出、失敗→false | 0x52aa68 `test esi,esi` / 0x52aa6a `je 0x52aaa0` (null 時は抽出をスキップ)。有時は 0x52aa90 `call 0x00517950`、0x52aa98 `test al,al` で false なら al=0 のまま pop/ret = return false |
| console フラグ検査 | 0x52aaa0-0x52aab0: TLS 配列 (fs:0x2c、index `[0x01179af4]`) の +0x250 バイトを `cmpb $0`、0 なら 0x52aace へ飛び印字なし |
| console 時印字 | 0x52aac1 push 0x00dd6d88 → 実文字列は .rdata より `"Actor Barter Gold is  %d "` (台帳 S008 行348 が記録する ScriptFunction index 262 ModBarterGold のハンドラという同定と整合) |
| 常時 true | 0x52aacf `mov $0x1,%al` → ret |

下書き `vm-drafts/wv-f52/crates/fo3_script/src/functions/blk52_eval_handlers3.rs::cmd_0052aa40`:

- `actor = cast(subject)` を先行 (順序一致)
- `actor != 0` の時のみ `evaluate(...)`、失敗→`return false` (一致)。抽出結果は正典でも `value` に書かれるだけで印字にも戻り値にも使われず破棄される — 下書きが outputs を破棄する点まで一致
- console 時 `query(actor)` → `print(value)` の順序 (一致)
- `true` 返し (一致)

非クラッシュ入力では計算トレース完全一致。差異は下記の1点のみ。

## クラッシュの正典由来証拠 (種別3: クラッシュ)

1. **印字側に null ガードがない**: バイナリ 0x52aab7 の console 判定通過後、actor (esi) の再検査は一切なく、0x52aab9 `mov ecx,esi` / 0x52aabb `call 0x006f57f0` を無条件に実行する。正典テキストの `if (t_bConsole...)` 節も同様に無ガード。
2. **callee は this=null で即座に落ちる**: 0x006f57f0 の先頭は `mov eax,[ecx+0x1c]` (0x6f57f0)、続いて `movzx eax,word [eax+0x3a]` (0x6f57f3)。this==0 では最初の命令が VA **0x0000001c** を読んでアクセス違反になる。仮想呼出ではない (vtable 経由でない直接 call) ため、null で別経路に逃げる余地もない。正典テキスト `f3blk_006e0000_o2.cpp:10273-10301` の FUN_006f57f0 (`data` はオフセット 0x1c のポインタ、`value` はその +0x3a の unsigned short、`return data->value`) とバイナリが一致する。
3. **null 状態は実在する通常状態**: dynamic_cast は self が Actor でない参照 (ドア・コンテナ等の非 Actor 参照) や null のときに通常に null を返す。本関数自身が抽出側で `actor &&` とガードしてその状態を想定しているのに、印字側だけガードを欠く。バイナリでも actor==null のとき 0x52aa6a `je` が console 判定 (0x52aaa0) へ直接到達する静的経路が実在する。console フラグはコンソール実行時の echo フラグ (TLS) で、コンソールから非 Actor 参照に対してこのコマンドを実行すれば到達する。
4. **対照証拠**: 同じ callee を使う `f3blk_00500000_o2.cpp:27520-27523` の FUN_00512600 は `if (ref && ref->v64())` のガード内で console 印字まで行っており、正典自身は同種の解参照にガードが必要なことを示している。本関数だけが欠く。

下書きの差異はこの経路のみ: `actor == 0` のとき query を呼ばず **0 を印字**して true を返す (下書きコメント自身が "the original dereferences the cast result there, so a null cast with the flag set is outside defined behaviour; zero stands in" と明記)。正典は印字も return true も到達せずクラッシュする。

## 判定

- (a) 移植側との差異はこの1点だけ — 上記トレースで確認済み。
- (b) その差異は正典由来のクラッシュ (種別3: クラッシュ) の回避である — クラッシュ箇所・アドレス (VA 0x0000001c 読取り)・到達経路をバイナリで確定した。
- (c) 再現性: 安全な Rust では null 解参照によるクラッシュを再現できず、再現には意図的な unsafe UB が必要。オーナー条件「そのバグが本当に正典由来であることを正典側の証拠で確認してから適用する」「再現が Rust／環境の仕様でできない場合は特殊扱いとする」を満たす。

**判定: 0052aa40 は「バグ修正済みとして確定可」。**

- 台帳フリップはしていない (MG レーンの仕事)。MG 側は着手時に台帳の現行ラベルを実測すること (本判定時点では S008 行348「関数あるが中身が違う」)。
- 成果物: `ra-135/verdicts.tsv`、本ファイル。
