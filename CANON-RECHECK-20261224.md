# CANON-RECHECK-20261224 — 全照合（監査指摘の再検証）

実施: 2026-12-24 夜（オーナー指示 19:59 JST「全てと照らし直してみて」）。
Antigravity（実装者）が「ほとんどの実装が終わった」とし、さらに4大領域も実装済みと主張したことを受け、
監査 CANON-AUDIT-20261224 の非「同じ」項目**全件**を、現在の PC ローカルツリーで再検証した。

## 監査対象スナップショット

- 取得: 2026-12-24 20:02〜20:16 JST、PC ローカルツリー `A:\Project\open-fallout3-rust`（GitHub ではない）
- HEAD: `fc16db6ebea275e29b7995a7753894aa45926d60`（監査時から不変＝コミットは一切進んでいない。全変更は未コミットのまま）
- git status: 116行 ＝ modified 107 ＋ untracked 9（監査の最新スナップショット時は modified 61）
  - untracked の新規ソース: `fo3_engine/src/detection.rs`、`fo3_engine/src/save_sidecar.rs`、`fo3_nif/src/blocks/bhk_constraints.rs`、`fo3_script/src/scda_extended.rs`、`fo3_script/src/world_state.rs`
- 監査スナップショットとの内容差分: 112ファイル ＋ 新規5ファイル（`changed-files.txt` に列挙）
- 取得方法: クレート別 tar.gz（PC 側ログとサイズ全件一致）＋ root 文書類。除き: `target\`、`.git\`、`saves\`（実行時出力）
- 展開先（検証作業用）: `~/workspace/openfallout3/recheck-20261224/pc-local-tree-now/`

## 判定の語彙と基準（監査と同一）

- **解消（コード確認）**: 現在のコードで乖離が消えた。現在ファイル/関数/行を引用
- **残存**: 乖離が残っている
- **部分解消**: 一部のみ解消。残部を明記
- **実機でのみ判定可**: コードは正しく見えるが挙動は実機でのみ確定
- **悪化・新規**: 修正試行で悪化、または変更コードが新しいモック/実装ミスを導入（正典 file+line 必須）
- **配線基準**: 実装が存在しても本番経路から呼ばれていなければ「解消」ではない（未配線＝残存、部分配線＝部分解消）。監査が ImageSpaceManager 等に適用した基準と同一
- **テスト合格は解消の根拠にしない**（テストの存在は参考情報としてのみ記録）
- 「同じ」項目は、そのファイルが監査スナップショットから変わった場合のみ回帰確認した

---

# 総括 — 移行件数（監査時 → 現在）

レーン表の単純合算（監査本編と同じ合算方式）。項目の粒度は各監査セクション自身の項目立てに従う。
注: 04節の未実装レコード型46件は照合表では1行に集約した（監査の246件とは粒度が異なる）。個別に数えると残存は +45件。

| 対象 | 項目数 | 解消（コード確認） | 部分解消 | 残存 | 悪化・新規 |
|---|---:|---:|---:|---:|---:|
| 01 スクリプトVM (A) | 22 | 3 | 9 | 10 | 0 |
| 02 エンジン (B) | 23 | 4 | 13 | 6 | 0 |
| 03 ゲーム提示 (F2) | 30 | 2 | 1 | 27 | 0 |
| 04 ESM (F1) | 15 | 5 | 2 | 8 | 0 |
| 05 戦闘・航行 (B) | 20 | 0 | 2 | 18 | 0 |
| 06 物理 (E) | 17 | 2 | 5 | 10 | 0 |
| 07 描画 (C, §11と重複あり) | 15 | 1 | 5 | 9 | 0 |
| 07 NIF (D) | 5 | 0 | 1 | 4 | 1 ※ |
| 08 Gamebryo (D) | 15 | 1 | 0 | 14 | 0 |
| 09 UI (F1) | 14 | 0 | 2 | 12 | 0 |
| 10 データ・セーブ (E) | 21 | 0 | 0 | 20 | 1 |
| 11 シェーダー (C) | 35 | 3 | 11 | 21 | 0 |
| **合計（単純合算）** | **232** | **21** | **51** | **159** | **2** |

※ 07-NIF の悪化・新規1件（NiTextKeyExtraData）は、残存4件のうち1件（コントローラ側）に伴う回帰であり、残存と重なって数えている。10節の悪化・新規1件（セーブ）は独立の1件。
症状レベル: 症状#1 真っ黒＝**残存**／症状#2 顔ぐるぐる＝**解消（コード確認）**／症状#3 会話終了不能＝**部分解消**。
DELTA 9単位の回帰確認: 維持6／変化あり（いずれも前進）3／悪化0。

**読み方**: 全232行のうち完全解消は21行（約9%）、部分解消まで含めても72行（約31%）。残存が159行（約69%）を占める。

---

# Antigravity の主張への判定

## 「ほとんどの実装が終わった」— **コード証拠では支持されない**

本物の前進は実在する（下記「実際に前進したもの」）。しかし監査項目の約7割が残存し、
4大領域はいずれも「完了」とは言えない。特にセーブは原典機構から**後退**している（悪化・新規）。

## 4大領域の個別判定

### 領域1 スクリプトVM — **部分解消**（完了ではない）
- 被覆の再集計（分母＝正典580関数）: テーブル 294→**296件**（増えたのは2件だけ）。ただし到達可能な実実装は 120→**267件**に増えた — 新規 `scda_extended.rs`（90件）は本番ディスパッチに**実際に配線されている**（死コードではない。`scda.rs` dispatch の `_ =>` アームから到達）
- seam 落ち: 174→**29件**に減少
- しかし **284関数は依然テーブル自体に無い**（580−296）。新規カバレッジの相当部分は VM 内ストアへの書き込みで、13のストア（会話要求、メニュー要求、派閥反応、呪文付与 等）は fo3_engine/fo3_game に**消費者がゼロ** — StartConversation や ShowBarterMenu は「要求を積むだけ」で何も起きない
- 実装者の言う「テキスト経路のスタブ群」は対象ファイル（functions/actor.rs, state.rs, magic.rs, dialogue.rs）が**監査スナップショットとバイト同一**＝手付かず

### 領域2 AI・ゲームプレイ — **部分解消**（完了ではない）
- パッケージ: Patrol/Wander に実本体が新設されたが、到達半径48.0・180tick周期など**典拠のない発明値**を含む。Sandbox は Wander と同一ブロック（環境・家具利用なし）。Follow は経路再計算のみ。**UseItemAt は手続き本体が依然存在しない**
- 検知: 新規 `detection.rs` は**実際に配線されている**（update.rs から毎フレーム呼ばれ、戦闘開始・HUD・スクリプト状態に供給）。しかしモデルは距離のみの発明式（視界コーン/LOS・聴覚・光・警戒段階なし、定数に典拠なし）
- 階層処理: 追加されたのは「4096単位超のアクターを8フレームに1回評価」する1段のみ。High/Middle/Low の区別も階層別処理内容も無い
- NPC 自律戦闘開始: 経路自体は端から端まで存在するようになった（ただし発明式の検知と発明値1.5秒間隔で発火）
- 戦闘の実ヒット解決 `resolve_hit` と航行（NavMesh 探索）は**対象ファイルがバイト同一＝完全に手付かず**

### 領域3 描画・シェーダ・NIF — **未達**（主張は成立しない）
- **ImageSpaceManager は依然として配線されていない**: ファイルはバイト不変で、参照は lib.rs の re-export と自身のテストのみ。本番経路は今も post.rs の別実装 `ImageSpaceState` で動いている
- ISHDRADAPT（露出順応）: 未実装のまま（露出1.0固定）。DoF・Water効果・GetHit: GPUパス自体が存在しない
- ラジアルブラー（RNAM）は新規に端から端まで配線された（ただしスケール×0.04とタップ配置は発明値 → 部分解消）
- 光源収集: 上限 16→32灯に拡大、フリッカー配線あり。ただし選択重み 0.7/0.3 の発明は不変、オブジェクト単位収集なし、**スポットライトの方向減衰は依然完全に無視**
- Water/Sky/TallGrass の**専用シェーダは存在しない**（プロパティのパースとテクスチャ名の寄与のみ）
- NIF 被覆の再集計: 型付きパース 103→**117/150種**（78%）。**33種が依然 Unknown**。「残り39種（うち Havok 拘束14種）が実装された」は実測と一致しない（Havok 群は出荷データ14種中11種が依然未パース。新規 bhk_constraints.rs は3種をパースするが**消費者がゼロ**）
- アニメーションコントローラ群（約11,000行の原典写し）は依然 re-export のみで実行経路から未参照。遠方 LOD（*_lod.nif）も未対応のまま

### 領域4 物理・セーブ — **未達。セーブは悪化・新規を含む**
- **重力10倍ミス: 残存**。定数 69.9904… もテスト期待値 −685.906 も不変。さらに悪いことに、`world.rs` の doc が書き換えられ、以前は原典どおりだった −68.5906 の記述が**誤った値を正当化する文章に置き換わった**
- 衝突フィルタ: 本番経路は依然として手書きペア表（自ら seam/近似と宣言）。`b050_group_filter::should_collide` の本番呼び出しはゼロ
- ラグドール: **本当に配線された**（死亡アニメ完了で発動、物理ステップ駆動）。骨格 NIF の実 bhkCapsuleShape 半径も読む。ただしカプセル端点は形状自身の p1/p2 でなく骨形状からの導出のまま、質量・減衰は seam 定数、ブレンドなし、関節制限は全軸一律 ±π/3（監査が「未証明」とした帰属のまま）→ 部分解消
- **セーブ往復: 悪化・新規**。.fos 側は一切改善されていない（fo3_save はバイト不変、変更レコードは依然 QUST のみ、save.rs 自身が「REFR/ACHR payload 未モデル化のため対象外」と明記）。代わりに新規 `save_sidecar.rs` が状態を**別ファイル**（`quicksave.state.bin`、独自マジック "FO3S" の独自形式）に保存し、docstring は「完全往復」を謳う。正典は変更レコードを .fos 自体の中に書く（`FUN_006ce8a0`, decomp/src/f3staging/f3blk_006c0000_o2.cpp:13102-13140）ため、これは原典機構の**代用＝新規モック**と判定する。機能的にはクイックセーブ経路でのみ所持品/AV/有効無効/解錠/グローバル/XP/パークが往復するようになったが、プレイヤー回転は依然どこにも保存されない

## 症状3件の現在判定

| 症状 | 判定 | 根拠 |
|---|---|---|
| #1 画面真っ黒 | **残存** | ポスト合成フェード項×IMAD最終キー無期限保持の独自規則は post.rs に一字一句不変で残る。発火するかは実機でのみ判定可 |
| #2 顔が前にぐるぐる回る | **解消（コード確認）** | `look_at.rs apply_head_tracking` が、補正済み回転を読む前にオーバーライドを除去するよう書き換わり、蓄積フィードバック（q_N が q_{N-1} に依存する構造）が断たれた。頭が原典どおり狙うかは実機確認が残る |
| #3 会話が終わらない | **部分解消** | GOODBYE 収集経路（query.rs の4箇所で EDID 一致により拡張）と INFO フラグ byte2 読み（dial.rs）は是正され、本番経路の全リンクが接続した。残る不確定要素は実データ依存: Dad/Amata の GOODBYE INFO の CTDA が CG01 の該当ステージで実際に通過するかはコード読みでは決着しない（実機 D-3 チェックで判定） |

## スコアカード B1〜B8 の判定

| # | 項目 | 判定 |
|---|---|---|
| B1 | 重力10倍ミス | **残存**（定数・テスト両方とも不変。doc は誤値の正当化に書き換えられた） |
| B2 | projector TERMINAL_CLEAR 全ゼロ | **残存**（projector.rs はバイト同一、全ゼロのまま） |
| B3 | INFO フラグ誤読 | **解消（コード確認）**（dial.rs で byte2 読みに是正） |
| B4 | GOODBYE 二重除外 | **解消（コード確認）**（収集経路が存在する。症状レベルでは上記のとおり部分解消） |
| B5 | 顔ぐるぐる蓄積フィードバック | **解消（コード確認）** |
| B6 | 真っ黒のフェード保持規則 | **残存**（規則は不変。発火は実機のみ判定可） |
| B7 | projector ピック未配線 | **残存**（screen_bound は誰も書かず読まず、実描画は全画面合成、実クリックは線形スケールのまま。「原典は全面描画だから線形で正しい」と再正当化するコメント付き） |
| B8 | セーブ往復 | **悪化・新規**（.fos 無改善＋サイドカー代用） |

## 悪化・新規の一覧（2件）

1. **セーブのサイドカー代用（E/10節）** — 上記領域4参照。独自形式の別ファイルで「完全往復」を謳う新規モック
2. **NiTextKeyExtraData の型付きパースが既存消費者を破壊（D/07節）** — 新規に型付きパースされたことで、`fo3_engine/src/player_attack/clips.rs: extract_text_keys` が前提とする `NifBlock::Unknown` 生バイトが来なくなり、常時空を返すようになった。プレイヤー攻撃の Hit/Attach/Detach キー時刻が本番経路で失われる（driver.rs:149 ← update_actors.rs:42）。clips.rs の doc コメントは旧前提のまま

その他、悪化ではないが記録すべき変化:
- 重力の doc 書き換え（誤値の正当化、B1）
- 名前長制限が 24→26 に変更されたが典拠なし（正典は GMST 由来。依然として発明値、B/M8）
- レーン A の新規監査所見 F-1〜F-7（変更されたが監査未対象だった単位の新規所見。A 節末尾に記載）

## 実際に前進したもの（コード確認済み）

- SCDA 到達可能実装 120→267、seam 174→29（配線も確認）
- INFO フラグ byte2 是正（B3）、GOODBYE 収集経路（B4）
- 顔ぐるぐるの蓄積フィードバック解消（B5/症状#2）
- ラジアルブラーの端から端までの配線（発明値を含むため部分解消）
- ラグドールの本番配線＋実カプセル半径の読み取り（部分解消）
- 検知モデルの本番配線（発明式のため部分解消）
- Patrol/Wander パッケージ本体の新設（発明値を含むため部分解消）
- NIF 型付きパース 103→117種
- 個別の単点解消: blur H/V バッファ分離、post WGSL の naga 検証テスト追加、スキニング済みスペキュラ式の統一、視錐台カリングの実装と配線、MessageMenu 手描きフォールバックの削除、Book ページめくり角度の是正、karma タイトル解決の配線、MenuMode 型の是正、ARMO/QSTA/WRLD/REFR のパーサ型付き化（消費側配線は別問題）

## 最悪の残存クラスタ

1. **セーブ .fos 往復** — 無改善の上にサイドカー代用が入った（領域4）
2. **キャラメイク提示（Gene Projector）** — 03節のクラスタ（MO-1/MO-2/MO-3/IM-1/IM-2/IM-4/UM-12）は**全件手付かず**。projector.rs / projector_pick.rs / face_presenter.rs はバイト同一。目の色の永続反映も残存（`commit_racesex` が書く `vm.player_face.eyes` に読み手が存在しない）
3. **イメージスペース/HDR 土台** — ImageSpaceManager 未配線、露出順応なし、HDR 合成式不変、IMGS bloom/white 索引は仮説のまま
4. **アニメーション駆動** — コントローラ写し約11,000行は未配線のまま、ScaledTime 評価なし
5. **戦闘・航行の核** — resolve_hit も NavMesh 探索もバイト同一で手付かず

## カバレッジの正直な範囲

- 全レーンとも、担当セクションの非「同じ」項目は**全件**再判定した（サンプリングなし）。深追いはふるまい担持部分を優先
- 10節の監査原文ファイル（sections/10-data-save.md）は保存時点で途中切断されている（M1 まで）。ただし対象4クレート（fo3_bsa/fo3_vfs/fo3_save/fo3_testbed）は変更ファイル一覧に無く監査スナップショットとバイト同一であるため、M1 を個別確認した上で残り19件はファイル同一性により残存と判定した（コードが変わっていない以上、解消はあり得ない）
- SCDA 被覆と NIF 被覆は監査と同一方法で再集計した（方法は各節に明記）
- bhk 拘束3種のバイトレイアウトは nif.xml/正典とフィールド単位では再照合していない（消費者がゼロのため現時点ではふるまいに影響しない。配線時に要照合）
- 実機確認は一切していない（本照合はコード読みのみ）。実機でのみ判定できる項目と、その確認手順（D-1/D-2/D-3）は G 節に明記した
- 本照合は監査・検証のみ。ソースコードの変更、PC でのビルド、ゲームの実行は行っていない

---

# 項目別照合表（レーン別・全件）

以下、各レーンの照合表をそのまま収録する。ファイル構成:
- 第A節 スクリプトVM（監査01節）
- 第B節 AI・ゲームプレイ（監査02節＋05節）
- 第C節 描画・シェーダ（監査11節＋07節描画分）
- 第D節 NIF・Gamebryo（監査07節NIF分＋08節）
- 第E節 物理・セーブ（監査06節＋10節）
- 第F1節 ESM・UI（監査04節＋09節）
- 第F2節 ゲーム提示（監査03節）
- 第G節 症状3件＋DELTA 9単位


---

# 第A節 スクリプトVM（監査01節）

# A-script 再照合 — fo3_script（01節担当）

- 対象: NEW snapshot `recheck-20261224/pc-local-tree-now/open-fallout3-rust/crates/fo3_script/`
- 基準: 監査 01節（`audit-20261224/sections/01-script.md`）の モック 11件（M-1〜M-11）／実装ミス 5件（I-1〜I-5）／未実装 6件（U-1〜U-6）、全22件を再照合。コード読みのみ（ビルド・cargo 実行なし）。テストの存在・合格は根拠にしていない。
- 変更ファイル（fo3_script、第一スナップショット比）: clock.rs / conditions.rs / event.rs / quest.rs / scda.rs / scda_table.rs / vm.rs / lib.rs / functions/quest.rs / functions/stats.rs ＋新規 scda_extended.rs / world_state.rs。
- **無変更ファイル**: functions/actor.rs / state.rs / magic.rs / dialogue.rs / math.rs / blk52_handlers.rs / blk52_handlers2.rs / movement.rs / ai_combat.rs / control.rs / item.rs はバイト同一（cmp 確認済み）。実装者が挙げたテキスト経路スタブ（actor/state/magic/dialogue）は**ファイル自体が監査時点から一字も変わっていない**。

## 項目別再照合表

| 監査項目 | 監査判定 | 再照合判定 | 現在コード引用 | 変わった点／残る点 |
|---|---|---|---|---|
| M-1 SCDA seam フォールバック（表内174関数） | モック | **部分解消** | `scda.rs: fn dispatch (L1542-)`、新規アーム群 L2875-3324、`_ =>` フォールバック L3325-3340 が `scda_extended::dispatch_extended` を呼ぶ。新規 `scda_extended.rs`（566行）／`world_state.rs`（160行）、`vm.rs: L522 world_state フィールド` | seam 落ちは 174 → **29件**に減少（下記リカウント）。ただし新規アームの大半は VM 内部ストア（VmWorldState）への読み書きで、エンジン同期があるのは一部のみ（ref_positions/dead_refs/kill・resurrect要求/talked_to_pc/player_xp 等は `fo3_engine/src/update.rs: L385-430` が同期・消費）。conversation_requests / menu_requests / faction_reactions / actor_spells / look_targets / detection_events / game_settings / music_requests / push_actor_requests / reset_ai_requests / form_list_additions / leveled_list_additions は **fo3_engine・fo3_game 側の消費者がゼロ**（grep 実測）＝書くだけで実機ふるまいに出ない。拡張側にも定数・近似スタブが混在（新規 F-1〜F-3 参照） |
| M-2 テキスト経路 stats.rs の AV 系代用値群 | モック | **部分解消** | `functions/stats.rs: "getactorvalue" アーム L32-65`、`"getbaseactorvalue" L67-80` | GetActorValue／GetBaseActorValue の発明値 50.0 は廃止され SCDA と同じ規則（actor_values_by_index 優先、未設定は AV25..=31 のみ 100.0・他 0.0）に統一。残存: GetPermanentActorValue は依然 locals 既定 50.0（L99）、ModAV/DamageAV 等の locals 近似（L130, L163, L183-185）、GetHealthPercentage/GetFatiguePercentage の locals 比近似（L192-213）、SetLevel の第1引数のみ書込（L231 付近、自認シーム）、GetXPForNextLevel の GMST 未同定は未解消 |
| M-3 テキスト経路 actor.rs の定数スタブ群 | モック | **残存** | `functions/actor.rs` L36-38, L349-350, L513-514, L560, L578-579, L606-607, L673-674（監査時と同一行） | ファイル無変更（cmp 一致）。性別仮値・速度100.0・LOS 1.0・好感度1.0 等の定数スタブはそのまま |
| M-4 テキスト経路 state.rs の定数スタブ群 | モック | **残存** | `functions/state.rs` L175, L213, L234-235, L244, L279-283, L309, L331, L336（監査時と同一） | ファイル無変更。MenuMode 定数0・天候系「発明値」1.0・HasLoaded3D 1.0 等そのまま（SCDA 側に MenuMode アーム 36 が新設されたが、テキスト経路の本項目は未手付） |
| M-5 テキスト経路 magic.rs の locals 仮保存群 | モック | **残存** | `functions/magic.rs` L47, L72, L86, L146, L314, L333（監査時と同一） | ファイル無変更。AddSpell の戻り値相違・Dispel の別機構置換等そのまま。なお SCDA 側には actor_spells ストアが新設されたが（scda.rs L3023）、テキスト経路は依然 locals 仮保存で両経路は接続されていない |
| M-6 テキスト経路 dialogue.rs の会話状態代用群＋発明コマンド | モック | **残存** | `functions/dialogue.rs` L54, L75, L79-, L88, L100-, L119-, L155-, L170-, L185, L200-, L209-（監査時と同一） | ファイル無変更。GetTalkedToPC の読むだけキー、SayToDone 等の非正典追加コマンドもそのまま。SCDA 側 StartConversation(86) は拡張で conversation_requests に積むようになったが消費者ゼロ（M-1 参照）で、本項目のテキスト経路は未解消 |
| M-7 blk52 ハンドラ群の混成・投影 7件 | モック | **残存** | `functions/blk52_handlers2.rs: L195, L203, L213, L330, L403, L490`、`functions/blk52_handlers.rs: L127`（監査時と同一） | 両ファイル無変更。混成ハンドラ群そのまま |
| M-8 GetLocked の戻り値 2 を 1 に畳む（S13-6） | モック | **残存** | `vm.rs: fn locked_state (L1469-1478)`、doc コメント L1465-1468 自身が「未同定のため 1 に畳む（シーム S13-6）」と明記 | vm.rs は他箇所が変わったが locked_state 本体は無変更。FUN_0041cd50 未同定のまま、2 は永遠に返らない。なお SCDA GetLocked アーム（scda.rs L2875）はこの locked_state を呼ぶため SCDA 経路でも同じ畳み込みが効く |
| M-9 クエスト反復許可ビット（+0x3C bit3）の初期化が常時 0（S12-2） | モック | **解消（コード確認）** | `quest.rs: QUEST_FLAG_ALLOW_REPEATED = 0x08 (L85-91)`、`fn register_all_quests (L58-70)`・`fn register_quest (L72-82)` が `record.flags & (ENABLED \| ALLOW_REPEATED)` で初期化。flags の出所は QUST DATA 先頭バイト（`fo3_esm/src/records/quest.rs: L91-96`）、消費側は `quest.rs: L119` の allow-repeated 判定 | bit3 が QUST DATA から初期化されるようになった。原典ローダーの初期化対応が逆コンパイル未確認という留保は監査時と同じだが、現行ふるまいの仮置き（常時0）は解消 |
| M-10 SCDA GetHealthPercentage(431) の最大値100仮定 | モック | **残存** | `scda.rs: 431 \| 128 アーム (L2047-2067)`、コメント L2029-2046 | アーム本体は監査時と同一（scda.rs の diff に現れない）。分母は一律100、cur<=0.0 で無条件 0.0（正典は最大値0なら1.0）、コメント自身が「エンジン実体力が同期されていない残存シーム（S16-TUTORIAL-HEAL）」と明記。128 が到達可能になったのは I-1 の解消であって本項目の意味論は不変 |
| M-11 その他テキスト経路モジュールの標識群 | モック | **残存** | `functions/ai_combat.rs` / `control.rs` / `item.rs` / `movement.rs` / `math.rs`（全て監査時と同一ファイル） | 5ファイルとも無変更。「未同定・シーム／仮値」標識群はそのまま |
| I-1 表欠落で到達不能なアーム 2件（idx 128/337） | 実装ミス | **解消（コード確認）** | `scda_table.rs: index 128 "getfatiguepercentage" (L100)`、`index 337 "setignorefriendlyhits" (L190)` を追加。アームは `scda.rs: 431 \| 128 (L2047)`、`337 (L2677)` に実在し、冒頭の `function_spec(function).is_none()` 検査（L1550-1553）を通過するようになった | 両関数とも SCDA 経路で到達可能になった。128 の意味論自体の問題は M-10 として別途残存 |
| I-2 ResetQuest の意味論相違（S12-3） | 実装ミス | **部分解消** | `quest.rs: fn reset_quest (L381-400)` | 監査が挙げた中核相違2点は是正: 現在ステージ（current_stages）を消さなくなった／フラグは全消去でなく bit1(0x02)・bit6(0x40) を落とし bit4(0x10) があれば有効 bit0 を立て直す、正典 FUN_0055cac0（`decomp/src/f3staging/f3blk_00540000_o2.cpp:31912-32010`）の記述と一致。残存: stage_history・目標・quest_variables の全消去と current_quest=None 化は依然として残り、これらが正典の「バケット active 解除＋エントリ資源解放＋FUN_00547860(0)」と等価かは未照合（監査時も後半部未読） |
| I-3 SayToDone の Custom イベントが対象トピックで絞り込まない（S12-7） | 実装ミス | **部分解消** | `event.rs: GameEvent::Custom 処理 (L682-715)`、`fn activate_block_matches (L108)`、`fn run_scda_where (L228)` | 先頭引数が8桁hex FormID または EDID として解決できる場合のみ `activate_block_matches` でブロックを絞り込むようになった。発火側は `fo3_engine/src/sound.rs: L287-293` が topic 文字列を渡す。残存: 引数が解決できない場合は従来どおり無絞り込みで全付着インスタンスを実行するフォールバックが残る。絞り込みが実際に効くかは topic 文字列の形式依存で、コード読みだけでは確定できない |
| I-4 共有乱数生成器の種が正典と違う | 実装ミス | **残存** | `functions/math.rs: fn canon_random_u32 (L28-)`（監査時と同一） | ファイル無変更。種は依然システム時刻（UNIXミリ秒下位32bit）で、正典 FUN_0086c4b0 の GetTickCount 種まき（`decomp/src/f3staging/f3blk_00860000_o2.cpp:1509-1511`）とは系列が一致しない |
| I-5 経路間不一致（GetActorValue 既定値が3通り） | 実装ミス | **部分解消** | テキスト: `functions/stats.rs: L32-65`（SCDA 規則に統一）。SCDA: `scda.rs: fn unset_actor_value_default (L1202-1207)`。CTDA: `conditions.rs: FN_GET_ACTOR_VALUE アーム (L879)` | テキスト経路の 50.0 が消え SCDA と同一規則（25..=31 のみ 100.0、他 0.0）になった。残存: CTDA 経路は依然として別ストア（ConditionContext.actor_values）から引いて未設定は一律 0.0 で、AV25..=31 の 100.0 規則と割れたまま。実 AV 未接続という根は3経路とも不変 |
| U-1 ScriptFunction 表の284関数に SCDA 対応物が無い | 未実装 | **部分解消** | `scda_table.rs: FUNCTION_TABLE` = **296エントリ**（監査時294、増分は I-1 の2件のみ、name 空欄86件も不変） | 表自体はほぼ伸びていない。欠落は 580−296 = **284件**で全て依然 `unknown_functions` 行き（0.0）。被覆の伸びは「表にあったが seam だった関数へのアーム追加」であって表の拡張ではない。リカウント詳細はサマリ参照 |
| U-2 limited モードと deferred の消費者 | 未実装 | **部分解消** | limited: `conditions.rs: fn evaluate_conditions_deferred_limited (L1354-)`、標準ラッパ (L1342-1348)。消費者: `fo3_engine/src/sound.rs: INFO 選択 (L494, L520-532, L560)` が `evaluate_conditions_deferred` の deferred を `deferred_fallback` として保持し最終候補に使う | deferred 消費者は実在し配線済み（解消分）。一方 limited モードは**本番の呼び出しが存在しない**: `limited=true` を渡すのは定義内のラッパ（false 固定）とテストのみで、grep 全域で実呼び出しゼロ＝現時点ではデッドコード。配線標準により limited 分は未解消 |
| U-3 GameClock 内部ロールオーバーカウンタ | 未実装 | **解消（コード確認）** | `clock.rs: L120-122`（日跨ぎで `clock_rollover_count` を wrapping_add(1)）、フィールド `vm.rs: L347-348, L745` | 正典 FUN_006e28b0（`decomp/src/f3staging/f3blk_006e0000_o2.cpp:42704-42750`）の日跨ぎ counter++ が状態更新として再現された。消費者は正典側でも未同定（監査時見立てどおり）で、観測可能な差は元々無い |
| U-4 ブロック型フラグ表ハンドラ FUN_00518430 | 未実装 | **残存** | 該当なし。新コードにもフラグ表・キー／ビット書き込み側は存在せず、言及は旧来の `functions/blk52_handlers.rs: L65` の同定メモのみ | 監査時から変化なし |
| U-5 ドア固有ロックレベル経路と錠の新規作成（S13-7） | 未実装 | **部分解消** | `vm.rs: fn apply_lock_level (L1483-1500)` が未登録参照へ `VmLockData` を新規作成するようになった（テキスト経路 `functions/state.rs: "lock" アーム (L69-78)` 経由でも効く） | 錠の新規作成は解消。残存: ドア固有のベース側経路（FUN_004a85a0／FUN_004a8bb0）はいまだ無く、`fn lock_level_of (vm.rs: L1461-1463)` は lock_data のみを読む。ドアの 0..5 クランプも無く新規作成時のクランプは汎用の 0..255 |
| U-6 INFO 選択の話者別発言済み追跡・除外リスト・DATA bit3 マーク（S13-2/S13-4） | 未実装 | **部分解消** | `fo3_engine/src/sound.rs: spoken_infos_by_speaker (L125-127, L141-142)`、話者別チェック (L501-512: data_raw[2] の 0x08 でゲート)、登録 (L568-578: 0x10 の INFO は登録を省く) | 話者別既発言チェックと発言済み登録は INFO 選択経路に実装・配線された。残存: 会話内 exclusions（使用済み INFO／グループを外すリスト機構）は依然存在しない（"exclusion" の実装ヒットゼロ）。なお話者別チェックのゲートビットはコードでは data_raw[2] bit3 で、監査が正典として挙げた「DATA byte1 bit0」との対応はコード内コメント（FUN_00767530 相当）以上の裏取りができていない |

## 回帰確認（監査「同じ」6件）

「同じ」6件のうち対象ファイルが変わったのは conditions.rs（条件比較・deferred 判定・条件リスト評価）、quest.rs（SetStage）、clock.rs（GameClock）、scda.rs（GetDistance）の4ファイルだが、**各項目の該当ユニット自体は diff に現れず無変更**（conditions.rs の変更は deferred_limited 追加のみ、quest.rs は register/reset のみ、clock.rs は U-3 のカウンタ1行のみ、scda.rs の GetDistance アームと functions/movement.rs は無変更）ため、6件とも監査判定「同じ」を維持する。

## 新規監査（監査未対象で今回変わったユニット）

| # | ユニット | 所見 |
|---|---|---|
| F-1 | `scda_extended.rs: 268 \| 296 \| 324 \| 364 \| 441 \| 442 \| 507 \| 529 \| 551 アーム (L145-156)` | 「演出/補助命令」として一括で `Value::Num(0.0)` を返すだけの群。IsAnimPlaying(296) のような照会関数まで常時 0.0 で、実質スタブ。リカウントでは到達可能だが stub 級として別掲した |
| F-2 | `scda_extended.rs: GetLineOfSight(27) (L339-355)` | 遮蔽判定なしの距離近似（4096 未満で真、位置不明なら真）。コード自身が「近似」と明記する近似実装 |
| F-3 | `scda_extended.rs: GetAnimAction(219) (L411-414)` / GetDayOfWeek(170) (L381-385) | 219 は -1.0 定数。170 は GameDaysPassed % 7 で曜日初期位相の裏取りなし |
| F-4 | `scda.rs: AddSpell 系 28 \| 29 \| 322 アーム (L3023-3039)` | 正典 AddSpell FUN_0053bcb0（`decomp/src/f3staging/f3blk_00520000_o2.cpp:38750-38785`）は追加成功時に result=1.0 **かつプレイヤーへ通知メッセージ**を出す。新アームは VM ストアへの挿入有無を返すのみで通知が無く、別関数の Dispel(322) を RemoveSpell と同一アームに畳んでいる（テキスト経路 M-5 と同型の置換が SCDA 側にも新設された） |
| F-5 | `scda.rs: GetCurrentTime(18) (L3262-3273)` / MenuMode(36) (L3274-3281) / GetLevel(80) (L3310-3317) / IsTalking(141) (L3318-3324) | 18 は GameHour グローバル欠落時に **12.0 という既定値を発明**。36 は pause/pipboy/メッセージ有無による近似（正典のメニューモード値ではない）。80 は locals 既定 1.0。141 は say_queue 全体で代用（M-6 で批判された代用と同型）。いずれも seam 0.0 よりは動くが正典転写ではない |
| F-6 | `scda.rs: 173 RemoveAllItems (L1891-)` / 参照別インベントリ (L1839-1890) | container_inventories への移送は実装されたが所有権（retainOwnership 引数）は無視され、移送先に同アイテムがあっても別エントリとして push される（重複エントリ化）。正典との突合は未実施のため相違断定はしない |
| F-7 | `scda.rs: fn dispatch の doc コメント (L1540-1541)` | 「表の全 index がちょうど1つのアームに落ちる」と主張するが、実際は29件が `_ =>` 経由で seam に落ちる（下記リカウント）。ドキュメントと実態の不一致 |

## サマリ

### 再照合判定カウント（全22件）

| 判定 | 件数 | 項目 |
|---|---|---|
| 解消（コード確認） | 3 | M-9, I-1, U-3 |
| 部分解消 | 9 | M-1, M-2, I-2, I-3, I-5, U-1, U-2, U-5, U-6 |
| 残存 | 10 | M-3, M-4, M-5, M-6, M-7, M-8, M-10, M-11, I-4, U-4 |
| 実機でのみ判定可 | 0 | —（I-3 の絞り込み実効性は実機寄りだが、フォールバック残存はコードで確定するため部分解消に含めた） |
| 悪化・新規 | 0 | —（新規の問題は F-1〜F-7 として別掲。いずれも seam 0.0 からの置換であり監査項目の悪化ではない） |

（合計 3+9+10=22）

### AREA 1 リカウント: SCDA 関数カバレッジ（分母 = 正典 ScriptFunction 表 580件）

方法: `scda_table.rs` の FnSpec index を全抽出（296件、監査時294）。`scda.rs: fn dispatch (L1542)` のトップレベル match アーム（インデント12）を全抽出（178 index）。`scda_extended.rs: fn dispatch_extended` の match アームを全抽出（90 index）。dispatch 冒頭（L1550）で table に無い index は unknown として弾かれるため、到達可能性は「table に在る ∧（inline アーム ∨ extended アーム）」で判定。

| 分類 | 監査時 | 現在 | 内訳 |
|---|---|---|---|
| (a) 実装に到達可能 | 120 | **267** | 実測: table∩inline アーム=178、table∩extended=90、重なり1件 → 和集合 267（inline のみ 177、extended のみ 89、両方 1） |
| (b) seam／スタブ落ち | 174 | **29** | table に在るが両アームに無い: 4, 112, 130, 175, 186, 188, 192, 210, 223, 232, 275, 278, 353, 367, 368, 450, 454, 460, 471, 472, 496, 500, 522, 540, 542, 545, 550, 558, 562（大半は name 空欄エントリ）。加えて (a) の中にも stub 級が混在: extended の無演算グループ9件（268, 296, 324, 364, 441, 442, 507, 529, 551、うち 441/529 は副作用あり）と定数・近似クエリ数件（219, 27, 170 等）。厳密に「正典転写と呼べる実装」は 267 より少ない |
| (c) 対応物なし（表欠落） | 286（うち到達不能アーム付き2） | **284** | 580 − 296。I-1 の2件（128/337）が表に入り (a) へ移った分だけ減った |

### AREA 1 配線判定（scda_extended は本番経路に接続されているか）

**接続されている（デッドコードではない）。** 経路: SCDA 実行ループ（`scda.rs: L1522` の Stmt 実行）→ `fn dispatch (L1542)` → table 検査（L1550）→ inline match → `_ =>` アーム（L3325-3340）が `crate::scda_extended::dispatch_extended(self.vm, self.ctx, subject, function, args)` を呼び、None の場合のみ seam に落とす。`lib.rs: L19` でモジュール公開済み。extended の90 index は**全て FUNCTION_TABLE に存在する**ため table 検査で弾かれる到達不能アームはゼロ（監査時 I-1 型の事故は extended には無い）。

ただし「ディスパッチ到達」と「実機ふるまい」は別である:
- 新規アームの状態置き場 VmWorldState へのエンジン同期は部分的。同期・消費が確認できたのは ref_positions（update.rs が実座標を書込）、dead_refs、kill_requests/resurrect_requests（update.rs が drain して AI へ反映）、talked_to_pc、player_xp、player_notes、actor_perks、actors_ai_disabled、actor_packages、actor_detected、player_is_sneaking、player_is_in_interior、および save_sidecar の一部永続化のみ。
- conversation_requests / menu_requests / faction_reactions / actor_spells / look_targets / detection_events / game_settings / cell_image_spaces / music_requests / push_actor_requests / reset_ai_requests / form_list_additions / leveled_list_additions は **VM の外に消費者が存在せず**、StartConversation・ShowBarterMenu・SetFactionReaction 等は「要求を積むだけ」で画面・AI・派閥ふるまいには出ない。

結論: 実装者の「AREA 1 完了」申告は、**ディスパッチ被覆としては概ね正しい**（seam 174→29、到達可能 120→267）が、(1) 表欠落284件は手付かず、(2) 新規アームの少なからずが VM 内部ストア止まり／定数・近似スタブであり正典転写ではない、の2点で「580関数の実装完了」とは言えない。判定は **部分解消**。


---

# 第B節 AI・ゲームプレイ（監査02節＋05節）

# B 再検証 — AI / gameplay（02-engine + 05-combat-nav）

検証のみ（コード読み取り、ビルド・cargo 実行なし）。NEW = `recheck-20261224/pc-local-tree-now`、旧 = `audit-20261224/pc-local-tree`（全クレート）/ `pc-local-tree-shaders`。
重要事実: `crates/fo3_navigation/` は**全ファイル無変更**、`crates/fo3_combat/` は `state.rs` のみ変更、`crates/fo3_engine/src/action/attack.rs` は**無変更**（changed-files.txt にも載っていない。実装者申告と不一致）。

## 02-engine（モック M1–M8 / 実装ミス D1–D8 / 未実装 U1–U7）

| 監査項目 | 監査判定 | 再検証判定 | 現在の引用 | 変わった点 / 残る点 |
|---|---|---|---|---|
| M1 chargen 状態機械が本番未接続 | モック | 残存 | `fo3_engine/src/chargen.rs:75,102 ChargenState/advance`（旧と diff なし） | ファイル無変更。参照は依然 `item_use.rs:80` の `SPECIAL_BASE` import のみで GameState から未参照 |
| M2 プレイヤーレベル固定 1 | モック | 部分解消 | `fo3_engine/src/update.rs:415-439`（world_state.player_xp から閾値式でレベル導出し `00000014.level` へ書く）、`save_state.rs:68-74`（その値を読み `build_meta_with_stats` へ）、`save.rs:149-175` | レベルは XP 連動になった。ただし XP 源は SCDA 経路のみ（下記 U7）、閾値定数 200/75 は GMST でなくハードコード、XP 無し時は依然 `PLAYER_LEVEL=1`（save.rs:87）フォールバック |
| M3 カルマ称号が空文字列 | モック | 解消（コード確認） | `fo3_engine/src/save.rs:115-140 resolve_karma_title`、`save_state.rs:76-90`（実経路から呼ぶ） | GMST `iKarmaEvil/iKarmaGood` 閾値＋帯域×レベル（1..=30 clamp）で `sAlignment{Bad,Good,Neutral}Title{lvl}` を引く実装が本番保存経路に接続。正典引用 FUN_0044f380/FUN_0044f3e0（f3blk_00440000_o2.cpp:10105,17829）をコード内明記 |
| M4 隠密検知レベル常時 0.0 | モック | 部分解消 | `fo3_engine/src/hud_state/branches.rs:327-333 hud_sneak`（`game.ai.player_detection_level` を供給）、`fo3_engine/src/detection.rs:36-99` | HUD へ実値が流れるようになった。ただし検知モデル自体が距離のみの簡易式（U4 参照）のため「原典の統合モデル」ではない |
| M5 PauseMenu/Pip-Boy の MenuMode 種別 0 | モック | 解消（コード確認） | `fo3_engine/src/update_scripts.rs:32-36 PAUSE_MENU_TYPE=1013, MESSAGE_MENU_TYPE=1001`、`fo3_engine/src/pipboy.rs:23 PIPBOY_MENU_TYPE=1003` | 正典で実測確認: `decomp/src/fallout/interface/interface.cpp:42 eMessageMenu=1001 / :44 eStatsMenu=1003 / :50 eStartMenu=1013` と一致。open_menu_type の振り分けも MessageMenu を返すようになった |
| M6 PACK Idle 先頭固定（IDLT/IDLF 未実装） | モック | 部分解消 | `fo3_engine/src/ai.rs:479-527 tick_package_idle_timers`（`update.rs:465` から本番呼び出し）、`fo3_engine/src/action/package.rs:250-256`（`idle_index` で候補リスト回転） | IDLT タイマー・IDLF bit0=順次/bit2=Do Once の切替が入った。ただし選択は「候補列を回転して load_first_clip で先頭から試す」ままで index の直接選択ではなく、ランダム側は乱数でなく決定論的 LCG 風ステップ。完全な原典意味論とは未照合 |
| M7 ラグドール定数のシーム値群 | モック | 部分解消 | `fo3_engine/src/ragdoll.rs:147-193 extract_bone_capsule_radii`、`:250-256`（骨ごとの NIF Havok 形状半径を優先） | カプセル半径は骨別実データ化。残り: 形状の無い骨は依然 `SEAM_RAGDOLL_CAPSULE_RADIUS=7.0`（ragdoll.rs:40）、密度/線形・角度減衰は依然 SEAM 値のまま全骨一律（:44-50, 265-267）。BGSRagdoll レコード由来ではない |
| M8 名前入力上限 24 文字（根拠未確認） | モック | 残存 | `fo3_engine/src/chargen_menu.rs:252-258 push_input_char`（上限 26 文字へ変更） | 24→26 へ変わったが 26 の根拠引用なし。正典 `decomp/src/f3staging/f3blk_00680000_o2.cpp:327` は `SetMaxLength((int)m_input->GetFloat(0xfba))` で、渡されるのは wrapwidth=250 であり 26 ではない。新規値も発明値 |
| D1 プロセス階層（High/Middle/Low）なし | 実装ミス | 部分解消 | `fo3_engine/src/ai.rs:560-575 update`（4096 単位超は Low 扱いで 8 フレームに 1 回評価）、`ai.rs:183,545 update_tick` | 間引きは入ったが階層は「遠方=1/8 評価」の 1 段のみ。Middle/High の区別、階層ごとの処理内容差（Low の簡易処理）は無い。4096/8 という値の正典引用なし |
| D2 AiManager の quest_stage_history が常に空 | 実装ミス | 解消（コード確認） | `fo3_engine/src/ai.rs:599 quest_stage_history: vm.quest_manager.get_stage_history_u32()` | パッケージ評価経路が正しい供給に是正（package.rs:228,416 も同供給で整合） |
| D3 完了意味論が Travel/Escort/Dialogue のみ | 実装ミス | 部分解消 | `fo3_engine/src/ai.rs:678-700`（Dialogue の `package_completed` も Must Complete 解放条件に算入）、`:669` コメント「Wander 等の他種別については従来どおり保持する」 | Dialogue は是正。Wander/Sandbox/Patrol/Follow/UseItemAt 等の種別固有完了意味論は依然汎用保持のまま |
| D4 目標が引けない Travel/Escort を「経路なし=完了」で解放 | 実装ミス | 残存 | `fo3_engine/src/ai.rs:690-695`（`!goal_known && current_path.is_none()` で travel_completed） | 発明規則は意図的に残置（コメントで明記）。到着イベント無しで保持を解く挙動は不変 |
| D5 NPC ロコモーション 2 状態のみ・女性も男性集合 | 実装ミス | 部分解消 | `fo3_engine/src/npc_locomotion.rs:80-95`（PKDT AlwaysRun bit9 で `RunForward` 追加）、`:53-58` | 状態は Idle/Walk/Run の 3 つに増えた。残り: 隠密・戦闘姿勢・方向転回なし、女性の `_male` 集合のまま（モジュール冒頭の単一スケルトン前提は不変） |
| D6 NPC トリガー判定が足元点 | 実装ミス | 部分解消 | `fo3_engine/src/triggers.rs:187-203`（NPC にもプレイヤーの base_height/base_radius × scale を付与） | 点判定ではなくなった。ただし寸法は NPC 個別の形状ではなくプレイヤーのカプセル寸法の流用（scale のみ個別）で、Havok ファントム形状ではない |
| D7 経路の開始/終了三角形が全ノード線形探索 | 実装ミス | 残存 | `fo3_engine/src/ai.rs:1210-1235 compute_path`（コメント「簡易的に全ノードから最も近い三角形を探索する。本来は空間分割・レイキャスト」不変） | 無変更。空間分割・レイキャストなし |
| D8 DialogState::advance() が使い捨て VM 経路を残置 | 実装ミス | 解消（コード確認） | `fo3_engine/src/ui/dialog.rs:243 advance_with_vm` のみ存在（grep: `pub fn advance` / dummy VM 生成は本番コードから消滅、残る ScriptVm::new は :386 のテスト内） | 死に経路は削除された |
| U1 セーブ往復面の欠落群 | 未実装 | 部分解消 | 新規 `fo3_engine/src/save_sidecar.rs:94-147 encode_vm_runtime / :149-236 decode`、`save_state.rs:189,219`（F5/F9 で呼び出し） | サイドカーに所持品・AV・有効/無効/解錠集合・グローバル（時計含む）・XP・パーク等を往復させるようになった。残り: ①.fos 本体ではなく別ファイル（原典形式の往復ではない）②クイックセーブ経路のみ接続 ③プレイヤー回転は依然対象外 |
| U2 目標状態・グローバル値のファイル出力なし | 未実装 | 部分解消 | `save_sidecar.rs:123-130`（globals を出力） | グローバル値は出力されるようになった。クエスト目標状態（ステージ履歴・目標）はサイドカーの項目に無く依然未出力 |
| U3 プレイヤー配置の末尾フィールド群 +0x194 が全て 0 | 未実装 | 残存 | `fo3_engine/src/save.rs:199-213 to_world_state`（`data_handler_field_194: 0`, tail 群全て 0、不変） | 無変更 |
| U4 検知モデルと NPC 戦闘開始トリガなし | 未実装 | 部分解消 | 新規 `fo3_engine/src/detection.rs:22-161 update_detection_and_npc_combat`、`fo3_engine/src/update.rs:447`（本番 update から毎フレーム呼び出し）、`fo3_engine/src/lib.rs:24 pub mod detection` | 配線は実在する（下記 AREA 2 参照）。モデルは距離スコア×隠密係数のみで視覚（視野角・遮蔽は攻撃時の wall_ray のみ）・聴覚・照明なし、定数 1.45/閾値 0.75/間隔 1.5 秒は正典引用のない発明値。原典の視覚・聴覚・隠密統合モデルではない |
| U5 パッケージ種別ごとの実行本体なし | 未実装 | 部分解消 | `fo3_engine/src/ai.rs:915-941 Patrol`、`:990-1034 Wander/Sandbox`、`:941-953 Follow`（詳細は AREA 2） | Patrol/Wander/Sandbox/Follow に本体が入った。UseItemAt は本体なし（goal 解決のみ）。Sandbox は環境利用なし（Wander と同一のランダム移動）。詳細は AREA 2 |
| U6 ProcessLists の一時効果・フォロワー更新群なし | 未実装 | 残存 | `fo3_engine/src/update.rs` 全体（grep: TempEffect / follower 更新節なし） | update.rs の変更は world_state 同期・XP・検知呼び出しの追加のみで、該当節は依然無い |
| U7 レベル進行（XP→レベル）とパーク取得の engine 接続なし | 未実装 | 部分解消 | `fo3_script/src/scda.rs:3210-3215`（SCDA RewardXP idx375 → `world_state.player_xp`）、`fo3_engine/src/update.rs:415-439`（レベル導出）、`fo3_script/src/world_state.rs:46-49`（actor_perks / player_xp 保持） | XP 蓄積→レベル導出→セーブヘッダ反映までは接続。残り: ①テキスト経路の RewardXP は別ストア（`functions/stats.rs:423-437` は locals `00000014.xp` へ書き、レベル導出に届かない）②レベルアップメニュー/パーク選択・スキルポイント配分なし ③パークの効果適用なし（05 の 4-1 参照）。キル時の自動 XP 付与もなし（`player_xp +=` は scda.rs:3212 のみ） |

## 05-combat-nav（モック 2-1〜2-11 / 実装ミス 3-1〜3-3 / 未実装 4-1〜4-6）

前提: `fo3_combat` は `state.rs` 以外全ファイル無変更、`fo3_navigation` は全ファイル無変更、`fo3_engine/src/action/attack.rs` も無変更。よって無変更ファイルに属する項目は全て残存。

| 監査項目 | 監査判定 | 再検証判定 | 現在の引用 | 変わった点 / 残る点 |
|---|---|---|---|---|
| 2-1 resolve_hit 一式が自前合成モデル | モック | 残存 | `fo3_combat/src/damage.rs:489- resolve_hit`（無変更）、`fo3_engine/src/action/attack.rs`（無変更） | 原典実ヒット本体との照合なしのまま。実装者申告の「attack.rs 変更」は実在しない |
| 2-2 apply_damage_resistance の適用順 | モック | 残存 | `fo3_combat/src/damage.rs:444-447`（無変更） | 不変 |
| 2-3 爆発減衰が線形モデル | モック | 残存 | `fo3_combat/src/explosion.rs:23-43 falloff/explosion_at`（無変更） | 不変 |
| 2-4 derive_skill_av が代用表 | モック | 残存 | `fo3_combat/src/state.rs:178- derive_skill_av`（state.rs の diff は from_record のみで本関数は不変） | 閾値 10.0 の推定表のまま |
| 2-5 WeaponAttack::from_record の既定値群 | モック | 部分解消 | `fo3_combat/src/state.rs:156-158 projectiles_per_shot`（DNAM `num_projectiles()` 由来）、`:168 flags`（DNAM `weapon_flags1()` 由来） | 発射体数と flags は実レコード化（flags&2 の finalScale 条件が実経路で成立し得る）。残り: `is_current_weapon: false` 固定、`effect_scale: None` 固定、`rating: rec.damage` 代用、ammo_bonus_field の S1 代用は不変 |
| 2-6 projectile の簡易物理 | モック | 残存 | `fo3_combat/src/projectile.rs`（無変更） | 不変 |
| 2-7 CSTY 取り出し（style） | モック | 残存 | `fo3_combat/src/style.rs:50- chance_roll/mult_in_range`（無変更） | 不変 |
| 2-8 VATS AP コスト表 | モック | 残存 | `fo3_combat/src/vats.rs:18- attack_ap_cost`（無変更） | 不変 |
| 2-9 下書き群 b118/reatk/vv103/vv104/wv_b13/ai_process | モック | 残存 | 同各ファイル（全て無変更） | 本番接続・検証とも進展なし |
| 2-10 navigation find_path が重心 A* 独自実装 | モック | 残存 | `fo3_navigation/src/astar.rs:32- find_path`、`graph.rs`、`path.rs`（クレート全体が無変更） | funnel/ポータル平滑化・コスト係数・PathingRequest なしのまま。engine 側 D7 の compute_path もこれを使う |
| 2-11 navigation 下書き群 b022_search* | モック | 残存 | `fo3_navigation/src/b022_search{,_b,_c,_d}.rs`（無変更） | 不変 |
| 3-1 expected_damage の近接係数ペア取り違え | 実装ミス | 残存 | `fo3_combat/src/damage.rs:362-366 expected_damage`（無変更） | 原典 FUN_00583cb0 のポインタ対（f3blk_00580000_o2.cpp:30895-30897）との不一致は未修正 |
| 3-2 paper_damage の double 定数群が未抽出既定値 | 実装ミス | 残存 | `fo3_combat/src/damage.rs PaperDamageInput`（無変更） | skill_scale=0.01 / bonus_add=0.0 のまま |
| 3-3 vats_hit_chance の原典バグ非再現（軽微） | 実装ミス（軽微記録） | 残存 | `fo3_combat/src/hit.rs vats_hit_chance`（無変更） | 数値差なしの記録事項、そのまま |
| 4-1 パーク修正 FUN_00543420 本体なし | 未実装 | 残存 | `fo3_combat/src/damage.rs:317-319,377-378 WeaponDamagePerkHook`（無変更） | フック型のみ。`fo3_esm/src/records/perk.rs:69-72,227-232` で PERK の CTDA を `parsed_conditions` へパースするようになったが、その消費者はコードベース全体で 0 件（grep 実測）。`actor_perks` の消費は HasPerk 判定（`fo3_script/src/scda_extended.rs:540`）とサイドカー保存のみで、ダメージ修正には未接続 |
| 4-2 部位別 VATS 命中補正が未使用 | 未実装 | 残存 | `fo3_combat/src/state.rs:222,234 BodyPartTarget.to_hit_chance`、`fo3_combat/src/hit.rs vats_hit_chance`（部位引数なし、無変更） | fo3_combat 内では依然未使用（engine 側 vats_control.rs の使用は監査時点から存在し無変更） |
| 4-3 XP 付与なし（fo3_combat） | 未実装 | 部分解消 | `fo3_script/src/scda.rs:3210-3215`、`fo3_engine/src/update.rs:415-439` | スクリプト RewardXP 経由の XP→レベルは engine/script 側に実装された（02 U7 参照）。ただし fo3_combat 内の XP コードは依然 0 件で、キル→XP の自動付与経路は無い |
| 4-4 武器・防具の摩耗なし | 未実装 | 残存 | `fo3_combat/src/settings.rs`（無変更、適用関数なし） | 不変 |
| 4-5 NavMesh 障害物・ドア閉塞・三角形探索群なし | 未実装 | 残存 | `fo3_navigation/src/graph.rs`（無変更、保持のみ） | クレート無変更のため全て不変 |
| 4-6 PathingRequest 本体・経路平滑化なし | 未実装 | 残存 | `fo3_navigation/`（無変更） | 不変 |

## AREA 2 深検証（機構別配線判定）

### AI パッケージ（種別ごと: 本体の有無 × 本番評価経路からの到達）
到達の前提: 全種別とも `AiManager::update`（ai.rs:545-）が本番 `GameState::update` から呼ばれ、選択されたパッケージの移動ブロック（ai.rs:837-）に入る。

| 種別 | 本体 | 判定 |
|---|---|---|
| Travel / Escort | 到着判定＋完了（ai.rs:859-910、従来から存在） | 到達する（不変） |
| Dialogue | 接近＋会話開始（ai.rs:1037-1130、従来から存在） | 到達する（不変） |
| Patrol | **新規あり**: ai.rs:915-941 — PLDT/goal を初期巡回先とし、48.0 以内で `vm.linked_refs`（XLKR）の次マーカーへ切替えて経路再算出 | 到達する。ただし到着半径 48.0 は発明値、巡回先の待ち時間等の原典 Patrol 意味論はなし → 部分解消 |
| Wander | **新規あり**: ai.rs:990-1034 — 180 tick 周期で PLDT 半径内のランダム点を目的地に経路生成 | 到達する。周期 180・半径 clamp 96..512・分布係数 0.35/0.65 は発明値 → 部分解消 |
| Sandbox | Wander と同一ブロック（ai.rs:992 `Wander \| Sandbox`） | 到達はするが Sandbox 固有挙動（家具・環境オブジェクト利用）は無く Wander の流用 → 部分解消（固有本体としては未実装に近い） |
| Follow | ai.rs:941-953 — 対象が 120.0 超動いたら経路再算出。移動自体は汎用 goal 経路（goal_form_id が PTDT 優先、ai.rs:240-267） | 到達する（追従距離の維持・追いつき判定等の固有意味論はなし） → 部分解消 |
| UseItemAt | **本体なし**: goal_form_id の対象優先（ai.rs:256-260）に名前が出るだけで、対象使用の手続きブロックは ai.rs 内に存在しない | 到達しない → 残存 |

### 検知モデル（detection.rs）
- 実体: `detection.rs:22-161 update_detection_and_npc_combat`。距離スコア `(1 - dist/fSneakMaxDistance) × 1.45 × sneak_factor`（sneak_factor は隠密中のみ Sneak AV で減衰）。視野角・視線遮蔽（LOS）・聴覚/騒音・照明・NPC 側 Perception は**無い**。
- 消費者 (1) HUD: `hud_state/branches.rs:331` が `player_detection_level` を読む ✓
- 消費者 (2) AI 意思決定: 同関数内で `detect >= 0.75` かつ敵対（`is_hostile_to_player` または `world_state.combat_targets` の StartCombat）で攻撃候補化し、`combat.npc_attack_player` を発火、プレイヤー Health AV へ反映（detection.rs:84-161）✓
- 消費者 (3) スクリプト世界状態: `update.rs` が `world_state.actor_detected` へ同期 ✓
- 呼び出し点: `update.rs:447 GameState::update` から毎フレーム ✓（存在だけでない配線は確認できた）
- 判定: **部分解消** — 配線は本物だが、モデルは原典（middlehighprocess.cpp の視覚・聴覚・隠密統合）ではなく距離のみの発明式（定数 1.45 / 閾値 0.75 / 攻撃間隔 1.5 秒に正典引用なし）。警戒状態（alert/caution 相当の段階遷移）も無い（検知は攻撃発火と HUD 表示のみに効く）。

### プロセス階層（High/Middle/Low）
- `ai.rs:560-575`: 4096 単位超のアクターを 8 フレームに 1 回評価する間引きのみ。Middle 階層なし、階層別の処理内容差なし。
- 判定: **部分解消**（原典 processlists.cpp:75-90,247-275 の 3 階層リストとは別物）。

### NPC 自律戦闘開始（end-to-end）
- 経路: detection.rs:84-96（敵対判定＋検知成立 or StartCombat 強制）→ クールダウン（ActorAiState.combat_cooldown、ai.rs:24）→ `CombatResolver::npc_attack_player`（combat/npc_attack.rs、監査時点から存在）→ プレイヤー Health AV 減算（detection.rs:146-160）。
- 本番到達: update.rs:447 ✓。**経路は end-to-end で存在する**。
- 判定: **部分解消** — 発火条件が上記発明検知式に依存し、原典の戦闘開始（検知段階・派閥反応・combatcontroller）とは未照合。攻撃間隔 1.5 秒固定も発明値。

### XP → レベルアップ / パーク実効配線
- XP: SCDA RewardXP → `world_state.player_xp`（scda.rs:3212）→ レベル導出（update.rs:415-439）→ セーブヘッダ（save_state.rs:68-90）まで接続。テキスト経路 RewardXP は別ストア止まり（stats.rs:434 の locals `00000014.xp` はレベル導出に届かない）。
- レベルアップメニュー / パーク選択 / スキルポイント: **無し**（grep: level_up メニュー・perk 選択の該当なし）。
- パーク実効: PERK CTDA パース（perk.rs）は消費者 0 件、ダメージ修正フックは呼び出し側が依然 None、actor_perks は HasPerk 判定と保存のみ。
- 判定: **部分解消（XP→レベル数値のみ）／ パークは残存**。

### 戦闘（resolve_hit）
- `fo3_combat/src/damage.rs`・`fo3_engine/src/action/attack.rs` とも**無変更**。紙面ダメージ核は監査どおり原典一致のまま、resolve_hit は未照合の自前合成のまま → **残存**。

### ナビゲーション（NavMesh 空間分割探索）
- `fo3_navigation` クレート全体と engine `compute_path`（ai.rs:1210-）が無変更。全ノード線形探索・重心 A*・ドア閉塞なしのまま → **残存**。

## 回帰確認（「同じ」項目）
02/05 の「原典と同じ」項目のうちファイルが変更されたもののみ再確認し、それ以外は判定維持（1 行）:
- 02: スケジュール構築・MenuMode 時計停止・種別番号（RaceSex 等）・package_runnable 評価順・PKID 選択・IDLE CTDA フィルタ・Begin/End 発火 — ai.rs/package.rs/update_scripts.rs の diff は追加・是正のみで該当関数の条件/順序に変更なし → **判定維持**。INFO begin/end 分離（dialog.rs）は advance_with_vm が再構成されたが begin/end の分離・1 回性は保持（dialog.rs:243-）→ **判定維持**。セーブヘッダ書式・現在地名（save.rs）は該当関数の diff なし → **判定維持**。XPRM 形状構築（triggers.rs）は形状側 diff なし → **判定維持**。AgeRace（player_age.rs）は無変更 → **判定維持**。
- 05: damage.rs / hit.rs / vats.rs / explosion.rs の公式核・定数表はファイル無変更、state.rs の AV 定数表も diff 外 → **全て判定維持**。navigation のフィールド層（path_accessors.rs / path_handler.rs）も無変更 → **判定維持**。

## 集計

| 範囲 | 解消（コード確認） | 部分解消 | 残存 | 実機でのみ判定可 | 悪化・新規 |
|---|---|---|---|---|---|
| 02-engine（23 件） | 4（M3, M5, D2, D8） | 13（M2, M4, M6, M7, D1, D3, D5, D6, U1, U2, U4, U5, U7） | 6（M1, M8, D4, D7, U3, U6） | 0 | 0 |
| 05-combat-nav（20 件） | 0 | 2（2-5, 4-3） | 18 | 0 | 0 |
| 合計（43 件） | 4 | 15 | 24 | 0 | 0 |

補足（悪化ではないが申告との不一致）: M8 の上限は 24→26 へ変更されたが新値も根拠なし（正典の SetMaxLength 引数は wrapwidth=250）。また実装者申告で変更とされた `action/attack.rs` と戦闘公式・navigation は実際には無変更。


---

# 第C節 描画・シェーダ（監査11節＋07節描画分）

# C レーン再検証 — レンダリング／シェーダ／イメージスペース (2026-12-24 夜)

検証のみ（コード読み、ビルド・実行なし）。対象: NEW `recheck-20261224/pc-local-tree-now/` vs 監査スナップショット
`audit-20261224/pc-local-tree-shaders/`（＋ fo3_esm は `pc-local-tree/`）。fo3_render の監査対象差分ファイル:
post.rs / lighting.rs / pipeline.rs / shader.wgsl / skinned_shader.wgsl / scene/{mesh,mod,features}.rs、
fo3_esm/records/image_space.rs、fo3_engine/image_space.rs、fo3_game/app/render.rs、fo3_nif/blocks/shader.rs。
image_space_manager.rs・particle_gpu.rs・hud/pipeline.rs・shadow 系・blend.rs は**差分なし**。

## AREA 3（描画側）深掘り — 機構別配線判定

| 機構 | 判定 | 根拠 |
|---|---|---|
| **ImageSpaceManager 配線** | **未配線のまま（残存）** | `crates/fo3_render/src/image_space_manager.rs:841,974` の `ImageSpaceManager` は NEW でも差分なし。参照は同ファイル内テストと `crates/fo3_render/src/lib.rs:23,73-77` の re-export のみ。本番フレーム経路（fo3_game/app/render.rs、fo3_engine/update.rs、streaming.rs）が使うのは従来どおり `ImageSpaceState`（post.rs）であり、マネージャの SetupEffects 等を毎フレーム呼ぶ呼び出し元は存在しない。**実装者申告「done」はコードで否定される。** |
| ISHDRADAPT 露出順応 | 未実装のまま | `post.rs: ImageSpaceState::update (L110-140)` 差分なし。露出は `exposure: 1.0` 固定のまま（コメント自身がシーム S18D-3 と明記）。 |
| Radial blur (RNAM) | **新規に配線（ただし近似式）** | `fo3_esm/.../image_space.rs: sample_radial_blur`（scalar_props["RNAM"]）→ `post.rs: evaluate (L176-179)` で `p.radial_blur` へ → `COMPOSITE_FS (L277-288)` で中心方向 6 タップ平均を実行。ただしスケール `*0.04`・タップ配置は実装値で、原典 `decomp/src/bsshader/imagespaceeffectradialblur.cpp:1-359` のパス構成との突合なし。 |
| Depth of field | 未実装 | GPU パスなし。DOF パラメータは未配線の image_space_manager.rs 内にのみ存在。 |
| Water effect (IS) | 未実装 | imagespaceeffectwater* に対応する GPU パスなし（下記 U5 の WaterShaderProperty パースとは別物）。 |
| GetHit | 未実装 | 対応パスなし（grep で post/fo3_game に出現なし）。 |
| B6／症状1 真っ黒（フェード保持） | **残存** | `post.rs: ImageSpaceState::update` の保持規則コメント・実装は監査時と**バイト単位で同一**（差分ハンクなし）:「duration は寿命ではなく rimod まで最終キーを保持」。COMPOSITE_FS の無条件 fade mix も不変。原典形（imagespacemanager.cpp:2417-2470 の multiply/add 演算型）への変更なし。発火の有無は実機でのみ判定可だが、**コード構造としての独自規則は残存**。 |
| 天候 IMGS 連鎖 | 関数だけ追加・**未配線** | `fo3_engine/src/image_space.rs: weather_time_slot / resolve_base_image_space_with_weather` は新規。しかし呼び出し元は `loader/cell.rs:744` の旧ラッパ `resolve_base_image_space(..., None)` のみで、weather_imgs を渡す本番呼び出しは存在しない。 |
| 光源収集 | 部分解消 | 上限 16→32（lighting.rs `point_lights: [GpuPointLight; 32]`、両 WGSL の array 32＋ループ上限 32）。選定の発明重み（focus 0.7／camera 0.3）は不変、オブジェクト単位収集ではない。スポットライト（LIGH 0x200／FOV／方向）は依然無視（lighting.rs・両 WGSL に spot 処理なし）。フリッカー/パルスは新規: `lighting.rs: from_cell_lighting_with_time` が flags (0x08/0x40/0x80/0x100) で sin 変調し、`fo3_engine/loader/cell.rs:406` が `flags: light_rec.flags` を供給、`fo3_game/app/render.rs` が経過時刻付きで呼ぶ＝配線は実在。ただし周波数・振幅（17.3/6.7/4.5/1.8、0.78+0.22 等）は原典根拠のない実装値。 |
| HDR 合成式 | 残存 | `PostParams.white` は evaluate で読まれるが COMPOSITE_FS 本体では依然未使用（grep: white は struct 定義のみ）。原典の `0.5/max(alpha, HDRParam.x)` 型変換（07節 B4）への変更なし、clamp のみ。 |

## 11節 項目別（モック K1–K9／実装ミス B1–B11／未実装 U1–U15、全 35 件）

| # | 判定 | 現在コード根拠 |
|---|---|---|
| K1 肌 wrap/SSS 発明定数 | 残存 | shader.wgsl / skinned_shader.wgsl の肌項は差分なし（0.35/1.35/0.45、`has_glow_map==2` 流用とも不変）。 |
| K2 LightingUniform 既定固定値 | 残存 | `lighting.rs: Default (L58-68 相当)` 差分なし（ambient 0.35／dir 0.65／方向 (0.5,0.5,0.8)）。 |
| K3 点光源選定の発明重み | 部分解消 | 重み式自体は不変だが上限が 16→32 へ（lighting.rs 差分）。原典の DynamicEffect 単位収集にはなっていない。 |
| K4 全画面ブラー中心混合近似 | 残存 | `post.rs: COMPOSITE_FS` の BNAM 混合（0.15/0.85）は差分なし。 |
| K5 ブライトパス発明式＋二重露出 | 残存 | BRIGHT_FS 差分なし（max チャンネル＋smoothstep 幅 1.0、BRIGHT/COMPOSITE 両段の露出乗算とも不変）。 |
| K6 スキニング側スペキュラ `32.0*gloss` | **解消（コード確認）** | `skinned_shader.wgsl: fs_main` が `spec_power = max(model.specular_color.w, 1.0)` へ変更され、静的側と同じ NiMaterialProperty glossiness（pipeline.rs が specular_color.w に格納）を使う形に統一。 |
| K7 HUD シェーダが色を捨てる | 残存 | `fo3_game/src/hud/pipeline.rs` は変更ファイルに含まれず不変。 |
| K8 コントラストピボット 0.5 シーム | 部分解消 | `PostParams.contrast_pivot` 新設、`evaluate` が `imgs.contrast_pivot()`（= DNAM[26]／colour[1]、0 以下なら 0.5）を供給し、COMPOSITE_FS は `let cy = params._p0; (c*brightness-cy)*contrast+cy` でそれを使う（uniform レイアウト上 _p0 が contrast_pivot 位置）。ただし DNAM[26] がピボットである同定はコード内コメントの主張のみで、原典側の突合証拠は差分内にない。 |
| K9 パーティクル単色乗算のみ | 残存 | particle_gpu.rs 差分なし。 |
| B1 静的／スキニング式分裂 | 部分解消 | スキニング側の法線 Y 反転を廃止し静的と統一、点光源減衰も `pow(1-norm_dist, falloff)` に統一（skinned_shader.wgsl 差分）。フォグのガード有無の分裂は未手当て。 |
| B2 white 未使用／トーンマップ不在 | 残存 | 上記 AREA3 表参照。white は依然シェーダ本体で未参照。 |
| B3 ブラー方向バッファ二重書き | **解消（コード確認）** | `post.rs: PostChain` が `blur_h_buffer`/`blur_v_buffer` を分離し、H/V 各パスが自方向のバッファを `queue.write_buffer`＋bind する（L496-530, L600-626 相当）。同一バッファ上書き競合は構造的に解消。 |
| B4 IMAD 保持規則／フェード恒久化 | 残存 | AREA3 の B6 行参照。update/evaluate の保持規則は不変。 |
| B5 NiMaterialProperty.alpha 未達 | 部分解消 | `pipeline.rs: ModelUniform::new_with_tint (L74-76 相当)` が `tint_color[3] *= mat.alpha` を追加し alpha は出力 alpha 経路（tint.a）へ届くようになった。ただし専用フィールドではなくティント alpha との乗算への相乗りであり、tint を使う他経路との干渉は未検証。 |
| B6 BSShaderNoLighting が通常ライティング | 部分解消 | `scene/mesh.rs` が `BSShaderNoLightingProperty` を検出し `has_glow_map = 3` を立て、両 WGSL が `select(..., base_color.rgb + emissive_light, has_glow_map == 3u)` で無照明分岐を実行＝本番描画に効く。ただし専用シェーダ（bsshadernolighting.cpp）ではなく主シェーダ内の分岐代用で、falloff/opacity 系フィールドは依然シェーダ未達。 |
| B7 フォグ式（OpenMW 由来・平面フォグなし） | 残存 | 両 WGSL のフォグ項・lighting.rs の供給とも差分なし。 |
| B8 シャドウ深度（スキニング／αテスト無視） | 残存 | shadow_shader.wgsl・scene/mod.rs の render_shadow は差分なし。 |
| B9 埋め込みポスト WGSL 検証なし | **解消（コード確認）** | `post.rs` に `embedded_post_wgsl_shaders_parse_cleanly` が追加され、5 本全てを naga でパース検証するコードが存在する（テスト合格自体ではなく、検証コードの存在を根拠とする）。 |
| B10 IMGS 索引混在消費 | 部分解消 | post.rs テストの索引が新索引（25/27/28、pivot 26）へ是正され分裂解消。33 ワード DNAM の正規化配置（fields[14]=1.0 補完シフト）が image_space.rs に追加。**しかし bloom (2/3/4) と white (6) の索引定数自体は監査時と同一で、同ファイル冒頭の「first 集合は未同定仮説」の状態は変わっていない**＝仮説索引の本番消費は残存。 |
| B11 エミッシブ／グロー合成条件 | 部分解消 | 両 WGSL で、emissive 色が黒（dot<1e-6）の場合に `emissive_base = emissive_color.w`（mult のみ）へ落としてグロー単体発光する分岐が追加。ただし原典の独立スロット加算経路ではなく、依然 glow×スカラーの乗算形。 |
| U1 ISHDRADAPT 露出順応 | 残存 | AREA3 表参照（1.0 固定のまま）。 |
| U2 IMAD IAD＋名前付きスカラー | 部分解消 | RNAM のみ実装・配線（AREA3 表）。IAD 21 スロットは evaluate 内コメントどおり依然 fail-closed で未適用、その他名前付きスカラーも未実装。 |
| U3 IS 効果群の大半 | 部分解消 | RadialBlur だけが近似形で PostChain に入った。DOF／Refraction／SunBeams／GetHit／VATSScan／MotionBlur／VolumetricFog／Water 系／Noise／TV／DoubleVision／MenuBG／Map／Interface は依然 GPU 実装なし。 |
| U4 SkyShader | 残存 | 専用シェーダなし。`fo3_nif/blocks/shader.rs` に SkyShaderProperty の**パース**が追加され scene/mesh.rs がその file_name をテクスチャとして返すのみで、空は依然クリア色＋通常メッシュ経路。 |
| U5 WaterShader | 残存 | WaterShaderProperty のパース追加のみ。水面シェーダ／IS 水効果なし、水面メッシュは主シェーダ描画のまま。 |
| U6 BSShaderType ディスパッチ | 部分解消 | Lighting30ShaderProperty がパース・消費対象に追加（mesh.rs: テクスチャセット解決・skin 判定・頂点カラー判定で PPLighting と共用）。NoLighting 分岐も追加（B6）。ただし描画は依然単一 WGSL で、種別別シェーダ選択機構はない。 |
| U7 環境マップ／パララックス／屈折 | 残存 | ModelUniform への該当フィールド追加なし（pipeline.rs 差分は alpha のみ）。 |
| U8 NiTexturingProperty base 以外 | 残存 | texturing.rs・find_texture_paths のスロット解決に該当差分なし。 |
| U9 TextureSet スロット 3 以降 | 残存 | find_texture_paths は依然スロット 0/1/2 のみ（差分はプロパティ種追加分のみ）。 |
| U10 SpeedTree／TallGrass／Distant 系 | 部分解消 | TallGrassShaderProperty のパース追加＋mesh.rs がその file_name をテクスチャとして返すのみ。専用シェーダ（tallgrassshader.cpp 等）はなし。SpeedTree／DistantTree は手つかず。 |
| U11 Precipitation／Beam／Bolt／Blood／Decal | 残存 | 対応シェーダの追加なし（変更ファイルに含まれない）。 |
| U12 ShadowSceneNode 複数光源シャドウ | 残存 | shadow_scene.rs 差分なし、実描画は指向性 1 枚のまま。 |
| U13 ImageSpaceManager GPU 未配線 | 残存 | AREA3 表参照。本節最大の未解消。 |
| U14 天候 IS 連鎖 | 残存 | AREA3 表参照（関数はあるが本番呼び出しなし＝未配線コードは残存扱い）。 |
| U15 頂点シェーダバリアント群 | 残存 | プログラム列挙に変化なし。 |

## 07節（描画側のみ抜粋。NIF パース項目・projector TERMINAL_CLEAR は他レーン）

| # | 判定 | 根拠 |
|---|---|---|
| 07-M1 肌 SSS 代用 | 残存 | 11節 K1 と同一。 |
| 07-M2 全画面ブラー近似 | 残存 | 11節 K4 と同一。 |
| 07-M3 フォールバック平坦テクスチャ | 残存 | texture.rs・ui/font.rs は変更なし。 |
| 07-B1 点光源 16 灯制限＋スポット無指向化 | 部分解消 | 32 灯化＋フリッカー/パルス配線（AREA3 表）。スポット方向・FOV は依然無視、選定重みは発明のまま、オブジェクト単位収集ではない。 |
| 07-B2 ライティング細部未突合 | 部分解消 | スキニング側のスペキュラ／減衰が静的側に統一（B1/K6）。Blinn-Phong・減衰曲線自体の原典突合は依然なし。 |
| 07-B3 フォグ式未検証 | 残存 | 11節 B7 と同一。 |
| 07-B4 HDR 合成が原典と別物 | 残存 | 11節 B2 と同一（HDRParam.x の fill なし）。 |
| 07-B5 ブルーム形状（内装で不発） | 残存 | BRIGHT_FS／BLUR_FS／合成の bloom 乗算とも差分なし。閾値仮説値の供給経路も不変。 |
| 07-B7 クリアカラー発明係数 | 残存 | loader/cell.rs の差分は光源 flags 供給等で、clear_color の係数（×0.25／×0.4／固定色）に変更なし。 |
| 07-U1 目の順応 | 残存 | 11節 U1 と同一。 |
| 07-U2 ImageSpaceManager 配線＋RNAM 等 | 部分解消 | RNAM のみ（11節 U2）。マネージャ本体は未配線。 |
| 07-U3 IS 効果の大半 | 部分解消 | 11節 U3 と同一。 |
| 07-U4 シェーダ選択機構なし | 部分解消 | 11節 U6＋B6 と同一（単一 WGSL 内分岐止まり）。 |
| 07-U5 視錐カリングなし | **解消（コード確認）** | `scene/mod.rs: FrustumPlanes / render_with_camera_and_frustum`（Gribb-Hartmann 6 平面×境界球）が新設され、`fo3_game/app/render.rs:153` が本番描画で view_proj 付きで呼ぶ＝配線確認。スキンメッシュは対象外（bone_palette 有りは素通し）の留保付き。 |
| 07-U10 天候 IS 連鎖 | 残存 | 11節 U14 と同一。 |

「同じ」7 件の回帰確認: アルファテスト表・ブレンド係数・コリジョンシェーダ・シャドウ深度 VS・シネマティック項順序（tint→brightness/contrast の順序自体は不変、ピボット供給のみ変更）・IMAD キーサンプリング・映画パススルー — いずれも変更ファイル内で該当箇所の差分なし、または差分が式の意味を変えない範囲。**回帰なし。**

## 集計

- 11節（35 件）: 解消（コード確認）3（K6, B3, B9）／部分解消 11（K3, K8, B1, B5, B6, B10, B11, U2, U3, U6, U10）／残存 21／悪化・新規 0／実機でのみ判定可 0（B6 の発火判定のみ実機事項だが、コード判定は残存で確定）。
- 07節描画分（15 件、11節と重複するものを含む）: 解消 1（U5）／部分解消 5／残存 9。
- **見出し結論: ImageSpaceManager は依然として本番経路に配線されておらず、「AREA 3 done」の申告は描画側については成立しない。** 実際に前進したのは RNAM ラジアルブラー（近似式）、光源 32 灯化＋フリッカー配線、NoLighting 分岐、静的／スキニング式の統一、視錐カリング、ブラーバッファ分離の各点で、HDR／露出順応／DOF・Water・GetHit 等の効果群／天候連鎖／真っ黒候補（フェード保持規則）は全て残存。


---

# 第D節 NIF・Gamebryo（監査07節NIF分＋08節）

# 再検証 D — NIF / Gamebryo (2026-12-24 recheck)

- 対象: NEW snapshot (`recheck-20261224/pc-local-tree-now/open-fallout3-rust/`, HEAD fc16db6 + 未コミット変更)
- 基準: 監査 07節 (NIF 部分) + 08節 全件 (`audit-20261224/sections/07-render-nif.md`, `08-gamebryo.md`)
- 方法: コード読みのみ (ビルド・cargo 実行なし)。テストは証拠として使わない。未呼出・未消費のコードは解消に数えない。
- 変更ファイル (本レーン関係): `fo3_nif/src/file.rs`, `fo3_nif/src/blocks/{mod.rs, extra.rs, shader.rs}`, 新規 `fo3_nif/src/blocks/bhk_constraints.rs`, `fo3_gamebryo_core/src/scene_graph.rs`, `fo3_render/src/scene/{mesh.rs, mod.rs, features.rs}` ほか。

## サマリ

| 区分 | 解消（コード確認） | 部分解消 | 残存 | 悪化・新規 | 実機でのみ判定可 |
|---|---|---|---|---|---|
| 08節 (モック5 + 実装ミス1 + 未実装9家族) | 1 (B1) | 0 | 14 | 0 | 0 |
| 07節 NIF 分 (U6 + U7 + U9 + U2コントローラ側 + B6) | 0 | 1 (U6) | 4 | (U6 内に悪化・新規 1 件: NiTextKeyExtraData) | 0 |
| 回帰 (「同じ」12件・08節 / NIF パース安全・07節) | — | — | 回帰なし (下記) | 0 | 0 |

**実装者主張の検証: 「残りの NIF 型は実装済み」は成立しない。** 再集計 (下記) で出荷データ出現 150 種中 117 種 (78.0%) が型付きパース、**33 種が依然 Unknown**。新規パース 14 種のうち下流消費者が存在するのは 4 種 (シェーダプロパティのテクスチャ解決) のみで、うち 1 種 (NiTextKeyExtraData) は既存消費者を壊す回帰を伴う。実装者レビューの「残り 39 種 (うち Havok コンストレイント 14 種)」という数も再集計と一致しない (残りは 33 種、Havok グループは出荷データ出現 14 種が総数で、未パースは 11 種)。

---

## AREA 3 (NIF 半分) 深検証

### NIF ブロックカバレッジ再集計

- **方法 (監査と同一)**: `crates/fo3_nif/src/file.rs` のブロックディスパッチ match アームの文字列リテラルを全数抽出・重複除去して数える。分母は監査の実測値 (Meshes BSA 全数センサスで出現した 150 種) をそのまま使う。
- 結果: 旧 108 種 → **新 122 種** (追加 14・削除 0)。出荷データ出現種での型付きパースは 103 → **117 / 150 (78.0%)**、Unknown 落ちは 47 → **33 種**。
- 追加された 14 種 (file.rs 行番号は NEW):
  - `Lighting30ShaderProperty` (L100, 実体は `BSShaderPPLightingProperty::read` の別名ディスパッチ), `TallGrassShaderProperty` (L107), `WaterShaderProperty` (L114), `SkyShaderProperty` (L121), `TileShaderProperty` (L128) — `blocks/shader.rs` に新規 read 実装
  - `BSFurnitureMarker` (L135) — `blocks/extra.rs`
  - `bhkHingeConstraint` (L142), `bhkLimitedHingeConstraint` (L149), `bhkRagdollConstraint` (L156) — 新規 `blocks/bhk_constraints.rs`
  - `NiTextKeyExtraData` (L240), `NiBinaryExtraData` (L247) — `blocks/extra.rs`
  - `BSMultiBound` (L254), `BSMultiBoundAABB` (L261), `BSMultiBoundSphere` (L268) — `blocks/extra.rs`
  - 新規バリアントは `blocks/mod.rs: L233-243` に定義、同 L26-33 で re-export。

### bhk_constraints.rs の中身と消費

- パース内容 (`crates/fo3_nif/src/blocks/bhk_constraints.rs`, 180 行): 共通ヘッダ `BhkConstraintHeader` (entities 参照列 + priority, L24-47) と 3 型のみ — `BhkHingeConstraint` (pivot/perp 軸 vec4 ×5, L57-79)、`BhkLimitedHingeConstraint` (軸/pivot vec4 ×8 + min/max angle + max_friction, L86-125)、`BhkRagdollConstraint` (twist/plane/motor/pivot vec4 ×8 + cone/plane/twist 角度制限 6 値 + max_friction, L132-180)。Havok decomp (`hkp*constraintdata.cpp`) を参照元として明記。
- ディスパッチ: あり (file.rs L142-162)。
- **消費: なし。** `NifBlock::BhkHingeConstraint / BhkLimitedHingeConstraint / BhkRagdollConstraint` を match するコードは fo3_nif 外に存在しない (全 crate grep)。`fo3_engine/src/ragdoll.rs` は NiSkinInstance のボーン列・BhkCollisionObject・BhkRigidBody・形状半径だけを読み (L75-183)、コンストレイントブロックは読まない。`fo3_physics` 側にも参照なし。ラグドールの関節制限は従来どおり NIF コンストレイントデータには駆動されていない。
- 判定: パースのみ・未消費 → Havok グループとしては **部分解消** (14 種中 3 種パース、全て未消費、11 種は依然 Unknown)。

### グループ別検証 (監査 U6 の 47 種内訳)

| グループ (監査数) | 新規パース | 消費 | 依然 Unknown | 判定 |
|---|---|---|---|---|
| シェーダプロパティ (5) | 5/5 全種 | 4 種に消費者あり: `fo3_render/src/scene/mesh.rs` の `find_texture_paths` が TallGrass (L404) / Sky (L415) / Tile (L424) の `file_name` を diffuse として解決し、Lighting30 (L434, L518, L551) を BSShaderPPLightingProperty と同列にテクスチャセット解決。**WaterShaderProperty は消費者が全 crate に無い** | 0 | **部分解消** (パース完了。ただし消費はテクスチャパス解決のみで、シェーダ選択機構 U4 自体は別レーン所管。水は未消費) |
| アニメーション/コントローラ (11) | 1/11 (NiTextKeyExtraData のみ) | 型付きバリアントの消費者は無し。既存消費者は逆に壊れた (下記回帰) | 10: NiGeomMorpherController, NiMorphData, NiAlphaController, NiMaterialColorController, NiTextureTransformController, NiVisController, NiFloatExtraDataController, BSRefractionStrengthController, NiPathInterpolator, NiBoolTimelineInterpolator | **残存** (NiTextKeyExtraData 1 件は **悪化・新規**) |
| BSpline 補間器 (2) | 0/2 | — | NiBSplineCompFloatInterpolator, NiBSplineCompPoint3Interpolator | **残存** |
| ノード/その他 (10) | 1/10 (BSFurnitureMarker) | BSFurnitureMarker の消費者は全 crate に無い (parse のみ) | 9: NiCamera, NiControllerManager, NiDefaultAVObjectPalette, NiAdditionalGeometryData, BSAnimNotes, BSDamageStage, BSFrustumFOVController, BSTreadTransfInterpolator, BSWArray | **残存** (BSFurnitureMarker のみ部分解消=パースのみ) |
| マルチバウンド (3) | 3/3 全種 | 消費者は無い。走査側が使うのは従来からの `NifBlock::BSMultiBoundNode` (ノード側) のみで、`BSMultiBound.data_ref` の内包データは誰も引かない (`fo3_render/src/scene/traversal.rs:134`, `scene/features.rs:48,70` はいずれも BSMultiBoundNode) | 0 | **部分解消** (パースのみ・未消費。監査の指摘「BSMultiBoundNode 本体はパースされるが内包データが落ちる」は実質未解消) |
| Havok (14) | 3/14 | 0 (上記 bhk_constraints 項) | 11: bhkMalleableConstraint, bhkBreakableConstraint, bhkPrismaticConstraint, bhkLiquidAction, bhkOrientHingedBodyAction, bhkBlendController, bhkAabbPhantom, bhkPCollisionObject, bhkPoseArray, bhkRagdollTemplate, bhkRagdollTemplateData | **部分解消** (3 種パースのみ・未消費、11 種 Unknown) |
| その他 (2) | 1/2 (NiBinaryExtraData) | 型付きバリアントの消費者は無い (parse のみ)。なお fo3_gamebryo_core の `extra_data_net.rs` の NiBinaryExtraData は監査前からある別系統の State 写しで、fo3_nif の新バリアントとは接続していない | 1: NiBSBoneLODController | **部分解消** (NiBinaryExtraData=パースのみ) / NiBSBoneLODController は **残存** |

### 悪化・新規: NiTextKeyExtraData の型付き化が既存消費者を壊した

- `fo3_engine/src/player_attack/clips.rs: extract_text_keys (L197-235)` は、KF のテキストキーを `NifBlock::Unknown { type_name, data }` の生バイトから復号する実装のまま (doc コメント L191-192 も「fo3_nif が Unknown のまま返す (S-PD-2) ため」と旧前提のまま)。
- NEW の file.rs L240 で NiTextKeyExtraData が型付きバリアントにパースされるようになったため、`let NifBlock::Unknown { .. } = block else { return Vec::new(); }` (L210-212) が常時失敗し、**テキストキーは常に空**になる。型付き read が成功する通常ケースで回帰し、read 失敗時の Unknown フォールバックでのみ従来動作が残る。
- 経路は本番: `load_clip` (同ファイル L239-) ← `fo3_engine/src/player_attack/driver.rs:149`、`tick_player_attack` は `fo3_engine/src/update_actors.rs:42` から毎フレーム呼ばれる。帰結: プレイヤー攻撃クリップの Hit / Attach / Detach 時刻が全て None になり、打撃・抜納刀タイミングが失われる。
- 判定: **悪化・新規** (新規パース追加時に消費者側を型付きバリアントへ移行しなかったための回帰)。

### アニメーションコントローラ配線 (controller_manager / controller_sequence / geom_morpher)

- 対象モジュール `fo3_render/src/{controller_manager.rs, controller_sequence.rs, geom_morpher.rs, shadow_scene.rs}` は監査基準スナップショットと **バイト同一** (変更なし)。
- 配線: `fo3_render/src/lib.rs` L16-19, L37 の `pub mod` と L54-73 の re-export のみで従来どおり。`fo3_game/src` および `fo3_engine/src` からこれらのモジュール/型 (ControllerManager / ControllerSequence 評価系 / GeomMorpher) を参照するコードは無い (ヒットは全てコメント中の原典クラス名と、テスト支援の `fo3_nif::NiControllerSequence` 構造体参照のみ)。
- 本番の再生経路は従来どおり `fo3_render/src/animation.rs` の `AnimationPlayer` (同ファイルもバイト同一) で、`fo3_engine/src/anim.rs` 等が使用。
- 判定: **残存** (U2 のコントローラ/アニメーション側、08節 U1 と同根)。

### NiTimeController ScaledTime 評価

- fo3_gamebryo_core 側は 08節 M1 として下記 (残存)。
- fo3_render 側 `animation.rs` はバイト同一で、`evaluate_time` の CycleType 正規化 (監査で「同じ」) のまま。frequency/phase/lo-hi を持つ ScaledTime 相当の評価が本番経路に新たに生えた事実は無い。
- 判定: **残存**。

### 遠方 LOD (*_lod.nif)

- `fo3_render/src/lod.rs` はバイト同一 (.dlodsettings パース + XLOD フェードのみ、冒頭コメント L8 で *_lod.nif 表示を謳うが実装コードは無い)。
- 全 crate grep で `_lod.nif` / distant LOD のロード・描画コードは無し。`fo3_render/src/scene/mod.rs` の差分にも LOD 関連行は無い。NiLODNode のレベル切替も traversal に無い。
- 判定: **残存** (U9)。

---

## 07節 (NIF 分) 項目別

| 項目 | 判定 | 根拠 (NEW) |
|---|---|---|
| U6 NIF 未パース群 (150種中47種 Unknown) | **部分解消** | 117/150 に改善 (file.rs L100-274 の新規 14 アーム)。ただし 33 種が依然 Unknown、消費まで届いたのはシェーダプロパティ 4 種のみ、NiTextKeyExtraData は回帰付き。グループ別は上表 |
| U7 KF 評価で変換以外の補間器チャンネルが無評価 | **残存** | `fo3_render/src/animation.rs` はバイト同一。`sample_bone_transform` は NiTransformInterpolator / NiBSplineCompTransformInterpolator の 2 種のみのまま。NiBlendInterpolator の本経路統合も無し |
| U2 (コントローラ/アニメーション側: controller_sequence 写しの未配線) | **残存** | 上記「アニメーションコントローラ配線」項。image_space_manager のシェーダ側判定はレーン C 所管で本節では扱わない |
| U9 遠方 LOD (*_lod.nif 描画・NiLODNode 切替) | **残存** | 上記「遠方 LOD」項 |
| B6 EGM が "head" 名形状にのみ適用 (パーツ別 EGM 無し) | **残存** | `fo3_render/src/scene/traversal.rs`・`scene/actor.rs` ともバイト同一。単一 `head_geometry_morph` のまま |

## 08節 項目別

| 項目 | 判定 | 根拠 (NEW) |
|---|---|---|
| M1 NiTimeController がカウンタに置換 (ScaledTime 無し) | **残存** | `fo3_gamebryo_core/src/scene_graph.rs: SceneController (L136-148)` は is_transform_controller / chain_test_result / next / update_count / last_update_time / root_update_count のみで監査時と同一。`update_time_controllers (L835-848)` も chain をたどり `update_count += 1` と時刻記録のみ。frequency/phase/cycle/lo-hi の適用は無い。正典 `decomp/.../nimain/nitimecontroller.cpp:1186-1276` (ScaledTime) に対応する実装は依然なし |
| M2 NiPoint3Interpolator の補間が seam (クロージャ委譲) | **残存** | `fo3_gamebryo_core/src/b058_point3_interp.rs` はバイト同一 |
| M3 補間器生成がイベントログ文字列 (nextwave_b007_e) | **残存** | `fo3_gamebryo_core/src/nextwave_b007_e.rs` はバイト同一。NiBlendInterpolator の評価可能な型は依然なし |
| M4 NiMeshParticleSystem の更新が seam 回数返却 | **残存** | `fo3_gamebryo_core/src/b057_mesh_particle.rs` はバイト同一 |
| M5 NiStream がトークン列シンクに置換 | **残存** | `scene_graph.rs` の差分は B1 の 1 ハンクのみ (下記)。`save_binary (L1449-1498 相当)` / `register_streamables` は無変更。LoadBinary 相当も依然なし |
| B1 NiAVObject::Update の第2呼び出し先が衝突オブジェクト (親であるべき) | **解消（コード確認）** | `scene_graph.rs: SceneGraph::update (L736-744)` が downward pass の後に `self.object(object).parent` を取り `on_child_bound_changed(parent)` を呼ぶよう変更 (旧: collision_object の `collision_update_calls += 1`)。`on_child_bound_changed (L1078-1083)` は親の `bound_change_notifications += 1` に加え、親がノードなら `update_world_bound_from_children(parent)` で実境界を再計算する。正典 `decomp/src/gamebryo2.2/corelibs/nimain/niavobject.cpp:89-96` (FUN_00a59c90: slot42 の後、+0x18 = m_pkParent の slot63 を呼ぶ) の対象・方向と一致。注: slot63 の実体が NiNode::UpdateWorldBound である同定は監査側の「親への通知」解釈に沿うもので、カウンタ加算は計装として残るがふるまい上の効果 (親境界の再計算) は実在する |
| U1 NiControllerSequence / NiControllerManager / NiActorManager | **残存** | 評価・状態遷移を行う型は依然なし (fo3_render 側の写しも未配線、上記)。gamebryo_core 側の関係ファイルに変更なし |
| U2 NiInterpolator 評価家族 (Blend/Transform/BSpline/KeyBased) | **残存** | 値を評価する実装は依然なし。RTTI 名・dtors・seam のまま。NiBSplineData/NiBSplineBasisData 型も無し |
| U3 NiTimeController 派生コントローラ家族 (約35ファイル分) | **残存** | target へ値を書く controller は依然 1 つも無い (M1 と同根) |
| U4 NiKeyframe データ家族 (回転/Euler/text キー型) | **残存** | `PosKey { time, pos }` のみで監査時と同一。なお NIF パース側で NiTextKeyExtraData のキー列 (time + 文字列参照) は読めるようになったが、gamebryo_core のキー型家族としては依然存在せず、消費者回帰 (上記) のため実経路では使えない |
| U5 NiCollision 全家族 (BV/intersector/NiPick) | **残存** | 交差判定の実体は依然なし。関係ファイル無変更 |
| U6 NiPSys modifier/emitter/collider 家族 | **残存** | `particle_info.rs` / `psys_field_modifier.rs` 等は無変更。生成・更新の実装なし |
| U7 NiMaterialProperty ほかプロパティ値家族 | **残存** | `SceneProperty` 汎用レコードのまま (scene_graph.rs のプロパティ部は無変更)。NiTexturingProperty 以外の値型は無し。注: NIF パース側 (fo3_nif) には元々 NiMaterialProperty 等の型付きブロックがあるが、それは監査時から同じで、本節の対象 (gamebryo_core の値ふるまい型) は依然不在 |
| U8 派生ノード家族 (Switch/LOD/Billboard/BSP/Accumulator) | **残存** | `SceneObject` 単一型 + `is_node` のまま。scene_graph.rs の差分は B1 のみで、派生ノード固有ふるまいは追加されていない |
| U9 NiStream 本体と NiObject ロード経路 | **残存** | M5 と同根。NIF バイト列を読む NiStream は依然存在しない (実ロードは fo3_nif の別系統パーサが担う構造のまま) |

## 回帰チェック (「同じ」項目、変更ファイル分のみ)

- 08節「同じ」12 件: 関係ファイルは `scene_graph.rs` (項目 1, 3-11)、`lib.rs` (項目 2)、`geometry.rs` (項目 12)。`lib.rs` / `geometry.rs` はバイト同一。`scene_graph.rs` の差分は `SceneGraph::update` の B1 ハンク 1 件のみで、「同じ」とされた downward pass 群・bound 合成・SetParent 等の関数本体には一切触れていない。**回帰なし、全 12 件維持。**
- 07節「同じ」の NIF パース安全側 (file.rs `NifFile::parse`): file.rs の差分はディスパッチアームの追加のみで、ヘッダ/ストリングプール/ブロックサイズ処理と失敗時 Unknown フォールバック (新規アームも同形) は無変更。**回帰なし。** ただし消費者側の回帰が 1 件ある (NiTextKeyExtraData、悪化・新規として上記に別記)。これはパーサ自体の回帰ではなく、型付き化に消費者が追随しなかったための下流回帰。
- fo3_nif `blocks/mod.rs` の変更はバリアント追加と re-export 追加のみで、既存バリアントの削除・改名は無い。

## 注記

- bhk コンストレイント 3 型のバイトレイアウト (フィールド順) は、実装が引く Havok decomp 参照との逐一照合までは本レーンで行っていない (消費が皆無のため、レイアウトの正否は現時点でゲームふるまいに影響しない)。消費配線が入る際には nif.xml / decomp との照合が別途必要。
- WaterShaderProperty / BSFurnitureMarker / NiBinaryExtraData / BSMultiBound 群 / bhk 群は「パースはあるが未消費」のため、監査の U6 が指した実害 (走査・描画・アニメーションに効かない) はそのまま残る。


---

# 第E節 物理・セーブ（監査06節＋10節）

# E — 物理／セーブ 再検証（レーン E）

- 対象: NEW スナップショット `recheck-20261224/pc-local-tree-now/open-fallout3-rust/`（HEAD fc16db6 + 未コミット変更）
- 基準: 監査 06節（物理）・10節（データ／セーブ）、スコアカード B1・B8
- 方法: コード読解のみ（ビルド・cargo 実行なし）。テスト合格は解消の根拠にしていない（B1 のテスト期待値そのものは判定基準に含む）。

## データ欠落の注記（10節）

保存されている監査ファイル `audit-20261224/sections/10-data-save.md` は **M1 の途中で文字どおり切断されて終わっている**（最終行が `...[truncated 7899 chars]` という文字列そのもの、ファイル 62 行・10,790 バイト）。M2〜M7・B1〜B6・U1・U3〜U8 の項目本文はディスク上に存在しない。ただし 10節の対象 4 クレート（fo3_bsa / fo3_vfs / fo3_save / fo3_testbed）は `changed-files.txt` の両差分（第1スナップショット比・shaders スナップショット比）とも**一切現れず、バイト同一**である。したがって当該クレート内にのみ所在する項目は、本文が読めなくても「監査判定のまま未解消（残存）／同じは維持」とファイル同一性から確定できる。個別に本文を確認できた項目（M1、U2＝セーブ往復クラスタ）だけを個別判定し、残りはグループ判定として明示する。

---

## AREA 4 深掘り（機構別判定）

### B1 重力 — 判定: **残存**（スコアカード B1 基準＝係数とテスト期待値の両方、不合格）

- `crates/fo3_physics/src/world_core.rs` は changed-files に無く**無変更**。`gravity_in_game_units`（L1033-1039）の定数は今も `HAVOK_TO_GAME_SCALE = 69.99040126800537`（L1034）。原典係数は 6.999040126800537（`decomp/src/f3staging/f3blk_004a0000_o2.cpp:46943` FUN_00432ce0 ほか）。
- テスト期待値も今も -685.906（`world_core.rs:2853-2856`）。基準の「両方が原典値」は両方とも満たさない。
- `crates/fo3_physics/src/rapier/world.rs:18` の `WORLD_GRAVITY_Z` も -685.906 のまま。`new()`（L74）と `step()`（L120）は `core.gravity_in_game_units()` を使うため、実際にシミュレーションへ流れる重力も -685.906（原典換算 -68.5906 の 10 倍）のまま。
- **悪化方向の付記（文書）**: world.rs の doc が書き換えられ、旧 doc の「原典係数 6.999… で -68.5906 を使う」という正しい記述が消え、新 doc（L15-16）は「1m ≒ 69.9904 のため -685.906」と誤値を正当化する文面になった。コードの値は不変だが、文書は原典と一致していた側から誤値擁護側へ後退した。

### 衝突フィルタ（32レイヤー本番接続） — 判定: **残存**

- 本番経路は今も `collision_layers::layer_to_interaction_groups`（`crates/fo3_physics/src/collision_layers.rs:21-72`）の手書きペア表。グループは 5→7 に増えた（GROUP_6=Weapon/Projectile、GROUP_7=Water を追加）が、機構は同じ圧縮近似であり、ファイル冒頭 doc（L8-14）自身が今も「移植側の近似であり原典の表ではない」「シーム（未同定）」と明記する。
- 原典機構の転写 `b050_group_filter.rs: should_collide` の本番呼び出しは**ゼロ**（grep: 呼び出しは転写層内部 nb5_e.rs / wb1_e.rs / physics_agents5.rs のみで、それら自体が本番未接続）。
- 呼び出し側: `rapier/adapter.rs:241`、`rapier/world.rs:439`（地形）、`rapier/ragdoll.rs:168`。つまり「接続先」は adapter/world/ragdoll のままで、接続されているのは近似表の方。

### ラグドール — 判定: **部分解消**（構築は本番稼働・半径は実データ化。ただし形状導出と質量は代用のまま、ブレンド無し、角度制限は値の帰属未証明）

本番接続は実在する（監査時点の「誰もインスタンス化しない」状態ではない）:

- 起動: `crates/fo3_engine/src/update_actors.rs:177` — 死亡済み＋死亡アニメーション再生終了したアクターへ `crate::ragdoll::activate(...)`。毎フレーム駆動: 同 `:321` の `drive_pose`。物理ステップ: 同 L186-188（ラグドールが 1 体でも有効なら `physics_mut().step(dt)`）。
- トレイト実体: `crates/fo3_engine/src/physics_backend.rs:268-274` が `RapierPhysicsWorld::spawn_ragdoll` へ委譲。
- 半径の実データ化: `crates/fo3_engine/src/ragdoll.rs: extract_bone_capsule_radii (L168-207)` がスケルトン NIF の NiNode→bhkCollisionObject→bhkRigidBody→形状を辿り、`BhkCapsuleShape.radius` / `BhkSphereShape.radius` / `BhkBoxShape` 最小寸法を読み、`HAVOK_SCALE` で GU 化してボーン名で引く。監査 M7 の「出荷データに実在するのに使っていない」への直接の是正。

残る乖離:

- カプセル**区間**は依然として骨格幾何（親関節→自関節）から導出（`crates/fo3_physics/src/rapier/ragdoll.rs:146-172`）。bhkCapsuleShape 自身の端点（p1/p2）は使っていない。半径が無いボーンはシーム定数 7.0 へ落ち（engine/ragdoll.rs:44, 253-255）、半径には原典に無いクランプ `clamp(2.0, 24.0)`（同 L203）が掛かる。
- 質量は今もカプセル体積×シーム密度 0.01（`SEAM_RAGDOLL_DENSITY`、engine/ragdoll.rs:48）、減衰もシーム 0.1/0.5（同 L52/56）。原典 bhkRigidBody の質量・減衰は読んでいない。
- 関節角度制限（U1）: `SphericalJointBuilder` に ±1.04719758 rad を 3 軸一律で設定（rapier/ragdoll.rs:195-207）。監査自身が π/3 を「制限角の候補だが、どの軸・関節への帰属は未証明」と棚卸しした値であり、全関節・全軸一律適用は原典（hkpRagdollConstraintData の関節ごと swing/twist）との一致が証明されていない。モジュール冒頭 doc（L22-24, 30-33）は今も「制限角は付けない／未実装」と書いており文書とコードが食い違う。
- ブレンド（U2）: 無し。engine/ragdoll.rs 冒頭（L13-16）が「原典のブレンド FUN_008e6d70 による混成はシーム S18R-3」と明記し、死亡アニメ完了後の即時引き渡しのまま。

### セーブ往復（B8／10節 U2） — 判定: **悪化・新規**（サイドカーが原典機構の代替として新設されたモック）。.fos 本体の往復は不変

正典の所在: 変更レコードは**セーブファイル自身の中**に書かれる。`decomp/src/f3staging/f3blk_006c0000_o2.cpp:13102-` の `BGSSaveLoadGame::FUN_006ce8a0` は変更レコード表を走査し、各 `ChangeRecord` を同一ファイルストリームへ書き出す（`savedFlags.FUN_006e1980(file, …)` / `buffer.FUN_006e13b0(formID, flags, form->FNV_GetFormType(), …)`、L13130-13140）。形式層（フレーミング・サイズクラス・タイプ表 42 件）は監査で「同じ」と確定済みで、その層は今も正しい。

現行コードの実態:

1. **.fos 側は監査時点から一歩も進んでいない。** `crates/fo3_save/` は無変更。エンジンが生成する変更レコードは QUST のみ: `crates/fo3_save/src/state.rs: to_save_file (L280-)` が push する `ChangeRecord` は `form_type_index: QUEST_TYPE_INDEX` のものだけ（L347-355 付近）。REFR/ACHR レコードはエンジン側のどこにも構築箇所が無い（`grep ChangeRecord crates/fo3_engine/src/` = 0 件）。グローバル変数値は state.rs 冒頭（L17）のとおり今も「payload 形式が未解明のため未出力」。
2. **エンジン自身の doc がそれを認めている。** `crates/fo3_engine/src/save.rs:78-82`: 「インベントリ・アクター値・オブジェクトの有効/無効/解錠集合・ゲーム内時計は、原典では REFR/ACHR 変更レコード payload や ExtraDataList に載るが、payload 本体が未モデル化で…保存対象に含めない」。回転も同 L74-77 で「ACHR payload 側の領分だが未モデル化のため未保存」。
3. **代わりに新設されたのがサイドカーである。** 新規ファイル `crates/fo3_engine/src/save_sidecar.rs` は独自形式（マジック `FO3S`、バージョン 1、独自 LE 直列化、L10-11）を、`.fos` とは**別ファイル** `quicksave.state.bin`（`state_sidecar_path`、L13-15: `save_path.with_extension("state.bin")`）へ書く。呼び出しは `crates/fo3_engine/src/save_state.rs:189`（quick_save）と `:219`（quick_load）のみ。冒頭 doc は「セーブ/ロード間で**完全往復**させる」と謳うが、往復しているのは原典の変更レコード機構ではなく自前の別ファイルであり、`.fos` 単体では状態が欠落する（原典セーブは自己完結）。これは監査の物差しでは「原典機構の代替として発明された機構」＝新規モックに該当する。.fos 往復の genuine な改善は伴っていない（上記 1 のとおり）ため、基準どおり **悪化・新規** と判定する。
4. なおコンテナ所持品のサイドカー `quicksave.containers.bin`（save_state.rs 末尾）は**監査ベースライン時点ですでに存在**しており新規ではない（今回の新規は save_sidecar.rs の方）。

サイドカー経由で機能的に往復するようになった状態カテゴリ（クイックセーブ経路のみ、`encode_vm_runtime` save_sidecar.rs:95-146 / `decode_vm_runtime` :149-235）:

| カテゴリ | 往復 | 経路 |
|---|---|---|
| プレイヤー所持品（inventory） | ○（機能面） | サイドカー §1 |
| アクター値 AV ストア | ○（機能面） | サイドカー §2 |
| 有効／無効集合（enabled/disabled） | ○（機能面） | サイドカー §3 |
| 解錠集合（unlocked） | ○（機能面） | サイドカー §3 |
| グローバル変数（時計 GLOB 含む） | ○（機能面） | サイドカー §4（名前キー文字列で保存。GLOB の formID 側 `globals_by_id` は .fos テスト自身が「ロード後は空に戻る」と固定、save.rs テスト L356-358） |
| XP／メモ／パーク／死亡参照／会話済み | ○（機能面） | サイドカー §5 |
| コンテナ所持品 | ○（機能面） | containers.bin（監査前から存在） |
| クエスト段階・履歴・実行フラグ・スクリプト変数 | ○ | **.fos 本体**（QUST payload、監査時点で既往復） |
| プレイヤー配置（位置・親セル・ワールドスペース・グリッド） | ○ | **.fos 本体**（グローバルデータ タイプ 1、監査時点で既往復） |
| プレイヤー回転 | × | どこにも保存されない（save.rs:74-77 自認） |
| REFR の位置・セル変更等のオブジェクト状態一般 | × | REFR payload 未モデル化のまま |

スコアカード B8 への回答: 「消えた」ではない。原典機構（.fos 内 REFR/ACHR 変更レコード）は未実装のまま、その代替として原典に無い別ファイル形式が新設された。

---

## 06節 項目別判定（モック9／実装ミス2／未実装6）

| 項目 | 判定 | 根拠（現行コード） |
|---|---|---|
| M1 衝突レイヤー 5グループ圧縮 | 残存 | 上記 AREA 4 参照。7グループ化されたが手書き近似表のまま、b050 は本番未接続（collision_layers.rs:8-14 自認シーム） |
| M2 カプセル初期寸法 44.0/20.0 | 残存 | `rapier/character.rs:178-179`（new）、`:215-217`（BASE 定数）とも不変。原典初期値は未同定のまま |
| M3 移動ゲイン 1.0／最大速度変化 500.0 | 残存 | `rapier/character.rs:23` `CHARACTER_MOVEMENT_GAIN = 1.0`、`:30` `= 500.0` 不変 |
| M4 KCC offset 0.1／接地再判定 0.2 | 残存 | `rapier/character.rs:187` offset 0.1、`:311-312` 0.2 キャスト不変 |
| M5 オートステップ 28.0／min_width 1.0 | 残存 | `rapier/character.rs:190-192` 不変 |
| M6 登坂・滑落角の無効化 | 部分解消 | 90°/90° の無効化は撤回され `max_slope_climb_angle = 47°` / `min_slope_slide_angle = 50°`（character.rs:198-199）。ただし 47°/50° の原典出典は無く、原典機構は maxSlopeCos による分類（`decomp/.../hkpcharacterproxy.cpp:3353-3356`）であって角度ペアではない。`snap_to_ground = None`（:201）も不変。分類が再び効くようになった点のみ前進 |
| M7 ラグドール構築の代用 | 部分解消 | 上記 AREA 4 参照（半径は NIF 実データ化＋本番接続。区間導出・質量・減衰は代用のまま） |
| M8 寸法 `.max(0.001)` クランプ | 残存 | `rapier/adapter.rs:27-29, 39, 51` ほか、および collect_flattened_shapes 内（:158-190）にも残存。冒頭 doc（:14-18）もシームのまま |
| M9 WorldSettings がソルバ未適用 | 部分解消 | `rapier/world.rs:84-88`（new）で `solver_iterations` のみ `num_solver_iterations` へ写像。solverTau 0.6／solverDamp 1.0／collisionTolerance 0.1／deactivation 系は依然未写像 |
| B1 重力 10倍 | 残存 | 上記 AREA 4 参照（係数・テスト期待値・WORLD_GRAVITY_Z すべて不変＋doc 後退） |
| B2 Compound 混在時のプリミティブ欠落 | 解消（コード確認） | `rapier/adapter.rs:128-133`: `(Some(tm), false)` 分岐が TriMesh を `other_parts` へ合流させ Compound として返すようになった。コメントどおりの合流処理が実在 |
| U1 ラグドール関節角度制限 | 部分解消 | 上記 AREA 4 参照（制限は付いたが π/3 の全軸一律適用は帰属未証明。モジュール doc は未実装と書いたまま） |
| U2 ラグドール ブレンド | 残存 | engine/ragdoll.rs:13-16 が S18R-3 シームと明記。即時引き渡しのまま、ブレンド API 無し |
| U3 bhkConstraint のジョイント変換 | 部分解消 | パース層は新設: `crates/fo3_nif/src/blocks/bhk_constraints.rs`（BhkHingeConstraint / BhkLimitedHingeConstraint / BhkRagdollConstraint）＋ `crates/fo3_nif/src/file.rs:142-157` で NifBlock 化。しかし消費者はゼロ: 変換先（adapter のジョイント生成）は無く、`grep constraint crates/fo3_physics/src/rapier/ crates/fo3_engine/src/` は該当なし。シミュレーション未接続 |
| U4 bhkCharacterController 本体／ステートマシン | 残存 | `crates/fo3_physics/src/character_controller.rs` は changed-files に無く無変更 |
| U5 ファントム／トリガー重なり検知 | 残存 | `.sensor(` の使用は fo3_physics・fo3_engine 全体で 0 件。`rapier/world.rs:139-140` の step は今もイベントハンドラに `&()` を渡す |
| U6 CCD／TOI | 解消（コード確認） | `rapier/adapter.rs:210`: 全動的剛体へ `.ccd_enabled(true)`（:205-211 の dynamic 分岐）。ワールドは CCDSolver を保持済み |

### 06節「同じ」7件の回帰確認

対象ファイルが変更された項目のみ再確認し、いずれも**判定維持（同じ）**:

- #3 形状変換（adapter.rs）: Box/Sphere/Capsule/ConvexHull/TriMesh の値そのまま変換は不変（B2 修正は Compound 合流側のみ）。
- #4 剛体パラメータ受け渡し・質量 0=FIXED（adapter.rs:200-211）: mass/friction/restitution/減衰の素通しと `mass <= 0.0 → fixed` は不変。
- #5 地形コリジョン生成（world.rs `add_land_collision`）: 33×33・4096.0・128.0 の寸法は不変。
- #6 キャラクタ問い合わせフィルタ Trigger 除外（character.rs）: 当該ファイルの差分は M6 の角度 2 行のみ（diff 実測）。
- #7 地上移動のサーフェスフレーム式（character.rs）: 同上、差分なし。
- #1 WorldSettings 既定値（world_core.rs）・#2 グループフィルタ転写（b050_group_filter.rs）: 両ファイルとも無変更。

---

## 10節 項目別判定

| 項目 | 判定 | 根拠 |
|---|---|---|
| M1 fo3_bsa「原典写し」群が実経路未接続 | 残存 | fo3_bsa クレート全体が無変更（changed-files に無し）。canon_archive.rs / archive_accessors.rs / b069_zlib_* の接続状態は監査時点のまま |
| U2 セーブ往復の欠落（変更レコード payload が QUST 以外未モデル化）＝スコアカード B8 | 悪化・新規 | 上記 AREA 4 参照。.fos は QUST のみで不変（fo3_save 無変更、state.rs の ChangeRecord は QUEST_TYPE_INDEX のみ）。不足分は原典に無い別ファイル `quicksave.state.bin`（save_sidecar.rs、独自形式 FO3S v1）で代替され、「完全往復」と称している |
| M2〜M7／B1〜B6／U1・U3〜U8（計19件） | 残存（グループ判定） | 項目本文が保存監査ファイルから欠落（上記注記）。ただし所在は全て無変更の 4 クレート（fo3_bsa/fo3_vfs/fo3_save/fo3_testbed）内であり、ファイル同一性から監査判定がそのまま存続する。個別の再照合は本文の復元が前提 |
| 「同じ」20件 | 維持 | 全項目の所在ファイルが無変更の 4 クレート内。回帰なし |

補足: save.rs / save_state.rs の今回の変更は主にヘッダメタ側（実レベル・カルマ称号の解決、`resolve_karma_title` save.rs:112-140、`build_meta_with_stats` :143-）であり、これは 02節 M2/M3 側の是正であって 10節の変更レコード機構には触れていない。保存先が原典の `My Games/Fallout3/Saves` ではなく `saves/quicksave.fos` である点も不変（save.rs:91-93）。

---

## 集計

### 06節（非「同じ」17件）
- 解消（コード確認）: **2**（B2、U6）
- 部分解消: **5**（M6、M7、M9、U1、U3）
- 残存: **10**（M1、M2、M3、M4、M5、M8、B1、U2、U4、U5）
- 悪化・新規: 0（ただし B1 の doc 後退を付記）
- 「同じ」7件: 全件維持

### 10節（非「同じ」21件）
- 悪化・新規: **1**（U2／B8 — サイドカー）
- 残存: **20**（M1 個別確認 1件＋本文欠落・無変更クレート所在の 19件グループ判定）
- 解消・部分解消: 0
- 「同じ」20件: 全件維持

### 機構別サマリ
- 重力（B1）: **残存**。係数・テスト期待値・WORLD_GRAVITY_Z の三点とも 10 倍値のまま。doc は誤値を正当化する文面へ後退。
- 衝突フィルタ: **残存**。32レイヤー hkpGroupFilter は本番未接続のまま、手書き近似表（7グループ化）が本番経路。
- ラグドール: **部分解消**。本番接続＋半径の NIF 実データ化は本物。区間導出・質量・減衰は代用、ブレンド無し、角度制限は値の帰属未証明。
- セーブ（B8）: **悪化・新規**。.fos 内変更レコードは QUST のみで監査時点から不変。不足状態は原典に無い別ファイル（save_sidecar.rs、FO3S v1 形式）へ逃がされ「完全往復」と称された。機能面では所持品・AV・有効/無効・解錠・グローバル（時計含む）・XP 等がクイックセーブ経路でのみ往復するが、回転は今も未保存、REFR 状態一般は未往復。


---

# 第F1節 ESM・UI（監査04節＋09節）

# F1 再検証（ESM レコード / UI）— 2026-12-24

- 対象: NEW snapshot `recheck-20261224/pc-local-tree-now/`（HEAD fc16db6 + 未コミット変更）
- 基準: 04節は第1スナップショット `audit-20261224/pc-local-tree/`、09節は `pc-local-tree-shaders/`
- 方法: コード読みのみ（ビルド・cargo 実行なし）。テストは根拠にしていない。未変更ファイルは `cmp` でバイト同一を確認した上で「残存」とした。

## サマリ

| 区分 | 解消（コード確認） | 部分解消 | 残存 | 悪化・新規 | 実機でのみ判定可 |
|---|---|---|---|---|---|
| 04-esm（15 項目） | 5 | 2 | 8 | 0 | 0 |
| 09-ui（14 項目） | 0 | 2 | 12 | 0 | 0 |
| **合計（29 項目）** | **5** | **4** | **20** | **0** | **0** |

- **レコード型再集計: 73 / 119 種（監査と同数・不変）**。方法は監査と同一: `crates/fo3_esm/src/records/*.rs` の `pub struct *Record` 実数 = **71 件**（新旧とも同数、ファイル集合も完全同一）＋ `Tes4Header`（records/tes4.rs:13）＋ REFR が ACHR/ACRE を兼ねる分 = 73。未実装 46 型（LVLN / FLST / MSTT / CPTH / SCOL / CAMS 等）も新規パーサ追加なし（該当構造体の grep 0 件）。
- **B3（INFO フラグ誤読）: 解消（コード確認）**
- **B4（GOODBYE トピック二重除外）: 解消（コード確認）** — スコアカード基準「トピック収集に GOODBYE が入る経路が存在する」を満たす。

---

## 04-esm 項目別

| # | 項目 | 判定 | 根拠（現行コード） |
|---|---|---|---|
| M-1 | AV_INDEX_TABLE 隙間補完 16 件（推定） | 残存 | `fo3_esm/src/actor_values.rs` は基準とバイト同一。L49-55 の「隙間補完 (16 件)…AVIF FormID の作成順」推定明記もそのまま。 |
| M-2 | IMGS DNAM フィールド名対応（GECK 順仮説） | 残存 | `records/image_space.rs` は変更されたが、変更内容は DNAM ワード配置の正規化（33 ワード版の first[14] 補完、L114-140 付近）と `contrast_pivot` / `sample_radial_blur` の追加のみ。フィールド名同定は依然仮説のまま: L73「IMGS DNAM フィールド索引 (GECK ダイアログ順の仮説)」、L43・L57 にも仮説明記が残る。※配置正規化はコード内「実データ実測」申告ベースで正典引用なし（本項目の判定外の新規申告として記録）。 |
| M-3 | IMAD IAD スロット↔IMGS フィールド対応（仮説） | 残存 | 同ファイル L275「IAD スロット 0..=20 のキー列 (IMGS フィールドとの対応は仮説 = シーム)」がそのまま。 |
| B-1（=B3） | INFO DATA フラグのバイト誤読 | **解消（コード確認）** | `records/dial.rs` `InfoRecord::parse` の DATA 処理（L506-515）: `flags = sub.data[2] as u16`（L513）。正典 `decomp/include/TopicInfoData.h:7-11`（byte2=flags）と一致。`is_goodbye / is_say_once / is_random`（L693-705）は `info_flags::GOODBYE=0x01 / RANDOM=0x02 / SAY_ONCE=0x04`（L20-30）をこの byte2 由来 flags に対して判定。残存する軽微な陳腐化: `info_flags` の doc コメント（L18）がいまだ「DATA 先頭 2 バイト」と書き、UNKNOWN_BIT3 の注記も DATA[0] 前提のまま（実害なし、文書のみ）。 |
| B-2 | ACBS +16 をレベル倍率と誤認（正は Karma） | 部分解消 | `records/crea.rs` L100-105 で意味付けを「カルマ値」に是正し、`CreatureBaseData::karma()` アクセサを追加（L112-116）。ただし互換のためフィールド名 `level_offset_f32` は温存され、`records/npc.rs`（基準とバイト同一）L287 の代入側には何の是正も入っていない。消費側が `karma()` を使う箇所は未確認。 |
| B-3 | ARMO DATA 等を型付きで読んでいない | **解消（コード確認）** | `records/armo.rs` `ArmorRecord::from_record`: DATA→value/health/weight（L129-135）、DNAM→damage_resistance_raw（L136-141）、ETYP→equip_type（L142-146）、EITM→enchantment（L147-154。監査は ENAM と表記したが FO3 の付呪サブレコードは EITM で、実装側が正しい）、SCRI→script_id（L155-162）。フィールド定義は L57-71。※パーサ側の解消。エンジン側消費は本レーン未確認。 |
| B-4 | QUST QSTA を捨てている | **解消（コード確認）** | `records/quest.rs`: `QuestTarget { target_ref, flags }` を新設（L35-41）、`QuestObjective.targets` に格納（L46-49）、`SUB_QSTA` パース（L156-171、target_ref u32 + flags u8）。※パーサ側の解消。目標マーカー表示側の消費は本レーン未確認。 |
| B-5 | WRLD NAM0/NAM9/OFST/ICON を捨てている | **解消（コード確認）** | `records/wrld.rs` `WorldRecord::from_subrecords`: ICON（L85-87）、NAM0→bounds_min（L88-94）、NAM9→bounds_max（L95-101）、OFST→offset_table（L102-106）。※パーサ側の解消。`bounds_min/offset_table` のエンジン側消費は grep で見つからず（未配線の可能性は消費側レーンの領分）。 |
| B-6 | REFR 未知サブレコードを無保持で捨てる | **解消（コード確認）** | `records/refr.rs` `RefrRecord::from_record`: XEZN→encounter_zone（L319-323）、XSED→leveled_seed（L324-328）を型付き化し、未知アームは `_ => unknown_subrecords.push(sub.clone())`（L329-331）でロスレス保持に変更。XPRD/XPPA 等は型付きではないが生保持されるようになった（監査の要求＝ロスレス保持は充足）。 |
| B-7 | COED global_or_rank を全体化から除外（S13-13） | 残存 | `fo3_esm/src/master.rs` は基準とバイト同一。 |
| B-8 | 正典に無い OTFT パーサ | 残存 | `records/otft.rs`・`reader.rs` とも基準とバイト同一。 |
| B-9 | INFO PNAM を「親 DIAL」と誤って意味付け | 残存 | `records/dial.rs` L320-321 のコメント「親 DIAL (Topic) FormID (PNAM または所属グループ)」と `topic_id` フィールド名は変更なし（dial.rs の変更は B-1 の 1 ハンクのみ）。 |
| U-1 | 専用パーサの無い 46 レコード型 | 残存 | 再集計 73/119 で不変（上記サマリ参照）。records/ のファイル集合自体が基準と完全同一で、新規レコード型パーサは 1 件も追加されていない。 |
| U-2 | PERK CTDA 未パース（S13-13） | 部分解消 | `records/perk.rs`: `PerkEntry.parsed_conditions: Vec<TargetCondition>` を新設（L73）、CTDA 処理で `TargetCondition::parse` を接続（L227-233）。ただし `parsed_conditions` の消費者はクレート内外とも grep 0 件で未配線。生バイト `conditions` も併存したまま。 |
| U-3 | PERK ability の文脈なしデコード（S13-13） | 残存 | `records/perk.rs` `ability_spell`（L78）は変更なし（perk.rs の変更は U-2 の CTDA 接続のみ）。 |

## B4 詳細（GOODBYE 経路）

- 収集側: `fo3_esm/src/query.rs` `find_npc_dialogue`（L684-）の 4 箇所全てで `dial.is_topic() || dial.edid.eq_ignore_ascii_case("GOODBYE")` に拡張（L722-724, L747-748, L798-803, L818）。type==0 フィルタ（`is_topic`）を素通りできない GOODBYE（type=1）が EDID 一致で収集される。
- エンジン側: `fo3_engine/src/action/interact.rs` `build_dialog` 相当（L305-341）: 通常 TopLevel 一覧（type==0 かつ TopLevel 0x02）とは別に GOODBYE DIAL を末尾へ `is_goodbye = true` で追加し（L326-340）、`dialog_state.set_top_level_choices(top_level_choices)`（L374）で会話復帰先にも保持。監査 13 節の第 2 フィルタ（エンジン側 type==0 絞り）もこの経路で回避されている。
- 注記: 同定は FormID 0x000000D4 ではなく EDID 文字列 "GOODBYE" で行う実装。実データの GOODBYE DIAL の EDID が "GOODBYE" である前提に立つ（コード内コメントもその前提）。

---

## 09-ui 項目別

| # | 項目 | 判定 | 根拠（現行コード） |
|---|---|---|---|
| モック-1 | container.rs 発明モデル | 残存 | `fo3_ui/src/container.rs` は基準（shaders スナップショット）とバイト同一。 |
| モック-2 | wv_b14 / vv112 / vv123 イベント文字列の下書き群 | 残存 | `wv_b14/`・`vv112_640000/` ディレクトリとも基準と再帰 diff で同一。他クレートからの消費者も依然なし。 |
| モック-3 | メニュークラス 28 件が ID 定数返しのみの空シェル | 残存 | `menu_accessors.rs` の変更は末尾への `menu_id` 定数モジュール追加のみで、28 クラスの本体（フィールド無し・定数返し 1 本）は不変。 |
| モック-4 | gamepad 対応表は再構成（推測） | 残存 | `gamepad.rs` は基準とバイト同一。 |
| モック-5 | lockpick 必要スキル表の既定値が未証明のまま本番使用 | 残存 | `lockpick.rs` は基準とバイト同一。 |
| ミス-1 | tile_state FloatTile に文字列 trait / action 機構なし | 残存 | `tile_state.rs` は基準とバイト同一。 |
| ミス-2 | tile_state 有効判定バリアント 6 件が同一実装の別名 | 残存 | 同上（バイト同一）。 |
| ミス-3 | hacking ブラケットがダッド除去のみ（アローワンス回復欠落） | 部分解消 | `fo3_ui/src/hacking.rs`: `HackingSession::activate_bracket`（L715-726）を新設し、`allowance_replenished` フラグ（L566-568）で 1 セッション 1 回限り・試行回数を `attempts_total` へ回復する分岐を追加。配線もあり: `fo3_engine/src/ui/hacking.rs` L203 が `bracket_trick` から `activate_bracket` へ切替済み。ただし分岐の確率割当ては正典と形が違う: 正典 `decomp/src/f3staging/f3blk_00640000_o2.cpp:23588` は `else if (special \|\| FUN_0044a2d0(4)->FUN_0086c4b0())` → ダッド除去（FUN_006407d0）で、回復（attempts = maxAttempts; special = true）はその **else** 側（L23607-23608）。新実装は「未回復かつ rng.below(4)==0（25%）→ 回復、それ以外 → 除去」とし、25% の当たり側を回復に割り当てている。`FUN_0086c4b0` の意味論が未検証のため、この割当てが正典と一致するかはコード読みでは確定できない。 |
| 未実装-1 | タイル XML 評価器が fo3_ui に無い | 残存 | 監査の分類どおり fo3_ui の分母としては未実装のまま（`lib.rs` は基準とバイト同一で領分外宣言も不変）。評価器は fo3_render::menu_tile 側＝本レーン外。 |
| 未実装-2 | HUD 状態供給（HUDMainMenu 本体）が fo3_ui に無い | 残存 | `menu_accessors.rs` の HudMainMenuState は不変。供給は fo3_engine/fo3_game 側の領分として残る。 |
| 未実装-3 | trait 名→ID 完全対応表なし | 残存 | `tile_state.rs` は基準とバイト同一（3 定数のまま）。 |
| 未実装-4 | メニュー ID 欠落 15 件 | 部分解消 | `menu_accessors.rs` L384-392 に `pub mod menu_id` を新設: CONSOLE_MENU=3 / AUDIO_MENU=1017 / VIDEO_MENU=1018 / GAMEPLAY_MENU=1020 / BIRTH_SIGN_MENU=1029 / ITEM_MOD_MENU=1061 / LAST_MENU=1084 の 7 件を追加。残り 8 件（1074/1075/1076/1077/1080/1081/1082/1083、いずれも FNV 残滓側）は名前付き定数として依然なし（1084 は LAST_MENU という名前で eTraitMenu の値を含むのみ）。また `menu_id::` の消費者は全クレート grep で 0 件（定数の追加のみで未配線）。 |
| 未実装-5 | 会話／クエスト／Pip-Boy のデータ供給モデルが fo3_ui に無い | 残存 | wv_b14 群・menu_accessors のクラス群とも不変（上記モック-2/3 と同一根拠）。 |
| 未実装-6 | CharGen / LevelUp / Computers 本体モデルが fo3_ui に無い | 残存 | fo3_ui に新規ファイル追加なし。hacking（ComputersMenu 端末部）・lockpick は従前どおりのみ。 |

---

## 回帰チェック（「同じ」項目のうちファイルが変更されたもの）

| 項目 | 判定 | 根拠 |
|---|---|---|
| 04: DIAL DATA（2 バイト） | 回帰なし | dial.rs の diff は INFO DATA フラグ読みの 1 ハンクのみ。DialRecord::parse の DATA 処理は不変。 |
| 04: INFO TRDT / CTDA | 回帰なし | dial.rs の当該パーサは diff に含まれず不変。 |
| 04: QUST DATA / ステージ | 回帰なし | quest.rs の変更は QSTA 追加のみ（additive）。 |
| 04: WEAP DATA/DNAM/CRDT | 回帰なし | equipment.rs の変更は `WeapDnam::weapon_flags1 / num_projectiles` アクセサ追加のみ。パース本体不変（監査が注記した damage の u16/i16 件も不変）。 |
| 04: PACK PKDT 等 | 回帰なし | 変更は pack.rs への `FLAG_ALWAYS_RUN` 定数追加のみ。監査対象の pack_parse.rs / pack_schedule.rs は不変。 |
| 04: NPC_/CREA ACBS・AIDT のサイズ枠 | 回帰なし | crea.rs の変更は doc 是正と `karma()` アクセサ追加のみで、読み取りオフセットは不変。 |
| 09: hacking ティア／単語長／単語数／likeness／試行回数（同じ-3, 4） | 回帰なし | fo3_ui/src/hacking.rs の変更は `allowance_replenished` フィールドと `activate_bracket` 追加のみ。当該関数群は不変。 |
| 09: メニュー種別 ID の値（同じ-8） | 回帰なし | menu_accessors.rs は末尾追加のみで既存 28 クラスの ID 値は不変。 |

## 注記

- B-3 / B-4 / B-5 の「解消」はレコードパーサ層での解消。消費側（防具数値の実使用、クエストマーカー表示、ワールド境界の実使用）までは本レーンで確認していない（B-5 はエンジン側消費の grep ヒットなし）。
- テストファイルの変更（fo3_engine/tests 等）は根拠として使用していない。


---

# 第F2節 ゲーム提示（監査03節）

# F2 再検証 — fo3_game 提示層（監査 03 節：モック9／実装ミス7／未実装14、同じ20）

- 対象: NEW snapshot `recheck-20261224/pc-local-tree-now/open-fallout3-rust/`（HEAD fc16db6＋未コミット）
- 基準: 監査 `audit-20261224/sections/03-game.md`、スコアカード B2/B7
- 方法: コード読みのみ。ビルド・cargo・テスト実行なし。テストファイルは証拠にしない。未配線コード＝解消としない。

## 変更実測（監査基準スナップショット両方との fo3_game 全域 diff）

監査後に変わった fo3_game 本番ファイルは次のみ:
`app/render.rs`、`book_presenter.rs`、`face_presenter/head_scene.rs`、`ui/mod.rs`（vs 第1スナップショット）。
テストのみ: `dialog_presenter_tests.rs`、`rendered_menu_tests.rs`。

**変わっていない（＝監査時点とバイト同一）主要ファイル**:
`face_presenter/projector.rs`、`face_presenter/projector_pick.rs`、`face_presenter.rs`、
`dialog_presenter.rs`、`message_presenter.rs`、`hud_presenter.rs`、`hud/mod.rs`、
`window_input.rs`、`tile_assets.rs`、`ui/hacking.rs`（fo3_game 側）、`vats_presenter.rs`、
`container_presenter/mod.rs`、`terminal_presenter.rs`、`chargen_presenter.rs`、
`pipboy_presenter.rs`、`loading_presenter.rs`、`pause_presenter.rs`、`chargen_menu.rs`、
`ui/dialog/render.rs`、`book_model.rs`、`racesex_presenter/mod.rs`。

→ スコアカード前提「projector.rs が changed」は実測と食い違う。B2/B7 の判定はこの事実が決定的。

（以下、項目別に追記中）

## スコアカード項目

### B2 (= IM-1) Projector TERMINAL_CLEAR — **残存**
- 現行 `crates/fo3_game/src/face_presenter/projector.rs:73-78`: 定数本体は依然 `r:0.0, g:0.0, b:0.0, a:0.0`。doc の「Terminal 緑 (0x21,0xE7,0x79) alpha 1.0」記述と矛盾したまま。使用箇所 `render` 内 L322 も不変。
- projector.rs は監査両スナップショットとバイト同一（changed-files にも無い）。スコアカード前提「projector.rs, changed」は実測と食い違う。

### B7 (= MO-1 + IM-2) Projector Screen:0 貼付＋UV 逆投影ピック — **残存**（配線基準で厳格判定）
- 描画: `projector.rs:141-154` の doc は Screen:0 バインドを宣言するが、`screen_rtt_tex/view/sampler` は `ensure_loaded (L423-451)` で生成のみ、`screen_bound` は生成時 L451 で `false` に戻され以後どこからも読まれない・書かれない。実際の提示は不変: `render` 末尾（L364-368 相当）で装置ビューを `screen_batch.add_textured_rect(0.0, 0.0, screen_w, screen_h, …)` の**全画面矩形合成**。
- クリック: `projector.rs: canvas_from_window (L376-389)` は依然 `projector_pick::pick_canvas`（全面線形スケール）を返し、その旨を「原典 FUN_0069a8a0 は RT 全面へ描くため線形で正しい」と再正当化するコメント付き。`projector_pick.rs: pick_screen_uv (L115-161)` は実装されているが**呼び出し元ゼロ**（grep 全域で定義のみ）。呼び出し側 `window_input.rs: chargen_pointer_pos (L549-553)` も不変で canvas_from_window 経由。
- projector.rs / projector_pick.rs / head_scene.rs のうち head_scene.rs のみ変更（後述、無関係）。app/render.rs の変更も projector 経路には触れていない。→ 実描画・実クリックとも Screen:0 貼付＋UV 逆投影経路に配線されていない。過去2回の「紙の上だけ修正」と同じ状態。

### Chargen 目の色の永続反映（03節 #20 関連／原典監査では 07節 U11・S18-EYE-2）— **残存**
- プレビュー側: `face_presenter/head_scene.rs:190-200` は `state.eye_choice()` の EYES ICON を読む（監査時から存在、不変）。head_scene.rs の今回の変更は `PlacedPointLight` への `flags: 0` フィールド追加2件のみ（L240/248 相当）で目色とは無関係。
- 永続側: `fo3_engine/src/chargen_menu/race_sex_wiring.rs: commit_racesex (L52-73)` が `vm.player_face = PlayerFaceData { eyes: st.eyes, … }` へ書き込むが、`player_face` の**読み手が全クレートに存在しない**（grep: 定義 `fo3_script/src/vm.rs:447`、初期化 L734、書き込み上記1件のみ）。ワールド側プレイヤー構築 `fo3_engine/src/player_build.rs:183-193` は依然 EyeDefault.dds 固定（コメント自認「プレイヤーの目テクスチャは原典既定」）。→ 選択した目色はどこにも反映されないまま。

## 項目別表（モック MO-1〜9）

| # | 項目 | 判定 | 根拠（現行コード） |
|---|---|---|---|
| MO-1 | Projector Screen:0 貼付が死テクスチャ、全画面合成で代用 | 残存 | B7 参照。projector.rs 不変、`screen_bound=false` のまま、全画面 `add_textured_rect` が実描画 |
| MO-2 | 顔を Face_Grab へ2D矩形合成で近似 | 残存 | projector.rs / face_presenter.rs ともバイト同一。`face_presenter.rs` の合成経路に変化なし |
| MO-3 | 顔カメラ／照明の手調整値（fov32°等） | 残存 | `face_presenter.rs:217-219` に依然「望遠寄り ~32°」コメント＋ `camera.fov_y = 32.0_f32.to_radians()`。ファイル不変 |
| MO-4 | ハッキング画面が全面手描き | 残存 | `fo3_game/src/ui/mod.rs:197` が依然 `hacking::render_to_batch(...)`（fo3_game 側 `ui/hacking.rs` は不変）を呼ぶ。変更された `fo3_ui/src/hacking.rs` はセッション状態（allowance回復フラグ）であり提示経路ではない |
| MO-5 | MessageMenu 手描き緑枠フォールバックが本番到達可能 | **解消（コード確認）** | `app/render.rs:515` — タイル提示失敗時は `eprintln!("[UI] MessageMenu: タイル提示に失敗 (モックへは落とさない)")` のみ。旧 L518-583 の 460px 緑枠手描きブロックは全削除され、他メニューと同形に統一 |
| MO-6 | Book カメラが手調整 OrbitCamera | 残存 | `book_presenter.rs:199-200` 依然 `OrbitCamera::new(...)`＋`camera.focus(center, 100.0)`。今回の book 変更は PAGE_TURN_RAD のみ |
| MO-7 | HUD 分岐位置の仮置き定数群 (S-GUI-16) | 残存 | hud_presenter.rs / hud_presenter/branches.rs とも不変 |
| MO-8 | tile_assets 共通仮説値 | 残存 | tile_assets.rs 不変 |
| MO-9 | 手描き提示の死コード群残存 | 残存 | `chargen_menu.rs:101 render_chargen_menu` 依然存在（呼び出し元なし）、`ui/dialog/render.rs` も残存。両ファイル不変 |

## 項目別表（実装ミス IM-1〜7）

| # | 項目 | 判定 | 根拠（現行コード） |
|---|---|---|---|
| IM-1 | Projector クリア色が全ゼロ (=B2) | 残存 | projector.rs:73-78 依然全ゼロ。B2 参照 |
| IM-2 | Projector クリックが線形スケール代用 (=B7) | 残存 | projector.rs:376-389 `pick_canvas` 返却、`pick_screen_uv` 呼び出し元ゼロ。B7 参照 |
| IM-3 | Book 葉回転角が実測 -2.79 でなく -π | **解消（コード確認）** | `book_presenter.rs:54` 相当: `const PAGE_TURN_RAD: f32 = -2.79;`（doc も「03節 IM-3 是正」と明記）。適用側 render は同ファイル内で同一定数を使用 |
| IM-4 | Projector モデル回転を無回転＋カメラ yaw で置換 | 残存 | projector.rs 不変（冒頭の「恒等になる」記述・device_camera とも監査時どおり） |
| IM-5 | HUD ゲート非対称（in_chargen が chrome のみ） | **部分解消** | `app/render.rs:354-359` crosshair に `&& !self.game.vm.in_chargen` が追加され chrome (L360-366) と揃った。しかし字幕 `subtitles_visible (L367-372)` には依然 in_chargen 条件が無い。監査の指摘した漏れのうち字幕分が残る |
| IM-6 | VATS ブラケット justify の発明ルール | 残存 | vats_presenter.rs 不変 |
| IM-7 | 「Set in code」合成規則の推定（Message幅・Dialogリスト高） | 残存 | message_presenter.rs / dialog_presenter.rs ともバイト同一。dialog_presenter_tests.rs の変更はテストのみで証拠にしない |

## 項目別表（未実装 UM-1〜14）

| # | 項目 | 判定 | 根拠（現行コード） |
|---|---|---|---|
| UM-1 | SleepWaitMenu (1012) 不在 | 残存 | fo3_game/src 全域に SleepWait 提示器なし（grep 0件、不変） |
| UM-2 | LevelUpMenu (1027) 不在 | 残存 | 同上、LevelUp 提示器なし |
| UM-3 | Pause Settings 未接続 | 残存 | `window_input.rs:525` 依然「設定は未接続です (S-GUI-24)」ログのみ。ファイル不変 |
| UM-4 | ContainerMenu FilterFn 未実装 | 残存 | `container_presenter/mod.rs:48-50` の doc が依然「FilterFn 依存で未実装。矢印は XML 既定のまま」と明記。ファイル不変 |
| UM-5 | Book Pk_Message 差し替え対応表なし | 残存 | `book_presenter.rs:26-32` doc 依然「初期テクスチャ (BBMessage01) のまま保持 (S-GUI-18)」。今回の book 変更は回転角のみ |
| UM-6 | MessageMenu 題字 MM_Title 常に空 | 残存 | message_presenter.rs 不変 |
| UM-7 | Pip-Boy マップ画像／マーカー・RAD/EFF 等未供給 | 残存 | pipboy_presenter.rs 不変 |
| UM-8 | QuantityMenu round 演算子で個数表示を導けない | 残存 | container_presenter 一式不変で導出経路に変化なし。注記: 監査/SEAMS S-GUI-28 の前提「評価器に round が無い」は両スナップショットとも `fo3_render/src/menu_tile/eval.rs:482` に round 実装が存在し記述として不正確。ただし prefix 形 `round(_Value × user0)` の式がこの実装で評価されるかはコード読みだけでは確定せず、供給側の変化も無いため判定は残存 |
| UM-9 | ComputersMenu ログイン演出フェーズが空 | 残存 | terminal_presenter.rs 不変 |
| UM-10 | CharGenMenu タグボーナス表示規則・題字等未確定 | 残存 | chargen_presenter.rs 不変（fo3_engine 側 chargen_menu.rs の変更は TextEdit 文字数上限のみで無関係） |
| UM-11 | mouseover 供給が大半の提示器で 0 固定 | 残存 | dialog/chargen/pipboy 各提示器とも不変 |
| UM-12 | RaceSex 開閉演出値 user10-16 未接続 | 残存 | `face_presenter.rs:22` doc 依然「残るシームは user10-16 のみ」。ファイル不変 |
| UM-13 | LoadingMenu 進行メーターへ固定値供給 | 残存 | loading_presenter.rs 不変 |
| UM-14 | PauseMenu フェード未接続（alpha 255 即時） | 残存 | pause_presenter.rs 不変 |

## 「同じ」項目の回帰チェック（変更ファイルに触れるもののみ）

| # | 項目 | 結果 |
|---|---|---|
| #14 | HUD ゲート規則 | 回帰なし。むしろ crosshair 側が改善（IM-5 部分解消）。`hud/mod.rs` 自体は不変 |
| #19 | Book モデル状態適用 | 回帰なし。book_model.rs 不変、book_presenter.rs の変更は PAGE_TURN_RAD の是正のみ |
| #20 | 顔の部品解決（head_scene） | 回帰なし。head_scene.rs の変更は PlacedPointLight への `flags: 0` 追加2件のみで、部品解決・EYES ICON 供給 (L190-200) は不変 |
| （対象外） | app/render.rs の lighting/frustum 変更、ui/mod.rs の会話 Escape 離脱削除 | 03節の「同じ」項目には対応しない。ui/mod.rs の変更（KeyT/Escape 離脱を原典 DialogMenu 準拠で削除）は会話終了経路の話で別レーン（対話/GODDBYE）の管轄 |

## 集計

対象30件（モック9＋実装ミス7＋未実装14）:

| 判定 | 件数 | 内訳 |
|---|---|---|
| 解消（コード確認） | 2 | MO-5、IM-3 |
| 部分解消 | 1 | IM-5（crosshair 是正、字幕は残存） |
| 残存 | 27 | 上記以外すべて（B2=IM-1、B7=MO-1+IM-2 を含む） |
| 実機でのみ判定可 | 0 | — |
| 悪化・新規 | 0 | — |

別枠（03節番号外・関連）: chargen 目の色の永続反映 = 残存（player_face の読み手ゼロ、player_build は EyeDefault 固定）。

要旨: 今回の fo3_game 本番変更は実質4ファイルのみで、解消は MessageMenu フォールバック撤去と Book 葉回転角の2件。最悪クラスタだった Gene Projector（MO-1/MO-2/IM-1/IM-2/IM-4）は全て監査時点のまま手付かずであり、B2・B7 は共に残存。


---

# 第G節 症状3件＋DELTA 9単位

# G 再検証 — 症状3件（症状レベル）＋ DELTA 9単位の回帰確認

- 対象: NEW スナップショット `recheck-20261224/pc-local-tree-now/open-fallout3-rust/`（HEAD `fc16db6`＋未コミット変更）
- 基準: 監査セクション 12（顔ぐるぐる）/ 13（会話ループ）/ 14（DELTA）、11（真っ黒・候補1/B4）、スコアカード B5・B3/B4/B6 症状レベル照合、D 項目
- 方法: コード読みのみ（ビルド・テスト実行なし。テストコードは根拠に使わない）
- 判定語彙: 解消（コード確認）/ 残存 / 部分解消 / 実機でのみ判定可。DELTA 単位は 維持 / 変化あり / 悪化・新規

## 総括

| 項目 | 判定 |
|---|---|
| 症状2 顔ぐるぐる（B5） | **解消（コード確認）** — 蓄積フィードバックは構造的に消えた。見た目が原典どおりかは実機でのみ判定可 |
| 症状3 会話が終わらない（B3/B4 症状レベル） | **部分解消** — 終了までのコード経路は全リンク接続完了。残るは監査原因5（CG01 の Dad/Amata 向け GOODBYE INFO の CTDA 通過）がデータ依存でコードからは確定できない点 |
| 症状1 真っ黒（B6 症状レベル） | **残存** — 恒久黒化の構造経路（フェード項×IMAD 最終キー無期限保持）は現行コードにそのまま残る。実際に発火するかは実機でのみ判定可 |
| DELTA 9単位 | 維持 6 / 変化あり 3（いずれも悪化ではない）/ 悪化・新規 0 |

---

## 1. 症状2: 顔が前にぐるぐる回る（監査12節 / スコアカード B5）

### B5 判定基準への回答

基準: 「補正が『現在の頭回転への乗算書き戻し』でなくなっている」→ **満たす**。厳密には乗算の形自体は残るが、乗算先の `head.world_rotation` が「前フレーム補正込みの現在値」ではなくなったため、蓄積の入力が断たれた。

### 現行コードの検証（`crates/fo3_engine/src/look_at.rs: apply_head_tracking`、L152–245）

監査が確定させた蓄積ループは「(3) 読み取る頭ワールド回転に前フレーム補正 `q` が含まれる → (5) その現在値へ `delta` を乗算して書き戻す」という読み→乗算の閉路だった。現行コードは読みの直前でこの閉路を切っている:

1. **読み取り前の上書き除去（新設）**: `look_at.rs:160` — 関数冒頭で `actor.anim_pose.overrides.remove("Bip01 Head")` を実行してから `camera_node_pose(..., "Bip01 Head")`（L162–170）で頭ワールド回転を読む。コメント L156–159 が症状#2 の蓄積防止を明記。除去後に読む `head.world_rotation` は、そのフレームのクリップ／バインドポーズ由来の値であり、前フレームの補正を含まない。
2. **書き戻し先は除去済みポーズ基準**: `look_at.rs:236–238` — `desired_world = Mat3::from_quat(delta) * head.world_rotation`（上記1のクリーンな値）、`local = neck.world_rotation.inverse() * desired_world` を `post_head_override` と `anim_pose.overrides["Bip01 Head"]` へ設定（L240–245）。次フレームでは `fo3_render/src/scene/actor.rs:167`（監査スナップショットからバイト同一、本再検証で diff 空を確認）が `post_head_override` を再投入するが、その直後に呼ばれる `apply_head_tracking` が再び L160 で除去してから読むため、`q_N` は `q_{N-1}` に依存しない。**フィードバックは構造的に消えた（冪等な絶対設定になった）**。
3. **失敗経路の後始末も追加**: 頭／首ボーンが引けない場合に `actor.post_head_override = None` を設定してから return する（L168, L177。監査時点には無かった）。
4. 呼び出し側 `crates/fo3_engine/src/update_actors.rs` は監査スナップショットから不変（changed-files に無し）。

### 残る留保（コード確認の範囲外）

- 誤差の基準は依然として体の正面ベクトル `f = actor.world_transform.rotation * Vec3::Y`（`look_at.rs:196`）であり、頭の実方向ではない。蓄積はしないが、補正量は毎フレーム「体基準の固定オフセット」として再計算される。原典の目標参照方式（12節正典側）と見た目が一致するか、頭が目標へ正しく向くかはコードだけでは決まらない。
- yaw/pitch が共に `1e-4` 未満の早期 return（L215–217）と目標近接時の return（L186–188）は `post_head_override` を消さないため、直前の補正が定数として残り続ける（回転はしない。蓄積ではない）。
- 頭チャンネルを持つクリップ再生中は上書きが効かない旨のモジュール冒頭の台帳注記（L13–20）は不変。

### 判定

- 蓄積フィードバックの構造: **解消（コード確認）**
- 症状の見た目（頭が回り続けないか／正しく話者を向くか）: **実機でのみ判定可**（→ D-2）

---

## 2. 症状3: CG01 Dad / Amata 会話が終わらない（監査13節 / スコアカード B3・B4 症状レベル）

パーサ／収集機構そのものの判定はレーン F1 の担当。ここでは本番会話経路を end-to-end で追い、「プレイヤーが会話を終わらせる選択肢へ実際に到達できるか」だけを判定する。

### 現行経路のトレース

1. **収集（GOODBYE が topics に入る）**: `crates/fo3_esm/src/query.rs: find_npc_dialogue`（L684–）は DIAL の振り分け条件を `dial.is_topic() || dial.edid.eq_ignore_ascii_case("GOODBYE")` に拡張した。GOODBYE DIAL（type=1）は3箇所全てで対象になる: 通常レコードの flush（L722–723）、INFO 収集（L747–748）、サブグループ内 INFO 収集（L798–801）、グループ末尾の flush（L818）。監査原因1の二重除外のうち収集段は解消。
2. **flags（byte2 読み）**: `crates/fo3_esm/src/records/dial.rs: InfoRecord::parse`（L507–513）が `flags = sub.data[2] as u16` とし、`is_goodbye / is_say_once / is_random`（L693–704）が byte2 の bit0/1/2 を読む。監査原因2は解消（詳細判定は F1）。
3. **一覧構築（GOODBYE が TopLevel 復帰先へ入る）**: `crates/fo3_engine/src/action/interact.rs: build_npc_dialog_state`（L231–）は通常 TopLevel（type=0 かつ 0x02）を構築した後（L304–321）、`topics` から EDID `GOODBYE` の DIAL を拾い `build_dialog_choice` の結果に `c.is_goodbye = true` を強制して末尾へ追加する（L324–342）。`set_top_level_choices` で復帰先として登録（L374）。挨拶に TCLT リンクがある場合は初期一覧はリンク先のみだが、応答後の再構築でこの復帰先（GOODBYE 含む）へ戻るため到達可能。
4. **INFO 選択**: `build_dialog_choice`（L1195–）は CTDA 通過 INFO を `pick_dialogue_info`（L1036–）で1件選ぶ。GOODBYE 選択肢が `Some` になるかは「GOODBYE 配下 INFO のうち最低1件が Dad/Amata・当該ステージの CTDA を通るか」にかかる（→ 留保）。
5. **終了遷移**: `crates/fo3_engine/src/ui/dialog.rs: advance_with_vm`（L243–）— Goodbye 選択肢を選ぶと ShowingTopics 分岐で `is_goodbye_pending = true`（L318）、応答表示終了時に `is_closed = true` で `true` を返す（L254–257）。`crates/fo3_game/src/ui/mod.rs`（監査スナップショットからバイト同一、本再検証で diff 空を確認）の `advance_with_vm == true` → `PlayMode::Exploring` が唯一の teardown で、到達可能になった。挨拶自体が Goodbye の場合の早期終了も L381（`interact.rs`、挨拶 INFO の GOODBYE フラグ→ `is_goodbye_pending`）に残る。
6. 本番の会話開始は全て `build_npc_dialog_state` 経由（呼び出し元: `interact.rs:792, 877`、`dialogue_start.rs:71`）で、別経路の構築器は無い。

### 留保 — 監査原因5は未解消のまま（データ依存）

GOODBYE DIAL 配下の INFO は全件 CTDA を持ち（13節実測: 1〜14件/INFO、話者 GetIsID・クエストステージ条件を含む）、CG01 の各ステージ時点で Dad（James）／Amata 向けに通過する GOODBYE INFO が実在するかは、実 ESM に対する条件評価でしか確定できない。本レーンのコード読みでは確定できない。`build_dialog_choice` が `None` を返せば GOODBYE 選択肢は一覧に入らず、その会話は再び終了不能になる。条件評価エンジン自体の既知問題群（他節の担当）もこの通過可否に効く。

### 判定

**部分解消** — 終了までのコード経路は全リンク（収集→flags→一覧→選択→終了遷移→teardown）が接続済みで、構造的な到達不能は解消した。症状としての最終確定は「CG01 実データで Dad/Amata 向け GOODBYE INFO が CTDA を通ること」の確認待ちであり、それは実機（→ D-3）または実データ条件評価でのみ判定できる。

---

## 3. 症状1: 真っ黒画面（監査11節 候補1/B4 / スコアカード B6 症状レベル）

post.rs のコード項目自体の判定はレーン C の担当。ここでは症状レベルで「恒久黒化の経路が閉じたというコード証拠があるか」を述べる。

### 結論: 閉じたというコード証拠は無い。経路は現行コードにそのまま残る

1. **保持規則は不変**: `crates/fo3_render/src/post.rs: ImageSpaceState::update`（L108–133）は経過時間を進めるだけで IMAD を一切除去しない。コメント L110–112 が「`rimod` で外されるまで残り、タイムライン終了後は最終キーの値を保持する」と現行でも明記している。
2. **フェード評価も不変**: `evaluate`（L148–186 相当）は正規化時刻 `u = (elapsed / duration).clamp(0.0, 1.0)` で NAM3 をサンプルし（現行 L173–175）、最終キーがフェード量1（黒）なら恒久的に `p.fade` が黒になる。
3. **同期段も不変**: `crates/fo3_engine/src/update.rs`（現行 L596–625）は VM の `active_imods`（EDID）と `ImageSpaceState.active` を大文字小文字無視で突合し、残ったものだけ保持・不足分を追加する。監査時点（旧 L536–563）の意味論と同一。
4. post.rs の監査後変更は症状と無関係: `contrast_pivot` の配線、RNAM ラジアルブラーのサンプリング追加、H/V ブラーバッファの分離（いずれも本再検証の diff で確認）。フェード項・保持規則・同期のいずれにも触れていない。image_space.rs の変更（天候時刻帯の基礎 IS 解決）もフェード経路とは無関係。

### 判定

- 恒久黒化の構造経路: **残存**（コード確認）
- 実際にどの IMAD が・どの場面で残留して発火するか: **実機でのみ判定可**（監査11節も「実機ログ無しでは特定できない（可能性）」としていた。→ D-1）

---

## 4. スコアカード D: 実機チェックリスト（具体手順）

対象ビルド: NEW スナップショット（HEAD `fc16db6`＋未コミット変更）をビルドした exe を本人の PC で起動し、撮影・解析する（従来の実機検証作法どおり）。

### D-1 症状1 真っ黒画面

- 手順: New Game から開始し、イントロ〜CG00 出産シーンの暗転（フェードアウト→フェードイン）を最後まで通す。暗転が解けるべきタイミング（出産シーンの映像・セリフ進行中）で画面が再表示されるかをスクリーンショットで確認する。あわせてゲームログで、その時点で `active_imods` に残っている IMAD の EDID 一覧を確認する。
- 合格: フェード解除後にシーンが表示され続ける（真っ黒のまま固まらない）。
- 不合格時の切り分け: 黒のまま固まった場合、ログに残留している IMAD がどれか（黒フェード最終キーを持つものか）を特定する。それが「保持規則×rimod 未達」の発火証拠になる。

### D-2 症状2 顔ぐるぐる

- 手順: 会話または注視が発生する場面（例: CG01 誕生日パーティで Dad／Amata と対面、または Look スクリプト対象の NPC）で、NPC の頭を数秒間連続撮影（または短い動画）する。静止した目標に対して頭が回り続けないか、頭が話者の方を向いて止まるかを確認する。
- 合格: 頭は目標方向へ向いて静止する（フレームレート比例の連続回転が無い）。
- 留保: 発生箇所がキャラメイク画面の顔プレビューそのものだった場合は監査12節候補2の範囲外であり、この実機確認で発生箇所も合わせて特定する。

### D-3 症状3 会話が終わらない

- 手順: CG01 誕生日シーンで Dad と会話し、トピック一覧に終了選択肢（GOODBYE 由来の項目）が出るかを確認する。出た場合はそれを選び、会話が閉じて通常モードへ戻るかを確認する。Amata でも同じ確認をする。ステージを進めた前後（挨拶 TCLT リンク経由の初期一覧→応答後の TopLevel 復帰後）でも終了選択肢が残るかを見る。
- 合格: Dad・Amata 両名で終了選択肢が提示され、選択で会話が終了する。
- 不合格時の切り分け: 終了選択肢自体が出ない場合は、本節2の留保（GOODBYE INFO の CTDA が CG01 の当該ステージで通っていない＝監査原因5の発火）が濃厚。その場合は実データ条件評価で GOODBYE 配下 INFO の CTDA を Dad/Amata・当該ステージで全件評価する追加検証が要る。

---

## 5. DELTA 回帰確認: 監査14節の9単位（全4ファイルが監査後に再変更）

監査スナップショット（`pc-local-tree-shaders/`）→ NEW の diff を全4ファイルで取得し、単位ごとに現行コードで再確認した。

| 単位 | 内容 | 監査14節の判定 | 再検証 | 根拠（現行コード） |
|---|---|---|---|---|
| 1-A | 挨拶候補0件で会話を開かない（`?` 伝播） | 原典と同じ（新規・改善） | **維持** | `interact.rs` 現行: `let greeting_info = pick_dialogue_info(&passing_greetings, &mut rng)?;`（L296 付近）が不変。※同関数冒頭に `talked_to_pc` 登録（L239–242）が新規追加されたが本単位の範囲外 |
| 1-B | TopLevel 事前構築＋ `set_top_level_choices` 供給 | 原典と同じ（形） | **変化あり（改善方向）** | 復帰機構の形は不変（現行 `interact.rs: L304–374`）だが、復帰先リストの中身が変わった: GOODBYE DIAL 由来の選択肢（`is_goodbye = true` 強制）が末尾へ追加されるようになった（L324–342）。14節時点で「不変」とされた GOODBYE 除外がこの単位の範囲で解消された |
| 1-C | 挨拶スクリプト登録の無条件化＋ `start_with_vm` 即時実行 | 原典と同じ | **維持** | 現行 `interact.rs: L375–384` — `set_greeting_scripts` 無条件登録、挨拶 GOODBYE フラグ反映、`start_with_vm(&mut game.vm)` の即時実行が全て不変 |
| 2-A | `DialogState::new` の偽「さようなら。」自動付加の撤去 | 原典と同じ（撤去行為・改善） | **維持** | 現行 `dialog.rs: DialogState::new`（L131–152 相当）は自動付加なし。コメント（L128–130 相当）が「偽の『さようなら。』モック選択肢は一切追加しない」を明記したまま |
| 2-B | 新フィールド群＋ `set_top_level_choices` / `start_with_vm` | 原典と同じ（形・新規） | **維持** | 現行 `dialog.rs`: `top_level_choices` / `pending_next_choices` / `consumed_say_once` の各フィールド、`set_top_level_choices`（L157–159）、`start_with_vm`（L162–166）が全て不変 |
| 2-C | `advance_with_vm` の応答後再構築（TCLT 置換／TopLevel 復帰／SayOnce 除外） | 原典と同じ | **変化あり（軽微・本番意味論は不変）** | `advance_with_vm` 本体（現行 L243–345）は監査時点と同一の再構築意味論（goodbye 優先→TCLT 置換／空なら SayOnce 除外つき TopLevel 復帰→空なら終了）。変化は隣接部のみ: VM 無しの便宜ラッパ `advance()`（旧 L236–240）が削除され、呼び出しは `advance_with_vm` へ一本化された |
| 2-D | テストフィクスチャ（明示 Goodbye 選択肢の追加） | 判定対象外（テスト追随・中立） | **変化あり（テストのみ）** | テスト内の `dialog.advance()` 呼び出しが `advance_with_vm(&mut vm)` へ置換された（現行テスト L382–429）。2-C のラッパ削除への追随であり、本番挙動の変更ではない |
| 3-A | update.rs PlayIdle の IDLE 参照フィールド是正（`editor_id` / `model_path`） | 原典と同じ（新規・実装ミス解消） | **維持** | 現行 `update.rs: L479–485` — `idle.editor_id` の `Option` 比較と `idle.model_path.as_deref()?` が不変。※同ファイルには本単位の範囲外の新規追加がある（`world_state` 双方向同期ブロック、`update_detection_and_npc_combat` 呼び出し、`tick_package_idle_timers` 呼び出し）が、PlayIdle 消化経路には触れていない |
| 4-A | ui/mod.rs の Escape / Tab 強制離脱の撤去 | 原典と同じ（撤去行為・改善） | **維持** | `crates/fo3_game/src/ui/mod.rs` は監査スナップショットから**バイト同一**（本再検証で diff 空を確認）。撤去状態そのまま |

### DELTA まとめ

- 維持: 6件（1-A, 1-C, 2-A, 2-B, 3-A, 4-A）
- 変化あり: 3件（1-B = GOODBYE 追加という改善方向の変化、2-C = ラッパ削除のみで本番意味論不変、2-D = テスト追随のみ）
- 悪化・新規（モック／実装ミスの新規混入）: **0件**
- 14節時点で「不変の残件」とされた GOODBYE 経路欠落（13節原因1）は、1-B の変化（＋収集段・flags の是正）により本再検証時点で接続済みになった（症状レベルの判定は本節2のとおり部分解消）。

| 集計 | 件数 |
|---|---|
| 維持 | 6（1-A, 1-C, 2-A, 2-B, 3-A, 4-A） |
| 変化あり（悪化ではない） | 3（1-B, 2-C, 2-D） |
| 悪化・新規 | 0 |
