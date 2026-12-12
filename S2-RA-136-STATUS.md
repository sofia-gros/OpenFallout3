# S2-RA-136 状態 — VV-126 実装161行 (f3blk_00520000_o2.cpp) の独立再照合

- レーン種別: 独立再照合 (判定のみ。実装なし・台帳フリップなし)
- 実施: 2026-12-08 (JST)。判定者≠実装者。VV-126 のメモ・トレース・テスト結果は全て主張として扱い、判定根拠にしていない。
- 正典: `f3_decomp/src/f3staging/f3blk_00520000_o2.cpp` (読み取り専用) を161行全行について自分で実読し要素トレースを作成。バイナリ: `Fallout3.exe` (p12-3-scratch のコピー、md5 `cca1519163124089e768cfe336c416a5` — RA-135 が用いた個体と一致) の objdump 逆アセンブルと .rdata/.data の LE デコードで型・精度・定数を裏付け。
- 成果物: `ra-136/verdicts.tsv` (161行全行)、本書、`ra-136/test_ra136.log` (自前テスト実行ログ)、`ra-136/canon/` (正典抜粋)。

## 判定結果: PASS 156行 / MISMATCH 5行

### MISMATCH 5行の内訳

1. **0x00529ae0** (part09 result_from_parent_presence): 正典は親ノードの unk0C を value へ代入してから評価 worker FUN_00516790(&value, out) を呼ぶが、実装は value=0 のまま渡す (debug ログも 0)。実装 docstring の「正典は値を代入しない」は正典本文 (20091-20093行) と矛盾。GetParentRef の結果が常時 0.0 になる観測差。
2. **0x0052aae0** (part09 set_npc_barter_gold): 下記の専用節参照。印字値のタイミング/型の通常差異があるため MISMATCH。空 NPC 経路については「バグ修正済み候補として切り分け」が妥当と判定。
3. **0x0052b400** (part02 apply_float_to_actor_target): 正典は TLS フラグが立てば actor の有無によらず (double)value をコンソール出力するが、実装は `actor_present && tls_debug` と余分な条件を加えており、actor==null かつ TLS 時に出力が欠落する。適用経路自体は一致。
4. **0x00534140** (part11 result_from_reaction): 正典の反応 worker は抽出した form 本体を引数に取る (actor->FUN_00551350(form)) が、実装の抽出は form を名前 String に縮約して本体を捨て、reaction クロージャは actor しか受け取らない。同じ計算を行う生産者が実経路に存在しない。
5. **0x00536b30** (part04 add_perk_rank_if_below_max): 正典のランク取得 table[292](actor, perk)・追加 table[290](actor, perk, rank+1) はどちらも perk 本体を取るが、実装は perk を (maxRank, 名前) に縮約し current_rank(0) / add(0, ...) とダミー 0 を渡す。actor 本体も関数引数に無い。ランク算術自体は一致。

### 0x0052aae0 の留保に対する判定 (VV-126 記録の検証)

バイナリで自分で確認した事実:

- setter FUN_0044f8e0 (0x44f8e0): 呼出側で ecx=npc+0x30 を作り、callee は ecx-=0x30 で基底へ戻して `mov %ax, 0x3a(%ecx)` — gold の下位16ビットを npc+0x3A へ書く (その後 ax!=0 なら vtable +0x48 を引数2で呼ぶ)。
- 本体 0x52aae0: npc (esi) が null の場合 0x52ab2c `je 0x52ab6f` で印字判定へ直行し、TLS console バイト (0x52ab7e `cmpb $0, 0x250(%ecx)`) が非0なら 0x52ab87 `movzwl 0x3a(%esi)` を esi=0 のまま実行 → VA 0x0000003a 読取りでアクセス違反。npc の再検査は無い。**正典由来のクラッシュ (バグ種別3) の静的到達経路が実在する。**
- したがって実装がこの経路で解参照せず何も出力せず true を返す扱いは、クラッシュの再現としてではなく **「バグ修正済み」特殊扱いの候補として切り分けるべき** ものと判定する (安全な Rust では再現不能であり、所有者規則の適用条件 = 正典由来を正典側証拠で確認、を満たす)。RA-135 の 0x0052aa40 判定と同型。
- ただし本行には非クラッシュ経路の通常差異が別にある: 正典/バイナリは設定**後**に npc->unk3A (= 設定された (gold & 0xFFFF)) を読んで印字するが、実装は関数入力として渡された設定**前**の gold_field スナップショットを印字する。このため本行の判定は MISMATCH (バグ修正済み切り分けは上記クラッシュ経路部分のみ)。

