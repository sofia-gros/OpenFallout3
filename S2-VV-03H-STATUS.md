# S2-VV-03H STATUS (読み取り専用 正典調査レーン VV-03H / VV-03 の保留 009bd4a0 の決着調査)
- 開始・完了: 2026-12-07 14:59–15:0x JST
- 問い: 009bd4a0 が呼ぶコピー callee (0x00d33330) はコピー先オフセット 0x20 および 0x40/0x44 を上書きするか
- 結論: **決着した (DECIDED)**。callee の実体は VA **0x009bcfd0** の関数であり、その書き込み集合は raw オフセットで確定する。**0x20 も 0x40/0x44 も上書きされる**。下書きの「保持される」前提は**誤り**で、009bd4a0 行は下記 (c) のとおり修正が必要。保留は「証拠不足」ではなく「下書き側の前提違い」として解消できる。

## (a) 0x00d33330 とは何か
- 0x00d33330 はこのバイナリ内のアドレスではない。関数名 `FUN_00d33330` に埋め込まれた参照側 (Havok 側 / @fnv 系) の番号であり、Fallout 3 バイナリ内での実体アドレスは **0x009bcfd0**。
- 根拠 (正典 f3_decomp 内の引用):
  1. `f3_decomp/src/f3staging/f3blk_009a0000_o2.cpp:3022` — 宣言コメント: `void FUN_00d33330(ValueBlock* src);   // out-of-line copy at 0x009bcfd0`
  2. `f3_decomp/build/units.json` (f3blk_009a0000_o2.cpp のユニット内): `"?FUN_00d33330@ValueBlock@f3m_009bd4a0@@QAEXPAU12@@Z": "0x009bcfd0"` — 当該名前空間での mangled 名が 0x009bcfd0 へ解決される。
  3. `f3_decomp/build/units.json` (hkpconvexlistagent3.cpp のユニット内): `"?FUN_00d33330@ValueBlock@@QAEXPAU1@@Z": "0x009bcfd0"` — 別ファイル (後述の第二の呼び出し側) の同名関数も同じ 0x009bcfd0 へ解決される。同一パターンの例: `?FUN_00d32cd0@@YAXHHH@Z -> 0x009bcad0` 等、00d3xxxx 名 → 009bxxxx 実アドレスの対応が同ファイル群に多数ある。
  4. `f3_decomp/build/function_index.json` — 0x009bcfd0 が関数アドレスとして列挙されている (前後 0x009bcf60 / 0x009bd040)。
- 関数ポインタテーブル / vtable スロット / import thunk / データ保持コードポインタのいずれでもない。直接のメンバ関数呼び出しがシンボル解決で 0x009bcfd0 の本体へ結ばれている。
- 本体は正典 `f3blk_009a0000_o2.cpp:2756–2790` (`// @f3 0x009bcfd0 (community match, verified in this file)`)、台帳 `audit/chunks/ledger-G029.tsv` の 009bcfd0 行トレースとも要素単位で一致。VV-03 はこの行自体を合格済み。

## (b) callee の正確な書き込み集合 (raw オフセット、本体トレースより)
本体 (`ValueBlock::FUN_009bcfd0(ValueBlock* source)`、`this` = コピー先、引数 = コピー元、同オフセット読み→書き):
- スカラーコピー 14 ワード: 0x00, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18, 0x1c (float×8)、0x20 (alpha)、0x24 (beta)、0x30 (gamma)、0x34 (delta)、0x38 (epsilon, volatile)、0x3c (zeta, volatile)
- `memcpy(coefficients, source->coefficients, 48)`: オフセット **0x40 から 48 バイト = 0x40–0x6f** (12 ワード)
- **書かないのは 0x28 と 0x2c の 2 ワードだけ** (本体レイアウトの unknown28 / unknown2c)。ブロック全幅は 0x70 バイト (0x00–0x6f)、書き込みは 26 ワード、読みも同じオフセット集合 (0x28/0x2c は読まない)。
- 引数に count / size は無い。固定長構造化コピー。戻り値は `this` (009bd4a0 側の宣言は void 形だが呼び出し側は戻り値を使わない)。
- コピー元レイアウトはコピー先と同一の 0x70 バイトブロック (同オフセット対応)。

