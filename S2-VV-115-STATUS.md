# S2-VV-115 STATUS — f3blk_00640000_o2.cpp 不一致5行の修正 (RA-122 仕様)

- 開始: 2026-12-08 04:26 JST。仕様出典: ra-122/verdicts.tsv + S2-RA-122-STATUS.md。
- 対象: 00642440 / 0064bfd0 / 0065aef0 / 0065b860 / 0065c280。
- 作業 dir: ~/workspace/openfallout3/vv-115/ (逆アセンブル証拠: fun_00642440.asm / fun_0047ca30.asm / f32_trace.txt)。

## 精度係争 (00642440 単語数) — バイナリ証拠と結論

対象: Fallout3.exe (p12-3-scratch 保管分、imagebase 0x400000) を objdump で直接逆アセンブルし、
呼出側 0x642440 と被呼出関数 0x47ca30 の機械語を自分で読んだ。

### 証拠
1. **被呼出関数 (0x47ca30) の署名と幅**: 冒頭 `flds [esp+4]` / `flds [esp+8]` — 引数は
   4 バイト単精度を 2 個 (cdecl)。内部は `fdivrp` の直後に `fstps` (単精度で格納→再ロード)
   で商を f32 に丸め、補助関数 0xc00690 (fstpl + cvttsd2si = 切り捨て変換) で整数部を取り、
   小数部を **f64 定数 0.5** (0xdb7de8 の 8 バイト = 0.5) と `fcompl` で比較し、
   小数部 >= 0.5 で +1、それ以外は切り捨て、最後に `fimull` して `fstps` で返す。
   すなわち「b * round_half_up(f32(a/b))」を f32 で返す関数。正典宣言 (float,float)->float と一致。
2. **呼出側 (0x64272e–0x642846) の格納幅**: skill・current は `fstps` で f32 格納。
   current の上限比較だけが `fldl` (f64 定数 100.0 @0xdba730) で行われ、選択値は
   `flds` (f32 定数 100.0 @0xdc0bc8) / `fstps` で f32。remaining・divisor・ratio・
   積 (high-low)*ratio はいずれも `fstps` で **f32 に丸めてから** 次に使われる。
   倍精度のメモリ格納は皆無。f64 が現れるのは定数ロード (比較・フォールバック) のみ。
3. **ratio の内部だけ拡張精度**: divisor 検査後、`fdivrs` (remaining/divisor) と
   `fld1; fsubp` (1 - 商) は x87 内部 (80bit) で続けて計算され、`fstps` で 1 回だけ
   f32 に丸められる。除算と減算の間に f32 丸めは無い。
4. **定数の格納幅 (実測)**: 0xdb7de8 = f64 0.5 (divisor==0 時の ratio フォールバックであり、
   同時に被呼出関数の小数部閾値)。0xdb8c48 = f64 1000.0 (入力間隔の分子)。
   0xdba730 = f64 100.0、0xdc0bc8 = f32 100.0、0xdb5744 = f32 4294967296.0 (符号なし変換補正)。
   → seam 既定値だった ratio 0.5 と入力間隔基準 1000.0 は **バイナリで実証済み** に変わる。
5. **最終変換**: 呼出側は戻り値を制御ワード切替 (切り捨て) + `fistpll` で整数化し、
   low と 32bit ラップ加算、`cmp 20; jbe` の符号なし比較で >20 のみ 20 にする。

### 結論
- **正典形は「全ての中間値が f32、ただし ratio の除算+減算だけは拡張精度で計算して
  最後に f32 へ 1 回丸める」形**。VV-111 の f64 モデル (中間値を f64 のまま保持し
  f64 で丸める) は格納幅の証拠に反し棄却。RA-122 の純 f32 モデル (演算ごとに f32 丸め)
  は主要判別行 (90,0→7 / 120,0→2) では一致するが、ratio の丸め位置がバイナリと違い
  120,25 と 120,50 でバイナリと食い違う。規則 (食い違えばバイナリ優先) により
  バイナリトレース形を採用する。
