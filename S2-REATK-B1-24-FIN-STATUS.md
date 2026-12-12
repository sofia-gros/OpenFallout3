# S2-REATK-B1-24-FIN STATUS (統合担当, VM側のみ)

## 段階: 配置前検証 (2026-12-07)
- 統合クローン実測: HEAD da77641 (BASE), branch reatk-b1-540000, clean, identity sofia-gros 設定済み (着手時 git log/status で確認)。
- drafted.tsv = 22 VA 全件 (g1a:3, g1b:2, g1c:1, g1d:1, g1e:3, g1f:2, g1g:2, g1h:3, g1i:2, g1j:1, g1k:2)。named_holds.tsv はヘッダのみ (空)。これを配置対象の正とする。
- PLACEMENT 相互参照主張の grep 実測照合: `grep -rn "crate::" src/` → 各 g1* の `use crate::common::*;` のみ + tests.rs/tests2.rs の `crate::g1*` use 行。モジュール間 (g1* 相互) 参照なし — PLACEMENT の機械スキャン主張と一致。
- 禁止識別子 grep (配置前, スクラッチ自作 .rs 全体・コメント含む): FUN_/DAT_/Cls_/GlobalObjectO2 + 小文字 fun_/dat_ = **0件**。

## 相互呼び出し2件の配線判断 (実コード確認, 両件とも書き換え不実施)
1. 0055a790 → 00554dc0: g1f.rs:104 は `ev(&mut t, "recalc-stats".into())` のトレースイベントのみ。呼び出し側入力 `NpcCopyIn` は CalcIn (race/class バイト列・skill_avs・multiplier 等) を一切保持しておらず、npc_calc (g1a.rs:38) へ渡せる入力が実在しない。配線すれば入力の捏造になるため不実施、データモデル化のままバイト同一配置。
2. 0055b750 → 00559110: g1g.rs:209 は `ev(&mut t, "eye-swap".into())` のみ (eyes_field_present フラグで発火)。呼び出し側入力には EyeSwapIn (children 名列・texture・shade_kinds 等) が保持されておらず、eye_swap (g1h.rs:25) へ渡せる入力が実在しない。同様に不実施、バイト同一配置。
- PLACEMENT の「実配線」分類は直近3系統と同様に実コード確認で覆った (2/2件)。0055b750→0055ac50 packet は PLACEMENT 自体がデータモデル化指定であり、g1g.rs:213-214 の `packet:apply:*` イベントのまま配置。

## 部分着地照合: 0055cd10/0055cfa0 vs BASE fo3_save/src/payload.rs QuestBlock
要素レベル照合結果 (下書き g1e が正典 (BLOK 方言) として要素完全、payload.rs は別文法):
- フレーミング: 下書き = BLOK マジック u32 0x424c4f4b + u16 サイズ (サイズ値 = サイズフィールド位置からの長さでサイズ2バイト自体を含む)。payload.rs = spacer 文法 (各フィールド直後に 0x7C) で、BLOK は方言として split_blocks/join_blocks のみ残置。かつ payload の split_blocks はサイズを「ヘッダ後の payload 長」として読むため、下書き正典のサイズ意味論とも不一致。
- セクション構成: 下書き = flags&2 の quest_flags 1B、flags&0x8000_0000 の stages、flags&0x4000_0000 の script seam のみ。payload.rs には正典ペアに無い flags&1 base_data (u32)、flags&4 float_field (f32)、flags&0x2000_0000 pairs ((u32,u32)列) が存在。
- count 符号化: 下書き = 素の u8 (wrapping)。payload.rs = 「4×要素数」の u8 (spacer count)。
- stage 単位: 下書き = index u8 + completed u8 + item-count u8。payload.rs = stage_index u8 + byte2 u8 (意味未解明と自記) + log-count。byte2 と completed の同一性は未証明。
- item/log 単位: 下書き = index u8 + date 4バイト (無条件)。payload.rs = log_byte u8 + flag u8 + flag!=0 のときのみ form_id u32 (条件付き)。要素構成が根本的に異なる。
- 結論: 下書きは正典トレース (MAPPING 0055cd10/0055cfa0) に対して要素完全であり、下書きをそのまま配置する。payload.rs 側の差異 (spacer 文法・4×count・追加セクション3件・log 文法) は payload.rs が実セーブ実証ベースの別モデルである可能性を含め、**検証フェーズ申し送り**とする。盲目マージは実施しない。payload.rs 自身も FUN_0055cd10/0055cfa0 を出典と自記しており、同一関数の二文法が併存する状態であることをここに記録する。

