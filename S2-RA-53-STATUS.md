# S2-RA-53 独立再監査 — VA 00b39410 `select_pass_list`
## ファイル: src/bsshader/bsshaderproperty.cpp (台帳 G007) / モジュール: crates/fo3_gamebryo_core/src/b010_shader_b.rs @ a85924c

開始: 2026-12-07 18:23 JST。本レーンは当該コードの著者ではない (VV-35 の修正を冷判定)。
対象は本行1行のみ。同ファイルの他2行 (VA 00b2ad00 / 00b2add0) は監査レーンの
(a) drafted-match 判定済みで本レーンの対象外。

## 正典の実読 (f3_decomp/src/bsshader/bsshaderproperty.cpp L927-966, @fnv 0x00bb73f0)

1. `shaderSlot = (int*)((char*)geometry + 0x9c)` を計算。
2. `pass = (arg4 << 8) | arg2`。
3. `arg4 == 7` → 0 を返す (他の副作用なし)。
4. `if (shaderSlot)`: `shader = shaderSlot[2]`; shader が非 null なら
   `alpha = *(float*)(shader + 0x3c) * m_fAlpha`、null なら `alpha = m_fAlpha`。
   その後 `FUN_00ba8ab0(alpha)` (不透明度設定) を呼ぶ。
5. `arg4 == 0xf`: `CreateSpawnedObjectIfMissing(1)` を常時呼ぶ →
   専用列 (+0x54) の `iSize == 0` のときだけ `Add(geometry, 0x237, true, 0,0,0,0,0)`
   し `m_pBase[0]->m_ucLightIndex = 0` → 専用列を返す。
6. 通常列: `m_uiPass != pass` のときだけ `FUN_00ba95e0(1)` → `iSize = 0` →
   `Add(geometry, 0x236, true, 0,0,0,0,0)` → `m_ucLightIndex = 0xa` →
   `m_uiPass = pass` の順。通常列を返す。
台帳 G007 行308 のトレースは上記と一致 (台帳欠陥なし)。

## 要素別判定 (下書き最終形 @ a85924c)

- パスキー: 下書きは通常分岐内で `(arg4 << 8) | arg2` を計算。正典は冒頭で計算するが
  純粋計算 (副作用なし) で、0xf 分岐では未使用。計算トレースに差なし。一致。
- `arg4 == 7`: 下書きは alpha 呼び出し・両コールバックより前に `None` を返す。一致。
- alpha 計算: `Some(a) => a * own_alpha.alpha` / `None => own_alpha.alpha` は正典の
  「shader 非 null → 係数 × 自身 alpha / null → 自身 alpha」と正確に対応し、乗算の
  順序 (係数 × m_fAlpha) も一致。その後 `own_alpha.set_alpha(alpha)` = FUN_00ba8ab0
  呼び出しで、0xf 分岐・通常分岐の前に実行される順序も正典どおり。一致。
- 0xf 分岐 (VV-35 修正1・2): `ensure_spawned(1)` を無条件で先に呼び (正典の
  CreateSpawnedObjectIfMissing(1) に対応、引数 1 一致)、`special_empty` のときだけ
  `(0x237, 0)` イベント = Add(0x237) + 光源添字 0 を記録。空でないときは追加なし。
  戻り値は Special。一致。
- 通常分岐 (VV-35 修正3): `*stored_pass != pass` のときだけ `reset_pass_state(1)`
  (正典 FUN_00ba95e0(1)、引数 1 一致) → `(0x236, 0xa)` イベント → `*stored_pass = pass`
  の順。正典の「リセット → iSize=0 → Add → 光源添字 0xa → m_uiPass = pass」の順序と
  一致。注: 正典の `iSize = 0` は下書きのシームでは列オブジェクト自体を保持しない
  設計のため独立の代入としては現れず、Add イベント列のモデルに含まれる。保持状態
  (stored_pass) の更新順・呼び出し順に影響はなく、シーム内では忠実と判定する。

## シーム抽象化の注記への判定 (VV-35 の申し送り)

正典の `if (shaderSlot)` は `geometry + 0x9c == 0`、すなわち geometry が
-0x9c のときだけ偽になる。有効なジオメトリオブジェクトへのポインタである
定義済み入力では常に真であり、alpha ブロックは常時実行される。下書きが
alpha ブロックを常時実行する (shader の有無は Option で別途表現) のは
定義済み入力の全範囲で忠実。geometry = -0x9c や geometry = 0 のような
野生ポインタ値は正典側でも参照先が無効 (geometry=0 では shaderSlot[2] の
読み自体が未定義動作) で、オーナー規則により未定義動作は一致対象外。
よって本抽象化は実在の不一致ではなく、忠実と判定する。

## 自レーンのテスト脚 (実測)

- クローン: `git clone --local` を vv-35/clone から ra-53/clone へ作成、origin を
  https://github.com/sofia-gros/OpenFallout3.git へ付け替え、git identity 設定、
  a85924c をチェックアウト (git log で確認)。
- 実行: `flock -w 1800 ~/workspace/.cargo-build.lock cargo test -p fo3_gamebryo_core b010`
  (CARGO_BUILD_JOBS=2、専用 CARGO_TARGET_DIR=ra-53/target)。
- 結果: **29 passed / 0 failed** (1013 filtered out)。本行の検証テスト
  `pass_list_rules` と `pass_list_special_branch_rules` の両方が ok。
- テスト後、専用 target ディレクトリは削除済み。

## 判定: PASS

VA 00b39410 `select_pass_list` の最終形は、正典本文 (L927-966) および台帳 G007 の
トレースと要素レベルで一致する。分岐構造・条件、呼び出し集合と順序 (復元された
`ensure_spawned(1)` の常時実行と `reset_pass_state(1)`、両方とも引数 1)、0x237 追加の
空ゲート、代入順序のすべてが一致し、VV-35 のシーム抽象化の注記は定義済み入力の
全範囲で忠実 (不一致ではない) と判定した。自レーンのテスト脚も全緑。

**これにより src/bsshader/bsshaderproperty.cpp は対象3行すべて判定済みとなり、
3/3 flip-ready としてマージキューに入る** (他2行 VA 00b2ad00 / 00b2add0 は監査
レーンの (a) drafted-match、本行は本再監査で PASS)。本レーンは何も flip しない。

完了: 2026-12-07 18:30 JST。