- 独立計算 (Python の有理数厳密計算で x87 トレースを再現、実装出力からは逆算していない。
  詳細 f32_trace.txt) による確定値: **science=90,A=0 → 7 / 120,0 → 2 / 120,50 → 20 / 150,0 → 20**。
  120,50 の内訳: ratio = f32(1 - 70/50) = -0.4000000059604645、積 = -6.0000000894 → f32 で -6.0、
  丸め結果 -6、count = 5 + (u32)(-6) = 4294967295 > 20 → 20。
  (RA-122 の「120,50→0 は両精度で一致」は純 f32 形と f64 形については正しいが、
  バイナリの拡張精度 ratio では -6.0 に着地するため 20 になる。仕様とバイナリが
  食い違う点として明記する。)
- golden word_count 行は上記トレースモデルで全 40 行を独立再計算し、変わる行のみ差し替える
  (変更行: 90,0: 6→7 / 120,0: 3→2 / 120,25: 2→1 / 120,50: 0→20)。

## 行単位の結果
- 00642440: 修正済み (BASE hacking.rs)。(A) word_count をバイナリトレース形へ
  (中間値 f32、ratio のみ拡張精度→f32 1 回丸め、丸めは被呼出側の f32 手続き)。
  seam 既定値 0.5 / 1000.0 はバイナリ実測で確定した旨へ doc 更新。
  golden は独立再計算で 4 行差替 (90,0: 6→7 / 120,0: 3→2 / 120,25: 2→1 /
  120,50: 0→20)、golden_gen.py も同モデルへ更新。(B) 特殊分岐に
  form_present ガードを追加し、特性 0x1006=1.0 設定と件数フィールド=4 代入の
  host 操作を追加。(C) 単語選択の後・ラベル対の前にルートタイル特性 0x1004
  ラベル設定を追加。(D) 大域ラベルポインタ代入をタイル取得前に host 操作として追加。
  判別テスト: word_count 境界 4 件 (90,0→7 / 120,0→2 / 120,50→20 / 150,0→20)、
  メニュー生成順序と特殊分岐ガードのテストを追加。
- 0064bfd0: 修正済み (p12hud hud/state.rs, hud/markers.rs)。(A) NearFade 引数を
  seam 供給値 near_fade_limit に統一 (値は決めず未証明と明記。alpha_base と
  f32::MAX の使用を廃止)。(B) 目標 alpha に objective_alpha_enabled ゲートを
  追加し、偽なら alpha=None。(C) normalize_heading の分数化を double 除算へ、
  目標 mapped 上限を f64 加算→f32 化へ。(D) 発見の二乗距離を x,y,z 順
  (長さ二乗の定義どおり) へ。from_refr の skip_compass はレコードヘッダー
  フラグ bit11 (初期無効) から実供給に接続。半径は参照ごとの供給経路が
  無いため未接続・未証明と型 doc に明示。
- 0065aef0: 修正済み (BASE lockpick.rs pick_move)。パッド分岐の丸め位置を
  正典形へ: normalized = ((count as f64 / 除数) as f32)、
  powered = ((normalized as f64).powf(冪) as f32)、
  delta = ((powered as f64 * 倍率) as f32)。判別テスト追加
  (count=5, 除数=3, 冪=2, 倍率=10 → 27.777777。旧形では 27.777779 で落ちる)。
- 0065b860: 修正済み (BASE lockpick.rs setup_sweet_spot)。unit を
  ((rand_u32 as f64) * 2.3283064365386963e-10) as f32 へ。
  ただし注意: バイナリの定数はビット単位で正確に 2^-32 (0x3df0000000000000)
  であり、2 の冪の乗算は丸めと可換なため、旧形 (先に f32 化) と新形は
  全入力で同値になる (乱数 20 万件で実証)。RA-122 の「2^24 以上で結果が
  変わる」は積の f64 値については正しいが、後段の f32 化で差が消える。
  正典本文の本文側キャスト表記と補助関数の表記が食い違う点は、
  逆アセンブル (変換直後に単精度格納が無く fmull で直接乗算) で
  補助関数側 (直接 double 化) が正しいと確定した。形を正典に合わせ、
  判別不能であることはここに明記する。
