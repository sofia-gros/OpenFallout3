# S2-RA-35 — 独立再監査ステータス: 完了

- 対象ファイル: src/f3staging/f3blk_00500000_o2_2.cpp (ledger-G012)、VV-31 が変更した (b) 3行のみ。
  (a) 行 00519040 は本レーンの対象外 (判定していない)。
- 判定者≠実装者: 本レーンはコードを書いていない。正典本文は
  ~/workspace/openfallout3/f3_decomp/src/f3staging/f3blk_00500000_o2_2.cpp を自分で再読し、
  台帳トレース (audit/chunks/ledger-G012.tsv) と要素単位で突き合わせた。
- 監査クローン: ~/workspace/openfallout3/vm-drafts/ra-35
  (git clone --local from vv-31 @ bf34e72、対象コードは
  fo3_gamebryo_core: b014_game_a2.rs / b014_game_c.rs / 新規 b014_game_c2.rs)。
  台帳の編集・flip・push はしていない。

## スコープテスト (本レーンが自分で実行)
- `cargo test -p fo3_gamebryo_core --lib b014`
  (PATH に rustup 1.99.1 toolchain bin を追加、flock -w 1800 ~/workspace/.cargo-build.lock、
  CARGO_BUILD_JOBS=2、private CARGO_TARGET_DIR=ra-35-scratch/target、実行後削除済み)
- 結果: **22 passed / 0 failed** (1013 filtered out)。警告13件は既存ファイル由来で VV-31 の報告と同一。
  本ファイル分: condition 3件、world_reset 2件、model_switch 2件、model_scene 1件が含まれ全て ok。

## 行ごとの判定

### 00504f60 reset_world_state (b014_game_c.rs) — **PASS**
- **台帳トレースの欠陥を明示的に確認する。** 正典本文 (f3blk_00500000_o2_2.cpp:340) は
  `if(!FUN_004543f0())flags4C|=1;` で、条件が付くのはこの1文だけである。
  台帳 G012 のトレースは `IF(!FUN_004543f0())` の後に全代入・全呼び出しを並べ末尾に ENDIF を
  置いており、条件範囲を誤読している。VV-31 の読み (台帳より正典本文が優先) は正しい。
  台帳側の訂正候補として確定してよい。
- 下書きとの要素照合: 先行4代入 (value70=0, valueD0=0, flags4C=0, parentFlags4E=0) →
  条件付き flags4C|=1 のみ → 無条件の value7C=0.f, value40=0, value44=0, value90=1.f,
  value74=0, value78=0, value94=0.f, value98=0.f → FUN_005042a0 相当の呼び出し →
  valueC8=大域 float, value9C=0, value48=0, valueCC=0.f → reference Clear, mapD4 Clear,
  mapE0 Clear。順序・条件範囲・定数すべて一致。value7C/valueC8 は正典どおり f32。
  (flags4C のフィールド幅は下書き i32 / 正典 unsigned char だが、代入値は 0 と |=1 のみで
  計算結果に差は出ない。)

### 00511510 condition_value / GetCurrentAIProcedure (b014_game_a2.rs) — **PASS**
- 冒頭 *result=0.0、正典の4条件 `ref && v64() && base && FUN_00766020()` の短絡順序どおり
  (refr_valid → has_base → has_record)。4番目の記録存在チェックは追加済み。
- kind = category_of(record_group, base_kind) の引数順、種別18+特殊フラグ→kind=10 の差替
  (短絡 &&) とも正典どおり。
- 種別→値の対応表は正典本文と全件一致 (数え直し: 48ケース + default -1.0。
  0→0, 2→1, 3→2, 13→3, 12→4, 16→5, 20→6, 1→7, 4→8, 18→9, 5→10, 6→11, 7→12, 9→13,
  8→14, 15→15, 10→16, 53→17, 11→18, 14→19, 17→20, 22→21 … 25→24, 27→27 … 40→40,
  44→41, 50→42, 49→43, 47→44, 43→46, 41→47, 51→49, 52→50)。抜け種別 (21, 26 等) は
  正典でも default -1.0 行きで一致。
