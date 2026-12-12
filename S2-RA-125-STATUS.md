# S2-RA-125 STATUS — 00640d70 (select_words) の独立再照合

- 実施: 2026-12-08 (JST)。判定者 RA-125 (実装者 VV-111/VV-116 とは独立)。先行記録 (VV-110 の分類、VV-111 の修正、RA-122 の判定、VV-116 の確定) は全て主張として扱い、根拠に使っていない。
- 出力: ~/workspace/openfallout3/ra-125/verdicts.tsv
- 結果: **00640d70 = MISMATCH** (辞書読込を含む大半の要素は一致。シャッフル計算とリスト挿入順序が、正典で確定可能な計算と証明可能な形で食い違うため)

## 判定方法 (自分のトレース)

- 正典本文: f3_decomp/src/f3staging/f3blk_00640000_o2.cpp の Owner640d70::FUN_00640d70 全文 (行 26625-26736) を文単位・括弧対応まで読み、被呼出関数の正典本文を自分で辿った: FUN_00640a70/FUN_0049fac0 (同ファイル内)、FUN_00640ac0 (同ファイル)、FUN_0063f7b0 (f3blk_00620000_o2.cpp)、FUN_0067cf50 と FUN_00661a20 (f3blk_00660000_o2.cpp)、FUN_0063fd80 (f3blk_00620000_o2.cpp)。
- バイナリ: Fallout3.exe (~/workspace/openfallout3/work/p3/Fallout3.exe、md5 cca1519163124089e768cfe336c416a5) を自前スクリプト (ra-125/dis_ra125.py、出力 ra-125/dis_out.txt) で逆アセンブルし、呼出側本体 0x640d70-0x6412e0、ReadLine 0xbcd600、比較子 0x63fd80、シェルソート 0x661a20、並べ替え 0x67cf50、RNG 0x86c4b0、取得子 0x44a2d0、ファイルクラス vtable 3種を実読した。正典本文とバイナリが食い違う点 (FUN_0044a2d0 の呼出規約) はバイナリ優先で確定した。
- 実装: vm-drafts/BASE (f43adef) の crates/fo3_ui/src/hacking.rs (parse_dictionary / candidates_of_length / select_words / shuffle_list / likeness / likeness_matrix) と rng.rs (UiRng::below 既定実装)。

## 要素別の結論

### 一致 (PASS 相当)
1. **辞書読込・トークン化**: VV-116 の確定は正しいことを独立に検証した。呼出側は ReadLine(line, 32, 32) (バイナリ 0x640e4f/0x640e76 の push 0x20 を実測)。vtable+0x30 は3クラスとも 0xbcd600。ReadLine 実体: 1バイトずつ生読込、区切りバイトは消費のみ・格納なし、格納上限は maxBytes-1=31 (超過は次回継続)、戻り値は消費総数 (初回 EOF のみ 0)、NUL 終端。区切りは渡された 0x20 のみで LF/CR/タブは通常バイト。空トークンは戻り値 1 + line[0]==0 で呼出側が棄却。現行 parse_dictionary は全要素一致 (候補絞り込みは candidates_of_length で strlen==wordLength と等価)。→ RA-122 の旧根拠 (行単位) は失効のままだが、現行実装では当該要素は正典一致。
2. **受入判定の逐次代入**: similarity==wordLength で棄却が先行。非最終枠は similarity>0 || below(10)<ahead (below は similarity==0 のときだけ、短絡)。最終枠は similarity>=8 || ++similarities[similarity]<=qty (u8[8]、候補ごと初期化、>=8 は短絡で添字外アクセスなし)。false で走査停止。バイナリ 0x640fc4-0x641024 と実装が一致。
3. **rng と ahead の関係**: FUN_0086c4b0 の範囲規則 (0→引かず 0、0xffffffff/0x7fff→AND、それ以外は剰余) は rng.rs の below 既定実装と一致。全抽選は単一の大域生成器 (0x106cfb0) を共有 (FUN_0044a2d0 は引数なし取得子で plain ret — 正典スプライスの __stdcall(int) 宣言はバイナリと食い違い、バイナリ優先。呼出前に積まれた 10 や 2 が上限引数になる)。実装の単一 UiRng 流と一致。
4. **100ms 時間窓リトライ**: limit=tick+100、++attacker のラップで窓終了、ahead++→10 で ahead=0・qty++、qty>requestedCount/2 で打ち切り、強制埋めなし。一致。
5. **末尾**: シャッフル呼出回数 (候補3・試行ごと1・選択4)、パスワード below(selectedCount) 一様抽選、likeness 行列 (対角 0xff、FUN_0063f7b0 は短い方までの同位置一致)、dimension=max(4, 再帰)、capacity=dimension。一致。
6. qty 初期式の saturating vs ラップ差は count<2 でのみ生じ、その範囲では qty は読まれないため観測差なし (バイナリのループ構造から独立に再確認)。