### バイナリで裏付けた型・精度・定数 (争点行)

- **0x00530030**: 逆アセンブルで確認 — acos 呼出 (0xc042f0) の結果を fstps で float 化してから fmull DAT_00dcd110、cos 側も (float)(value * DAT_00dc2df0) → cos → fstps の float 化位置が正典テキストどおり。定数は LE 実測: DAT_00db38b8 = -1.0f、DAT_00dcd110 = 57.2957763671875 (double)、DAT_00dc2df0 = 0.01745329238474369 (double)。実装の float 化位置は全て一致 → PASS。
- **0x00530200**: logf (0xc04a60) の結果は fstps で float 格納され、除算は fdivrs (float 内存オペランド) = f32 のまま、結果のみ fstpl で double 化。正典テキスト `logf(value)/logf(base)` と一致。底の初期値 DAT_00dd75b0 = 2.7182817459106445 (float e、LE 実測)。実装と一致 → PASS。
- **0x00536600**: 除数は fldl DAT_00dbeb78 = 255.0 (double、LE 実測) で double 除算→fstps float 格納。正典 `r / 255.0` と一致 → PASS。
- **0x00522670**: DAT_00dd6570 = 0.00390625 (1/256、double、LE 実測)。double 乗算→float 格納で実装と一致 → PASS。
- **0x005380a0**: 除算は fdivl (8バイト読込)、DAT_00dba730 = 100.0 (double、LE 実測)。maximum は FUN_00456720 の戻りを fstps で float 化、health は fmuls の float 乗算。delta は float 値同士の差を広い精度で計算し float 化するため、実装の f32 減算 (正解丸め) と一致 → PASS。
- **0x00520880**: DAT_00e08dc8 = 0.0005000000237487257 (float、LE 実測)。**0x0052f990**: DAT_00db8c48 = 1000.0 (double)。**0x00532d80**: FUN_006f2050 の第4引数は double 昇格、定数 0x113c を確認。

### 自前スコープテスト (判定根拠ではなく実測報告)

- 実行: VM 上で `flock -w 1800 ~/workspace/.cargo-build.lock`、`CARGO_BUILD_JOBS=2`、専用 `CARGO_TARGET_DIR=~/workspace/openfallout3/ra-136/target`、rustup ツールチェーン 1.99.1 の cargo で `cargo test --offline` (vv-126/crate)。
- 結果 (test_ra136.log を実読): **22 passed; 0 failed** (単体テスト22件、doc-test 0件)。VV-126 の自己申告 (22件) と一致。テスト後に ra-136/target は削除済み。テストの緑は判定根拠に使っていない。
- 命名監査: crate/src/*.rs に FUN_/DAT_ 由来識別子 0 件 (grep 実測)。

### その他

- 共有ジェネリック関数への複数 VA の対応付け (event_flag_result のマスク違い5行、evaluate_global_value、toggle 系、create_form 系など) は全て内容で突き合わせ、VA と実装関数の対応自体も検証した。マスク・定数は呼び出し側が渡す引数としてモデル化されており、関数内の評価順序・短絡・定数の使われ方は正典と一致するため PASS とした (定数値そのものは上記のとおりバイナリで別途確認)。
- PC には触っていない。鍵素材には触っていない。/tmp は使っていない (作業は ra-136/ 内、バイナリのコピーは検証後に削除)。
- 台帳は変更していない。

## STATE: DONE
- 161行全行判定済み: PASS 156 / MISMATCH 5 (00529ae0, 0052aae0, 0052b400, 00534140, 00536b30)。
