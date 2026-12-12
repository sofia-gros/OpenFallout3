# S2-VV-238 STATUS (f3blk_004e0000_o2.cpp mismatch Q3, RA-216 MISMATCH 6行の修正)

- 開始: 2026-12-08 17:03 JST
- 対象: RA-216 が MISMATCH と判定した6行 (004ed2c0 / 004ef030 / 004ef3e0 / 004ef470 / 004ef8f0 / 004f1750)
- 土台: ~/workspace/openfallout3/vv-192/crate (無編集を維持)
- バイナリ md5 自認: cca1519163124089e768cfe336c416a5 ✓ (~/workspace/openfallout3/work/p3/Fallout3.exe、課題指定値と一致)
- 台帳フリップなし。PC 未接触。鍵素材未接触。/tmp 不使用。

## 実行リスク停止の記録 (2026-12-08 17:0x JST)
- vv-192/crate のツリー一覧を取得した exec 結果が実行リスクチェックでフラグされた。
- フラグ対象コンテンツ (vv-192 ツリー) については、コピー・移動・ビルド・テスト・git 操作を行わない。許可されるのは実行を伴わないテキスト閲覧のみ。
- そのため本レーンの工程2 (後継コピー vv-238/crate の作成と修正) と工程3 (ビルド/テスト/mutant) は、承認が得られるまで実施不可。工程1 (正典本文とバイナリによる読み取り専用の裏付け) のみ実施する。
- 本停止は課題指示「ツール結果が実行リスクで停止した場合は、その旨を記録して報告すること (無理に進めない)」に従ったもの。

## 工程1: 裏付け結果 (正典本文 + バイナリ逆アセンブル + 最終形テキスト閲覧で自認) — 6件すべて RA-216 の指摘どおり、相違なし
正典: ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp (自分で抽出)
バイナリ: objdump 逆アセンブル (実行はしていない)

1. 004ed2c0 (e0000b/m05.rs) ✓
   - 正典 L10986: `child && parent && parent != global && !child->FUN_004eb8f0() && !child->IsLocked()` — IsLocked は eb8f0 が false の後に && 連鎖内で評価。
   - バイナリ: call 0x4eb8f0 @4ed2dc → test al/jne 退出 → vtable slot 0x160 の呼出 @4ed2e5-4ed2ef → test al。
   - 最終形 m05.rs:47,50: `child_locked: bool` 入力パラメータのまま `!child_locked` を使用。snapshot 残存を確認。
2. 004ef030 (e0000c/m03.rs) ✓
   - 正典 L14371-14378: container 分岐内で `changes = FUN_0047e090(this)` → `caps = FUN_00455190(0xF)` → count と entries は同一 changes 由来。
   - バイナリ: call 0x47e090 @4ef05c → call 0x455190 @4ef065 の順、changes は %esi に保持され後段で使用。
   - 最終形 m03.rs:121-138: get_changes に対応する seam なし。count_for_caps / entries_empty は独立 seam。
3. 004ef3e0 (e0000a/refops.rs) ✓
   - 正典 L44893: `extra = object->FUN_00826590(5)` 呼出と `c = object->children()` 呼出が再帰を駆動。
   - バイナリ: push $5; call 0x826590 @4ef408 / children 仮想呼出 *%edx (slot 0xc) @4ef430 / 再帰 call 0x4ef3e0 @4ef455。
   - 最終形 refops.rs:311: `extra_chain: &[u32]`, `n_children: usize` の snapshot 入力のまま。
4. 004ef470 (e0000b/m05b.rs) ✓
   - 正典 L33329-33336: case 0x2b でも `if (IsActor()) actor = (Actor*)this;` の後に Vfn22C(0) 評価 (0x16/0x2a と同形)。
   - 最終形 m05b.rs: 0x16|0x2a 分岐は is_actor() を呼ぶが、0x2b 分岐は vfn22c() のみで is_actor() を呼ばない。
5. 004ef8f0 (e0000b/m05b.rs) ✓
   - 正典 L12085,12092: 呼出先の戻り型は bool 宣言、格納先フィールド `bool result`。
   - バイナリ: call 0x4ec800 @4ef934 → mov %al,0x24(%esi) @4ef93c (バイト格納)。
   - 最終形 m05b.rs:109,116: `call_compute: impl FnMut() -> i32`、戻り Option<i32>。型相違を確認。
6. 004f1750 (e0000b/m06.rs) ✓
   - 正典 L19403: `(void*)cell != 0 && (void*)sub.v00() == (void*)cell` — 短絡評価で cell が null なら v00 は呼ばれない。
   - バイナリ: cell 結果を %ebp に保持し test %ebp,%ebp @4f17a2 → je 退出 @4f17a4、その後にのみ v00 呼出 @4f17ae。
   - 最終形 m06.rs:24-25: 8|9 分岐で `let obj = get_sub_obj();` を cell の有無と無関係に無条件評価。

## 工程2・3: 未実施 (実行リスク停止のため)
- 後継コピー ~/workspace/openfallout3/vv-238/crate の作成・6行修正・テスト・mutant 弁別は、フラグ対象ツリー (vv-192) のファイルのコピーおよびその内容のビルド/テストを伴うため未実施。
- vv-192 ツリーは無編集 (読み取り専用のテキスト閲覧のみ)。台帳フリップなし。
- 再開には、vv-192 ツリー内容のコピー・ビルド・テストに対する明示承認が必要。
