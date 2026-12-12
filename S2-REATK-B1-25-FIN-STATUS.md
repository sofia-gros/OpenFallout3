# S2-REATK-B1-25-FIN STATUS (統合担当 / フィニッシャー)

対象: B1-25 (f3blk_004a0000, 全13 VA) の下書きを統合クローンへ配置。
下書き: ~/workspace/openfallout3/step2-scratch-reatk-b1-4a0000/
統合クローン: ~/workspace/openfallout3/vm-drafts/reatk-b1-4a0000 (branch reatk-b1-4a0000)

## 着手時実測 (2026-12-07)
- 統合クローン HEAD = da77641, git status clean, branch reatk-b1-4a0000 ✓ (申し送りどおり)
- drafted.tsv = 13 VA 全件 (004a1220, 004bfe50, 004a4b50, 004bf8b0, 004ab230, 004bbcf0, 004abb60, 004bc040, 004b5010, 004a7ec0, 004b4780, 004b6740, 004b92b0), named_holds.tsv は空 ✓
- スクラッチ側テスト: test.log 実測 14 passed / 0 failed ✓

## PLACEMENT 主張との照合 (配置前 grep 実測)
- 主張「相互参照は `crate::common::*` のみ」→ 実測一致: src モジュールの crate:: 参照は
  g1b.rs:3 `use crate::common::swap32;`, g1c.rs:3, g1d.rs:3, g1e.rs:3 の use 行と
  g1e.rs:35 の inline `crate::common::swap32(...)` のみ。他の相互参照なし ✓
- 主張「相互呼び出しは全てデータモデル化」→ 実測一致 (上記のとおり実コード呼び出しは common の swap 関数のみ)

## 集約判断 (PLACEMENT の2クレート分割 → 1クレート集約)
PLACEMENT は fo3_esm / fo3_gamebryo_core の2クレート分割を指定するが、以下により
バイト同一配置と両立しないため、先例に従い fo3_esm へ全モジュール集約配置する:
- g1b.rs は単一ファイル内に 004bf8b0 (PLACEMENT: fo3_esm) と 004bc040 (PLACEMENT:
  fo3_gamebryo_core) の両方を含む。2クレートへ分けるにはファイル分割が必要でバイト同一にならない。
- tests.rs は単一テストモジュールで common+g1a..g1e (g1b の両関数を含む) を import する。
- 集約先は fo3_esm: PLACEMENT 上 13 VA 中 10 VA (common, g1a×6, g1b の 004bf8b0, g1c, g1d, g1e)
  が esm 側であり、共通基盤 common の置き場でもある。
パス書き換えは不要 (crate::common:: は fo3_esm クレートルートでそのまま解決する)。

## 相互呼び出しの配線判断
- データモデル化された呼び出しは書き換えていない (捏造回避)。
- 実在する呼び出し可能なシームは common の swap16/swap32/Step/Chunk のみで、これは
  下書き時点で既に実コード参照済み (use 行)。新規配線は行っていない。

## 禁止識別子 grep
- 配置前 (スクラッチ src/): FUN_/DAT_/Cls_/GlobalObjectO2/fun_/dat_ = 0 件 ✓
- 配置後: (配置ファイル10件) 0 件 ✓ (BASE 既存ファイルは対象外)

## FIN 申し送り (検証フェーズ事項・FIN では直さない)
1. 004bc040 スロット別エラーメッセージ文言の復元 ("on weapon" vs "for weapon" 等、スロット毎の正典文言)
2. 004b5010/004b4780 BMDT 現代分岐の末尾バイト配置確認 (受け入れ側構造体レイアウトとの照合)
3. 004b92b0 の process/player-global null 参照は UB として記録のみ (再現しない)

## 段階記録
- [x] 着手・実測・PLACEMENT 照合
- [x] 配置: src/{common,g1a,g1b,g1c,g1d,g1e,g1f,g1g}.rs → crates/fo3_esm/src/、
      tests.rs→reatk_b1_4a0000_tests.rs, tests2.rs→reatk_b1_4a0000_tests2.rs。
      全10ファイル sha256 一致でバイト同一を確認。パス書き換え 0 件 (調整コミット不要)。
- [x] lib.rs モジュール登録 (pub mod common/g1a..g1g + cfg(test) テスト2件)
- [x] ローカルコミット: 2ae3c0a (11 files, +984)。push なし。
- [x] flock 下 cargo check/test (-p fo3_esm, --offline): 試行1回で成功。
      flock requested 2026-12-06 19:11:49 UTC / acquired 同秒 / released 19:12:35 UTC。
      ログ: ~/workspace/openfallout3/vm-drafts/reatk-b1-4a0000-fin-test.log
      check exit 0。test exit 0: fo3_esm 合計 409 passed / 0 failed
      (lib 372 + 統合 9+1+6+8+5+6+2+0=37)。うち自レーン分 14 passed / 0 failed
      (reatk_b1_4a0000_tests 9件 + tests2 5件、スクラッチ側の 14 件と一致)。
      Cargo.lock は生成されず一時コピー不要だった。hk_string_ptr の失敗なし。
      私有 CARGO_TARGET_DIR (vm-drafts/reatk-b1-4a0000-target) は使用後削除済み。
      試行回数: 1 (失敗試行なし)。