### 不一致 (MISMATCH の根拠)
1. **シャッフル内部アルゴリズムは「未分解」ではない**。FUN_0067cf50 = 要素収集→FUN_00661a20 (シェルソート、gap 列 3g+1、limit=(count-1)/9)→リスト再構築、比較子 FUN_0063fd80 = 引数無視で below(2) を引き 2*draw-1 を返す。正典本文・バイナリ双方で確定済みの計算である。実装の Fisher-Yates は抽選回数 (データ依存 vs 固定 n-1)、抽選の上限 (常に 2 vs i+1)、置換分布 (二進有理数確率のみ vs 一様 1/n!、n>=3 で一致し得ない) の全てが異なり、共有 RNG 流の後続状態まで変える。seam の折り畳み条件 (同じ計算を行う生産者が実経路に存在) を満たさず、定数返しの捏造ではないが「未証明」でもなく、不一致が証明できる。
2. **リスト挿入順序**: 正典の追加はヘッド挿入 (FUN_0049fac0) で走査順は挿入の逆順。実装は Vec の push で正順。ソートを直しても入力順・内側走査順 (早期停止と抽選消費) が食い違う独立要素。

### 条件付き PASS / 保留の判断
- 条件付き PASS は「未証明だが反証のない seam 供給」に対する扱いであり、本件のシャッフルは正典側の計算が確定し反証が成立するため適用できない。
- 保留は「証明も反証もできない」場合の扱いであり、本件は反証済みのため不適切。
- よって行全体は MISMATCH。修正仕様 (正典ソートの実装+逆順リスト) は verdicts.tsv に要素単位で記載した。修正自体は本レーンの担当外。

## 退化ケースの記録 (判定を左右しない)
- wordLength==0: 原典バイナリは qty の除算 (div wordLength) が先行し例外経路。本文の早期 return より前に来るため一致対象外として扱う。
- 選択 0 件時: 原典は below(0)=0 で head の null 語を solution に格納する。実装は password_index=0 (無効印)。dimension/capacity は両者とも 4 で一致。表現差として記録のみ。
- parse_dictionary の from_utf8_lossy: 非 UTF-8 入力ではバイトが変わりうるが実データは ASCII のため観測差なし。

## 命名監査
- hacking.rs を自前 grep: FUN_/DAT_/Cls_ 由来識別子 0 件、16進アドレス識別子も 0 件。

## テスト
- 判定根拠にしないため自分では実行していない (未実測)。FULLTEST は実行していない (オーナー停止指示)。

## STATE: DONE
- 00640d70 は MISMATCH (1行)。辞書読込要素は VV-116 の確定どおり正典一致に回復していることを独立検証で確認。残る不一致はシャッフル計算 (正典=ランダム比較子つきシェルソート vs 実装=Fisher-Yates) とリスト逆順の2要素で、修正仕様は verdicts.tsv に記載。
