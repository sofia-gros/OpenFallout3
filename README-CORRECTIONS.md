# README 添削一覧（README.md / README.en.md）

作成: 2026-12-06。オーナー指示「README に嘘が書かれている部分を添削」への対応。
対象: 公開中 README.md（= ~/workspace/openfallout3/README-new.md、2026-12-06 push 済み）と README.en.md（PC クローン A:\Project\openfo3-readme から取得した現行版）。
成果物: 本ファイル（添削一覧）＋ README-fixed.md ＋ README.en-fixed.md（いずれも下書き。push はしない）。

## 進め方（計画）
1. 両 README を節ごとに走査し、事実主張（機能・更新履歴・ロードマップ状態・操作表・テスト数）を全件抽出する。
2. 各主張に TRUE / STALE（かつて正しかったが古い）/ OVERSTATED（部品・単体レベルの成果を「ゲームとして動く機能」として提示）/ FALSE の判定を付け、検証済みの実態と差し替え文案を併記する。
3. 判定の根拠は STEP2-STATUS.md、各 PHASE/P12/OVERSIGHT 記録、および確定済みの検証事実（下記）に限る。
4. 修正下書きは既存の書式・構成（節・表・バッジ配置）を一切変えず、虚偽・古い・過大な文言だけを差し替える。逆コンパイル／リバースエンジニアリングへの言及は入れない。監査の合格／残り件数は載せない（通常テストの件数は載せてよい）。

## 検証済みの実態（判定の物差し）
- 現在起動できるビルドはビューア：全 DLC を含む完全なロードオーダーでワールドが読み込め、歩き回れ、既存セーブの読み込みとバイト一致の書き戻しができる。
- ゲームとして動いていないもの：HUD（照準のみ）、ゲーム内時計（停止したまま）、ドアの鍵・キー判定（鍵付きドア40件は封印状態）、原典のゲームカメラ（ビューアの周回カメラのみ。マウスの左右は反転）、実プレイでのクエスト／会話の流れ。
- 戦闘・VATS・AI・セーブ系は「部品として実装され単体で検証済み」であって、遊べる統合システムではない。
- Phase 12 は完了していない（通しプレイ確認は未実施。プレイ中のセーブ／ロード配線は未接続で、Phase 12 ゲートの前提条件も未達）。
- FaceGen の顔合成は未検証。
- 物理は現代エンジンへの置き換えであり、Havok ランタイムは存在しない（Havok はコリジョンデータの変換のみ）。
- Bink は全35本のデコード検証まで（外部デコーダ経由）。エンジン内再生ではない。
- 統合ツリーのテストは現在 3,028 件合格（バッジの 2,144 / 英語版の 67 は古い）。

## 速報の指摘（第一弾）
1. **ロードマップ Phase 7/8/9/10/11/12 の「完了」が最大の問題**。Phase 12 は未完了、Phase 8 の「GMST実機カメラ」は現行ビルドに存在せず（ビューアカメラのみ）、Phase 7 のインタラクション・Phase 11 のゲームシステムは部品レベル。→ 全て「進行中（部分実装）」等へ差し替え（詳細は下記 C-01〜C-06）。
2. **2026-12-03〜05 の更新履歴3行が過大**。特に 12-04 行「プレイヤー状態・クエスト進行・所持品を保持」は実プレイのセーブが未配線のため虚偽。12-05 行の戦闘・VATS・AI・Pip-Boy も部品レベルの成果を統合済みと読める書き方（詳細 C-07〜C-09）。
3. **操作表の E キー**（ドア/箱の開閉・アイテム拾得・NPC会話・ターミナル）が実態と乖離（詳細 C-10）。
4. **概要の「サブシステムの実装が一通り揃い」**は過大（詳細 C-11）。
5. **テスト数のバッジ・本文が古い**（2,144 / EN 67/67・44/44 → 3,028）（詳細 C-12）。
6. **英語版は 2026-09 時点で止まっている**（12月の履歴行・Phase 11〜13 のロードマップ行・既知の課題節が無い）。虚偽の新規主張は無いが、古さ自体を指摘として記録する（詳細 E-00）。

