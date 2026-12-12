# S2-RA-03 STATUS (独立再監査レーン RA-03 / 実装者 VV-03・VV-03F と別人)

- 開始: 2026-12-07 15:23 JST
- 対象: canon src/f3staging/f3blk_009a0000_o2.cpp、台帳 G029 の 7 行 (009a83a0, 009b5e60, 009b8200, 009baee0, 009bf0c0, 009bbc70, 009bd4a0)。VV-03/VV-03F の自己判定で flip され差し戻された行の最終形を独立判定する。
- 最終形: vm-drafts/vv-03 @ commit 49fc62b3f5f68c98cecb88828d5f4b8734bc4d6e (git rev-parse で実測確認済み)。対象ファイル: b078_shapes.rs / b078_agents.rs / b078_core.rs。
- 正典: f3_decomp/src/f3staging/f3blk_009a0000_o2.cpp の各行本体を自分で再読済み (009a83a0=2371行〜, 009b5e60=1049行〜, 009b8200=878行〜, 009baee0=1055行〜, 009bf0c0=1061行〜, 009bbc70=1424行〜, 009bd4a0=3015行〜, コピー callee 本体 009bcfd0=2756行〜)。
- 進捗: 正典・移植両側の要素記録を作成済み。スコープテスト実行中 → 結果を追記する。
- コード編集・コミットは一切しない (読み取り専用監査 + テスト実行のみ)。

## 行別判定 (要素単位)

### 009a83a0 — sampled heightfield tree shape ctor (b078_shapes::new_sampled_height_field_tree)
正典要素: (1) 基底参照オブジェクト初期化で自参照カウント=1、(2) 基底形状初期化 userData=0・種別=9、(3) 子コンテナ構築: 子ポインタ格納 → 子の参照加算呼び出し (カウント加算は子のサイズ/フラグ語が非ゼロのとき、という条件は呼び出し先側の要素)、(4) 未初期化メンバー unk18 (初期化子なし=不定、何も一致させるものがない)、(5) 真偽値メンバー = 引数 value。(3) が (5) より先。
移植要素: add_reference シームを 1 回呼び (構造体構築=子格納と同時点、真偽値設定より前) → { child, flag=value, kind=9 }。
判定: **PASS** — 既知論点の参照加算副作用は存在し、回数1・位置 (子構築時、真偽値格納前) とも正典と一致。種別 9・真偽値も一致。userData=0 と自参照カウント=1 は基底初期化としてモデルに吸収 (本行の観測可能要素は全て対応)。unk18 は正典でも未初期化のため対象なし。

### 009b5e60 — alloc64 forward4 factory (b078_agents::create_alloc64_forward4)
正典要素: アロケータ解決 → alloc(0x40, 0x1f) → r->w = 0x40 (確保直後・初期化前) → return init(a, b, c, d)。
移植要素: alloc(0x40, 0x1f) → record_size(0x40) → return init(args[0..3] を順に)。
判定: **PASS** — 定数 (0x40 / 0x1f / 記録値 0x40)、順序、引数順、戻り値の素通し全て 1:1。

### 009b8200 — alloc64 init-last-only (b078_agents::create_alloc64_init_last_only)
正典要素: alloc(0x40, 0x1f) → r->w = 0x40 → init(d) のみ呼び出し (a, b, c は未使用)、戻り値なし。
移植要素: alloc(0x40, 0x1f) → record_size(0x40) → init(d)、戻り値なし (引数 d のみを取る署名)。
判定: **PASS** — サイズ記録 (0x40) の位置・定数、第4引数のみ使用、void 性まで一致。

### 009baee0 — alloc24 forward4 factory (b078_agents::create_alloc24_forward4)
正典要素: alloc(0x18, 0x1f) → r->w = 0x18 → return init(a, b, c, d)。
移植要素: alloc(0x18, 0x1f) → record_size(0x18) → return init(順に4引数)。
判定: **PASS** — 全要素 1:1。

### 009bf0c0 — alloc28 forward4 factory (b078_agents::create_alloc28_forward4)
正典要素: alloc(0x1c, 0x1f) → r->w = 0x1c → return init(a, b, c, d)。
移植要素: alloc(0x1c, 0x1f) → record_size(0x1c) → return init(順に4引数)。
判定: **PASS** — 全要素 1:1。