## 集約判断
- PLACEMENT は3クレート (fo3_esm / fo3_save / fo3_gamebryo_core) 指定だが、バイト同一配置と両立しない: (1) 単一ファイル g1a.rs が PLACEMENT 上2クレートに分割される (00554dc0→fo3_gamebryo_core、0054e030/0055f0f0→fo3_esm) ためファイル分割なしには配置不能。(2) tests.rs/tests2.rs は全 g1a–g1k を import する単一のクレート内テストモジュールであり、分割すればバイト同一でなくなる。(3) common.rs は全モジュール共有。
- よって先例 (B1-22/23) に従い、PLACEMENT 指定クレートのうち最多 (11/22 VA) の **fo3_gamebryo_core** へ全群を集約配置する。PLACEMENT 指定どおりの分割は上記部分について両立しないため、この集約判断をここに開示する。

## 段階: 配置コミット完了
- 配置先: crates/fo3_gamebryo_core/src/ に common + g1a..g1k (クレートルートモジュール), tests.rs/tests2.rs は tests_reatk_b1_540000.rs / tests2_reatk_b1_540000.rs として登録 (ファイル名のみ変更, 中身バイト同一, crate:: 維持)。
- バイト同一検証: cmp で 14/14 ファイル同一 (モジュール12 + テスト2)。common.rs sha256 = 41b8484311dd5133… (配置元と一致)。
- lib.rs に pub mod common / g1a..g1k と #[cfg(test)] mod tests_reatk_b1_540000 / tests2_reatk_b1_540000 を末尾登録。
- 禁止識別子 grep (配置後, 新規ファイル全体・コメント含む): 0件。なお fo3_gamebryo_core の BASE 既存ファイルにも該当言及は 0 件 (grep 実測)。
- 配置時書き換え: **実施なし** (相互呼び出し2件は入力未保持のため不実施, 上記参照)。よって調整コミットなし、配置コミット1件のみ。
- 配置コミット: 00195b5 (push なし)。

## 段階: テスト完了 (試行1回, 成功)
- flock: 要求/取得 2026-12-06T19:06:20Z (即時取得), 解放 19:07:24Z。ログ: vm-drafts/reatk-b1-540000/test-b1-24-fin-flock.log
- `cargo check --offline --tests -p fo3_gamebryo_core` = exit 0 (警告は未使用 import/代入等の既存性質のもののみ)。
- `cargo test --offline -p fo3_gamebryo_core` = exit 0。クレート総数 **1043 passed / 0 failed** (lib 1043 + doc 0)。
- 自レーン分 (tests_reatk_b1_540000 19件 + tests2_reatk_b1_540000 11件): **30 passed / 0 failed** — 下書き側実測 30/0 と完全一致 (テスト名30件がログ上で ok を確認)。
- hk_string_ptr の失敗は本クレートには存在しない (発生なし)。
- Cargo.lock は兄弟クローン b019 の生成済みを一時コピーし使用後削除。私有 CARGO_TARGET_DIR (.target-b1-24) も使用後削除。git status clean。push なし。
- 試行回数: 1回 (失敗なし)。

## 申し送り (検証フェーズ)
- payload.rs QuestBlock との二文法併存 (上記部分着地照合の全項目): spacer 文法/4×count/追加セクション (base_data・float_field・pairs)/log 文法 (log+flag+条件付き form_id vs index+date 無条件)/stage byte2 と completed の同一性/BLOK サイズ意味論の差。
- 相互呼び出し2件 (0055a790→00554dc0, 0055b750→00559110) は入力シームが下書きに保持されておらず未配線。配線には呼び出し側への正典入力の追加が前提 (下書き改訂事項)。
- PLACEMENT の FIN items (0054c5c0 の Sound:/Enum: 構築・group-scan slot 表・morph seam、0054f830/00556810 の dialogue menu 尾部、00558640 bone-copy 内ループ、0054ecd0/0055bc40 CNTO/COED 内側順序、00554dc0 の lookup seam 実配線) は未実施のまま。
- PLACEMENT の他シーム実配線指定 (0054b3a0 の b8/30/7c/90 サブロード、0055cd10 の script-write seam、g1g/g1h の lookup/cast seam) も本配置では書き換えていない (いずれも下書き側はトレースイベント/データモデルであり、実在する呼び出し可能シームなし)。