- case 42: 既定 45.0 → script あり時の分岐接続は正典どおり else-if が kind==3 に付く形
  (台帳トレースの ELIF 接続先とは異なるが、正典本文が優先)。index=value+1、index<7 で
  値表、kind 0..3 (符号なし比較) で種別表。値表/種別表は f32 引数で f64 へ正確に拡張して代入
  (正典の float 配列→double 代入と一致)。
- コンソール記録は `if(console_mode)` の中だけ、return true は無条件 — ともに参照チェックの
  if の外にあり、正典本文どおり。無効入力でも result=0.0 のまま記録され true が返る。
- 注記 (不一致ではない): case 42 の index は下書き入力型が usize のため負の script value を
  表現できない (正典は int で value=-1→index 0、value<=-2→範囲外)。シーム入力の表現範囲の
  話であり、本体計算 (式・順序・境界) は一致している。

### 00507cd0 prepare_model_scene + apply_model_state_switch (b014_game_c2.rs / b014_game_c.rs) — **PASS**
- 前段シーム (prepare_model_scene) の呼び出し順・引数は正典どおり:
  モデル非空→読込 (load 引数 0,1,1,0,0 はシーム内) → シーン有→カメラ探索 / 無→camera=0 →
  カメラ無→警告 (DAT_00dd0b20 相当) →シーン空化→モデル解放 の順序が正典と一致 →
  シーン残存を再判定してから Bit5 付随呼び出し (-時刻) →更新→アニメ判定 (animated==-1 のみ)
  →位置警告→錐台警告。正典で Update 構築が Bit5 判定より前にある点は局所構築のみで
  ゲームに見える計算の差はない。
- アニメ判定の内部チェーン (制御子 Get(0)、2種の補間子キャスト、キー数検査、
  Animated 検査、ctrl がある場合のみ -1→0 の確定) は detect_animation シームの内側であり、
  外側は「-1 のときだけ呼び、戻り値をそのまま代入」する形で、正典の定義済み計算を
  落としていない。シーム境界として妥当と判定する (内部はシーム実装側の保証範囲)。
- 錐台判定 (frustum.top/frustum.right < double 閾値) と位置比較もシーム述語の内側で、
  呼び出し位置・順序は正典どおり。
- 後段: switch 前の input=arg / active=true の記録あり。種別0/1/2 の代入と
  種別2・モード3 の条件 (blend>0.0f ? blend : 既定値) は正典どおりで、早期 return は無い。
  switch 後のリセット群 (value1974/1978=0.0、位置2つ=番兵)・状態処理・最終呼び出し
  (secondary_call) は全種別で無条件実行 — 正典本文どおり
  (台帳トレースは最終呼び出しを else-if 枝内・switch 内に置いていたが、これも正典本文が優先)。
- 状態イベントの else-if 接続: 第1条件は (state 有 && 未通知) 全体で、正典どおり。
  state が無い場合も第2枝 (通知済 && モード≠2 → 通知解除+イベント1) が発火する。
  両枝とも正典どおり通知フラグの変更がイベント送信より前にある。
  注記 (不一致ではない): 状態ビット (Bit2||Bit3||Bit4) の評価はシーム呼び出し側で
  無条件に行われるが、ビット検査は副作用のない純粋述語であり計算結果は変わらない。

## まとめ
- 3行すべて **PASS** (MISMATCH 0行)。3行とも flip-ready と判定する (flip 自体は本レーンでは行わない)。
- 台帳訂正候補: 00504f60 の条件範囲 (確定)、00507cd0 の最終呼び出しの配置も台帳トレースと
  正典本文が食い違う (正典本文が正)。00511510 の case 42 の ELIF 接続先も同様。