---

## オーナー指摘項目（2026-12-06 21:19 明示フラグ）

### O-1. Phase 10 変更履歴「実機クエスト垂直スライス」— FALSE（虚偽側として確定）
- 現在の文（README.md 2026-09-13 Phase 10 行）: 「**実機クエスト垂直スライス**: メガトン「Moriarty's Saloon」におけるクエスト進行（コリン・モリアティとの会話・ターミナル・キャビネット解錠と連動したステージ進行）」
- 実態: 現在の起動可能ビルドでは会話は流れず、鍵付きの扉・キャビネットは開かず、クエストは実プレイで進行しない（オーナーの実プレイと監査で確認済み）。実在するのは、スクリプトのステージ進行・イベントディスパッチ等の処理を部品として実装し単体で検証した成果のみ。
- 書き換え案: 「**メガトンでの検証ケース**: 「Moriarty's Saloon」を題材に、スクリプトのステージ進行処理を部品として実装・単体検証（会話・ターミナル操作・キャビネット解錠を含むクエスト進行は、現在の起動可能ビルドでは動作しない）」
- 英語版にも同一主張あり（"Authentic Quest Vertical Slice"）→ 同様に書き換える（E-07）。

### O-2. 同種の「実機で動いた」系主張の洗い出し結果
| 場所 | 現在の文 | 判定 | 対応 |
| :--- | :--- | :--- | :--- |
| README.md ロードマップ Phase 8 | 「GMST実機カメラ（目線124/右肩越しX30/レイキャスト壁抜け防止）」 | FALSE: 現行ビルドのカメラはビューア用（周回＋歩行モード）のみで、原典のゲームカメラは存在しない。マウス左右反転も未修正 | 書き換え（C-03） |
| README.md ロードマップ Phase 10 | 「メガトン実機垂直スライス」 | FALSE（O-1 と同一） | 書き換え（C-05） |
| README.md Phase 9 行 | 「会話ダイアログ & ターミナル実機 UI」 | OVERSTATED: UI 部品とレイアウト描画はあるが、実プレイの会話・ターミナル操作として動いていない | 書き換え（C-13） |
| README.en.md Phase 9 行 | "Dialogue & Terminal In-Game UI" | OVERSTATED（同上） | 書き換え（E-08） |
| README.en.md Phase 9 行 | "Authentic `.fnt` ... parser" | OVERSTATED 寄り: 実在の .fnt 形式のパーサーである点は正しいが "Authentic" の太鼓判は外す | 書き換え（E-08） |
| README.md Phase 9 行 | 「実機 `.fnt` ... パース」 | TRUE: ゲーム実在の .fnt フォーマットを解析する旨で、動作の主張ではない | 残す |
| README.md 既知の課題 #2 | 「Fallout 3 実機システム準拠」 | TRUE: 今後の是正目標としての記述で、現状の動作主張ではない | 残す |
| README.md 2026-12-04 行 | 「実際のセーブデータ」 | TRUE: 実在セーブを使った検証の意。同行の「保持」主張のみ虚偽（C-08） | 残す（「保持」のみ修正） |

---

## 完全主張の一覧表（「完全」「完成」「100%」「full / complete / fully」等・全件検証）

判定: KEEP = 全数検証等の裏付けあり残置 / REWRITE = 裏付けなし・範囲表現へ書き換え / NOTE = 完全主張ではない（念のため記録）。

### 日本語版 README.md

