# S2-VV-116 STATUS — ハッキング辞書トークン化の正典確定と実装修正

- 開始: 2026-12-08 05:13 JST (brief)。MG-55 残件 (golden_real_data::dictionary_census_matches_golden が PC 実データでのみ失敗) の後続。
- 対象行: 00640d70 (select_words / 辞書読込が要素、RA-122 で条件付きPASS)。
- オーナー恒常事前承認 2026-11-26 適用。push しない。FULLTEST 実行しない (オーナー停止指示)。

## 1. 正典の辞書トークン化 (実装を見る前に、正典本文+バイナリで独立確定)

### 読込経路 (正典本文 f3blk_00640000_o2.cpp, Owner640d70::FUN_00640d70)
- ファイル名文字列を設定し、ファイルファインダ経由で開く (mode 0, flags 0x2800, buffer 0x100)。開けなければエラー報告して終了。
- ループ: `char line[32]` を毎回ゼロクリアし、仮想関数 ReadLine(line, 32, 32) を呼ぶ。戻り値 0 で終了。`line[0] != 0 && strlen(line) == wordLength` のときだけ候補リストへコピー追加。
- 注: 正典本文の File640d70 宣言では第3引数の名前が maximum と付けられているが、実体は区切り文字 (下記バイナリで確定)。他の呼出箇所でも同関数は ReadLine(buf, 2600, 13=CR) / ReadLine(buf, 1024, 10=LF) / ReadLine(buf, 520, 13) と使われ、第3引数は区切り文字コードであることが呼出パターンからも一貫する。

### ReadLine の実体 (バイナリ裏付け, Fallout3.exe ローカルコピー md5 cca1519163124089e768cfe336c416a5)
- 呼出側 0x00640d70 本体: vtable+0x30 の呼出で引数 (buffer, 32, 32) を積むことを逆アセンブルで確認 (0x640e4f/0x640e76 の push 0x20)。
- ファイルオブジェクトの実クラスは3種 (通常ファイル用 vtable 0x00ea836c / アーカイブ用 0x00ea82b4 / 0x00ea8304) とも vtable+0x30 = 0x00bcd600 で同一の ReadLine 実装を共有 (BSA 内ファイルでも同じ)。
- ReadLine(this, out, maxBytes, delimiter) @0x00bcd600 の要素動作:
  1. 内部の生読込 (vtable+0x40) で1バイトずつ読む。読込総数を数える。
  2. 読めなければ (EOF) 停止。
  3. 読んだバイトが delimiter と等しければ停止。そのバイトは**消費されるが格納されない**。
  4. それ以外のバイトは out へ格納。
  5. 格納カウンタ (1始まり) が maxBytes に達したら停止 (maxBytes=32 では最大31バイト格納。長いトークンは31バイト単位に分割され、次回呼出が続きから再開する)。
  6. out[格納数]=0 で NUL 終端。戻り値は消費バイト総数 (区切りバイトを含む)。EOF で1バイトも読めなかった場合のみ 0。

### 確定した方式 (要素単位)
- 区切り文字の集合 = {0x20 空白} のみ (第3引数 32)。**行という概念は無い**。LF/CR/タブは通常バイトとして格納され、strlen に数えられる。
- 空トークン: 連続する空白や先頭の空白では ReadLine が戻り値1・空文字列を返す。呼出側は line[0]==0 で棄却する (リストに入らない)。末尾の空白の後にもう1回呼ばれると EOF で 0 を返しループ終了。
- バッファ上限: 1回の読込は最大31バイト格納。31バイトを超えるトークンは分割される。
- 候補判定: トークン (NUL 終端文字列) の strlen == wordLength、かつ先頭バイト非ゼロ。

