# S2-VV-232 STATUS

対象: f3blk_004e0000_o2.cpp 行 004efec0（say_topic 相当）の要素単位完全転写照合と修正
レーン: VV-232（この1行のみ担当）

## 段階記録
- 2026-12-08 開始。バイナリ md5 確認済み: cca1519163124089e768cfe336c416a5（指定値と一致）。
- VV-189 verdicts.tsv 行334 を確認: mismatch。下書き所在（主張）= vm-drafts/reatk-b1-e0000e/crates/fo3_gamebryo_core/src/reatk_b1_e0000e/m01.rs::say_topic。要旨: 正典の呼出列（v100/GetProcess/v22c/00564bf0/v214/v308×2/v244/006193a0/004e9a10/GetText/v1d0/vfc/v13c 等）が下書きでは SayCtx の snapshot 入力に置換されている。修正方針（主張）: 呼出列を seam として正典位置で呼ぶ。本レーンで正典本文により自分で裏付ける。
- 正典本文の切り出し・行数計測・下書き実在確認へ進む。

## 正典確認（自分で実施）
- 正典: f3_decomp/src/f3staging/f3blk_004e0000_o2.cpp、名前空間は 35605 行目開始、本体は 35982〜36016 行目（約35行）。プリアンブル（35606〜35981）で Process（v1d8/v244/v248/v2a0/v308）、Dialog（応答取得・前進・設定、info はオフセット 0xc）、Topic（対話生成）、Actor（vd0/vfc/v100/v1d0/v1f4/v214/v22c、process フィールド、parent、target、dialogFlag）を確認。
- 下書き実在確認: vm-drafts/reatk-b1-e0000e/crates/fo3_gamebryo_core/src/reatk_b1_e0000e/m01.rs の say_topic（284〜336行目）が実在。所在記録は正しかった。
- バイナリ裏付け（objdump、0x004efec0〜0x004f01a7、ret $0xc）: 正典本文と全点一致。主な実測:
  - 全体フラグ読み→保存、0x7fffffff 書込み（0xf5e380）。
  - v100 は vtable+0x100、結果は test al（bool）。process は this+0x60 のフィールド読み（毎回再読み）。v22c は +0x22c、引数 false、true なら末尾へ。
  - 対話生成は直接呼出 0x564bf0、引数 (actor, [0x107a104], 0, 0, true)。dialogFlag は this+0x77 へ 1、target は this+0x68 へ [0x107a104]。
  - v214 は +0x214、test eax（int）。0 のときだけ process の v308（+0x308, test al）→ 直接呼出 0x704050(0)、process の v1d8（+0x1d8, actor, true）。
  - process の v2a0（+0x2a0）引数 (actor, topic, arg2, true, true, 0) はスタック実測で一致。
  - dlg 非null時: 0x6c65c0、0x6c6fc0（結果は破棄される）、0x6c6ee0(0)、0x6c6ee0(1)、0x518df0(topic, this+0x40 の extra, 0x40000)。
  - 2回目の v308（フィールド再読み＋再評価）→ extra の 0x40e6b0（結果破棄）→ process の v244（+0x244）→ 非null時 0x6c6fc0 → 0x6193a0（test al）。true 分岐: 応答テキスト読み（[r]）→ 0x4e9a10（名前）→ sprintf（0xc00b80）。false 分岐: v1f4（+0x1f4）→ 応答テキスト読み。両分岐とも 0x61b770(text, SoundHandle(0), *v1f4(), [0x107a104], false)、その後 process の v248（+0x248, 0）。
  - 非actor分岐: v1d0（+0x1d0）を先に呼び、次に vfc（+0xfc, test al）。model が null なら parent（this+0x64）の v1d0 を呼び結果破棄で末尾へ。非nullなら 0x4e9050(topic)、対話生成 0x564bf0(this,0,0,0,false)、非null時 0x4e9020(d+0xc の info)、v13c（+0x13c, topic, [0x107a104],0,0,0,0）、ハンドルの 0xbd0510(コールバック 0x4e8eb0, this+0xc の id)。
  - 末尾（全経路共通）: vd0（+0xd0, true）、全体フラグ復元、0x107c0a0 に対する 0x78c970。
  - 書式文字列: VA 0xdce69c → .rdata ファイルオフセット 0x9cd09c、LE バイト列 `'%s' :%s\0` を実測確認。
- 正典本文とバイナリの食い違いなし。

