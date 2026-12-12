# S2-RA-31-STATUS — 独立再監査 RA-31（判定者≠実装者）

- 実施: 2026-12-07 JST / VM only / オーナー事前承認 2026-12-07 14:57（本プロジェクトの build/test/git は事前承認済み）
- 対象: MECH-01 が変更した4行（2正典ファイル）。実装者は B050/MECH-01、判定者は本レーン RA-31（当該コードは書いていない）。
- 作業クローン: `vm-drafts/ra-31`（mech-01 から `git clone --local`、`2c93807d280a403684ce8f2e96cfd08c601f509c` に checkout）
- 正典: `f3_decomp/src/havok/physics/collide/filter/group/hkpgroupfilter.cpp` / `.../dynamics/collide/contactlistener/util/hkpendofstepcallbackutil.cpp` を自ら再読。台帳トレース: `audit/chunks/ledger-G206.tsv` / `ledger-G255.tsv`。
- 移植側: `crates/fo3_physics/src/b050_group_filter.rs`（`shape_collection_filter`）/ `crates/fo3_physics/src/b050_end_of_step.rs`（`merge_pending_batch`, `strip_collision_arrays`, `merge_entries_by_object`, `run_end_of_step`）。
- 注記: clone 実行結果に execution-risk の注意が付いたが、本プロジェクト自身の git 出力に対するもので、オーナー事前承認の範囲内として記録のうえ継続した（作業は止めていない）。
- 台帳の編集・flip・push はしていない。

## 判定サマリ

| VA | 正典関数 | 判定 |
|---|---|---|
| 00e48b90 | `hkpGroupFilterE48B::ShapeCollectionFilter` (G206) | **PASS**（下記シーム注記あり） |
| 00d9e4a0 | `FUN_00d9e4a0` merge pending batch (G255) | **PASS** |
| 00d9e680 | `FUN_00d9e680` strip collision arrays (G255) | **PASS** |
| 00d9ea80 | `S_00d9ea80::FUN_00d9ea80` run end-of-step (G255) | **MISMATCH**（整列分岐のマージキーのモデル化） |

## 行別判定

### 00e48b90 — PASS
正典（hkpgroupfilter.cpp:338-390）と要素単位で照合:
- B側: `uiInfoB = kBContainer.GetFilterInfoForKey(uiBKey)`、`== 0xffffffff` なら root の情報へ置換 → 移植 `container_info_b == USE_COLLIDABLE_FILTER_INFO (0xffff_ffff)` なら `root_info_b`。一致。
- A側・親なし: `kA.getParent() == 0` → root 情報 → 移植 `parent_shape_types.is_empty()` → `root_info_a`。一致。
- A側・祖先走査: 正典は `do { iType = pkParent->getShape()->m_type; hasAlternateType(iType,7) → collection の GetFilterInfoForKey(pkChild->getShapeKey()); elif 8 → container 経由; elif 21 → root 情報; elif 22 → return true; pkChild=pkParent; pkParent=pkParent->getParent(); } while (pkParent)`。移植は `parent_shape_types` を近い順に走査し、各祖先で 7→8→21→22 の順に調べ、初回一致で確定（`break`）、22 は即 `return true`、全滅時は `topmost_child_info()`（正典のループ後 `pkChild`＝最上位子の `GetFilterInfoForKey()` に対応）。条件評価の順序・反復回数/順序・早期 return・フォールバック・末尾の `ShouldCollide(uiInfoA, uiInfoB)` 呼び出しすべて一致。MECH-01 の修正（親1段→祖先チェーン全体）は正典どおり。
- シーム注記（PASS を妨げないが記録する）: collection/container シームへ渡す子キーは移植側で定数 `0` 固定であり、正典の `pkChild->getShapeKey()`（祖先ごとに変わる）は関数の入力に含まれていない。これは MECH-01 変更前からの B050 シーム設計（キー自体がモデル化されていない）であり、今回の祖先走査修正の差分ではない。コーディネーターが別途「キー未モデル化」として扱うかは委ねる。

