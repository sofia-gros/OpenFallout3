# S2-RA-144 STATUS — VV-134 実装2行 (0052db10 / 0052dc00, f3blk_00520000_o2.cpp) の独立再照合

- 実施: 2026-12-08 (JST)。独立再照合レーン (判定のみ、実装なし・台帳フリップなし)
- 対象: VV-134 が実装した 0x0052db10 (set_objective_completed) / 0x0052dc00 (set_objective_displayed)、実装本体 `vv-134/crate/` (src/part01.rs)
- 結論: **2行とも「バグ修正済みとして確定可 (フリップ可能)」**。全要素が正典・バイナリと一致し、唯一の差異は RA-139 が特殊扱いとした null-form/quest else 節のクラッシュ回避 (プレースホルダ報告への置き換え) のみ。null 節以外の差異は 0 件 → MISMATCH 該当なし
- 検証方法: RA-139 の判定・VV-134 の実装メモは全て「主張」として扱い、正典原本 `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp` と実バイナリ `Fallout3.exe` (md5 `cca1519163124089e768cfe336c416a5`、p12-3-scratch コピーで実測一致) から独立に再検証した

## 独立検証の実測

- **正典抜粋の真正性**: vv-134/canon/0052db10.txt は正典原本 54777-54900 行とトークン数 867=867、0052dc00.txt は 27859-27958 行と 896=896 で一致 (機械比較)。
- **if の範囲**: 両関数の本体を括弧対応で機械走査し文単位の深さを実測。0052db10 の `else FUN_00547860(0)` は `if(enabled)` に結合 (内側 `if(state<=1)` ではない)、0052dc00 の `else FUN_00547860(0)` は `if(state!=0)` に結合。内側印字 = else of if(entry/objective)、quest 印字 = else of if(form/quest)。実装の match/if 構造はこれと同型。
- **書式文字列2件**: バイナリ .rdata の実バイトと NUL 終端まで機械比較 — DAT_00dd741c (file offset 0x9d5e1c) = `"Script error: objective %d does not exist in quest %s (%08X)"`、DAT_00dd73ec (0x9d5dec) = `"Script error: quest %s (%08X) does not exist."`、どちらも実装定数と完全一致。

## 0052db10 — 要素トレース (全一致)

| 要素 | 正典＋バイナリ | 実装 |
|---|---|---|
| 抽出失敗→false | 0x52db45 call 0x517950、失敗時 al=0 のまま ret | extract false → return false |
| entry 検索 | form 非null 時のみ 0x52db61 call 0x55c7d0(stage)、stage は int | Some 時のみ find_entry(quest, stage: i32) |
| flags ゲート | unsigned char @+0x3c、0x52db6f test byte [eax+0x3c],0x2 | u8 flags & 2 == 0 |
| enabled 判定 | int enabled、0x52db75 cmp dword,0 | i32 enabled != 0 |
| state<=1 | Entry.state は int 宣言、0x52db7c cmp dword [ecx+0x20],1 / **jg (符号付き)** | i32 state <= 1 (符号付き) |
| 変換値 | ((unsigned char)state&1)\|2、0x52db82-89 movzx byte / and 1 / or 2、setter 引数 int | (state as u8 & 1) \| 2 を i32 で記録 |
| 非enabled | FUN_00547860(0) (0x52db98)、state 無関係 | else 節で 0 を記録 |
| 内側印字の評価順 | 0x52dba8 id 読取り → 0x52dbac-b4 vtable+0x138 name() → stage | id 読取り → editor_id 取得 → 報告 (stage は副作用なし局所値) |
| 返値 | 全経路 true | 全経路 true |

差異は null-form else 節のみ: 正典は 0x52dbcf `mov eax,[0x0000000C]` でクラッシュし印字到達不能。実装は同書式を名称 ""・id 0 のプレースホルダで発行 — RA-139 の許容範囲内。

## 0052dc00 — 要素トレース (全一致)

| 要素 | 正典＋バイナリ | 実装 |
|---|---|---|
| 抽出失敗→false | 0x52dc35 call 0x517950 | 同左 |
| objective 検索 | quest 非null 時のみ 0x52dc51 call 0x55c7d0 | Some 時のみ find_objective |
| index/state の型 | **unsigned int** 宣言 (検索引数・setter 判定とも) | u32 (unsigned 性一致) |
| flags ゲート | 0x52dc5f test byte [eax+0x3c],0x2 | u8 flags & 2 == 0 |
| state!=0 時の bit0 検査 | 正典 int unk20 & 1、0x52dc6c test **byte** [ecx+0x20],0x1 | i32 state & 1 == 0 (bit0 判定として等価)。なければ setter(1) (0x52dc74) |
| state==0 | FUN_00547860(0) (0x52dc7f) | 0 を記録 |
| 内側印字の評価順 | 0x52dc8f GetID [ecx+0xc] → 0x52dc92-9b vtable+0x138 GetEditorID() → index | id → editor_id の順。index は %d 用に u32 as i32 のビット保存キャスト (正典も unsigned を %d へ渡す) |
| 返値 | 全経路 true | 全経路 true |

差異は null-quest else 節のみ: 正典は 0x52dcb6 `mov eax,[0x0000000C]` でクラッシュ。実装は同書式のプレースホルダ報告 — RA-139 の許容範囲内。

## スコープテスト (自ら実行し実ログを確認)

- 実行: VM 上で `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/ra-144/target`、rustup ツールチェーン 1.99.1 の cargo で `cargo test` (vv-134/crate)。実ログは `ra-144/test-log.txt`。
- 結果: **14 passed; 0 failed** (統合テスト14件、単体0件、doc-test 0件)。VV-134 の申告 (14 passed) と一致。テストの緑は一致の根拠には使っていない (根拠は上記の正典・バイナリ要素比較のみ)。
- テスト後に target ディレクトリは削除済み。

## その他

- 台帳フリップはしていない (MG レーンの仕事)。本判定により2行ともフリップ可能。
- PC には触っていない。鍵素材には触っていない。/tmp は使っていない (作業は全て ra-144/ 内)。
- 成果物: `ra-144/verdicts.tsv`、`ra-144/test-log.txt`、本ファイル。