## 差異列挙（下書き say_topic、要素単位）
- D1 v100() が is_actor_kind へ snapshot 化（位置での呼出なし）。
- D2 GetProcess() が has_process へ snapshot 化。正典はフィールドを7箇所で再読みする。
- D3 v22c(false) が blocked へ snapshot 化。
- D4 actor 側の対話生成呼出そのものが dialog_found へ snapshot 化（呼出の副作用ごと欠落）。
- D5 v214() が snapshot 化。
- D6 v308() が proc_speaking へ snapshot 化され2回評価が1回化（再評価で結果が変わる場合に不一致）。
- D7 dlg 側の応答取得呼出（結果破棄）が欠落（下書きのイベント列に無い）。
- D8 extra への呼出（結果破棄、2回目 v308 ブロック冒頭）が欠落（イベント自体が無い）。
- D9 v244() が proc_dialog_found へ snapshot 化。
- D10 字幕判定呼出が subtitle_on へ snapshot 化。
- D11 名前取得・応答 GetText が name_text/response_text へ snapshot 化（分岐ごとの評価順序も喪失）。
- D12 v1f4() 呼出が両字幕分岐とも欠落（位置取得の呼出なし）。
- D13 非actor側で v1d0() と vfc() の順序が逆転し、vfc が偽のとき v1d0() 呼出が表現されない（正典は v1d0 を無条件に先行呼出）。
- D14 parent の v1d0() が parent_model_present へ snapshot 化（呼出として表現されない）。
- D15 非actor側の対話生成呼出も同じ dialog_found フィールドで代用（別位置・別引数の呼出の混同）。
- 一致していた要素: 全体フラグの保存/0x7fffffff/復元、dialogFlag・target の代入位置、v214==0 条件、dlg 内イベント順（前進→設定0→設定1→トピック確認 0x40000）、書式文字列、v248(0) の位置、末尾の vd0(true)・復元・マネージャ更新の無条件実行、非actor側の音声→ハンドル解放の順序。
- 修正方針: 全呼出を seam メソッドとして正典位置で呼ぶ形に書き起こす（getter/述語の snapshot 化を全廃）。後継クレートへ進む。

## 修正（後継コピー、下書きツリー無編集）
- 後継クレート: ~/workspace/openfallout3/vv-232/crate（Cargo.toml / src/lib.rs / tests/say_topic.rs）。
- say_topic を SaySeam トレイト経由に書き起こし: 全体フラグ読み書き・相手グローバル読み（使用位置ごとに再読み）・v100・プロセス再読み・v22c・対話生成（actor 側／非 actor 側を別メソッドに分離）・dialogFlag/target 格納・v214・v308 の2回評価（再評価あり）・0x704050・v1d8・v2a0・dlg の前進/応答取得（結果破棄でも呼出）/設定0/設定1/トピック確認・extra 呼出（結果破棄でも呼出）・v244・応答取得→GetText・字幕判定・話者名取得・v1f4（分岐ごとのバイナリ評価順: 字幕あり=テキスト→名前→位置、字幕なし=位置→テキスト）・発声・v248(0)・v1d0（vfc より先に無条件）・親 v1d0・0x4e9050・info 登録・v13c・ハンドル解放（自身 id）・vd0(true)・フラグ復元・マネージャ更新、を全て正典位置の seam 呼出にした。書式は実測済み `'%s' :%s` を使用。逆コンパイラ由来識別子は不使用。
- hold として残す部分: なし（全要素を一致させられた）。

## テスト実測（flock + CARGO_BUILD_JOBS=2 + 専用 CARGO_TARGET_DIR、終了後 target 削除済み）
- 修正形: 12 passed / 0 failed（tests/say_topic.rs、実ログで確認）。
- mutant（scratch/mutant のコピーのみ、成果物ツリーには未適用）:
  - M1 v308 を snapshot 化（1回目の結果を2回目に流用）→ 5 failed（speaking_is_reevaluated 含む）。弁別成功。
  - M2 extra 呼出を削除 → 4 failed。弁別成功。
  - M3 dlg 応答取得呼出を削除 ＋ M4 v1d0 を vfc の内側へ移動（順序逆転）→ 4 failed（M3 起因: actor_full_path_subtitle_on、M4 起因: 非 actor 系3件）。弁別成功。
- 台帳フリップなし。PC 未接触。再照合は別 RA レーン担当。