| # | 場所 | 主張 | 裏付け | 判定 | 書き換え案 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| J-01 | 冒頭タグライン | 「完全エミュレート再実装」 | なし（エミュレーションは未完成） | REWRITE | 「Rust でゼロから再実装するオープンソースプロジェクト（開発中）」 |
| J-02 | 概要 | 「完全なロードオーダー読み込み」 | あり: ロードオーダー全レコード 932,168 件 100% の全数検証 | KEEP | — |
| J-03 | 機能 §1 fo3_esm | 「完全デシリアライズ」 | 部分的: パースは全レコード種別対応だが、読み込んだデータを扱う処理系には未実装・検証中のものがある（オーナー例示の書き換え対象） | REWRITE | 「〜レコードのデシリアライズに対応（データ読み込み層。処理系の実装状況はロードマップ参照）」 |
| J-04 | 機能 §1 | 「完全なロードオーダー対応」「全レコード種別のパース」 | あり（J-02 と同じ全数検証） | KEEP | — |
| J-05 | 機能 §1 LVLI | 「末端の具象アイテムまで完全自動解決」 | なし（装備解決は実例検証までで全数検証なし） | REWRITE | 「完全」を外し「末端の具象アイテムまで自動解決」 |
| J-06 | 機能 §1 fo3_nif | 「バイナリブロック完全解析」 | なし（全ブロック種別の完全解析を保証する全数検証なし） | REWRITE | 「バイナリブロック解析」 |
| J-07 | 機能 §4 | 「マルチパーツアクター完全合成」 | なし。README 自身の既知の課題 #3（FaceGen 未検証）・#2（目のメッシュ再消失）と矛盾（オーナー例示） | REWRITE | 「マルチパーツアクター合成」 |
| J-08 | 履歴 2026-12-03 行タイトル | 「データ基盤の完成」 | 部分的: パース層は全数検証済みだが、同行に未完のスクリプト実行系を含む | REWRITE | 「データ基盤: 完全ロードオーダー & スクリプト実行基盤」 |
| J-09 | 履歴 2026-12-03 行 | 「全レコード種別のパース完了」 | あり（全数検証） | KEEP | —（「完了」は残置可。行タイトル側のみ修正） |
| J-10 | 履歴 2026-12-03 行 | 「条件式（CTDA）の全関数対応」 | なし: 条件関数の全対応は未完（対応範囲の拡大中） | REWRITE | 「条件式（CTDA）評価エンジン（対応関数は実装・検証中）」 |
| J-11 | 履歴 2026-09-12 6-D 行 | 「GPU スキニングへ完全移行」 | あり: レンダラー自身のパイプライン置き換えの記述で、当時の実装・検証で裏付け | KEEP | — |
| J-12 | 履歴 2026-09-12 装備行タイトル | 「装備品解決エンジンの完成」「アクタービジュアル完全修正」 | なし（「完成」「完全」とも全数裏付けなし） | REWRITE | 「装備品解決エンジン & アクタービジュアル修正」 |
| J-13 | 履歴 2026-09-12 装備行 | 「装備欠損を完全解決」 | なし（実例検証のみ） | REWRITE | 「装備欠損を解決」 |
| J-14 | 履歴 2026-09-12 装備行 | 「バインドポーズ関節長を100%維持」 | あり: 機構の性質として、移動キー非保持ボーンの並進量をそのまま保持する設計であり、検証済み | KEEP | — |
| J-15 | 履歴 2026-09-07 6-A 行 | 「〜の完全解析と CPU スキニング」 | なし（J-06 と同じ） | REWRITE | 「〜の解析と CPU スキニング」 |
| J-16 | 実行方法コメント | 「住民を完全描画」 | なし。既知の課題（目のメッシュ等）と矛盾 | REWRITE | 「住民を描画」 |
| J-17 | 実行方法 §3 見出し・コメント | 「フルアクター全身結合」「指が完全連動」 | 部分的: 全身結合自体は動作するが「完全連動」の裏付けなし | REWRITE | 「アクター全身結合」「指が連動」 |
| J-18 | 操作表 マウスホイール | 「一人称シームレス遷移」 | NOTE: ビューア自身のズーム挙動の表現で、完全性の主張ではない | KEEP | — |
| J-19 | ロードマップ Phase 2 概要 | 「マテリアル完全解析」 | なし（J-06 と同じ） | REWRITE | 「マテリアル解析」 |
| J-20 | ロードマップ Phase 8 概要 | 「一人称腕/三人称全身シームレス切替」 | なし: 切替自体はビューア機能としてあるが、同行の GMST 実機カメラ主張（FALSE）と一体 | REWRITE | C-03 の書き換えに含める |
| J-21 | ロードマップ Phase 1〜6-D 状態 | 「完了」 | あり（各フェーズの範囲＝データ／ビューア基盤の実装と検証は完了し、現行ビルドで動作） | KEEP | —（Phase 7 以降は別扱い、C-01〜C-06） |