### 00d9e4a0 — PASS
正典（hkpendofstepcallbackutil.cpp:1213-1239）と照合:
- `initialCount = destination.size()`、`sourceCount = incoming.size()`、`if (initialCount)` ガード → 移植一致（ガード外では何もしない点も一致）。
- ループ: `i < sourceCount` の順に `destination.find(incoming[i])`（先頭一致・Equals は3ワード一致）→ 無ければ `temporary[written++] = incoming[i]`、有れば `destination.remove(matchIndex)`。
- remove の意味論: 正典 `BatchArrayView::remove` は `--count; if (count != i) transferEntry(data+i, data+count)` ＝末尾要素を空きへ移す swap-remove。移植は今回 `Vec::remove`（順序保持シフト）から `swap_remove` へ修正され、正典と一致（末尾位置の除去で移動なし、の分岐も `swap_remove` と同義）。MECH-01 のテスト `pending_batch_swap_remove_order`（[1,2,3] から 1 除去 → [3,2]）がこの差を正しく捕捉している。
- 後段: `temporary.resize(sourceCount - initialCount + destination.size())` → `SwapThreeInts(incoming, temporary)` → `temporary.clear()` の順序・計算式とも移植（`wrapping_sub/add` は正典の int 演算と同値域）と一致。内容の受け渡しは `swap_headers` シームで観測される設計。

### 00d9e680 — PASS
正典は本体が転送のみ: `stripCollisionArrays(*apFirstArray, *apSecondArray)`。実体（同ファイル static 版）と照合:
- `asize0 = a.count; bsize = b.count; if (asize0 == 0) return;` → 移植 `first.is_empty()` で早期 return（swap シームも呼ばれない）。一致。
- ループ: `i < bsize` の順に `idx = a.indexOf(b[i])`（先頭一致・3ワード Equals）→ `-1` なら `kept[k++] = b[i]`、有れば `a.removeAt(idx)`。`removeAt` は `--count; if (count != idx) memCpy(last → idx)` ＝ swap-remove。移植は `position` + `swap_remove` + 無ければ `kept.push` で一致（kept の順序＝第2配列の元の順序を保持、も一致）。
- 終端: 正典 `kept.SetSizeAndGrow(bsize - asize0 + a.m_iElementCount)` の最終要素数は、不一致数 k と恒等（一致数 = asize0 − 走査後の a 件数 なので k = bsize − asize0 + a_after）。移植 `kept.len()` は同じ値。続く `b.SwapThreeInts(kept)` → `kept.ClearAndRelease()` は移植で `swap_headers()` シーム呼び出し後に `*second = kept` として観測可能な最終状態が一致（kept 側の旧データ破棄は外部から観測不能）。
- 旧下書き（引数をそのまま転送シームへ渡すだけ）からの実装化は正典どおり。MECH-01 のテスト `strip_collision_arrays_keeps_unmatched` は kept 列と第1配列の swap-remove 結果を正しく検証している（ただし第1配列が [1,3,3] 的な末尾移動ケースまでは踏み込んでいない点はテスト範囲の話であり、実装自体は `swap_remove` で正典一致）。

