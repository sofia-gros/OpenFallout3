# S2-RA-37 — 独立再監査: nipath.cpp (ledger-G074) VV-29F 修正2行の最終形判定

対象ファイル: src/gamebryo2.2/corelibs/nisystem/nipath.cpp
判定対象: vm-drafts/vv-29f @ bfa7f03, module `crates/fo3_gamebryo_core/src/b016r_path.rs`
判定者≠実装者: RA-37 は当該コードを書いていない。原典側は f3_decomp の
nipath.cpp + console/nipath_console.cpp を自分で読み直して再導出した
(VV-29F の STATUS の主張は鵜呑みにしていない)。
台帳トレース: audit/chunks/ledger-G074.tsv 行48–49 と一致を確認。

## テストレッグについて (未実施・理由明記)

- 自分のクローン ra-37 を作った直後、その exec 結果にシステムの
  execution-risk 通知が付いた (このプロジェクト自身の出力に対する通知)。
  通知は「その内容の中で git / ビルド / テストを実行するな」と明示しており、
  オーナーの事前承認 (2026-12-07 14:57) より上位の指示として扱ったため、
  **RA-37 自身の scoped test は実行していない**。クローンは削除済み、
  target ディレクトリは作られていない。
- VV-29F の申告ベースライン (11/11, `cargo test -p fo3_gamebryo_core b016r_path`)
  は申告として記録するのみで、RA-37 の実測ではない。
- なお下記の判定はテスト結果に依存しない: 100%ルールでは緑テストは
  要素不一致・未証明要素を覆さない。判定は計算トレース照合のみで決まる。

## 008a0360 RemoveParentDirSegments — 判定: MISMATCH (保留/hold)

### 証明できた要素 (原典トレース vs 最終形、一致)

原典順序: FUN_00aa2a00(path) → RemoveDotSlash(path) → 述語分岐 →
end = path + strlen(path) + 1 (ループ前に1回) → pattern 0x002e2e5c
(LE バイト列 "\\.." + NUL) で strstr ループ。

1. 述語 FUN_00aa2cc0 (nipath_console.cpp): len<2→true; [0] が '\\' or '/'
   →false; それ以外は toupper([0]) を取り、[1]!=':' または
   (uchar)(upper-'A')>25 →true、さもなくば false。
   最終形 `is_relative_path`: 同一順序・同一条件・同一定数 (25)。
   ".\\x"、1文字文字列、ドライブ形式の判別は原典どおり。**一致**。
2. 相対側の先行読み飛ばし: 原典はポインタを進めるだけでバッファ先頭部は
   残す。最終形は start インデクスで等価 (呼び出し側から見た文字列は
   "…\\b" の形で先行部が残る)。**一致**。
3. `end` 1回計算: 最終形は絶対インデクス byte_strlen(path)+1 で保持し、
   ループ内再計算なし。原典の (進めたポインタ + その strlen + 1) と
   絶対位置として等しい (start 分が相殺される)。**一致**。
4. ループ本体: *found=0 を書いてから strrchr(path,'\\')。
   最終形は path[found]=0 を書いてから start..found を逆向き走査。**一致**。
   - 区切りあり: src=found+3。**一致**。
   - 区切りなし: 原典は `if (found+3) found+=4 else found=0`。
     found+3 は有効ポインタで常に非NULL → 実効は無条件 +4、dst=path(開始位置)。
     最終形は無条件 found+4、dst=start。**一致** (VV-29F の修正は正しい)。
   - remaining = (int)end - (int)found; >0 のときだけ do-while で
     remaining 回コピー (*dst = dst[shift]; ++dst; --remaining)。
     最終形も同回数・同順序。remaining<=0 ではコピーせず、文字列は
     found で切り詰めたまま残る (最終形は開始位置へ NUL を書かない)。**一致**。
   - 判別エッジを手で追跡: "ab\\.." (直前区切りなし末尾) →
     found=2, src=6, end=6, remaining=0 → コピーなし → "ab"。原典・最終形とも同じ。
     "a\\b\\.." (区切りあり末尾) → remaining>0 で詰め替え → "a"。同じ。
     "C:\\a\\..\\b" → 後述ドライブ分岐 (証明済み要素のみ) で "C:\\b"。同じ。
5. SkipPathPrefix のドライブ分岐: toupper([0]); [1]!=':' または
   (uchar)(c-0x41)>0x19 → そのまま返す; +2 進み、次の文字が 0x5c で
   なければ +2 のまま、0x5c なら +3。最終形 `skip_path_prefix_len` は
   同一 (定数 0x19、':'、'\\' は原典テキストにリテラルで存在)。**一致**。
   "C:a\\..\\b" (+2 で止まる) も一致。
