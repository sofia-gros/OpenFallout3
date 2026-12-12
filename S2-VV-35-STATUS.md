# S2-VV-35 検証レーン — src/bsshader/bsshaderproperty.cpp (台帳 G007)

開始: 2026-12-07 18:14 JST。担当行: 台帳 G007 で当ファイルの行は全22行、そのうち
19行は「現代化層」(対象外)、残り3行が「関数がない未実装」= 本レーンの対象3行。

## 対象行と正典照合 (f3_decomp/src/bsshader/bsshaderproperty.cpp で実読)

1. VA 00b2ad00 — BSShaderProperty の不透明度設定 (@fnv 0x00ba8ab0, canon L60-69)
   トレース: 旧 alpha(+0x28) と新値が 1.0 境界を跨ぐ (旧>=1&&新<1 || 旧<1&&新>=1)
   とき +0x38 の int を 0 にし、その後に新 alpha を +0x28 へ代入。台帳と一致。
2. VA 00b2add0 — 後処理の深さ上書き (@fnv 0x00ba8be0, canon L217-222)
   トレース: 基底処理 (引数) を先に呼び、フラグ & 0x4000000 > 0 なら深さ = 1.0f。台帳と一致。
3. VA 00b39410 — レンダーパス列の選択 (@fnv 0x00bb73f0, canon L927-966)
   トレース: pass=(arg4<<8)|arg2 を計算 → arg4==7 なら 0 を返す → ジオメトリ+0x9c の
   スロットがあれば、その+8 のシェーダの +0x3c 係数 × 自身 alpha (無ければ自身 alpha)
   を不透明度設定へ渡す → arg4==0xf なら生成確認呼び出し(1) を常に行い、専用列が
   空のときだけ 0x237 で追加し光源添字 0、専用列を返す → 通常列は pass が前回と
   違うときだけ リセット呼び出し(1) → 件数 0 → 0x236 で追加し光源添字 0xa →
   pass を記録。通常列を返す。台帳と一致。

## 下書きの所在
- step2-scratch-nextwave-b010/work/crates/fo3_gamebryo_core/src/b010_shader_b.rs
  (B010 下書きコミット abe408c 系)。vm-drafts/ 配下のクローンには当モジュールなし。

## 下書きの要素監査 (途中)
- 行1 set_alpha: 条件・代入順とも正典一致 → (a) drafted-match 候補
- 行2 forward_and_apply_depth: 転送が先、フラグ判定後に深さ代入 → (a) 候補
  (Rust では `flags & 0x4000000 > 0` は (& が比較より優先) 正しく解釈される)
- 行3 select_pass_list: 不一致あり → (b) 修正対象
  * 0xf 分岐で「生成確認呼び出し(1)」が無い
  * 0xf 分岐の追加イベントが無条件 (正典は専用列が空のときだけ追加)。
    引数 special_empty を受け取りながら捨てている
  * 通常列の作り直し時に「リセット呼び出し(1)」が無い

## 結果 (完了 2026-12-07)

分類: (a) drafted-match 2行 / (b) 自レーンで修正 1行 / (c) hold 0行

- (a) VA 00b2ad00 set_alpha: 条件 (旧>=1&&新<1 || 旧<1&&新>=1) → 作業値 0 → 代入、
  の順序まで正典と一致。
- (a) VA 00b2add0 forward_and_apply_depth: 基底転送が先、(flags & 0x4000000) > 0
  で深さ = 1.0f、正典と一致。
- (b) VA 00b39410 select_pass_list を vv-35/clone で修正:
  * 0xf 分岐に生成確認コールバック ensure_spawned(1) を常時追加
  * 0x237 追加イベントを special_empty のときだけに限定 (従来は無条件)
  * 通常列の作り直し時に reset_pass_state(1) コールバックを追加
  * テスト pass_list_special_branch_rules を追加、pass_list_rules を新シグネチャへ更新
  残る抽象化の注記: 正典の「ジオメトリ+0x9c スロットが非 null」判定は下書きの
  シームに表現が無く (ジオメトリ自体を渡さない設計)、実質 null になるのは
  ジオメトリ = -0x9c の場合のみで通常到達不能。再監査レーン向けに明記する。

コミット: a85924c (vv-35/clone、ローカルのみ・push なし)
テスト: cargo test -p fo3_gamebryo_core (flock + CARGO_BUILD_JOBS=2 + 専用 target)
  - b010 フィルタ: 29 passed / 0 failed (新規 pass_list_special_branch_rules 含む)
  - クレート全体: 1042 passed / 0 failed
  - テスト後 target ディレクトリは削除済み

台帳の欠陥: なし。3行とも台帳トレースは正典本文と一致していた。
ファイルの役割: 描画時に各ジオメトリへ適用するシェーダの不透明度・深さ上書きと、
どのレンダーパス列を使うかの選択を担うゲーム描画の中核部品。