### 00d9ea80 — MISMATCH（ differing element: 整列分岐のマージキー ）
本体の大部分は一致するが、1要素が正典と異なるため 100% ルールにより MISMATCH。
- 一致する要素: タイマ開始記録 "TtEndOfStepCbs" → `FUN_00d9e4a0(m_iThirdValue, &m_src)` → `FUN_00d9e680(m_iThirdValue, &m_entries)` の呼び出し順（移植は timer/merge_batch/strip シームで同順序）。`m_sort` が真で `m_src.m_iElementCount > 1` のときだけ QuickSort（移植 `source.len() > 1`）。非整列分岐: reserve 後に obj/a/b を src の順に追記し `m_src.m_iElementCount = 0`（移植 `extend_from_slice` + `clear`）。通知走査: 件数 > 0 のとき全エントリを順に、`flags26 & 0xc` で `FUN_00d9e2e0(pObj, e->a, e->b)`（移植 `info_flags & 0xc` + `notify_entry`、順序一致）。`unk4 = 0` の代入位置（通知後・終了タイマ前）と終了タイマ "Et" の記録も一致。
- **異なる要素 — 整列分岐のマージキー（FUN_00d9e8b0 の GetKey8b0）**:
  - 正典キー: `((unsigned __int64) obj->m_kPointA->m_iOwnerObjectOffset << 32) | obj->m_kPointB->m_iOwnerObjectOffset`。すなわちエントリの obj が指す2つの接触点の所有者オフセット対（64bit 複合キー）であり、エントリ自身の obj 識別子でも a/b フィールドでもない。このキーは移植側 `EndOfStepEntry { object, a, b, info_flags }` のどのフィールドからも計算できない（接触点オフセット自体がモデルに存在しない）。
  - 移植 `merge_entries_by_object` はキーを `object`（ObjectId）で代用する。これは計算トレースを保存しない:
    1. **順序の非保存（反例あり）**: ObjectId の大小と正典キー（オフセット対の辞書順）の大小は無関係に入力しうる。例: エントリ X（ObjectId=1、正典キー=(5,0)）と Y（ObjectId=2、正典キー=(3,0)）では、正典マージは Y→X の順、移植マージは X→Y の順になり、後段の通知走査（FUN_00d9e2e0 の呼び出し順）という観測可能な副作用の順序まで変わる。
    2. **同キーの扱いの非保存**: 正典では異なる obj でもオフセット対が等しければ同キーとなり、マージは同点で既存エントリ列側を先に取る（`keyA < keyB` のときだけ新規側を取る）。移植では ObjectId が相異なれば同点にならず、既存側優先の分岐が発動しない場合がある。
  - 結論: オブジェクト識別子による代用は「たまたま ObjectId が正典キーと順序同型かつ同キー関係を保存する場合にだけ一致する表現」であり、定義された全入力に対してトレースを保存しない。MECH-01 自身が状態ファイルで「再監査で要確認」としていた点であり、本再監査の判定は **要確認＝不一致** とする。マージの骨格自体（両列走査・同点で既存側優先・末尾ドレイン・新規列を空にする・新規列が空なら早期 return）は正典 FUN_00d9e8b0 と一致しているので、差異はキー計算の1要素に限定される。
  - なお MECH-01 のテスト `merge_entries_by_object_interleaves` は ObjectId がキーと一致する入力しか検証しておらず、上記反例を捕捉しない。

## テスト（本レーンで自ら実行）
- 手順: `vm-drafts/ra-31`（mech-01 から local clone、`2c93807`）/ `flock -w 1800 ~/workspace/.cargo-build.lock` / `CARGO_BUILD_JOBS=2` / private `CARGO_TARGET_DIR=~/workspace/openfallout3/vm-drafts/ra-31-target`（使用後削除済み）/ cargo は toolchain 1.99.1 の PATH を使用。
- コマンド: `cargo test -p fo3_physics b050`
- 結果: **20 passed / 0 failed**（exit 0）。対象には `shape_collection_filter_walks_ancestor_chain`、`pending_batch_swap_remove_order`、`strip_collision_arrays_keeps_unmatched`、`merge_entries_by_object_interleaves` を含む。テスト緑は上記 MISMATCH 判定を覆さない（キーの反例入力がテストに無いため）。

## 申し送り
- flip 可否: 00e48b90 / 00d9e4a0 / 00d9e680 は本再監査で PASS。00d9ea80 はマージキーを正典のオフセット対キーとしてモデル化し直すまで flip 不可（キーの材料である接触点所有者オフセットをエントリのモデルへ追加する必要がある）。
- 本レーンは修正・台帳編集・flip・push を行っていない。