## (c) 009bd4a0 行への帰結 — 下書き前提は成り立たない、修正が必要
正典 009bd4a0 (`f3blk_009a0000_o2.cpp:3019–3059`): コピー先 = BlockHolder::blk (this+0x1010)、コピー元 = rec->blk (rec+0x3010)。上記書き込み集合を呼び出し側レイアウトへ写すと:
- **m20 (0x20)**: 事前の `m20 = DAT_0104da48` (= 3.402823466e+38F / FLT_MAX、`units.json` で実アドレス 0x00de6e60) はコピーで **上書きされる = 死に書き込み**。コピー後の m20 はコピー元ブロックの 0x20 ワードそのもの。
- **m40 / m44 (0x40 / 0x44)**: 事前の `b->m44 = b->m40 = 0.0f` は memcpy の先頭 8 バイト (coefficients[0..1]) で **上書きされる = 死に書き込み**。コピー後の m40/m44 はコピー元の 0x40/0x44 ワード。
- コピー後に事前値が残るのは 0x28 / 0x2c のみ (この関数内では事前書込み自体が無いので、保持者ブロックの従前値が残る)。
- VV-03 が「矛盾」とした点は、正典上は矛盾ではなく**実在の死に書き込み**である (汎用コピーの再利用に対する防御的初期化が本体側で無効化されている形)。推測ではなく本体トレースからの確定事項。

下書き (`vm-drafts/vv-03/crates/fo3_physics/src/b078_core.rs` の `build_block_holder` / `ValueBlock::copy_from_block`、253–345 行) への要素単位の修正指示 (本レーンは読み取り専用のため未実施):
1. `copy_from_block` は現在 mid_float (0x20 ワード) をコピーしない → **コピー対象に追加** (`self.mid_float = source.mid_float` 相当。canon では int としての 4 バイトコピーだがビット同一)。
2. `copy_from_block` は現在 tail_floats (0x40/0x44) をコピーしない (coefficients を別フィールドとして後ろに置いている) → canon では 0x40–0x6f の 48 バイト memcpy が 0x40/0x44 を含むため、**tail_floats もコピー元の同オフセット値で上書きされる**形に直す (`self.tail_floats = source.tail_floats` 相当)。なお下書きの統合モデルは両正典ビューのフィールドを別スロットとして併記しており、raw オフセットでは mid_float = callee ビューの alpha (0x20)、tail_floats = coefficients[0..1] (0x40/0x44) と同一である点に注意。
3. `build_block_holder` の事前書込み2件 (`mid_float = f32::MAX`、`tail_floats = [0.0, 0.0]`) は canon の要素列に実在するため**順序どおり残す**が、最終状態はコピー後の値になる。現行コメント「コピーで mid_float は元に戻らない（コピー対象外）ため最大値のまま残る」は**誤り**として訂正が必要。最終状態: mid_float = record.block の 0x20 ワード、tail_floats = record.block の 0x40/0x44 ワード。
4. gap_a / gap_b (0x28 / 0x2c) がコピー対象外である点は現行下書きどおりで正しい。変更不要。
5. この修正は 009bcfd0 行 (合格済み) の判定を変えない。同関数の書き込みをそのファイルのフィールド名で言えば alpha (0x20) と coefficients[0..1] (0x40/0x44) のコピーであり、同一の raw 書き込みである。

## 補足の裏付け (第二の呼び出し側)
- `f3_decomp/src/havok/physics/collide/agent3/convexlist3/hkpconvexlistagent3.cpp:495, 519–541` — VA 0x009bd1a0 の `Container::FUN_00d33600` (台帳 ledger-G192.tsv) も同じ `ValueBlock::FUN_00d33330` を呼び、ブロック配置も同じ (元 +0x3010 / 先 +0x1010)。同関数が時刻比較に使うのはブロック +0x20 (source+0x3030 vs destination+0x1030) で、0x20 が実データを持つコピー対象フィールドであることと整合する。なお同ファイルの宣言は引数名を `destination` としているが、これはファイル毎の再構成側の命名であり、本体トレース (引数 = 読み取り元) が優先する (この呼び出し側の方向の解釈は 009bd1a0 行側の監査事項であり、本保留の範囲外)。

## (d) 未決事項
なし。全項目が正典データ (本体トレース + units.json のシンボル解決 + 台帳トレース) で決着した。推測で補った箇所はない。