### 英語版 README.en.md

| # | 場所 | 主張 | 裏付け | 判定 | 書き換え案 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| E-01 | 冒頭タグライン | "faithful emulation" | なし | REWRITE | "An open-source re-implementation of the Fallout 3 (Gamebryo 2.6) engine from scratch in Rust (in development)" |
| E-02 | Overview | "reconstructs the entire rendering pipeline" | なし（"entire" の裏付けなし。天候・空の描画等に未完あり） | REWRITE | "reconstructs the rendering pipeline" |
| E-03 | Features §1 fo3_esm | "Complete deserialization" | 部分的（J-03 と同じ） | REWRITE | "deserialization for ... records (data layer; the systems consuming the data are implemented per subsystem — see Roadmap)" |
| E-04 | Features §1 fo3_nif | "Complete parser" | なし（J-06 と同じ） | REWRITE | "Parser" |
| E-05 | Features §3 | "Full support for nested compound shapes" | なし（"Full" の全数裏付けなし） | REWRITE | "Support for nested compound shapes" |
| E-06 | Features §4 | "Full Multi-Part Actor Assembly" | なし（J-07 と同じ。英語版に既知の課題節は無いが実態は同じ） | REWRITE | "Multi-Part Actor Assembly" |
| E-07 | Features §4 | "under full helmets" | NOTE: 兜の形状種別の表現で完全主張ではない | KEEP | — |
| E-08 | Changelog Phase 10 行 | "Authentic Quest Vertical Slice" | なし。FALSE（O-1 と同一、オーナー明示フラグ） | REWRITE | E-07 参照（検証ケース＋部品実装の範囲表現） |
| E-09 | Changelog 2026-09-12 行タイトル | "Full Equipment Resolution Engine" | なし | REWRITE | "Equipment Resolution Engine" |
| E-10 | Changelog 2026-09-12 行 | "fixing all missing equipment" | なし（実例検証のみ） | REWRITE | "fixing missing equipment" |
| E-11 | Changelog 2026-09-07 行 | "Complete parsers" | なし（J-15 と同じ） | REWRITE | "Parsers" |
| E-12 | Viewer Usage コメント | "fully assembled security officers" / "fully linked" | なし | REWRITE | "assembled" / "linked" |
| E-13 | Viewer Usage §3 見出し | "Full Actor Assembly & Animation" | 部分的（J-17 と同じ） | REWRITE | "Actor Assembly & Animation" |
| E-14 | Controls マウスホイール | "seamless first-person transition" | NOTE（J-18 と同じ） | KEEP | — |
| E-15 | Roadmap Phase 1〜6-D 状態 | "Complete" | あり（J-21 と同じ範囲） | KEEP | —（Phase 7 以降は E-16〜） |
| E-16 | Roadmap Phase 7/8/9 状態 | "Complete" | なし（実態は部分実装・未接続） | REWRITE | "In Progress" / "In Progress (Partial)"（E-13〜E-15 参照） |

---

## 添削一覧（日本語版 README.md）