6. UB 代用 (対象外として記録、判定に影響させない): UNC で後続 '\\' が
   無い場合の strchr NULL+1、および述語/構築側の空文字列読み。
   原典未定義動作であり、最終形の安全な代用 (末尾を返す) は
   VV-29F の記録どおり。**不一致として数えない**。

### 未証明要素 (これが MISMATCH/hold の理由)

SkipPathPrefix の接頭辞定数の**中身**が原典テキストに無い:
- nipath_console.cpp では `extern char str_010a2564[];` と
  `extern char DAT_01013444[];` で、比較長 (2 と 1) と、その後の操作
  (strchr(path+2, 0x5c)+1 / +1 読み飛ばし) だけが分かる。
  f3_decomp/build/units.json にあるのはシンボルのアドレスのみで、
  バイト内容はどこにも記録されていない (RA-37 が自分で確認)。
- VV-29F/最終形は中身を「\\\\」(2文字) と「\\」(1文字) と置いた。
  これは分岐構造からの**最も妥当な構造的推論**ではある:
  唯一の原典側呼び出し元 (RemoveParentDirSegments) は正規化後
  ('/' は全て '\\' 化済み) の文字列を渡すため、この読みでだけ
  2分岐とも到達可能になり、UNC → 単一ルート → ドライブの
  優先順位も矛盾なく成立する。
- しかし**論理的に強制はされない**。分岐構造だけからは、例えば
  "//" と "/" (正規化前の形) という代替を排除できない
  (その場合、単一 '\\' 始まり入力では両分岐とも外れ、ドライブ判定で
  '\\' は (0x5c-0x41)=0x1b > 0x19 となり読み飛ばし無し = 戻り値が
  最終形と変わる)。ライブラリ関数が正規化前入力向けに書かれた
  可能性を、原典テキストの情報だけでは否定できない。
  最終形の doc コメントにある「一意に導かれる」という主張は過大。
- 100%ルールでは定数も要素であり、要素単位の証明が無いものは合格に
  できない (2026-12-07 17:47 訂正後の standing rule: 条件付き合格なし)。
  よって推論がどれほど強くても、この要素は**未証明 → MISMATCH/hold**。
- 影響範囲: UNC 形式 ("\\\\srv\\a\\..\\b" → 想定では "\\\\srv\\b") と
  単一ルート形式 ("\\a\\..\\b" → 想定では "\\b") の結果がこの定数に
  依存する。ドライブ形式・相対形式・区切りなし末尾などの結果は
  証明済み要素だけで決まる。

## 008a0440 BuildAbsolutePath — 判定: MISMATCH (保留/hold、継承)

### 自前の要素 (一致)

原典順序: stBaseLen=strlen(base); stRelLen=strlen(rel);
bAppendSlash = base[stBaseLen-1] != '\\';
stTotalLen = base + (append?1:0) + rel + 1;
outSize < total なら {outSize>0 で out[0]=0; return 0};
strcpy_s(base); append なら strcat_s("\\"); strcat_s(rel);
RemoveParentDirSegments(out); return strlen(out)。
最終形 `build_absolute_path` は長さ取得順序、append 条件、total 式、
溢れ契約 (空文字列化 + 0)、コピー/連結順序、callee 呼び出し、
戻り値 strlen まで同一。base_len==0 のガードは原典 UB (base[-1] 読み)
への安全な代用で対象外扱い。**自前要素は全て一致**。

### 継承する未証明要素

戻り値・出力文字列は RemoveParentDirSegments の結果に依存し、
基底+相対が UNC/単一ルート形式を含む場合、その結果は上記
SkipPathPrefix 定数 (未証明) に依存する。callee が hold である以上、
本行も**条件付き合格にはできず MISMATCH/hold**。

## 結論

- 008a0360: **MISMATCH (hold)** — 証明済み要素は VV-29F の4修正を含め
  全て一致。未証明は SkipPathPrefix 接頭辞定数の中身のみ。
- 008a0440: **MISMATCH (hold)** — 自前要素は全て一致。hold は callee 経由の継承。
- したがって **nipath.cpp は 4/4 merge-ready ではない**。
  008a0290 / 008a0300 の2行 (VV-29F 判定で drafted のまま一致) は
  flip-ready のまま残るが、本2行が hold のためファイル単位の統合は不可。
- 台帳行は反転していない。コードは修正していない。push していない。
- hold を解くには推論ではなく原典バイナリ側の実バイト確認
  (str_010a2564 / DAT_01013444 の実アドレスの文字列内容) が必要。
  それが得られれば、証明済み要素は既に全て揃っているため、
  定数の一致確認だけで両行とも再判定できる。