### 009bbc70 — symmetric heightfield agent factory (b078_agents::create_symmetric_heightfield_agent)
正典要素: (1) アロケータ解決、(2) alloc(sizeof, 31) — sizeof は対象型レイアウト (vtable 4 + サイズ/参照語 4 + 4語 = 0x18 = 24)、(3) agent->memorySizeAndFlags = 24 (sizeof と同値)、(4) 非ゼロ前提 (__assume、実行時分岐なし)、(5) 配置構築: 内側エージェントへ (second, first, input, manager) の順で渡す (ボディ入替、input/manager は順序どおり)、(6) return agent。
移植要素: allocate(31) → store_size() → forward(body_b, body_a)、戻り値なし。
判定: **MISMATCH** — 順序とボディ入替と タグ 31 は一致するが、次の正典要素に対応要素がない:
  - M1: 確保呼び出しのサイズ引数 24 が移植側に現れない (allocate シームは タグ 31 のみを受ける)。
  - M2: サイズ記録の値 24 が移植側に現れない (store_size シームは値を受け取らない)。兄弟行 (forward4 系) では記録値が明示されているのと対照的。
  - M3: 構築へ渡す第3・第4引数 (input, manager) が移植側 forward シームに渡されない (2 引数のみ)。
  - M4: 正典は構築したエージェントを返すが、移植関数は何も返さない。
  → 専用関数の追加自体は確認したが、定数 24 と引数 2 件と戻り値が要素レベルで欠落しており 100% 一致ではない。

### 009bd4a0 — block holder build (b078_core::build_block_holder + ValueBlock::copy_from_block)
正典要素 (本体 3019–3059 + コピー callee 本体 2756–2790 を自分で再読して確定):
  E1. b = 保持者の内蔵ブロック
  E2. m20 (0x20) = 最大値定数 3.402823466e+38F ← 事前書込み
  E3. unk00 = rec->unk00
  E4. m40 = 0.0f, 続いて m44 = 0.0f ← 事前書込み
  E5. コピー呼び出し (元 = rec の内蔵ブロック)。callee の書き込み集合は raw オフセットで: スカラー 0x00,0x04,…,0x1c (float×8)、0x20、0x24、0x30、0x34、0x38、0x3c + memcpy 0x40–0x6f (48 バイト)。書かないのは 0x28 / 0x2c のみ。よって E2 は 0x20 コピーで、E4 は memcpy 先頭 8 バイトで、それぞれ上書きされる **死に書き込み**。最終状態: 0x20 語 = 元ブロックの 0x20 語、0x40/0x44 = 元ブロックの同オフセット語、0x28/0x2c は保持者側の従前値が残る。
  E6. if (rec の追加バッファポインタが非 null) memcpy(buf, それ, 0x1008)
  E7. return this
移植要素 (最終形 49fc62b):
  E1'. block = ValueBlock::new() (保持者の内蔵ブロック)
  E2'. block.mid_float = f32::MAX (同順序・同定数)
  E3'. head = record.head
  E4'. block.tail_floats = [0.0, 0.0]
  E5'. copy_from_block: floats[0..8] 昇順 (0x00–0x1c) → mid_float (0x20) → alpha (0x24) → beta → gamma (0x30) → delta (0x34) → epsilon (0x38) → zeta (0x3c) → tail_floats (0x40/0x44) → coefficients (0x40–0x6f の一括コピー)。gap_a / gap_b (0x28/0x2c) は書かない。書き込み集合・順序とも正典の raw 集合と一致し、E2'/E4' が死に書き込みになる点 (最終値 = レコード側の値) も一致。
  E6'. if let Some(extra): buffer = extra[..0x1008] (条件・長さ 0x1008 一致)
  E7'. BlockHolder { head, buffer, block } を返す
判定: **PASS** — VV-03H の確定どおり、事前書込み 2 件は実在の死に書き込みであり、最終形はその最終状態まで含めて正典と一致する。観察事項 (判定は変えない): 移植の統合 ValueBlock は両正典ビューのフィールドを併記するモデルであり、正典オフセットに対応しない余分なフィールド 1 個 (beta) のコピーを含むが、正典オフセットの最終値・書き込み順序はどれも変わらない。

## スコープテスト (実測、RA-03 自身が実行)
- 2026-12-07 15:3x JST、クローン vm-drafts/vv-03 @ 49fc62b で実行: flock -w 1800 ~/workspace/.cargo-build.lock + CARGO_BUILD_JOBS=2 + private target (target_priv_ra03) + cargo test -p fo3_physics (rustup toolchain 1.99.1 を PATH に明示)。
- 結果: unit **63 passed** / 統合 **1 + 2 passed** / doc 0 / **failed 0**、exit 0。VV-03 / VV-03F の実測 (63+3, 0 failed) と一致。
- private target は実行後に削除済み。作業ツリー clean (git status --porcelain 出力なし)。コード編集・コミットなし。
- 逆コンパイル由来識別子 grep (対象3ファイル b078_shapes.rs / b078_agents.rs / b078_core.rs): FUN_ / DAT_ / Cls_ いずれも **0 件**。

## 完了
- 監査完了: 2026-12-07。判定は上記のとおり PASS 6 / MISMATCH 1 (009bbc70)。

## まとめ
- PASS 6 / MISMATCH 1 (009bbc70)
- 009bbc70 以外の 6 行は re-flip 可。009bbc70 は上記 M1–M4 の要素欠落が解消されるまで re-flip 不可。