| # | 場所 | 現在の文（短縮引用） | 判定 | 実態 | 差し替え文案 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| C-01 | ロードマップ Phase 7 | 状態「**完了**」 | FALSE | ドア開閉は一部のみ。鍵付きドア40件は開かず、解錠・アイテム拾得・インベントリはゲームとして未接続 | 状態「**進行中（部分実装）**」。概要: 「クロスヘア物理レイキャスト（壁遮蔽判定）、一部ドアの開閉アニメーション、コンテナ蓋分離、アイテム拾得 & インベントリの部品実装（鍵・解錠判定は未対応）」 |
| C-02 | ロードマップ Phase 12 | 状態「**完了**」、概要に「Bink ムービー再生」 | FALSE | Phase 12 は未完了（通しプレイ確認は未実施、プレイ中セーブ/ロード未配線がゲート前提として残る）。Bink はデコード検証のみ | 状態「**進行中**」。概要: 「セーブデータ読み書き、会話音声 & リップシンク、Bink ムービーのデコード検証、天候・イメージスペース効果」 |
| C-03 | ロードマップ Phase 8 | 状態「**完了**」、「GMST実機カメラ（目線124/右肩越しX30/…）」 | FALSE | 原典のゲームカメラは現行ビルドに無い。あるのはビューア用カメラ（周回/歩行、一人称/三人称切替）。マウス左右反転の既知の問題あり | 状態「**進行中**」。概要: 「プレイヤーアクター組み立て、一人称/三人称視点の切替（ビューア実装。原典のゲームカメラは実装中）、KF駆動ロコモーションステートマシン（Walk/Run/Jump）」 |
| C-04 | ロードマップ Phase 11 | 状態「**完了**」 | OVERSTATED | 戦闘・VATS・AI・キャラクター・Pip-Boy は部品として実装・単体検証済みで、遊べる統合システムではない | 状態「**進行中（部分実装）**」（概要は範囲の列挙として残す） |
| C-05 | ロードマップ Phase 10 | 状態「**完了**」、「メガトン実機垂直スライス」 | FALSE | O-1 と同一 | 状態「**進行中（部分実装）**」。概要の末尾を「メガトン検証ケース（部品レベル）」へ |
| C-06 | ロードマップ Phase 9 | 状態「**完了**」 | OVERSTATED | 会話・ターミナル・UI は部品レベル。実プレイの会話フローは動いていない | 状態「**進行中（部分実装）**」 |
| C-07 | 履歴 2026-12-05 行 | タイトル「ゲームシステム統合」、戦闘/VATS/AI/Pip-Boy の各 bullet | OVERSTATED | いずれも部品の実装と差分・単体検証の成果。「統合」はされていない | タイトル「ゲームシステム部品の実装と検証」。各 bullet に「部品として実装し、差分検証を通過（実プレイへの統合は実装中）」の範囲表現を付す（下書き参照） |
| C-08 | 履歴 2026-12-04 行（セーブ/メディア） | 「書き戻して再度読み込める往復処理を実装。プレイヤー状態・クエスト進行・所持品を保持」「会話音声の再生と .lip の同期」「ムービーのデコード・再生」 | FALSE / OVERSTATED | 往復処理（読み込み＋バイト一致書き戻し）は実在。ただし「保持」はプレイ中セーブが動く含みで虚偽。音声はデータ読み込み・解析まで。Bink は全35本のデコード検証（外部デコーダ経由）でエンジン内再生ではない | 「実際のセーブデータを読み込み、バイト一致で書き戻せる往復処理を実装（プレイ中のセーブ/ロード操作への接続は実装中）」「`INFO` 会話音声データと `.lip` リップシンクデータの読み込み・解析（実プレイでの会話再生は実装中）」「Bink 形式ムービー全35本のデコード検証（外部デコーダ経由。エンジン内再生は実装中）」 |
| C-09 | 履歴 2026-12-04 行（環境） | 「天候システム: WTHR 天候定義に基づく空・雲・霧・降水の遷移」 | OVERSTATED | 天候データによる空・霧・色調の表現はあるが、ゲーム内時計が止まっているため時間経過による遷移は起きない | 「天候表現: `WTHR` 天候定義に基づく空・雲・霧・降水の表現（時間経過による遷移はゲーム内時計の実装待ち）」 |
| C-10 | 操作表 E / T | E「ドア遷移、ドア/箱の開閉、アイテム拾得、NPC会話、ターミナルアクセス」、T「会話終了 / ターミナル画面戻る・ログアウト」 | OVERSTATED | 動くのはドア遷移など一部のみ。鍵付きドアは開かず、会話・ターミナル操作・アイテム拾得はゲームとして未接続 | E「インタラクト（ドア遷移など一部のみ。鍵付きドアの開閉、アイテム拾得、NPC 会話、ターミナル操作は実装中）」。T「ターミナル画面の戻る操作（会話・ターミナル UI は実装中）」 |
| C-11 | 概要 第2段落 | 「Havok 物理演算」「サブシステムの実装が一通り揃い」 | OVERSTATED | Havok ランタイムは無く、物理は現代エンジン＋Havok コリジョンデータ変換。ゲームシステム群は部品段階で「一通り揃った」とは言えない | 「Havok コリジョンデータの変換と物理演算」に修正し、後半を「本体と全 DLC を含む完全なロードオーダー読み込みとワールドの描画・歩行は動作しています。スクリプト VM、戦闘・VATS、AI、セーブ/ロード等のゲームシステムは部品として実装・検証が進んでおり、ゲームとして統合する作業と、エンジン全体の挙動の精度向上を継続しています。」へ |
| C-12 | バッジ & ビルド節 | 「Tests-2144 Passing」「全単体テストの実行 (2,144 件合格)」 | STALE | 統合ツリーの現行テストは 3,028 件合格 | 「Tests-3028 Passing」「(3,028 件合格)」 |
| C-13 | 履歴 Phase 9 行 | 「会話ダイアログ & ターミナル実機 UI … Result Script 即時連動」 | OVERSTATED | O-2 参照 | 「会話ダイアログ & ターミナル UI（部品）: …レイアウトとフォントレンダリングを部品として実装（実プレイでの会話・ターミナル操作への接続は実装中）」 |
| C-14 | 履歴 Phase 10 行 | 「Eキー操作と連動した OnActivate 優先実行」「実機クエスト垂直スライス」 | FALSE | O-1 参照 | O-1 の書き換え案どおり（下書き参照） |
| C-15 | 既知の課題 | 節自体は正しいが、最大の未完（鍵付きドア・HUD・ゲーム内時計・ゲームカメラ）が載っておらず、他節の主張と矛盾して見える | 追加 | — | 項目を追加: 「5. **鍵付きドア**: 鍵・ピッキング判定が未実装のため、鍵付きドア（40件）は現在開きません。6. **HUD とゲーム内時計**: HUD は照準のみで、ゲーム内時計は停止したままです。7. **ゲームカメラ**: 現在のカメラはビューア用です（原典のゲームカメラは実装中）。マウス視点の左右が反転する既知の問題があります。」 |