- 0065c280: 修正済み (BASE lockpick.rs update)。(A) 導入スキップフラグ
  (intro_skip_pending) とクラスゲート入力 (class_allowed) を追加:
  フラグが立っている間はゲート+解除キーまで早期 return。状態 2 の
  バインド代入 (intro_binding)、状態 3/4 のゲート時解除、状態 5/6 の
  ゲート条件も再現。(B) 状態 2: (参照なし || 残数あり) 分岐内で
  入力保持→状態 3、ピック移動を毎フレーム呼ぶ (テンプレート seam)、
  減衰は分岐の外・ゲート内へ移動。(C) stop_angle_deg フォールバックを
  update から除去。停止角は move_pick が書いた場合のみ有効で、
  未供給なら回転・遷移判定を保留。(D) 解錠遷移: 参照あり=状態を
  変えず副作用フラグのみ、参照なし=状態 6。(E) 状態 7 (ExitCheck) と
  Exited イベントを追加。(F) 閾値 30/60 はバイナリの double 定数を
  実測して確定 (0xdbe1e8 = 30.0、0xdb3e10 = 60.0)。比較は double で行う。
  呼出側 (BASE fo3_viewer/src/ui/lockpick.rs) の TickFrame 構築に新
  フィールドの既定値を追加。

## テスト (実ログ裏付け)
- BASE fo3_ui (flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 target、cargo test
  --offline -p fo3_ui): 単体 **464 passed / 0 failed** (VV-111 時点 459 から
  新規 5 件: turning_holds_without_supplied_stop_angle / intro_skip_gate_
  blocks_until_key / class_gate_blocks_positioning_body /
  pick_move_pad_rounding_positions / sweet_spot_rand_conversion_form)、
  golden_formulas 1 passed (新 word_count 行を含む)、golden_real_data
  2 passed、doctest 0。cargo プロセスの実行とログを実読して確認。
- BASE fo3_viewer: cargo check --offline が完走 (警告のみ)。TickFrame 新
  フィールドの呼出側変更がコンパイル可能であることを確認 (VV-111 時点の
  テストビルド不可は getrandom の環境制約で、check は通過)。
- p12hud (fo3_viewer): p12hud-src はワークスペースルートを持たないため
  vv-115/hudws に複製し BASE のルートを持ち込んで実行 (スナップショット
  自体の既存不整合 E0382/E0609 はスクラッチ側でのみ最小補正、p12hud-src
  本体は無変更)。hud 絞り込み **12 passed / 0 failed** (compass_place_
  pixel_mapping の NearFade/ゲート追加アサート、発見系テストを含む)、
  全体 **64 passed / 0 failed** + 統合テスト 1 passed。
- 判別テストの旧形失敗確認: word_count は旧 golden 行そのものが旧形の出力
  (90,0=6 / 120,0=3 / 120,50=0) であり新形テスト値と異なることで確認。
  pick_move パッドは Python の f32 厳密計算で旧形 27.7777786… ≠ 正典形
  27.7777767… を確認。0065b860 は上記のとおり旧形と判別不能 (理由を明記)。
- FULLTEST は実行していない (オーナー停止指示)。専用 target dir と
  hudws スクラッチは終了後に削除済み。

## コミット
- BASE クローンに c4c11eb (push なし)。p12hud-src は git 管理外のため
  コミットなし。

## 命名監査
- 今回触った Rust ファイル (hacking.rs / lockpick.rs / fo3_viewer 側
  ui/lockpick.rs / hud/state.rs / hud/markers.rs) を grep し、逆コンパイル
  由来識別子 (FUN_/DAT_/Cls_) は 0 件。golden_gen.py の docstring には
  Phase 11c 以来の既存参照が残るが、今回の編集では追加していない
  (対象範囲外として未変更)。