## 2. 現行実装との突き合わせ (確定後)
- BASE (vm-drafts/BASE @c4c11eb) crates/fo3_ui/src/hacking.rs の parse_dictionary は LF 分割+末尾 CR 除去の**行単位**モデル → 正典と食い違う (MISMATCH)。実データ (LF/CR/NUL ゼロの単一行) では1件しか返さない。
- 単体テスト内にも誤ったモデルを固定するアサーションがある (「1行に空白で並んだ語は1行として扱われ」) → 併せて修正が必要。
- golden_dict.tsv の値そのものは golden_gen.py の text.split() (空白類全般で分割) で生成されている。正典方式 (0x20 のみ+31バイト分割) で実データから独立に再計算し、一致するか検証する (次節)。

## 3. 00640d70 の条件付きPASS根拠への影響
- RA-122 verdict の要素(1)「辞書は行単位、先頭0バイト行除外、strlen==wordLength で候補化 (32バイト行バッファの分割は wordLength<=12 の候補判定に影響しない)」は**誤り**だったことが確定した。正しくは「空白区切りトークン単位」。行単位という前提そのものが崩れているため、その要素に関する限り条件付きPASSの根拠は失効する。
- ただし他の要素 (シャッフル回数・受入判定・100ms時間窓・パスワード抽選・likeness行列・dimension/capacity) は本件と独立で、本レーンの修正対象外。
- 本レーンで実装を正典形へ修正した後は、辞書読込要素は正典一致に回復する。残る条件は従来どおりシャッフル内部アルゴリズムの seam (未証明) のみ。行全体の再判定は再照合レーンの仕事であり、本レーンは判定そのものは行わない。

## 4. 実データ独立再計算 (PC, vv-116/canon_probe.py, ログ pc_canon_probe.log)
- 実物 falloutdict.txt (Fallout - Misc.bsa 内): 36,377 バイト、使用バイトは {0x20, A-Z} のみ。LF/CR/NUL/タブ いずれも 0 個。空白 4,710 個。
- 正典方式シミュレーション (実装からではなく上記の正典確定から作成): ReadLine 呼出 4,711 回 (最終回が EOF)、空戻り 0 回、保持トークン 4,710 件、最長トークン 17 バイト (31 バイト分割は実データでは発動しない)。
- 長さ別 census は既存 golden_dict.tsv の全行と完全一致 (total 4710、各 len 行の件数・先頭・末尾すべて)。→ **golden_dict.tsv の期待値は正典方式でも正しく、変更不要**。旧生成器の text.split() は、実データに空白以外の空白類も31バイト超トークンも無いため偶然一致していた。
- golden_gen.py の辞書抽出を正典シミュレーションへ書き換え、PC で再実行 (pc_goldengen.log): 再生成された golden_dict.tsv / golden_formulas.tsv は既存と内容一致 (行末差のみ) を diff で確認。

## 5. 実装修正
- BASE (VM クローン) crates/fo3_ui/src/hacking.rs: parse_dictionary を正典形へ書き換え (空白 0x20 のみ区切り、31 バイト分割、空トークン棄却、NUL 打ち切り)。doc コメントも正典形に更新。単体テスト dictionary_parse を正典形のアサーションへ差し替え (空白区切り・改行は通常バイト・31バイト分割・空入力)。
- golden_gen.py: 辞書抽出を正典シミュレーションへ (上記)。
- BASE コミット: f43adef (2 files, 84 insertions / 20 deletions, push なし)。
- PC 統合ツリー (A:\Project\openfo3-integrate, branch integrate): 同一変更を着地しコミット 63ce458 (2 files, 84/20, push なし)。注意: PC 側 golden_gen.py は MG-55 が docstring の逆コンパイル由来識別子を除去した清浄化版だったため、ファイル丸ごと上書きではなく清浄化版へ該当ブロックだけを適用した (diff --stat が VM コミットと完全一致することで確認)。hacking.rs は丸ごと転送 (diff は該当ハンクのみ)。
- PC main ブランチ (e1b1970) には未反映 (本レーンの指示は統合ツリーまで。要否はコーディネータ判断)。

