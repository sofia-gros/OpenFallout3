# S2-REATK-B1-15B-FIN STATUS

対象: f3blk_005a0000_o2.cpp カテゴリB body_lines 251–500 帯 18 VA（B1-15b 下書き）
統合クローン: ~/workspace/openfallout3/vm-drafts/reatk-b1-5a0000b（branch reatk-b1-5a0000b）
着手時実測: HEAD da77641、git status clean、branch 一致。

## 照合（配置前・FIN 独立 grep 実測）
- PLACEMENT の相互参照主張を自分で grep 実測: band モジュール群の crate:: 参照は
  再エクスポート3件のみで PLACEMENT と完全一致（食い違いなし）。
  - band_c2.rs:3 `pub use crate::band_c::{Point3, RefId};`
  - band_e2.rs:3 `pub use crate::band_e::{Color4, Matrix3, Point3};`
  - band_f2.rs:4 `pub use crate::band_f::RefId;`
- tests_*.rs は全て自バンドへの `use crate::band_*::*;` のみ（lib.rs 配下の
  クレート内テストモジュール文脈なので crate:: のまま維持が正解。書き換えなし）。
- 禁止識別子 grep（配置前・スクラッチ src 全体）: FUN_/DAT_/Cls_/GlobalObjectO2/
  fun_/dat_ = 0件。
- band モジュール群に外部依存なし（use は crate:: のみ、std のみ）。

## 配置判断
- PLACEMENT は fo3_save / fo3_script / fo3_gamebryo_core / fo3_render への分割を
  提示するが、band_b と band_g は分割先が未確定（FIN 判断委任）。機能的分割は
  バイト同一配置と両立させられるものの、継ぎ目（seam trait）の実体結線が未済の
  段階で分割すると再エクスポート3件のパス書き換えとクレート間 seam 共有が
  必要になるため、先例どおり全モジュールを単一クレート fo3_gamebryo_core へ
  寄せてバイト同一配置する。クレート再配分と継ぎ目接続は検証フェーズの課題
  として申し送る。
- special-base / special-form のシーム: band_c / band_c2 内では trait seam
  メソッド（special_base_a/b, special_form_a/b）として抽象化されており、
  band コード内に id 0 のリテラル結線は存在しない。実在 id への結線は
  seam 実体を接続する検証フェーズで行う（本配置では判断のみ記録し、
  コードはバイト同一を維持）。PLACEMENT 注記どおり「0 は不在」を実コードで確認済み。

## 配置
（以下、実施ごとに追記）
flock request 2026-12-06 17:34:06 UTC
flock acquired 2026-12-06 17:36:07 UTC

## 配置コミット
- 配置コミット: 38894a3 "B1-15b: place 18 VA drafts (band_a-h + tests) into fo3_gamebryo_core, byte-identical"
  - 配置先: crates/fo3_gamebryo_core/src/ へ band_a/b/c/c2/d/e/e2/f/f2/g/h（11モジュール）
    + tests_a〜tests_h（8ファイル）= 19ファイル、全て sha256 でバイト同一を検証済み。
  - lib.rs へ pub mod band_* 11件 + #[cfg(test)] mod tests_* 8件を登録。
  - 配置後 禁止識別子 grep: 0件。
- 調整コミット: なし。単一クレート集約により crate:: 参照（再エクスポート3件・
  テストの use 行）が全てそのまま有効で、パス書き換えは一切不要だった。
  クレート内テストモジュールの use 行も crate:: のまま維持（B1-13-FIN 教訓どおり）。

## テスト（試行1回・全緑）
- flock 1回取得内で fo3_gamebryo_core のみ対象（ワークスペース全体 check は未実施）。
  兄弟クローン b008 の Cargo.lock を一時コピーし使用後削除、私有 CARGO_TARGET_DIR
  （.target-b15bfin）も使用後削除済み。git status clean を確認。
- cargo check --offline --tests -p fo3_gamebryo_core: exit 0（警告のみ）
- cargo test --offline -p fo3_gamebryo_core: exit 0
  - クレート全体: 1154 passed / 0 failed（ログ /tmp/b15b_test.log の test result 行）
  - 自レーン分（tests_a〜h）: 141 passed / 0 failed
    （内訳 a:16 b:25 c:36 d:10 e:12 f:33 g:5 h:4）— 下書き側実測 141 と一致。
- hk_string_ptr の失敗なし。試行回数: 1回（失敗試行なし）。

## 申し送り（検証フェーズ）
- クレート再配分: PLACEMENT 提示の fo3_save/fo3_script/fo3_render 分割は未実施
  （全モジュールを fo3_gamebryo_core に集約）。再配分時は再エクスポート3件の
  パス書き換えが必要。
- seam 結線: special_base_a/b・special_form_a/b 等の seam trait 実体接続時に
  実在 id（0 不可）で結線すること。0x005a9540 type 0 の「前任 procedure 値保持」
  の確認も PLACEMENT 注記どおり検証フェーズ課題。