## 添削一覧（英語版 README.en.md）

| # | 場所 | 現在の文（短縮引用） | 判定 | 実態 | 差し替え文案 |
| :--- | :--- | :--- | :--- | :--- | :--- |
| E-00 | 全体 | 2026-09 時点で更新が止まっている（12月の履歴行、Phase 11〜13 のロードマップ行、既知の課題節が無い） | STALE（欠落） | 虚偽の新規主張は無いが、現行状態を反映していない | 構成維持の原則により本下書きでは行・節を追加しない。公開時に日本語版と同期するかは別途判断（推奨: 同期） |
| E-01 | バッジ & ビルド節 | "Tests-67/67 Passing" / "Run All Unit Tests (44/44 passing)" | STALE | 現行は 3,028 件合格 | "Tests-3028 Passing" / "(3,028 passing)" |
| E-02 | Overview | "Havok physics" | OVERSTATED | Havok ランタイムは無い | "Havok collision-data translation with a modern physics engine"（完全主張表 E-02 の "entire" 修正と併記） |
| E-03 | Features §4 | "CPU bone skinning" | STALE | Phase 6-D で GPU スキニングへ移行済み（自らの履歴行と矛盾） | "Vertex weight deformation evaluated on the GPU (see Phase 6-D), bind-pose inverse transforms, and auto-culling of dismemberment gore caps" |
| E-04 | Features §3 見出し周辺 | "Havok Collision Translation" 等 | TRUE | コリジョンデータ変換の記述として正しい | 残す |
| E-05 | Roadmap Phase 7 | Status "Complete" | FALSE | C-01 と同じ | "In Progress (Partial)"、概要に "(as parts; lock/key checks not yet supported)" の範囲表現 |
| E-06 | Roadmap Phase 8 | Status "Complete"、"GMST camera (eye height 124, ...)" | FALSE | C-03 と同じ | "In Progress"、概要: "Player actor assembly, first/third-person view toggle (viewer implementation; the original game camera is in progress), KF locomotion state machine (Walk/Run/Jump)" |
| E-07 | Changelog Phase 10 行 / Roadmap Phase 10 | "Authentic Quest Vertical Slice"、"Prioritized OnActivate triggers on E-key interaction"、Status "In Progress (Planning Complete)" | FALSE / OVERSTATED | O-1 と同じ。部品は計画段階を超えて実装済みだが実プレイでは動かない | 行 bullet: "**Megaton Test Case**: Script stage progression for the 'Moriarty's Saloon' scenario, implemented as parts and unit-verified (dialogue, terminal use, cabinet picking, and quest progression do not run in the current playable build)"。ディスパッチ bullet は部品の範囲表現へ。Roadmap 状態 "In Progress (Partial implementation)"、概要末尾 "Megaton test case (parts-level)" |
| E-08 | Changelog Phase 9 行 | "Dialogue & Terminal In-Game UI ... immediate Result Script triggers"、"Authentic .fnt" | OVERSTATED | C-13 と同じ | "**Dialogue & Terminal UI (parts)**: `dialog_menu.xml` / `terminal_menu.xml` compliant layout and real-time font rendering, implemented as components (not yet wired into playable dialogue/terminal interaction)"。"Authentic" を外し "Parser for the game's `.fnt` font format (following OpenMW `fontloader.cpp`)" |
| E-09 | Roadmap Phase 9 | Status "Complete" | OVERSTATED | C-06 と同じ | "In Progress (Partial)" |
| E-10 | Controls E / T | E "Interact (Door transition, door/container open/close, item pickup, NPC talk, terminal access)"、T "Exit dialogue / Back or logout in terminal menu" | OVERSTATED | C-10 と同じ | E "Interact (door transitions and a few others only; locked doors, item pickup, NPC dialogue, and terminal use are in progress)"。T "Back in terminal screens (dialogue/terminal UI in progress)" |
| E-11 | Workspace 構成 tree | "Reverse-engineered binary specifications & Gamebryo notes" | 要修正（表記ルール） | 公開文面にリバースエンジニアリングへの言及を入れない方針 | "Binary format specifications & Gamebryo design notes" |
| E-12 | Features §2 | "volumetric fog" | OVERSTATED 寄り | 実装は環境フォグであり体積フォグではない | "environmental fog" |

## 残置と判定した主な主張（参考）
- ロードオーダー／全レコード種別のパース（全数検証 932,168 件）: KEEP（J-02/J-04/J-09）。
- BSA アーカイブ読み込み: 全数検証 159,155/159,155 の裏付けがあり、現行文面（ハッシュ検索・zlib 解凍）もその範囲内: KEEP。
- スクリプト解釈エンジン: 全スクリプトでの差分検証を通過した部品であり、C-07/C-14 の書き換えではその範囲で明記した。
- 描画・地形・ライティング・シャドウ・アクター合成（ビューアで実際に見える範囲）: 実プレイで確認済みの範囲として KEEP（完全主張の語のみ除去）。
- Phase 1〜6-D の「完了」: 各フェーズの範囲（データ／ビューア基盤）についての完了として KEEP（J-21/E-15）。