## 6. テスト (実ログ裏付け)
- VM (BASE, flock -w 1800 + CARGO_BUILD_JOBS=2 + 専用 target (終了後削除), cargo test --offline -p fo3_ui, ログ vv-116/vm_test*.log):
  - dictionary_parse (新) / dictionary_census (VM では実データ無しでスキップ扱い) を含め、hk_string_ptr の1件を除き全通過: lib 463 passed (1 filtered), golden_formulas 1, golden_real_data 2, doctest 0。
  - 唯一の失敗: hk_string_ptr::tests::assign_returns_the_holder_itself — 本変更と無関係の既存脆弱テスト。文字列リテラルのアドレス最下位ビットをそのまま比較するアサーションで、リンクレイアウト (アドレスのパリティ) で成否が変わる。未変更ツリー (stash) では通過し、変更後レイアウトでは 3/3 失敗することを実測で確認済み。PC レイアウトでは通過 (下記 537 件に含まれる)。修正は本レーンの対象外 (別モジュールの既存問題として記録のみ)。
- PC 統合ツリー (cargo.exe 直接, 窓なし, ログ vv-116/pc_test_out_utf8.txt を実読): EXIT=0。lib 537 passed / 0 failed、その他スイート 17+14+9+2+1 passed、golden_real_data 2 passed で **dictionary_census_matches_golden が実データで合格** (MG-55 残件解消)。
- FULLTEST は実行していない (オーナー停止指示)。

## STATE: DONE
- 正典方式を独立確定 (空白 0x20 のみが区切り、行概念なし、31バイト分割、空トークン棄却)。現行実装は行単位モデルで不一致だったため正典形へ修正。golden 期待値は正典方式の独立再計算と一致し無変更 (生成器だけ正典化)。
- 着地: VM BASE f43adef / PC integrate 63ce458 (いずれも push なし)。
- 00640d70 の条件付きPASS: 辞書読込要素の根拠 (行単位) は誤りと確定し失効したが、修正により当該要素は正典一致へ回復。残条件はシャッフル seam のみ (第3節)。行の再判定は再照合レーンへ。
- 申し送り: (a) PC main ブランチへの同変更の要否。(b) hk_string_ptr のアドレスパリティ依存テスト (既存脆弱性、レイアウトで成否変動)。

## VV-116F (フィニッシャー) — PC main ブランチへの反映
- 実施: 2026-12-08 05:23 JST 以降。オーナー恒常事前承認 2026-11-26 適用。push なし。FULLTEST 実行なし。
- 着手前確認: PC A:\Project\openfo3-integrate は branch integrate・ツリークリーン (git status --porcelain 空)、cargo/rustc プロセスなし (他レーン使用なし) を実測。よって共有ツリーで直接作業 (ローカルクローン不要)。
- cherry-pick: main (e1b1970) へ 63ce458 を cherry-pick 成功 → main 新コミット **4300f6f** (2 files, 84 insertions / 20 deletions、元コミットと一致)。
- スコープテスト (main, cargo.exe 直接・窓なし): `cargo test --offline -p fo3_ui` EXIT=0。実ログ (PC vv116f_test.log を実読、確認後削除) — lib 307 passed / 0 failed (dictionary_parse ok)、b116_a 17、b116_b 14、b116_c 9、b116_vv94 2、golden_formulas 1、**golden_real_data 2 passed で dictionary_census_matches_golden が実データで合格**、doctest 0。合計 352 passed / 0 failed。
  - 注: lib 件数 307 は main 側ツリー構成によるもの (integrate 側 537 とはベース差)。対象テストの合格は実ログで確認済み。
- 最終状態: branch integrate・ツリークリーンに戻し済み (git status --porcelain 空を実測)。main=4300f6f / integrate=63ce458。push はしていない (コーディネーターのバッチ push 待ち)。

## STATE: VV-116F DONE
- VV-116 の辞書トークン化修正は PC main (4300f6f) へ反映済み、main で実データテスト合格確認済み。ツリーは integrate・クリーンで返却。
