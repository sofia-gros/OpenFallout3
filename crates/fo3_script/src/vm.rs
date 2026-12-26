//! # スクリプト仮想マシン (VM) カーネル
//!
//! Fallout 3 実機アセットのスクリプト (`SCPT`) および会話・ターミナルの Result Script を決定論的に実行する。
//! 参照元: `references/bevyout/docs/plans/M7_SCRIPTING_ARCHITECTURE_ROADMAP.md`

use crate::quest::QuestManager;
use fo3_esm::{EsmMasterContext, FormId, ScptRecord};
use std::collections::{HashMap, HashSet};

/// スクリプト実行時エラー。
#[derive(Debug, Clone, PartialEq)]
pub enum ScriptError {
    UnknownCommand(String),
    ParseError(String),
    InvalidArguments(String),
}

impl std::fmt::Display for ScriptError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScriptError::UnknownCommand(cmd) => write!(f, "Unknown command or variable: {}", cmd),
            ScriptError::ParseError(msg) => write!(f, "Parse error: {}", msg),
            ScriptError::InvalidArguments(msg) => {
                write!(f, "Invalid arguments for function: {}", msg)
            }
        }
    }
}

impl std::error::Error for ScriptError {}

/// プレイヤー操作の有効/無効フラグ (Gamebryo / GECK DisablePlayerControls 仕様)
/// 参照元: GECK Wiki `DisablePlayerControls`, `EnablePlayerControls`
///
/// `DisablePlayerControls` / `EnablePlayerControls` の引数順は
/// 第1引数から順に Movement, Pipboy, Fighting, POV, Looking, Sneaking, Menu。
/// 根拠は `Fallout3.esm` 実スクリプトの開発者コメント:
/// - CG01 ステージ Result Script: `EnablePlayerControls 0 0 0 0 1 ; enable looking`
///   (第5引数 = Looking)、`DisablePlayerControls 1 1 1 1 0 0 1 ; disable everything but looking`
/// - CG02 ステージ Result Script: `EnablePlayerControls 1 1 1 1 1 ; everything available`
/// - MQ05 系スクリプト: `DisablePlayerControls 0 0 1` は戦闘のみ無効化の文脈で使用
///   (第3引数 = Fighting)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerControlFlags {
    /// 移動操作 (WASD / スティック) — 第1引数 Movement
    pub movement: bool,
    /// 視点回転操作 (マウス移動 / 右スティック) — 第5引数 Looking
    pub looking: bool,
    /// Pip-Boy 開閉 — 第2引数 Pipboy
    pub pipboy: bool,
    /// 攻撃・武器構え・戦闘 — 第3引数 Fighting
    pub fight: bool,
    /// 1人称/3人称 視点切り替え (マウスホイール等) — 第4引数 POV
    pub pov: bool,
    /// しゃがみ (スニーク) 操作 — 第6引数 Sneaking
    pub sneaking: bool,
    /// メニュー操作 — 第7引数 Menu
    pub menu: bool,
    /// バニティモード (放置時の自動カメラ回転) の可否。
    /// `DisablePlayerControls` のカテゴリではなく `DisableVanityMode` /
    /// `EnableVanityMode` 専用のフラグ (GECK Wiki `DisableVanityMode`)。
    pub cam_switch: bool,
}

impl Default for PlayerControlFlags {
    fn default() -> Self {
        Self {
            movement: true,
            looking: true,
            pipboy: true,
            fight: true,
            pov: true,
            sneaking: true,
            menu: true,
            cam_switch: true,
        }
    }
}

impl PlayerControlFlags {
    /// `DisablePlayerControls` の全カテゴリ (バニティモードを除く) が
    /// 有効かどうか。`GetPlayerControlsDisabled` とチャージェン中の
    /// 固定カメラ条件が参照する全体可否はこの値で決まる。
    pub fn all_categories_enabled(&self) -> bool {
        self.movement
            && self.pipboy
            && self.fight
            && self.pov
            && self.looking
            && self.sneaking
            && self.menu
    }
}

/// VM 側の錠データ (ESM `XLOC` の写し)。原典のロックエクストラ
/// (fo3_gamebryo_core::extra_data::LockData) のうち、スクリプト可視な
/// レベルと鍵を保持する。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VmLockData {
    /// 錠レベル (XLOC 先頭バイト。そのまま GetLockLevel の戻り値になる)
    pub level: u8,
    /// 解錠に必要な鍵アイテム FormID (XLOC、無い場合は None)
    pub key: Option<FormId>,
    /// XLOC フラグ (生値保持)
    pub flags: u32,
}

/// VM 側のマップマーカー静的情報 (REFR の XMRK 配置の写し)。
/// セルロード時にエンジンが登録する (錠データ `lock_data` と同じ
/// 「エンジンが登録しスクリプト層が保持する」形)。原典ではマーカーは
/// 配置参照そのもので、ShowMap (ScriptFunction テーブル idx 85) は
/// その表示状態を立てる。表示名は REFR の FULL、初期表示は FNAM
/// フラグ (bit0 = Visible / bit1 = Can Travel To) が決めるが、
/// `fo3_esm::RefrRecord` は FULL / FNAM をまだ抽出していないため、
/// 本ポートの表示名は当面 EDID を使う (シーム: TEXTPATH-BURNDOWN1)。
#[derive(Clone, Debug, PartialEq)]
pub struct VmMapMarker {
    /// 表示名 (当面は REFR の EDID。FULL 抽出後に差し替える)
    pub name: String,
    /// ワールド空間位置 (X, Y, Z)
    pub position: [f32; 3],
    /// マーカー種別 (TNAM 先頭バイト。アイコン選択用)
    pub marker_type: Option<u16>,
    /// 所属セル FormID
    pub cell_id: FormId,
    /// 室内セルのマーカーか (ファストトラベル可否の判定に使う)
    pub is_interior: bool,
}

/// Pip-Boy ワールドマップへ渡すマーカー 1 行分のデータ。
/// 表示側 (fo3_game) はこの形だけを読む。
#[derive(Clone, Debug, PartialEq)]
pub struct VmMapMarkerRow {
    /// 表示名
    pub name: String,
    /// ワールド平面座標 (X, Y)
    pub position: [f32; 2],
    /// 発見済み (徒歩で到達した) か
    pub discovered: bool,
    /// ファストトラベル可能か (発見済みかつ屋外マーカー)
    pub can_fast_travel: bool,
}

/// スクリプト実行コンテキストおよび永続化ステートマシン。
/// プレイヤーの年齢状態変更リクエスト (SetPCYoung / SetPCToddler / AgeRace)。
///
/// 原典の各ハンドラはプレイヤーシングルトンへ即時に作用する
/// (SetPCYoung: FUN_0052f5a0、SetPCToddler: FUN_0052f600、
/// AgeRace 本体: FUN_0052f3b0)。本ポートでは VM が要求を記録し、
/// エンジン側の消費者 (fo3_engine::player_age) がフレーム更新で適用する
/// 既存のリクエストキュー方式 (script_package_requests 等) に揃える。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerAgeRequest {
    /// SetPCYoung (引数 != 0 で true): 若年フラグの設定
    SetYoung(bool),
    /// SetPCToddler (引数 != 0 で true): 幼児フラグの設定
    SetToddler(bool),
    /// AgeRace (引数 = 段数。正で年長方向、負で年少方向へ種族連鎖を辿る)
    AgeRace(i32),
}

/// PlaceAtMe (idx 37) / PlaceLeveledActorAtMe (idx 465) のスポーン要求。
/// 原典の各ハンドラは参照を即時生成してその FormID を返す
/// (PlaceAtMe 本体 FUN_0053ca20、PlaceLeveledActorAtMe 本体
/// FUN_0052ec90)。本ポートでは VM が新規参照 ID を割り当てて要求を
/// 記録し、実体化はエンジン側の配置生成経路 (S19-9 の非 NPC 物質化と
/// 同じ受け皿) が担う。ID は原典の実行時生成参照と同じ
/// 0xFF000000 台から連番で割り当てる。
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnRequest {
    /// 配置基準の参照 (コマンドの subject)
    pub subject: FormId,
    /// 生成するベースフォーム (leveled の場合は leveled リスト側)
    pub base_form: FormId,
    /// 生成数 (PlaceAtMe の Count。既定 1)
    pub count: u32,
    /// subject からの距離 (PlaceAtMe の Distance。既定 0)
    pub distance: i32,
    /// 配置方向 (PlaceAtMe の Direction。既定 0)
    pub direction: i32,
    /// PlaceLeveledActorAtMe 経由か
    pub leveled: bool,
    /// レベル修飾 (PlaceLeveledActorAtMe の LevelModifier)
    pub level_modifier: i32,
    /// 強制ゾーン (PlaceLeveledActorAtMe の ForcedZone、任意)
    pub forced_zone: Option<FormId>,
    /// VM が割り当てた新規参照 ID (コマンドの戻り値)
    pub new_ref: FormId,
}

/// SendAssaultAlarm (idx 95) の襲撃警報イベント。
/// 原典本体 FUN_0052f120 は subject (被害側アクター) がプレイヤー
/// (引数 Actor 指定時はそのアクター) の襲撃を通報し、Faction 引数が
/// あればその派閥の警備アクターが警報を受ける。本 VM ではイベントを
/// 記録し、警報の伝播と AI 反応はエンジン側が担う。
#[derive(Clone, Debug, PartialEq)]
pub struct AssaultAlarmEvent {
    /// 通報者 (コマンドの subject)
    pub reporter: FormId,
    /// 襲撃者 (引数 Actor。省略時はプレイヤー)
    pub assaulter: Option<FormId>,
    /// 警報先の派閥 (引数 Faction、任意)
    pub faction: Option<FormId>,
}

/// UseWeapon (idx 412) の武器使用要求。
/// 原典本体 FUN_0052d950 の引数順と既定値 (CrouchToReload /
/// HoldFire の省略時 1、AlwaysHit / DoNoDamage の省略時 0) を保持する。
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponUseRequest {
    /// 使用者 (コマンドの subject)
    pub subject: FormId,
    /// 武器フォーム
    pub weapon: FormId,
    /// 位置参照 (Location。FormId(0) は無し)
    pub location: FormId,
    /// 標的参照 (Target。FormId(0) は無し)
    pub target: FormId,
    /// 攻撃回数 (NumAttacks)
    pub num_attacks: i32,
    /// CrouchToReload
    pub crouch_to_reload: bool,
    /// HoldFire
    pub hold_fire: bool,
    /// AlwaysHit
    pub always_hit: bool,
    /// DoNoDamage
    pub do_no_damage: bool,
    /// 標的位置参照 (TargetLocation。FormId(0) は無し)
    pub target_location: FormId,
}

/// RaceSexMenu の確定が書き込むプレイヤーの容姿一式。
/// 原典では編集対象 NPC の格納値そのもので、複写範囲は
/// TESNPC::FUN_005579a0 と同じ (頭部パーツ列・髪・髪の長さ・
/// 目・髪色・FaceGen データ一式)。FaceGen は種族基礎からの
/// 差分 (NPC 格納値の意味論そのまま)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlayerFaceData {
    /// 髪 (HAIR FormID、NPC+0x198 の HNAM)。
    pub hair: Option<FormId>,
    /// 顔の髪 (HAIR FormID、リスト 7 の選択)。
    pub facial_hair: Option<FormId>,
    /// 髪の長さ (NPC+0x19C の LNAM)。
    pub hair_length: Option<f32>,
    /// 目 (EYES FormID、NPC+0x1A0 の ENAM)。
    pub eyes: Option<FormId>,
    /// 髪色 (NPC+0x1B8 の HCLR、RGB)。
    pub hair_color: [u8; 3],
    /// 頭部パーツ列 (PNAM)。
    pub head_parts: Vec<FormId>,
    /// FGGS 差分 (50 件)。
    pub fg_geometry_symmetric: Vec<f32>,
    /// FGGA 差分 (30 件)。
    pub fg_geometry_asymmetric: Vec<f32>,
    /// FGTS 差分 (50 件)。
    pub fg_texture_symmetric: Vec<f32>,
}

pub struct ScriptVm {
    /// グローバル変数 (`GLOB`) マップ (EDID -> f32)
    pub globals: HashMap<String, f32>,
    /// クエストステージマップ (QuestFormID -> Stage) [互換用]
    pub quest_stages: HashMap<FormId, u32>,
    /// クエスト進行状態マネージャー (GetStageDone, 目標管理など)
    pub quest_manager: QuestManager,
    /// EditorID (大文字) -> FormID 逆引きマップ
    pub edid_map: HashMap<String, FormId>,
    /// セル FormID -> EditorID マップ (GetInCell の名前前方一致用)。
    /// 原典 FUN_005100c0 (f3blk_00500000_o2.cpp) は対象セルの名前と
    /// 引数セルの名前を引数側の長さで _strnicmp 比較する。セル名は
    /// EDID であることは実データで確定している (引数セル Vault101
    /// 0x0001E7FC の FULL は "Dummy cell for GetInCell" で前方一致が
    /// 成立せず、EDID "Vault101" が Vault101d 等の前方一致になる)。
    pub cell_edids: HashMap<FormId, String>,
    /// XESP (有効化親) の対応表: 子 FormID -> (親 FormID, 反転するか)。
    /// 原典では XESP を持つ配置の有効状態は親から導出され
    /// (ローダのロード時解決と同一規則: フラグ 0x01 で反転)、
    /// 子自身への Enable / Disable では変わらない。実測根拠:
    /// CG02 の出演者ほぼ全員が CG02DadREF (初期無効) を親に
    /// 持ち、CG01 ステージ 5 の結果の `CG02DadRef.enable` 1 件で
    /// 全員が現れる設計になっている。
    pub xesp_parents: HashMap<FormId, (FormId, bool)>,
    /// 現在実行中のローカル変数テーブル (変数名 -> f32)
    pub locals: HashMap<String, f32>,
    /// プレイヤー所持品マップ (ItemFormID -> Count)
    pub inventory: HashMap<FormId, u32>,
    /// 配置参照別コンテナ所持品ストア (REFR FormID -> Vec<(ItemFormID, Count, Name)>)。
    /// 開閉後も中身を維持し、クイックセーブ／ロードで永続化する。
    pub container_inventories: HashMap<u32, Vec<(FormId, u32, String)>>,
    /// 有効化されたオブジェクト FormID 群
    pub enabled_objects: HashSet<FormId>,
    /// 無効化されたオブジェクト FormID 群
    pub disabled_objects: HashSet<FormId>,
    /// ベース FormID ごとの死亡数 (GetDeadCount 用)。原典では
    /// エンジンがアクターの死亡を数える (対象関数の実測は
    /// opcodes.rs の FN_GET_DEAD_COUNT 参照)。本実装では
    /// OnDeath イベント処理 (event.rs) が refr_base_map 経由で
    /// 加算する (F-22: 従来は誰も加算せず常時 0 だった)。
    pub dead_counts: HashMap<FormId, u32>,
    /// 配置のリンク先参照 (XLKR) 登録表 (GetLinkedRef 用)。
    /// セルセットアップ時にエンジンが登録する (F-23: 従来は
    /// XLKR 自体が未解析で、ポッド → ギアドアの連動が
    /// 成立しなかった)。
    pub linked_refs: HashMap<FormId, FormId>,
    /// スクリプトからの有効化要求 (対象, 発火者)。Activate
    /// (SCDA fn 13 / テキスト経路) が積み、エンジンが毎
    /// フレーム消化する (F-23)。
    pub activation_requests: Vec<(FormId, Option<FormId>)>,
    /// OnActivate ディスパッチ中の対象 (dispatch_activate が
    /// 実行中だけ立てる)。この対象自身への Activate は
    /// 「既定動作の要求」であり、キューの往復ではなく
    /// ディスパッチャの seam 検出 (trigger_default_activate)
    /// へ渡す (F-23 補正: ギアドアの VaultDoorSCRIPT が
    /// 自身を Activate する原典パターン)。
    pub activate_dispatch_target: Option<FormId>,
    /// 常駐配置 (ESM ヘッダーフラグ 0x400) の初期有効状態を
    /// エンジンが種付け済みか。種付けは初回セルセットアップ時に
    /// 一度だけ行い、再入場で実行時の Enable / Disable を
    /// 巻き戻さないためのガード (セル側種付けの初回登録規則と対)。
    pub persistent_refs_seeded: bool,
    /// 解錠されたオブジェクト FormID 群
    pub unlocked_objects: HashSet<FormId>,
    /// 配置参照の錠データ登録表 (REFR FormID -> XLOC 由来の錠情報, Step 13)。
    /// セルロード時にエンジンが登録する。原典では錠は参照のエクストラ
    /// データ (BSExtraDataLock) として存在し、GetLocked / GetLockLevel /
    /// Lock / Unlock はその実体を読む (FUN_0050f380 / FUN_0050f430 /
    /// FUN_00527e70)。
    pub lock_data: HashMap<FormId, VmLockData>,
    /// マップマーカー登録表 (REFR FormID -> 静的情報)。
    /// セルロード時にエンジンが登録する (S-TP-1)。
    pub map_markers: HashMap<FormId, VmMapMarker>,
    /// ShowMap で表示状態になったマーカー FormID 群 (S-TP-1)。
    /// 発見とは別状態で、地図に出るがファストトラベルはできない。
    pub shown_map_markers: HashSet<FormId>,
    /// 発見済みマーカー FormID 群 (徒歩到達で立つ。ShowMap では立たない)。
    pub discovered_map_markers: HashSet<FormId>,
    /// ShowAllMapMarkers (引数 1) で全マーカー表示が有効か。
    pub all_map_markers_shown: bool,
    /// ForceTerminalBack (ScriptFunction テーブル idx 547) の要求回数。
    /// ターミナル側が項目スクリプト実行前後で差分を取り、1 回でも
    /// 増えていれば「戻る」遷移を行う (S-TP-2)。
    pub terminal_back_requests: u32,
    /// ゲーム時計の GLOB 束縛 (Step 13)。原典 GameClock (FUN_006e28b0) が
    /// 保持する 6 つの GLOB へのポインタの対応物。
    pub clock_binding: Option<crate::clock::ClockBinding>,
    /// GameClock の日跨ぎロールオーバーカウンタ (原典 `FUN_006e28b0`; 01節 U-3 是正)。
    pub clock_rollover_count: u32,
    /// 実機 ESM スクリプトレコード群 (FormId -> ScptRecord)
    pub scripts: HashMap<FormId, ScptRecord>,
    pub attached_scripts: HashMap<FormId, FormId>,
    /// 配置参照 FormID からベースオブジェクト FormID への逆引きマップ (REFR/ACHR -> Base)
    pub refr_base_map: HashMap<FormId, FormId>,
    pub pending_var_updates: Vec<(FormId, String, f64)>,
    pub pending_events: Vec<crate::GameEvent>,
    /// Bink ムービー再生リクエストキュー (再生ファイル名)
    pub play_bink_queue: Vec<String>,
    /// 表示メッセージリクエストキュー
    pub show_messages: Vec<String>,
    /// テキスト経路 (AST / execute_statement) でハンドラが無く落ちた
    /// 正典コマンドの記録 (コマンド名 -> 回数)。SCDA 経路の seam 記録と
    /// 同方針で、無言の消失を観測可能にする (TEXTPATH-CENSUS-REPORT)。
    pub dropped_text_commands: HashMap<String, u32>,
    /// アクター別装備中アイテム集合 (EquipItem/UnequipItem/GetEquipped
    /// の VM 内ストア。所持 (inventory) とは独立した状態で、正典
    /// FUN_0053cf40 が変更する装備状態に対応する)。
    pub equipped_items: HashMap<FormId, std::collections::HashSet<FormId>>,
    /// プレイヤー操作の個別フラグ (GECK DisablePlayerControls 仕様)
    pub player_controls: PlayerControlFlags,
    /// プレイヤー操作の有効/無効フラグ (互換用)
    pub player_controls_enabled: bool,
    /// キャラクター作成中フラグ (SetInCharGen)
    pub in_chargen: bool,
    /// 最後に押されたメッセージボタン番号 (GetButtonPressed で取得・消費)
    pub last_button_pressed: std::cell::Cell<Option<i32>>,
    /// 画面エフェクトスタック (ImageSpaceModifier)
    pub active_imods: Vec<String>,
    /// サウンド再生キュー
    pub sound_queue: Vec<String>,
    /// キャラクター作成イベントキュー (GetPlayerName, ShowRaceMenu)
    pub chargen_events: Vec<String>,
    /// テレポート移動リクエストキュー: (Subject FormID (None は player), Target Marker EDID)
    pub teleport_requests: Vec<(Option<FormId>, String)>,
    pub chargen_menu_active: bool,
    /// Pip-Boy メニューが開いているか (殻側の Tab 入力が切り替える)。
    /// 開いている間は `GameState::update_scripts` が MenuMode を
    /// ディスパッチし、ゲーム時計を止める (原典の Pip-Boy 表示中は
    /// ゲーム世界が停止する契約)。表示状態の正本は殻側の
    /// PipBoyState で、本フラグはスクリプト層から見た写し。
    pub pipboy_open: bool,
    /// ポーズメニュー (PauseMenu) が開いているか (殻側の ESC 入力が
    /// 切り替える)。開いている間は `GameState::update_scripts` が
    /// MenuMode をディスパッチし、ゲーム時計を止める (原典では
    /// ポーズ表示中はゲーム世界が停止する契約。`pipboy_open` と
    /// 同じ写しのパターンで、表示状態の正本は殻側の
    /// `PauseMenuState`)。
    pub pause_open: bool,
    pub playgroup_queue: Vec<(FormId, String)>,
    /// 台詞発言リクエストキュー: (Speaker FormID, Topic EDID)
    pub say_queue: Vec<(Option<FormId>, String)>,
    /// say_queue と同じ順序で対応する聞き手 (SayTo の相手)。
    /// Say (相手なし) は None。原典の SayTo (idx 52、
    /// FUN_00534660) は相手を引数に取り、INFO 条件の
    /// run_on=Target はその相手に対して評価される。従来は
    /// 相手がキューへ載らず、音声側は常に対象=プレイヤーで
    /// 評価していたため、相手でゲートされた INFO (例:
    /// CG02IntercomConv の GetIsID Target=Jonas) が選べ
    /// なかった。push は必ず push_say 経由で行い、消費側は
    /// say_queue と同時に drain して対応を保つ。
    pub say_listeners: Vec<Option<FormId>>,
    /// スクリプトパッケージ追加リクエストキュー: (Subject FormID, Package EDID)
    pub script_package_requests: Vec<(Option<FormId>, String)>,
    /// プレイヤー年齢状態変更リクエストキュー (SetPCYoung / SetPCToddler / AgeRace)。
    /// エンジン側の消費者が毎フレーム drain して適用する。
    pub player_age_requests: Vec<PlayerAgeRequest>,
    /// AIパッケージ再評価リクエストキュー: (Subject FormID)
    pub evaluate_package_requests: Vec<Option<FormId>>,
    /// プレイヤーの性別 (true: Female, false: Male)
    pub player_is_female: bool,
    /// プレイヤーの基本種族 (RACE FormID)。`initialize_from_master` が
    /// プレイヤーベース NPC (0x00000007) の種族で初期化し、RaceSexMenu
    /// の確定が書き換える。FormId(0) は未初期化 (マスター未ロード)。
    /// MatchRace の複写元。年齢変種 (実効種族) はエンジン側
    /// (fo3_engine::player_age) が基本種族 + 若年フラグから導く。
    pub player_race: FormId,
    /// MatchRace による種族上書き (対象参照 -> 種族 FormID)。
    /// 原典の MatchRace は対象アクターの種族を即時に書き換える。
    /// 本 VM では上書きを記録するに留め、モデル再構築への適用は
    /// エンジン側消費者の管轄 (シーム S-GUI-4、SEAMS.md)。
    pub actor_race_overrides: HashMap<FormId, FormId>,
    /// MatchFaceGeometry の要求キュー: (対象, 複写元, 顔テンプレート)。
    /// 顔形状の実適用は FaceGen 消費者の管轄 (シーム S-GUI-4)。
    pub face_match_requests: Vec<(FormId, FormId, FormId)>,
    /// プレイヤーのタグスキル (AV インデックス列)。CharGenMenu の
    /// タグページ確定 (SetTagSkills) が書く。タグ効果 (+15) は
    /// fo3_esm::actor_values の派生スキル計算が消費する。
    pub player_tag_skills: Vec<u32>,
    /// プレイヤー種族の変更要求キュー (新しい基本種族 FormID)。
    /// RaceSexMenu の確定が積み、エンジン側のモデル再構築消費者
    /// (Step 17 player_age の管轄) が drain する (シーム S-GUI-4)。
    pub race_change_requests: Vec<FormId>,
    /// RaceSexMenu の確定が書き込むプレイヤーの容姿一式
    /// (髪・顔の髪・目・髪色・FaceGen 差分)。原典では編集対象
    /// NPC 自体へ書き戻される (TESNPC::FUN_005579a0 の複写
    /// 対象と同範囲)。ワールド側プレイヤー構築への適用は
    /// エンジン側消費者の管轄 (シーム S-GUI-4 (a))。
    pub player_face: Option<PlayerFaceData>,
    /// フレームデルタタイム秒 (GetSecondsPassed 評価用)
    pub delta_time: f32,
    /// ステージ Result Script の遅延実行キュー: (QuestFormID, Stage, ScriptSource)
    /// 実機の setstage は同フレームで連鎖せず、次フレームの GameMode ループで処理される。
    /// 参照元: Fallout 3 実機ゲームループ — SetStage の遅延実行仕様
    pub pending_stage_scripts: std::collections::VecDeque<(FormId, u16, String)>,
    /// SCDA: アクター値のインデックスキー保存 (FormID -> AV インデックス -> 値)。
    /// 実機の AV は名前ではなくインデックスで引くため、バイトコード経路はこちらを使う。
    pub actor_values_by_index: HashMap<FormId, HashMap<u16, f64>>,
    /// SCDA: グローバル変数の FormID キー保存 (GLOB FormID -> 値)。
    pub globals_by_id: HashMap<FormId, f64>,
    /// SCDA: 他スクリプトの変数保存 ((所有スクリプトの付いた参照 FormID, SLSD インデックス) -> 値)。
    pub scda_vars: HashMap<(FormId, u16), crate::scda::Value>,
    /// SCDA: デコード済みプログラムのキャッシュ (SCPT FormID -> Program)。
    pub scda_programs: HashMap<FormId, std::sync::Arc<crate::scda::Program>>,
    /// SCDA: スクリプトインスタンスの変数状態 ((SCPT FormID, 付着先 FormID) -> Instance)。
    pub scda_instances: HashMap<(FormId, FormId), crate::scda::ScriptInstance>,
    /// アクター別戦闘スタイル上書き (SetCombatStyle, idx 177)。
    /// 原典本体 FUN_00528de0 は対象アクターの戦闘スタイル (CSTY) を
    /// 差し替え、AI データの再構築を促す。既定値は NPC_/CREA レコードの
    /// ZNAM が持ち、本マップはスクリプトによる上書きだけを保持する
    /// (値 FormId(0) の設定は上書き解除としてエントリを消す)。
    /// AI 側の消費は fo3_engine の管轄 (S-TP-4)。
    pub combat_styles: HashMap<FormId, FormId>,
    /// スポーン要求キュー (PlaceAtMe / PlaceLeveledActorAtMe、S-TP-5)。
    pub spawn_requests: Vec<SpawnRequest>,
    /// 次に割り当てるスポーン参照 ID (0xFF 台、0x100 刻み。
    /// 刻みの理由は coverage_state の alloc_spawn_id 参照)。
    pub next_spawn_id: u32,
    /// IgnoreCrime (idx 171) が立っているアクター集合。
    /// 原典本体 FUN_0052fa80 は対象アクターの犯罪無視フラグを
    /// (引数 > 0) で設定する。犯罪/AI 側の消費はエンジンの管轄。
    pub ignore_crime_actors: HashSet<FormId>,
    /// SendAssaultAlarm (idx 95) のイベントキュー (S-TP-13)。
    pub assault_alarm_events: Vec<AssaultAlarmEvent>,
    /// StopCombatAlarmOnActor (idx 257、テキスト略称 SCAOnActor) の
    /// 警報停止要求キュー。原典本体 FUN_00523220 は警報管理側から
    /// 対象アクターの警報を取り下げ、アクター側の警報状態を消す。
    pub combat_alarm_stops: Vec<FormId>,
    /// プレイヤー対派閥フラグ (派閥 FormID -> ビットワード)。
    /// 原典の共通セッタ FUN_005512f0(mask, bool) が読み書きする
    /// 派閥ごとのプレイヤー関係フラグで、ビット割当は
    /// 8 = 追放 (SetPCExpelled idx 194)、16 = 敵対
    /// (SetPCEnemyofFaction idx 198)、32 = 攻撃
    /// (SetPCFactionAttack idx 200)、64 = 殺人
    /// (SetPCFactionMurder idx 196)。取得側 (idx 193/195/197/199) は
    /// 同じワードを読む。
    pub pc_faction_flags: HashMap<FormId, u32>,
    /// Wait (idx 183) の待機要求キュー: (アクター, パッケージ)。
    /// 原典本体 FUN_005290c0 は対象が「現在のパッケージ」である場合
    /// のみ待機フラグを立てる (Follow はプロセス状態 2 も伴う)。
    /// 現在パッケージの判定は AI 側の状態であるため、VM は要求を
    /// 記録し適用判定はエンジン AI が担う。
    pub wait_requests: Vec<(FormId, FormId)>,
    /// StopWaiting (idx 184) の待機解除要求キュー: (アクター, パッケージ)。
    /// 原典本体 FUN_005291d0 (Follow はプロセス状態 3 へ戻す)。
    pub stop_waiting_requests: Vec<(FormId, FormId)>,
    /// PlayIdle (idx 400) のアイドル再生要求キュー: (アクター, IDLE の
    /// EditorID 名)。原典本体 FUN_00534c40 は名前から IDLE フォームを
    /// 引いてコントローラへ再生を指示する (再生中の同一アイドルや
    /// パッケージ状態によるガードはアニメーション側の判定)。
    pub idle_play_requests: Vec<(FormId, String)>,
    /// GetAmountSoldStolen (idx 190) が返すプレイヤー統計:
    /// 盗品を売った累計額。原典本体 FUN_00511f00 はプレイヤー
    /// オブジェクト +0x638 の int をそのまま返す。書き込みは
    /// エンジン側の取引処理が行う。
    pub amount_sold_stolen: i32,
    /// 参照の所有者上書き (SetOwnership, idx 279): 参照 -> 所有者
    /// (NPC または派閥の FormID)。原典本体 FUN_0051e640 は引数省略
    /// (0) のときプレイヤーベースフォームを所有者にする。
    pub ownership: HashMap<FormId, FormId>,
    /// セルの所有者上書き (SetCellOwnership, idx 281): セル -> 所有者。
    /// 原典本体 FUN_0052b2e0 (引数省略時はプレイヤーベース)。
    pub cell_ownership: HashMap<FormId, FormId>,
    /// ワールド・アクター・派閥・スペル・パーク・統計状態ストア (01節 M-1 是正)。
    pub world_state: crate::world_state::VmWorldState,
    /// 商人コンテナの結び付け (SetMerchantContainer, idx 439):
    /// 商人参照 -> コンテナ参照。原典本体 FUN_0052e1f0。
    pub merchant_containers: HashMap<FormId, FormId>,
    /// アクター表示名の上書き (SetActorFullName, idx 284):
    /// 対象参照 -> 名前文字列。原典本体 FUN_00539d20 は引数 MESG の
    /// テキスト (+0x1C の文字列) を対象の名前へ写す。
    pub actor_name_overrides: HashMap<FormId, String>,
    /// セル表示名の上書き (SetCellFullName, idx 283): セル -> 名前。
    /// 原典本体 FUN_00539c90 (同じく引数 MESG のテキスト)。
    pub cell_name_overrides: HashMap<FormId, String>,
    /// MESG レコードのテキスト表 (FormID -> 本文)。
    /// `initialize_from_master` が mesg_map から構築する
    /// (SetActorFullName / SetCellFullName の名前解決用)。
    pub message_texts: HashMap<FormId, String>,
    /// セルの公開フラグ (SetCellPublicFlag, idx 187): セル -> 公開可否。
    /// 原典本体 FUN_00525470 は (値 > 0) をセルの FUN_004d3340 へ渡す。
    pub cell_public_flags: HashMap<FormId, bool>,
    /// アイテム価値の上書き (SetItemValue, idx 341): ベースフォーム ->
    /// 価値。原典本体 FUN_0052bc60 は subject のベースフォーム
    /// (TESValueForm) の価値そのものを書き換える。
    pub item_value_overrides: HashMap<FormId, i32>,
    /// 遭遇ゾーンのリスポーン可否 (SetZoneRespawns, idx 490):
    /// ゾーン -> リスポーン有効か。原典本体 FUN_0052f7a0 は引数 0 で
    /// ゾーン +0x1E の bit0 (リスポーン無効) を立て、非 0 で消す。
    pub zone_respawn_flags: HashMap<FormId, bool>,
    /// 無効化された NavMesh 集合 (DisableNavMesh idx 447 /
    /// EnableNavMesh idx 448)。原典の両ハンドラは文字列引数を
    /// 16 進 FormID として解釈し対象 NavMesh の有効状態を切り替える。
    pub navmesh_disabled: HashSet<FormId>,
    /// SetTalkingActivatorActor (idx 369) が指す会話アクティベータの
    /// 話者アクター。原典本体 FUN_0052c6b0 は subject のベース種別が
    /// 0x16 のときだけ大域の話者を差し替える (種別判定はエンジン側
    /// データの管轄で、VM は値の保持だけを行う)。
    pub talking_activator_actor: Option<FormId>,
    /// SetLastExtDoorActivated (idx 560) が記録する最後に開いた
    /// 屋外ドア参照。原典本体 FUN_00530560 はプレイヤーの該当
    /// フィールドへ参照を書き、所属ワールドスペースを登録する。
    pub last_ext_door_activated: Option<FormId>,
    /// ResetInterior (idx 295) のセルリセット要求キュー。
    /// 原典本体 FUN_0052b620 は対象セルへ FUN_004d34f0(-1, 0)
    /// (リセット実行) を呼ぶ。実リセットはエンジンの管轄。
    pub interior_reset_requests: Vec<FormId>,
    /// ResetInventory (idx 493) の所持品リセット要求キュー。
    /// 原典本体 FUN_0052f830 は対象参照へ Apply(0) (ベース所持品への
    /// 復元) を呼ぶ。ベース所持品の実体はエンジン側が持つ。
    pub reset_inventory_requests: Vec<FormId>,
    /// PlaySound3D (idx 178) の位置音声キュー: (サウンドフォーム,
    /// 発生源参照)。原典本体 FUN_00523640 は SOUN の音を subject の
    /// 位置で 3D 再生する (非位置の `sound_queue` とは等価にできない
    /// ため別キュー。S-TP-12)。
    pub sound3d_queue: Vec<(FormId, FormId)>,
    /// CastImmediateOnSelf (idx 473) の即時詠唱要求キュー:
    /// (アクター, マジックアイテム)。原典本体 FUN_005233d0 は
    /// アイテム種別 4 を除き、所属セルがロード済みなら対象自身へ
    /// 即時適用する。効果適用はエンジン魔法系の管轄。
    pub cast_requests: Vec<(FormId, FormId)>,
    /// FireWeapon (idx 482) の発射要求キュー: (使用者参照, 武器)。
    /// 原典本体 FUN_0052f2b0 (TERM 項目からのターレット発射等)。
    pub weapon_fire_requests: Vec<(FormId, FormId)>,
    /// UseWeapon (idx 412) の武器使用要求キュー。
    pub weapon_use_requests: Vec<WeaponUseRequest>,
    /// ラジオ参照の放送状態 (SetBroadcastState, idx 469): 参照 -> 放送中か。
    /// 原典本体 FUN_0052e080 は (値 > 0) を対象の放送状態へ書く。
    /// fo3_engine の RadioManager への反映はエンジン側の管轄 (S-TP-11)。
    pub broadcast_states: HashMap<FormId, bool>,
    /// PipBoyRadioOff (idx 548) の要求回数。原典本体 FUN_00530350 は
    /// ラジオ管理へ FUN_006c0d10(0) (Pip-Boy ラジオ停止) を呼ぶ。
    pub pipboy_radio_off_requests: u32,
    /// ForceRadioStationUpdate (idx 556) の要求回数。原典本体
    /// FUN_0052e0e0 は FUN_006c41f0(1) (局情報の強制更新) を呼ぶ。
    pub radio_station_update_requests: u32,
    /// Autosave (idx 350) の要求回数。原典本体 FUN_00524230 は
    /// セーブ管理へオートセーブ実行を呼ぶ (S-TP-14 と同じ
    /// 「VM が数え、セーブ系がポーリングする」形)。
    pub autosave_requests: u32,
    /// ForceSave (idx 535) の要求回数。原典本体 FUN_00524250 は
    /// 保存可能条件を満たすときだけ強制セーブを実行する
    /// (条件判定と実保存はセーブ系の管轄)。
    pub force_save_requests: u32,
    /// SetPCSleepHours (idx 189) が積んだ睡眠時間 (pending)。
    /// 原典本体 FUN_00529380 はプレイヤー文脈の result フィールドへ
    /// 値を格納し pending フラグを立てる。睡眠/待機系が消費する。
    pub pc_sleep_hours: Option<i32>,
    /// EnableFastTravel (idx 273) のファストトラベル可否。
    /// 原典本体 FUN_0052b030 はプレイヤーの該当フラグへ (値 != 0)
    /// を書く。既定は有効 (原典の初期状態)。
    pub fast_travel_enabled: bool,
    /// SetPCCanUsePowerArmor (idx 553) のパワーアーマー使用可否。
    /// 原典本体 FUN_00530440 はプレイヤー文脈 (DAT_0107a104) の
    /// enabled バイトへ (引数 != 0) を書く。既定は不可。
    pub pc_can_use_power_armor: bool,
    /// KillQuestUpdates (idx 561) が立てるクエスト更新停止フラグ。
    /// 原典本体 FUN_005305e0 は大域構造 DAT_010762b4 の +0x218
    /// バイトを true にする (MS09 の複製入れ替え処理がクエスト
    /// 処理を凍結するために使う)。クエスト更新ループ側の消費は
    /// エンジンの管轄。
    pub quest_updates_killed: bool,
    /// AutoDisplayObjectives (idx 549) の目標自動表示フラグ。
    /// 原典本体 FUN_0052a350 は (値 > 0) を UI 構造 +0x1d5 へ書く。
    pub auto_display_objectives: bool,
    /// SetLocationSpecificLoadScreensOnly (idx 512) の大域フラグ。
    /// 原典本体 FUN_005238c0 は DAT_01071b70 へ (値 != 0) を書く。
    pub location_specific_load_screens_only: bool,
    /// SetNoActivationSound (idx 508) / ClearNoActivationSound
    /// (idx 509) が読み書きする大域の起動音サウンド。
    /// 原典の両ハンドラは単一の大域ポインタ DAT_01079048 を
    /// 対象にし、Set は音響管理へ対象サウンドを登録したうえで
    /// ポインタへ格納、Clear は 0 に戻す。
    pub no_activation_sound: Option<FormId>,
    /// コンソールコマンドのトグル状態 (コマンド名 -> 現在値)。
    /// コンソール表 (exe VA 0xF525D0) のトグル群は大域フラグの
    /// 反転が本体であり、その実体はここに保持する。描画系の消費は
    /// エンジンの管轄 (blk52 (b) のコンソール基盤受け皿)。
    pub console_flags: HashMap<String, bool>,
    /// ToggleRefractionDebug (コンソール 355) のゲート条件の写し:
    /// マスター有効フラグ (原典 DAT_0116ef70)。エンジン描画側が書く。
    pub refraction_debug_master: bool,
    /// ToggleRefractionDebug のゲート条件の写し: デバッグレベル
    /// (原典 DAT_0116efb0)。2 以上でのみトグルが作用する。
    pub refraction_debug_level: u32,
    /// ClearAdaptedLight (コンソール 389) のゲート条件の写し:
    /// 適応光が有効か (原典 DAT_0116f20e)。エンジン描画側が書く。
    pub adapted_light_active: bool,
    /// ToggleWaterRadius (コンソール 372) の前提フラグの写し
    /// (原典 DAT_00f4cf80)。エンジン描画側が書く。本体 FUN_0052bae0
    /// はこれが立っているときだけ表示フラグ (DAT_0106fd54) を立てる。
    pub water_radius_master: bool,
    /// ClearAdaptedLight の実行要求回数 (ゲート成立時のみ数える)。
    pub clear_adapted_light_requests: u32,
    /// ResetAllTerminals (コンソール 433) の要求回数。
    /// 原典本体 FUN_0052e530 はプレイヤー管理オブジェクトへ
    /// 全端末リセットを呼ぶ。
    pub reset_all_terminals_requests: u32,
    /// DumpNiUpdates (コンソール 448) の要求回数。
    /// 原典本体 FUN_0052fd00 はフラグ DAT_010904e5 を立てて
    /// ダンプ処理を呼ぶ (フラグ側は `console_flags` の
    /// "dump_ni_updates" として保持する)。
    pub dump_ni_updates_requests: u32,
    /// DeleteReference (コンソール 418) の削除要求キュー。
    /// 原典本体 FUN_0052c000 はコンソール対象参照を削除する。
    pub delete_reference_requests: Vec<FormId>,
    /// ToggleGrabIK (コンソール 423) の対象別トグル状態:
    /// 参照 -> サブオブジェクトのトグルバイト (原典 +0x21d)。
    /// 原典本体 FUN_00520030 の式は `unk21c && (unk21d ^ 1)` で、
    /// 前段のマスターバイト (unk21c) は VM に無いため、反転結果の
    /// 保持だけを行う (マスター側の判定はエンジンの管轄)。
    pub grab_ik_toggled: HashMap<FormId, bool>,
}

impl Default for ScriptVm {
    fn default() -> Self {
        let mut globals = HashMap::new();
        // マスター未ロード時の種値。原典の取得側フォールバックに合わせる:
        // 時刻 FUN_006e2a90 のフォールバックは DAT_00db99e8 = 12.0、
        // 経過日数 FUN_006e2b60 のソース不在時フォールバックは 1.0。
        // 実ゲームでは initialize_from_master が GLOB 実値で上書きする
        // (Fallout3.esm: GameHour=12, GameDaysPassed=5)。
        globals.insert("GameHour".to_string(), 12.0);
        globals.insert("GameDaysPassed".to_string(), 1.0);

        Self {
            globals,
            quest_stages: HashMap::new(),
            quest_manager: QuestManager::new(),
            edid_map: HashMap::new(),
            cell_edids: HashMap::new(),
            xesp_parents: HashMap::new(),
            locals: HashMap::new(),
            inventory: HashMap::new(),
            container_inventories: HashMap::new(),
            enabled_objects: HashSet::new(),
            persistent_refs_seeded: false,
            disabled_objects: HashSet::new(),
            dead_counts: HashMap::new(),
            linked_refs: HashMap::new(),
            activation_requests: Vec::new(),
            activate_dispatch_target: None,
            unlocked_objects: HashSet::new(),
            scripts: HashMap::new(),
            attached_scripts: HashMap::new(),
            refr_base_map: HashMap::from([(
                FormId(0x0000_0014),
                FormId(0x0000_0007),
            )]),
            pending_var_updates: Vec::new(),
            pending_events: Vec::new(),
            play_bink_queue: Vec::new(),
            show_messages: Vec::new(),
            dropped_text_commands: HashMap::new(),
            equipped_items: HashMap::new(),
            player_controls: PlayerControlFlags::default(),
            player_controls_enabled: true,
            in_chargen: false,
            last_button_pressed: std::cell::Cell::new(None),
            active_imods: Vec::new(),
            sound_queue: Vec::new(),
            player_age_requests: Vec::new(),
            chargen_events: Vec::new(),
            teleport_requests: Vec::new(),
            chargen_menu_active: false,
            pipboy_open: false,
            pause_open: false,
            playgroup_queue: Vec::new(),
            say_queue: Vec::new(),
            say_listeners: Vec::new(),
            script_package_requests: Vec::new(),
            evaluate_package_requests: Vec::new(),
            player_is_female: false,
            player_race: FormId(0),
            actor_race_overrides: HashMap::new(),
            face_match_requests: Vec::new(),
            player_tag_skills: Vec::new(),
            race_change_requests: Vec::new(),
            player_face: None,
            delta_time: 0.016,
            pending_stage_scripts: std::collections::VecDeque::new(),
            actor_values_by_index: HashMap::new(),
            lock_data: HashMap::new(),
            map_markers: HashMap::new(),
            shown_map_markers: HashSet::new(),
            discovered_map_markers: HashSet::new(),
            all_map_markers_shown: false,
            terminal_back_requests: 0,
            clock_binding: None,
            clock_rollover_count: 0,
            globals_by_id: HashMap::new(),
            scda_vars: HashMap::new(),
            scda_programs: HashMap::new(),
            scda_instances: HashMap::new(),
            combat_styles: HashMap::new(),
            spawn_requests: Vec::new(),
            next_spawn_id: 0xFF00_0000,
            ignore_crime_actors: HashSet::new(),
            assault_alarm_events: Vec::new(),
            combat_alarm_stops: Vec::new(),
            pc_faction_flags: HashMap::new(),
            wait_requests: Vec::new(),
            stop_waiting_requests: Vec::new(),
            idle_play_requests: Vec::new(),
            amount_sold_stolen: 0,
            ownership: HashMap::new(),
            cell_ownership: HashMap::new(),
            world_state: crate::world_state::VmWorldState::default(),
            merchant_containers: HashMap::new(),
            actor_name_overrides: HashMap::new(),
            cell_name_overrides: HashMap::new(),
            message_texts: HashMap::new(),
            cell_public_flags: HashMap::new(),
            item_value_overrides: HashMap::new(),
            zone_respawn_flags: HashMap::new(),
            navmesh_disabled: HashSet::new(),
            talking_activator_actor: None,
            last_ext_door_activated: None,
            interior_reset_requests: Vec::new(),
            reset_inventory_requests: Vec::new(),
            sound3d_queue: Vec::new(),
            cast_requests: Vec::new(),
            weapon_fire_requests: Vec::new(),
            weapon_use_requests: Vec::new(),
            broadcast_states: HashMap::new(),
            pipboy_radio_off_requests: 0,
            radio_station_update_requests: 0,
            autosave_requests: 0,
            force_save_requests: 0,
            pc_sleep_hours: None,
            fast_travel_enabled: true,
            pc_can_use_power_armor: false,
            quest_updates_killed: false,
            auto_display_objectives: false,
            location_specific_load_screens_only: false,
            no_activation_sound: None,
            console_flags: HashMap::new(),
            refraction_debug_master: false,
            refraction_debug_level: 0,
            adapted_light_active: false,
            water_radius_master: false,
            clear_adapted_light_requests: 0,
            reset_all_terminals_requests: 0,
            dump_ni_updates_requests: 0,
            delete_reference_requests: Vec::new(),
            grab_ik_toggled: HashMap::new(),
        }
    }
}

impl ScriptVm {
    /// メッセージダイアログ等のボタン押下結果を設定する (GetButtonPressed で取得・消費される)。
    pub fn set_button_pressed(&self, button: i32) {
        self.last_button_pressed.set(Some(button));
    }

    /// `DisablePlayerControls` / `EnablePlayerControls` の引数列を保持状態へ適用する。
    ///
    /// 引数順 (第1引数から): Movement, Pipboy, Fighting, POV, Looking, Sneaking, Menu
    /// (根拠は [`PlayerControlFlags`] のドキュメント参照)。
    /// 各引数は 0 でない場合にそのカテゴリを `enable` の値へ変更し、
    /// 0 の場合は現状を維持する (選択的無効化/有効化)。
    ///
    /// 省略された引数の既定値は原典 `Fallout3.exe` に厳密準拠して非対称である:
    /// - `DisablePlayerControls` (`enable == false`, `FUN_00527950`,
    ///   `f3blk_00520000_o2.cpp:8719`): `[1, 1, 1, 0, 0, 0, 0]`
    ///   (`movement=1, pipboy=1, fighting=1, pov=0, looking=0, sneaking=0, menu=0`)。
    ///   これにより `CG03` Stage 40/50 の `DisablePlayerControls 0 0 1` は戦闘のみを
    ///   無効化し、`POV` / `Looking` / `Sneaking` / `Menu` を維持する。
    /// - `EnablePlayerControls` (`enable == true`, `FUN_00527870`,
    ///   `f3blk_00520000_o2.cpp:12968`): `[1, 1, 1, 1, 1, 1, 1]`。
    ///   これにより `CG02` Stage 44 の `EnablePlayerControls 1 1 1 1 1` が全カテゴリを
    ///   有効化する。
    /// 適用後は全体可否 [`ScriptVm::player_controls_enabled`] を
    /// 全カテゴリの有効状態から再計算する。
    pub fn apply_player_controls(&mut self, args: &[f32], enable: bool) {
        let defaults: [f32; 7] = if enable {
            [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]
        } else {
            [1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0]
        };
        for i in 0..7 {
            let v = args.get(i).copied().unwrap_or(defaults[i]);
            if v == 0.0 {
                continue;
            }
            match i {
                0 => self.player_controls.movement = enable,
                1 => self.player_controls.pipboy = enable,
                2 => self.player_controls.fight = enable,
                3 => self.player_controls.pov = enable,
                4 => self.player_controls.looking = enable,
                5 => self.player_controls.sneaking = enable,
                _ => self.player_controls.menu = enable,
            }
        }
        self.player_controls_enabled = self.player_controls.all_categories_enabled();
    }
    /// 新規 ScriptVm を生成。
    pub fn new() -> Self {
        Self::default()
    }

    /// マスター ESM コンテキストから全定義を一括初期化する。
    pub fn initialize_from_master(&mut self, master: &EsmMasterContext) {
        self.quest_manager
            .register_all_quests(master.quest_map.clone(), master.quest_edid_map.clone());
        self.scripts = master.script_map.clone();
        self.load_globs(&master.glob_map);
        // 全ベースレコードの EDID を名前解決テーブルへ登録する。
        // 原典は SCDA バイトコードを実行し、フォーム引数はコンパイル
        // 時に全レコード種を対象へ解決されて参照リストの FormID に
        // なっている (scda.rs 冒頭)。本ポートのテキスト経路が実行時に
        // EDID を引く以上、被覆は全種でなければならない。種別を絞った
        // 登録 (クエストと PACK のみ) では ARMO 等を参照する実文
        // (CG02 ステージ 100 の `player.additem vaultsuit101`) が
        // 解決失敗となり、Result Script 全体がその行で中断して
        // 後続の AgeRace / setstage CG03 まで失われた (実測)。
        for (edid, &form_id) in &master.edid_map {
            self.edid_map.insert(edid.clone(), form_id);
        }
        // セルの EDID 表 (GetInCell の名前前方一致用)。セル索引に
        // 存在する FormID だけを対象にし、非セルレコードの EDID が
        // 混入しないようにする。
        self.cell_edids.clear();
        for (edid, &form_id) in &master.edid_map {
            if master.cell_index.cell(form_id).is_some() {
                self.cell_edids.insert(form_id, edid.clone());
            }
        }
        // MESG のテキスト表 (SetActorFullName / SetCellFullName が
        // 引数メッセージの本文を名前として写すための解決表)。
        self.message_texts.clear();
        for (form_id, mesg) in &master.mesg_map {
            self.message_texts.insert(*form_id, mesg.text.clone());
        }
        for (edid, &form_id) in &master.quest_edid_map {
            self.edid_map.insert(edid.clone(), form_id);
        }
        // AI パッケージ (PACK) の EDID も名前解決テーブルへ登録する。
        // 原典のスクリプトでは AddScriptPackage 等がパッケージを EDID で
        // 参照する (例: CG00 ステージ 40 Result Script の
        // `player.addScriptPackage CG00PlayerSection3`)。未登録だと
        // resolve_form_id が失敗し、Result Script 全体がその行で中断して
        // 後続の `set CG00.timer to 1` (タイマー再装填) まで巻き添えで
        // 実行されず、クエストのタイマー連鎖が空転する。
        for (form_id, pack) in &master.pack_map {
            if let Some(edid) = &pack.editor_id {
                self.edid_map.insert(edid.clone(), *form_id);
            }
        }
        // プレイヤーの基本種族はプレイヤーベース NPC レコードの種族。
        // RaceSexMenu の確定と MatchRace はこの値を正本として扱う。
        if let Some(npc) = master.npc_map.get(&FormId(0x00000007)) {
            self.player_race = npc.race;
        }
        println!(
            "[ScriptVm] マスター定義同期完了: クエスト {} 件, スクリプト {} 件",
            self.quest_manager.quests.len(),
            self.scripts.len()
        );
    }

    /// MatchRace (ScriptFunction テーブル idx 485): 対象アクターの
    /// 種族を複写元の種族へ合わせる。複写元がプレイヤーなら現在の
    /// プレイヤー基本種族、それ以外なら既知の種族上書きを辿る。
    /// 解決できない場合は何も記録せず false を返す (仮値を置かない)。
    /// 実適用 (モデル再構築) はエンジン側消費者の管轄 (シーム S-GUI-4)。
    pub fn apply_match_race(&mut self, target: FormId, source: FormId) -> bool {
        let race = if source == FormId(0x00000014) {
            self.player_race
        } else if let Some(&r) = self.actor_race_overrides.get(&source) {
            r
        } else {
            return false;
        };
        if race == FormId(0) {
            return false;
        }
        self.actor_race_overrides.insert(target, race);
        println!(
            "[Script] MatchRace: {:08X} の種族を {:08X} へ (複写元 {:08X})",
            target.0, race.0, source.0
        );
        true
    }

    /// MatchFaceGeometry (ScriptFunction テーブル idx 479): 対象の顔
    /// 形状を複写元の顔へ合わせる要求を記録する。引数は
    /// (複写元アクター, 顔テンプレート参照) の順 (実スクリプト:
    /// CG00 ステージ 65 `CG01DadREF.MatchFaceGeometry player CGMatchFace`)。
    /// 顔形状の実適用は FaceGen 消費者の管轄 (シーム S-GUI-4)。
    pub fn apply_match_face_geometry(
        &mut self,
        target: FormId,
        source: FormId,
        template: FormId,
    ) {
        println!(
            "[Script] MatchFaceGeometry: {:08X} の顔を {:08X} に一致 (テンプレート {:08X})",
            target.0, source.0, template.0
        );
        self.face_match_requests.push((target, source, template));
    }

    /// 文字列 (0x16進数, 10進数, または EditorID) から FormID を解決。
    pub fn resolve_form_id(&self, s: &str) -> Result<FormId, ScriptError> {
        let clean = s.trim();
        let res = if clean.eq_ignore_ascii_case("player") || clean.eq_ignore_ascii_case("playerref") {
            Ok(FormId(0x14))
        } else if let Some(hex) = clean.strip_prefix("0x").or_else(|| clean.strip_prefix("0X")) {
            u32::from_str_radix(hex, 16).map(FormId).map_err(|e| ScriptError::ParseError(e.to_string()))
        } else if let Ok(val) = clean.parse::<u32>() {
            Ok(FormId(val))
        } else if let Some(&form_id) = self.edid_map.get(clean) {
            Ok(form_id)
        } else if let Some(&form_id) = self.edid_map.get(&clean.to_ascii_uppercase()) {
            Ok(form_id)
        } else if let Some((_, &form_id)) = self.edid_map.iter().find(|(k, _)| k.eq_ignore_ascii_case(clean)) {
            Ok(form_id)
        } else if let Some(form_id) = self.quest_manager.resolve_quest_id(clean) {
            Ok(form_id)
        } else {
            Err(ScriptError::ParseError(format!("Unknown FormID/EditorID: {}", clean)))
        };
        res
    }

    /// クエストのステージを設定し、ステージに紐づく Result Script (SCTX) を遅延実行キューへ積む。
    /// 実機 Fallout 3 では setstage は次フレームの GameMode ループ開始時に実行される。
    /// 同フレーム内での setstage 連鎖 (ステージ 5→6→8→9→10 の一気連鎖) を防ぐため、
    /// Result Script は pending_stage_scripts キューへ積み、GameMode 開始時に
    /// 1 クエストにつき 1 件ずつ消化する (event.rs の GameMode 処理参照)。
    /// 参照元: Fallout 3 実機ゲームループ仕様 — SetStage 遅延実行
    pub fn set_stage(&mut self, quest_id: FormId, stage: u32) {
        println!("[EVENT:QUEST] Quest 0x{:08X} -> Stage {}", quest_id.0, stage);
        let entries = self
            .quest_manager
            .set_stage_entries(quest_id, stage as u16, None);
        // S-CG01DAD-4 修正: ステージの実体は原典でも 1 箇所だけ
        // (SetStage 本体 FUN_0055c9c0 は現在ステージ +0x60 を
        // max(現在, 指定) で更新し後退させず、GetStage 本体
        // FUN_0055c780 は同じ値を読む)。本 VM の `quest_stages` は
        // その鏡像であるため、要求値をそのまま書くとマネージャ側の
        // 単調増加と食い違い鏡像だけが後退する (エンジン AI が
        // max() で回避していた不具合)。マネージャ適用後の値を
        // 読み戻して鏡像を同期する。
        let current = self.quest_manager.get_stage(quest_id) as u32;
        self.quest_stages.insert(quest_id, current);
        // ステージ項目のログエントリをファイル順に評価・実行する
        // (原典 FUN_0055e8a0 は各エントリの CTDA 条件を満たした場合のみ
        // FUN_0055e690 で結果スクリプトを実行する。CG02 Stage 20/21/23 の
        // 「全プレゼント取得時のみ setstage CG02 34」等を正確に再現)。
        let cond_ctx = crate::conditions::ConditionContext {
            target: Some(FormId(0x0000_0014)),
            ..Default::default()
        };
        for entry in &entries {
            if !entry.conditions.is_empty()
                && !crate::conditions::evaluate_conditions(&entry.conditions, &cond_ctx, self)
            {
                continue;
            }
            if let Some(script) = &entry.script_source {
                println!(
                    "  - ステージ {} Result Script 自動実行: \"{}\"",
                    stage,
                    script.trim()
                );
                let lines: Vec<String> = script.lines().map(|s| s.to_string()).collect();
                if let Err(e) = self.execute_block(&lines, Some(quest_id)) {
                    eprintln!("[Script] SetStage {} ResultScript エラー: {:?}", stage, e);
                }
            }
        }
    }

    /// クエストのステージを取得。
    pub fn get_stage(&self, quest_id: FormId) -> u32 {
        self.quest_manager.get_stage(quest_id) as u32
    }

    /// GetInCell の原典セマンティクス (FUN_005100c0、
    /// f3blk_00500000_o2.cpp): 対象の所属セル名と引数セル名を
    /// 引数側の名前の長さだけ _strnicmp で比較する前方一致。
    /// 同一セルは当然一致する。名前が引けないセル同士は一致しない
    /// (原典でも名前の無い屋外セルは前方一致の対象にならない)。
    pub fn cell_name_matches(&self, current: FormId, arg: FormId) -> bool {
        if current == arg {
            return true;
        }
        match (self.cell_edids.get(&current), self.cell_edids.get(&arg)) {
            (Some(cur_name), Some(arg_name)) => {
                cur_name.len() >= arg_name.len()
                    && cur_name[..arg_name.len()].eq_ignore_ascii_case(arg_name)
            }
            _ => false,
        }
    }

    /// GetInCell の VM 側評価: 対象参照の所属セル記録
    /// (`"{:08X}.cell"` ローカル。script_pos_sync が毎フレーム実
    /// セルを供給し、MoveTo 系も同じキーを書く) を読み、引数セルと
    /// [`Self::cell_name_matches`] で判定する。所属セルの記録が無い
    /// 参照は原典でもセルを持たないため不一致 (0)。
    /// 従来は CTDA 条件評価 (conditions.rs) だけが実セルで判定し、
    /// スクリプト経路 (テキスト / SCDA) はどちらも未実装で常に 0 を
    /// 返していたため、CG04Script の脱出ゲート
    /// `player.GetInCell Vault101 == 0` がステージ 10 到達直後に
    /// 誤発火しクエストが自己完了した (F-17、run63 実測)。
    /// アクター死亡の記録 (GetDeadCount の分母)。OnDeath
    /// イベント処理からベース FormID で呼ばれる (F-22)。
    pub fn note_actor_death(&mut self, base: FormId) {
        *self.dead_counts.entry(base).or_insert(0) += 1;
    }

    /// ベース FormID の現在の死亡数 (GetDeadCount)。
    pub fn dead_count(&self, base: FormId) -> u32 {
        self.dead_counts.get(&base).copied().unwrap_or(0)
    }

    pub fn get_in_cell(&self, subject: FormId, arg: FormId) -> bool {
        match self.locals.get(&format!("{:08X}.cell", subject.0)) {
            Some(&c) => self.cell_name_matches(FormId(c as u32), arg),
            None => false,
        }
    }

    /// 配置の実効的な無効状態を XESP 連鎖で導出する。
    /// XESP を持つ配置は親の状態に従い (フラグで反転)、親が
    /// 表に無い場合は親自身の集合状態で判定する。XESP を
    /// 持たない配置は disabled_objects の収録そのもの。
    /// ローダのロード時解決 (fo3_engine loader/cell.rs の
    /// refr_enabled) と同じ規則の実行時版。
    pub fn effective_disabled(&self, id: FormId) -> bool {
        let mut current = id;
        let mut invert = false;
        for _ in 0..16 {
            match self.xesp_parents.get(&current) {
                Some(&(parent, opposite)) => {
                    if opposite {
                        invert = !invert;
                    }
                    current = parent;
                }
                None => {
                    let base = self.disabled_objects.contains(&current);
                    return if invert { !base } else { base };
                }
            }
        }
        self.disabled_objects.contains(&id)
    }

    /// 全 XESP 子の disabled_objects 収録を親の現在状態から
    /// 導出し直す。Enable / Disable の実行後に呼ぶことで、
    /// 親への 1 回の操作が子孫へ連動する (原典の有効化親
    /// 機構)。子自身への直接の Enable / Disable は次回の
    /// 本同期で親の状態へ戻る (原典でも子の状態は親が支配
    /// する)。
    pub fn sync_xesp_states(&mut self) {
        if self.xesp_parents.is_empty() {
            return;
        }
        let children: Vec<FormId> = self.xesp_parents.keys().copied().collect();
        for child in children {
            if self.effective_disabled(child) {
                self.disabled_objects.insert(child);
            } else {
                self.disabled_objects.remove(&child);
            }
        }
    }

    /// クエスト付属スクリプト (SCPT) のローカル変数を名前から解決する。
    /// 戻り値: (スクリプト FormID, SLSD インデックス)。
    /// 参照元: GECK — クエストスクリプト変数はクエストの SCRI が指す
    /// スクリプトの SLSD テーブルで名前引きする。
    fn quest_script_var_slot(&self, quest_id: FormId, name: &str) -> Option<(FormId, u32)> {
        let quest = self.quest_manager.quests.get(&quest_id)?;
        let script_id = quest.script_form_id?;
        let record = self.scripts.get(&script_id)?;
        record
            .local_vars
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case(name))
            .map(|v| (script_id, v.index))
    }

    /// クエストスクリプト変数を名前で書き込む。
    ///
    /// 原典ではスクリプト変数のストアはスクリプトインスタンス 1 つだけであり、
    /// ステージ Result Script の `set CG00.timer to ...` もクエストスクリプト
    /// 本体の `timer` と同じ実体を指す。本実装ではテキスト経路 (名前キー
    /// ストア `quest_variables`) と SCDA 経路 (インスタンスストア) が
    /// 分かれているため、テキスト経路からの書き込みは両方へ同期する。
    /// 同期しないと SCDA で動くクエストスクリプトが Result Script の
    /// 書き込み (タイマー再装填等) を永遠に読めず、クエストが進行しない。
    pub fn set_quest_script_variable(&mut self, quest_id: FormId, name: &str, value: f64) {
        self.quest_manager.set_quest_variable(quest_id, name, value);
        if let Some((script_id, index)) = self.quest_script_var_slot(quest_id, name) {
            let var_count = self
                .scripts
                .get(&script_id)
                .map(|r| r.local_vars.len())
                .unwrap_or(0);
            let instance = self
                .scda_instances
                .entry((script_id, quest_id))
                .or_insert_with(|| crate::scda::ScriptInstance::new(var_count));
            instance.set(index as u16, crate::scda::Value::Num(value));
        }
    }

    /// クエストスクリプト変数を名前で読み出す。
    /// SCDA インスタンス (実行中のクエストスクリプトが実際に読み書きする
    /// ストア) を優先し、無ければ名前キーストアへフォールバックする。
    pub fn get_quest_script_variable(&self, quest_id: FormId, name: &str) -> Option<f64> {
        if let Some((script_id, index)) = self.quest_script_var_slot(quest_id, name) {
            if let Some(instance) = self.scda_instances.get(&(script_id, quest_id)) {
                return Some(instance.get(index as u16).as_num());
            }
        }
        self.quest_manager.get_quest_variable(quest_id, name)
    }

    /// セーブ復元用の変数書き戻し (fo3_save の apply から使う)。
    /// 実行器の write_var (scda.rs) と同じ原則で、所有者の
    /// スクリプトが解決できればそのインスタンスの実ストアへ、
    /// できなければ互換ストア `scda_vars` へ書く。従来の復元は
    /// 互換ストアへしか書かなかったため、インスタンスが実在する
    /// 所有者 (実行中クエスト等) では復元値が実行器から読めず、
    /// 変数が初期値へ戻っていた (F-20、節目セーブ実測)。
    pub fn restore_script_variable(
        &mut self,
        owner: FormId,
        index: u16,
        value: crate::scda::Value,
    ) {
        let script_id = self.attached_scripts.get(&owner).copied().or_else(|| {
            self.quest_manager
                .quests
                .get(&owner)
                .and_then(|q| q.script_form_id)
        });
        match script_id {
            Some(sid) => {
                let var_count = self
                    .scripts
                    .get(&sid)
                    .map(|r| r.local_vars.len())
                    .unwrap_or(0);
                let inst = self
                    .scda_instances
                    .entry((sid, owner))
                    .or_insert_with(|| crate::scda::ScriptInstance::new(var_count));
                inst.set(index, value);
            }
            None => {
                self.scda_vars.insert((owner, index), value);
            }
        }
    }

    /// 参照に付着したオブジェクトスクリプト (SCPT) のローカル変数を
    /// 名前から解決する。戻り値: (スクリプト FormID, SLSD インデックス)。
    /// 付着関係は `attached_scripts` (REFR/ACHR -> SCRI の SCPT) が保持する。
    fn attached_script_var_slot(&self, ref_id: FormId, name: &str) -> Option<(FormId, u32)> {
        let script_id = self.attached_scripts.get(&ref_id).copied()?;
        let record = self.scripts.get(&script_id)?;
        record
            .local_vars
            .iter()
            .find(|v| v.name.eq_ignore_ascii_case(name))
            .map(|v| (script_id, v.index))
    }

    /// オブジェクトスクリプト変数を名前で書き込む。
    ///
    /// 原典ではスクリプト変数のストアはスクリプトインスタンス 1 つだけ
    /// であり、クエストステージ Result Script や INFO 終了スクリプトの
    /// `set CG00DadREF.doTalk to 1` も、Dad のオブジェクトスクリプト本体
    /// (GameMode ブロック) が読む `doTalk` と同じ実体を指す (Fallout3.esm
    /// 実データの振付: QUST 0x0001F388 ステージ 10 Result が
    /// CG00DadREF.doTalk / .timer を書き、SCPT 0x0002C9F6 の GameMode が
    /// それを読んで SayTo する。INFO 0x0001F385 / 0x0005EDD6 の終了
    /// スクリプトも同じ書き込みで会話を連鎖させる)。
    /// 本実装ではテキスト経路の書き込みが互換ストア
    /// (`EventDispatcher::instances` の local_vars) にしか届かず、SCDA で
    /// 動くオブジェクトスクリプトが永遠に読めなかったため、クエスト版
    /// (`set_quest_script_variable`) と同じ原則で SCDA インスタンスへ
    /// 同期する。
    pub fn set_attached_script_variable(&mut self, ref_id: FormId, name: &str, value: f64) {
        if let Some((script_id, index)) = self.attached_script_var_slot(ref_id, name) {
            let var_count = self
                .scripts
                .get(&script_id)
                .map(|r| r.local_vars.len())
                .unwrap_or(0);
            let instance = self
                .scda_instances
                .entry((script_id, ref_id))
                .or_insert_with(|| crate::scda::ScriptInstance::new(var_count));
            instance.set(index as u16, crate::scda::Value::Num(value));
        }
    }

    /// オブジェクトスクリプト変数を名前で読み出す。
    /// SCDA インスタンス (実行中のオブジェクトスクリプトが実際に読み
    /// 書きするストア) を優先する。インスタンスが無い場合は None。
    pub fn get_attached_script_variable(&self, ref_id: FormId, name: &str) -> Option<f64> {
        let (script_id, index) = self.attached_script_var_slot(ref_id, name)?;
        self.scda_instances
            .get(&(script_id, ref_id))
            .map(|instance| instance.get(index as u16).as_num())
    }

    /// アイテムを追加 (ジャーナル積載あり: スクリプト実行経路用)。
    /// 根拠: `OpenFallout3-source` `FUN_00530c50` (`AddItem`)。
    pub fn add_item(&mut self, item_id: FormId, count: u32) {
        if count == 0 {
            return;
        }
        self.add_item_quiet(item_id, count);
        self.world_state
            .pending_player_inventory_ops
            .push(crate::world_state::PlayerInventoryOp::Add {
                item: item_id,
                count,
                health_percent: None,
            });
    }

    /// 耐久度割合指定付きでアイテムを追加 (ジャーナル積載あり: `AddItemHealthPercent` 用)。
    /// `health_percent` が 1.0 を超える場合は百分率 (0..=100) として 0.0..=1.0 へ正規化する。
    /// 根拠: `OpenFallout3-source/src/f3staging/f3blk_00520000_o2.cpp` (`AddItemHealthPercent`)。
    pub fn add_item_with_health(&mut self, item_id: FormId, count: u32, health_percent: f32) {
        if count == 0 {
            return;
        }
        let cond = if health_percent > 1.0 {
            (health_percent / 100.0).clamp(0.0, 1.0)
        } else {
            health_percent.clamp(0.0, 1.0)
        };
        self.add_item_quiet(item_id, count);
        self.world_state
            .pending_player_inventory_ops
            .push(crate::world_state::PlayerInventoryOp::Add {
                item: item_id,
                count,
                health_percent: Some(cond),
            });
    }

    /// アイテムを追加 (ジャーナル積載なし: エンジン側からの同期書戻し用)。
    pub fn add_item_quiet(&mut self, item_id: FormId, count: u32) {
        if count == 0 {
            return;
        }
        *self.inventory.entry(item_id).or_insert(0) += count;
    }

    /// アイテムを除去 (ジャーナル積載あり: スクリプト実行経路用)。
    pub fn remove_item(&mut self, item_id: FormId, count: u32) -> u32 {
        if count == 0 {
            return 0;
        }
        let removed = self.remove_item_quiet(item_id, count);
        if removed > 0 {
            self.world_state
                .pending_player_inventory_ops
                .push(crate::world_state::PlayerInventoryOp::Remove {
                    item: item_id,
                    count: removed,
                });
        }
        removed
    }

    /// アイテムを除去 (ジャーナル積載なし: エンジン側からの同期書戻し用)。
    /// 残数が 0 になったエントリはキーごと削除する。
    pub fn remove_item_quiet(&mut self, item_id: FormId, count: u32) -> u32 {
        if let Some(c) = self.inventory.get_mut(&item_id) {
            let removed = (*c).min(count);
            *c -= removed;
            if *c == 0 {
                self.inventory.remove(&item_id);
            }
            removed
        } else {
            0
        }
    }

    /// プレイヤー所持品を全消去し、エンジン同期ジャーナルへ記録する。
    /// 根拠: `RemoveAllItems` (idx 173)。
    pub fn clear_inventory(&mut self) {
        self.inventory.clear();
        self.world_state
            .pending_player_inventory_ops
            .push(crate::world_state::PlayerInventoryOp::Clear);
    }

    /// 発話リクエストを聞き手と対でキューへ積む
    /// (say_queue / say_listeners の対応を保つ唯一の入口)。
    pub fn push_say(
        &mut self,
        speaker: Option<FormId>,
        topic: String,
        listener: Option<FormId>,
    ) {
        self.say_queue.push((speaker, topic));
        self.say_listeners.push(listener);
    }

    /// テキスト経路でハンドラが無い正典コマンドを記録する。
    /// SCDA 経路が seam を記録するのと同じ方針で、テキスト経路の
    /// 無言の消失を観測可能にするための共通記録点。
    pub fn record_dropped_text_command(&mut self, cmd: &str) {
        *self.dropped_text_commands.entry(cmd.to_string()).or_insert(0) += 1;
        println!("[Script] 未実装コマンド (テキスト経路): {} — 記録のみ", cmd);
    }

    /// 派閥への加入 (AddToFaction, 正典 idx 383)。
    /// ストアは functions/ai_combat.rs の GetInFaction /
    /// SetFactionRank (正典表 idx 137) と共有する locals キー規約:
    /// `{actor}.faction.{faction}` = 1.0 が所属、
    /// `{actor}.factionrank.{faction}` がランク。
    pub fn add_to_faction(&mut self, actor: FormId, faction: FormId, rank: f32) {
        self.locals
            .insert(format!("{:08X}.faction.{:08X}", actor.0, faction.0), 1.0);
        self.locals.insert(
            format!("{:08X}.factionrank.{:08X}", actor.0, faction.0),
            rank,
        );
        println!(
            "[Script] AddToFaction: Actor {:?}, Faction {:?}, Rank {}",
            actor, faction, rank
        );
    }

    /// 派閥からの離脱 (RemoveFromFaction, 正典 idx 384)。
    /// SetFactionRank の正典意味論 (ランク -1 で派閥エントリ削除、
    /// FUN_00525bc0 -> FUN_0070b650) と同じ形で、所属キーごと消す。
    /// `faction` が None の場合は全派閥から離脱する (GECK 仕様)。
    pub fn remove_from_faction(&mut self, actor: FormId, faction: Option<FormId>) {
        match faction {
            Some(f) => {
                self.locals
                    .remove(&format!("{:08X}.faction.{:08X}", actor.0, f.0));
                self.locals
                    .remove(&format!("{:08X}.factionrank.{:08X}", actor.0, f.0));
            }
            None => {
                let prefix = format!("{:08X}.faction.", actor.0);
                let rank_prefix = format!("{:08X}.factionrank.", actor.0);
                self.locals
                    .retain(|k, _| !k.starts_with(&prefix) && !k.starts_with(&rank_prefix));
            }
        }
        println!(
            "[Script] RemoveFromFaction: Actor {:?}, Faction {:?}",
            actor, faction
        );
    }

    /// カルマ増減 (RewardKarma, 正典 idx 516)。対象は常にプレイヤーで、
    /// Karma は Actor Value index 23 (fo3_esm::actor_values)。SCDA 経路が
    /// 読む `actor_values_by_index` と、テキスト経路の GetAV が読む
    /// locals ミラー `{player}.av.karma` の両方へ加算する (名前入力
    /// 確定時の AV 二重書きと同じ原則)。初期値は正典どおり 0
    /// (GetAV の汎用既定 50.0 は別シームであり、カルマには適用しない)。
    pub fn reward_karma(&mut self, amount: f32) {
        let player = FormId(0x14);
        let by_index = self
            .actor_values_by_index
            .entry(player)
            .or_default()
            .entry(23)
            .or_insert(0.0);
        *by_index += amount as f64;
        let key = format!("{:08X}.av.karma", player.0);
        let cur = self.locals.get(&key).copied().unwrap_or(0.0);
        self.locals.insert(key, cur + amount);
        println!("[Script] RewardKarma: Amount {}", amount);
    }

    /// タグスキルをスロットへ設定 (SetPlayerTagSkill, 正典 idx 461)。
    /// 引数は (スキル AV index, スロット番号)。`player_tag_skills` は
    /// fo3_engine の chargen が初期選択として読むスロット順リスト。
    /// 出荷データの呼び出しは常にスロット 0,1,2 を組で設定するため、
    /// 隙間は 0 埋めで拡張する (観測されることはない)。
    pub fn set_player_tag_skill(&mut self, av_index: u32, slot: u32) {
        let slot = slot as usize;
        if self.player_tag_skills.len() <= slot {
            self.player_tag_skills.resize(slot + 1, 0);
        }
        self.player_tag_skills[slot] = av_index;
        println!(
            "[Script] SetPlayerTagSkill: AV {}, Slot {}",
            av_index, slot
        );
    }

    /// 装備状態を直接更新する (ジャーナル積載なし: エンジン側からの同期書戻し用)。
    /// 根拠: `OpenFallout3-source` `FUN_007198e0` (`Actor::EquipObject`)。
    pub fn set_equipped_quiet(&mut self, actor: FormId, item: FormId, equipped: bool) {
        if equipped {
            self.equipped_items.entry(actor).or_default().insert(item);
        } else {
            if let Some(set) = self.equipped_items.get_mut(&actor) {
                set.remove(&item);
            }
            if let Some(set) = self.world_state.equipped_items.get_mut(&actor) {
                set.remove(&item);
            }
        }
    }

    /// アイテムを装備状態にする (EquipItem, ハンドラ FUN_0053cf40、
    /// 正典表 idx 238)。プレイヤー対象時はエンジン同期ジャーナルへ積む。
    pub fn equip_item(&mut self, actor: FormId, item: FormId) {
        self.set_equipped_quiet(actor, item, true);
        if actor == FormId(0x0000_0014) {
            self.world_state
                .pending_player_equip_ops
                .push(crate::world_state::PlayerEquipOp { item, equip: true });
        }
    }

    /// アイテムの装備を外す (UnequipItem, 正典表 idx 239)。
    /// プレイヤー対象時はエンジン同期ジャーナルへ積む。
    pub fn unequip_item(&mut self, actor: FormId, item: FormId) {
        self.set_equipped_quiet(actor, item, false);
        if actor == FormId(0x0000_0014) {
            self.world_state
                .pending_player_equip_ops
                .push(crate::world_state::PlayerEquipOp { item, equip: false });
        }
    }

    /// 装備中かどうか (GetEquipped)。
    pub fn is_equipped(&self, actor: FormId, item: FormId) -> bool {
        self.equipped_items
            .get(&actor)
            .is_some_and(|set| set.contains(&item))
            || self
                .world_state
                .equipped_items
                .get(&actor)
                .is_some_and(|set| set.contains(&item))
    }

    /// アイテム所持数を取得。
    pub fn get_item_count(&self, item_id: FormId) -> u32 {
        self.inventory.get(&item_id).copied().unwrap_or(0)
    }

    /// オブジェクトを解錠。
    pub fn unlock(&mut self, form_id: FormId) {
        self.unlocked_objects.insert(form_id);
    }

    /// オブジェクトが解錠されているか判定。
    pub fn is_unlocked(&self, form_id: FormId) -> bool {
        self.unlocked_objects.contains(&form_id)
    }

    /// GLOB レコード群を VM のグローバルストアへ初期ロードする (Step 13)。
    ///
    /// 原典では GLOB レコードの値 (レコード +0x24) がそのままグローバル
    /// 変数の実体であり、GameClock (FUN_006e28b0) も同じ実体を読み書き
    /// する。テキスト経路 (EDID 名キー `globals`) と SCDA 経路 (FormID
    /// キー `globals_by_id`) の両ストアへ同じ初期値を入れ、時計の束縛も
    /// ここで確立する。
    pub fn load_globs(&mut self, glob_map: &HashMap<FormId, fo3_esm::GlobRecord>) {
        for (form_id, glob) in glob_map {
            self.globals.insert(glob.edid.clone(), glob.value);
            self.globals_by_id.insert(*form_id, glob.value as f64);
            self.edid_map
                .insert(glob.edid.to_ascii_uppercase(), *form_id);
            self.edid_map.insert(glob.edid.clone(), *form_id);
        }
        self.clock_binding = crate::clock::ClockBinding::from_glob_map(glob_map);
    }

    /// セルロード時に REFR の XLOC を VM へ登録する (Step 13)。
    /// 既登録は保持する: スクリプトによる Lock のレベル変更など実行時
    /// 状態を、セル再ロード時の再登録で消さないため。
    pub fn register_lock_data(
        &mut self,
        form_id: FormId,
        level: u8,
        key: Option<FormId>,
        flags: u32,
    ) {
        self.lock_data.entry(form_id).or_insert(VmLockData {
            level,
            key,
            flags,
        });
    }

    /// 参照が錠データ (原典のロックエクストラ) を持つか。
    pub fn has_lock(&self, form_id: FormId) -> bool {
        self.lock_data.contains_key(&form_id)
    }

    /// セルロード時に REFR の XLKR を VM へ登録する (F-23)。
    pub fn register_linked_ref(&mut self, form_id: FormId, linked: FormId) {
        self.linked_refs.insert(form_id, linked);
    }

    /// ドア / コンテナの開閉状態 (GetOpenState) を読む。
    /// 保持形式はテキスト経路 (functions/state.rs) と共通の
    /// locals キー `"{:08X}.openstate"` で、既定は 3 (Closed)。
    /// 状態値: 1 = Open、3 = Closed (遷移中 2 / 4 は即時
    /// 遷移のみのため未保持 = テキスト経路と同じシーム)。
    pub fn get_open_state(&self, form_id: FormId) -> u32 {
        let key = format!("{:08X}.openstate", form_id.0);
        self.locals.get(&key).copied().unwrap_or(3.0) as u32
    }

    /// 開閉状態を書く (SetOpenState / エンジンのドア開閉)。
    /// テキスト経路と同じ正規化: 1 → Open (1)、それ以外 →
    /// Closed (3)。
    pub fn set_open_state(&mut self, form_id: FormId, state: u32) {
        let key = format!("{:08X}.openstate", form_id.0);
        self.locals.insert(key, if state == 1 { 1.0 } else { 3.0 });
    }

    /// 錠レベル (GetLockLevel の原典経路: ロックエクストラの値)。
    /// 錠データが無ければ None (呼び出し側で原典既定 0.0 に落とす)。
    pub fn lock_level_of(&self, form_id: FormId) -> Option<u8> {
        self.lock_data.get(&form_id).map(|l| l.level)
    }

    /// スクリプト可視の施錠状態 (GetLocked の原典経路 FUN_0050f380):
    /// 錠データが無い参照は施錠されていない (0)。錠データがあり解錠
    /// 集合に入っていなければ施錠 (1)。原典の戻り値 2 (FUN_0041cd50
    /// 成立時) の条件は未同定のため 1 に畳む (シーム S13-6)。
    pub fn locked_state(&self, form_id: FormId) -> f32 {
        if !self.has_lock(form_id) {
            return 0.0;
        }
        if self.is_unlocked(form_id) {
            0.0
        } else {
            1.0
        }
    }

    /// Lock コマンドのレベル書き込み (原典 `FUN_00527e70`; 01節 U-5 是正):
    /// レベル引数が 0 でない場合、既存錠のレベルを上書きし、未登録参照へは
    /// 新規のロックエクストラ (`VmLockData`) を作成する。
    pub fn apply_lock_level(&mut self, form_id: FormId, level_arg: i32) {
        if level_arg != 0 {
            let level = level_arg.clamp(0, 255) as u8;
            if let Some(l) = self.lock_data.get_mut(&form_id) {
                l.level = level;
            } else {
                self.lock_data.insert(
                    form_id,
                    VmLockData {
                        level,
                        key: None,
                        flags: 0,
                    },
                );
            }
        }
    }

    /// セルロード時にマップマーカー (XMRK 配置) を VM へ登録する
    /// (S-TP-1)。登録は静的情報の写しで、表示・発見の実行時状態は
    /// 別集合が持つため、再登録で状態は消えない。
    pub fn register_map_marker(&mut self, form_id: FormId, info: VmMapMarker) {
        self.map_markers.insert(form_id, info);
    }

    /// ShowMap (ScriptFunction テーブル idx 85): マーカーを表示状態に
    /// する。原典では表示されたマーカーは地図に現れるが、徒歩で
    /// 到達するまでファストトラベルはできない (発見とは別状態)。
    /// 未登録の ID でも記録する: 登録はロード済みセルの範囲に限られ、
    /// 後から登録された時点で表示行へ反映されるため。
    pub fn show_map_marker(&mut self, form_id: FormId) {
        self.shown_map_markers.insert(form_id);
        println!("[ScriptVm] ShowMap: マーカー {:08X} を表示", form_id.0);
    }

    /// ShowAllMapMarkers: 全マーカー表示を有効にする。
    /// 出荷データでの唯一の実使用は `ShowAllMapMarkers 1 0 0`
    /// (引数 1 = 全表示)。引数 0 の意味は出荷データに現れないため
    /// 呼び出し側で 1 のときだけ本メソッドを呼ぶ。
    pub fn show_all_map_markers(&mut self) {
        self.all_map_markers_shown = true;
        println!("[ScriptVm] ShowAllMapMarkers: 全マーカー表示");
    }

    /// マーカーを発見済みにする (徒歩到達時のエンジン側 API)。
    /// 発見は表示を内包し、屋外マーカーはファストトラベル可能になる。
    pub fn discover_map_marker(&mut self, form_id: FormId) {
        self.discovered_map_markers.insert(form_id);
        self.shown_map_markers.insert(form_id);
    }

    /// Pip-Boy ワールドマップ用の表示行を組み立てる (S-TP-1)。
    /// 登録済みで、表示中 (ShowMap / 全表示 / 発見) かつ初期無効でない
    /// マーカーだけを行にする。名前順で安定させる。
    pub fn visible_map_markers(&self) -> Vec<VmMapMarkerRow> {
        let mut rows: Vec<VmMapMarkerRow> = self
            .map_markers
            .iter()
            .filter(|(id, _)| {
                !self.disabled_objects.contains(id)
                    && (self.all_map_markers_shown
                        || self.shown_map_markers.contains(id)
                        || self.discovered_map_markers.contains(id))
            })
            .map(|(id, m)| {
                let discovered = self.discovered_map_markers.contains(id);
                VmMapMarkerRow {
                    name: m.name.clone(),
                    position: [m.position[0], m.position[1]],
                    discovered,
                    can_fast_travel: discovered && !m.is_interior,
                }
            })
            .collect();
        rows.sort_by(|a, b| a.name.cmp(&b.name));
        rows
    }

    /// ForceTerminalBack (ScriptFunction テーブル idx 547): 現在の
    /// ターミナルセッションへ「戻る」要求を記録する。消費は
    /// ターミナル側の責務 (項目スクリプト実行直後の 1 点で差分を見る)。
    pub fn request_terminal_back(&mut self) {
        self.terminal_back_requests += 1;
        println!("[ScriptVm] ForceTerminalBack: ターミナルへ戻る要求");
    }

    /// 単一行のテキストスクリプトステートメントを実行。
    ///
    /// 例:
    /// - `SetStage 0x00012345 10`
    /// - `set bOpen to 1`
    /// - `player.additem 0x000abcde 1`
    /// - `CG00DadREF.evp` (dot 記法: prefix が subject EDID)
    /// - `Unlock`
    pub fn execute_statement(
        &mut self,
        line: &str,
        self_id: Option<FormId>,
    ) -> Result<(), ScriptError> {
        let no_comment = if let Some(pos) = line.find(';') {
            &line[..pos]
        } else {
            line
        };
        let trimmed = no_comment.trim();
        if trimmed.is_empty() {
            return Ok(());
        }

        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.is_empty() {
            return Ok(());
        }

        // dot 記法 subject 解決: `CG00DadREF.evp` や `player.additem` などの
        // `<ObjectRef>.<Command> [args...]` 形式を検出し、prefix を subject FormID に解決する。
        // 参照元: GECK スクリプトリファレンス — "Dot Notation (Object Reference)"
        let (effective_self_id, cmd, cmd_parts) = if let Some(dot_pos) = parts[0].find('.') {
            let prefix = &parts[0][..dot_pos];
            let cmd_after_dot = parts[0][dot_pos + 1..].to_lowercase();
            // prefix を EditorID または特殊キーワードとして解決
            let resolved = if prefix.eq_ignore_ascii_case("player") {
                Some(FormId(0x00000014)) // プレイヤーの固定 FormID
            } else if let Some(&fid) = self.edid_map.get(&prefix.to_ascii_uppercase()) {
                Some(fid)
            } else {
                // グローバル変数名などの場合は prefix スキップ (例: CG00.timer は set コマンドで処理)
                self_id
            };
            // コマンド引数を再構築: dot 後のコマンドと残りの parts
            let mut new_parts = vec![parts[0][dot_pos + 1..].as_ref()];
            new_parts.extend_from_slice(&parts[1..]);
            (resolved, cmd_after_dot, new_parts)
        } else {
            (self_id, parts[0].to_lowercase(), parts.to_vec())
        };

        let cmd = cmd.as_str();
        let parts = cmd_parts;
        match cmd {
            "setstage" => {
                if parts.len() >= 3 {
                    let q_id = self.resolve_form_id(parts[1])?;
                    let stage = parts[2]
                        .parse::<u32>()
                        .map_err(|e| ScriptError::ParseError(e.to_string()))?;
                    self.set_stage(q_id, stage);
                }
            }
            "setobjectivedisplayed" => {
                // SetObjectiveDisplayed <QuestID> <ObjectiveIndex> <Flag>
                if parts.len() >= 4 {
                    let q_id = self.resolve_form_id(parts[1])?;
                    let obj_idx = parts[2]
                        .parse::<u32>()
                        .map_err(|e| ScriptError::ParseError(e.to_string()))?;
                    let flag = parts[3].parse::<u32>().unwrap_or(0) != 0;
                    self.quest_manager
                        .set_objective_displayed(q_id, obj_idx, flag);
                }
            }
            "set" => {
                // set [var] to [expr...]
                if parts.len() >= 4 && parts[2].eq_ignore_ascii_case("to") {
                    let var_name = parts[1];
                    let expr = parts[3..].join(" ");
                    let val = self.eval_expr(&expr, self_id);
                    let lower_var = var_name.to_ascii_lowercase();
                    // グローバル変数                    // 変数解決 (case-insensitive 検索)
                    let global_key = self
                        .globals
                        .keys()
                        .find(|k| k.eq_ignore_ascii_case(var_name))
                        .cloned();
                    if let Some(k) = global_key {
                        self.globals.insert(k, val);
                    } else if let Some((prefix, sub)) = lower_var.split_once('.') {
                        // 2. Cross reference set (e.g. CG00.timer)
                        let mut target_q_id = None;
                        if let Some(q_id) = self
                            .edid_map
                            .get(prefix)
                            .or_else(|| self.edid_map.get(&prefix.to_ascii_uppercase()))
                        {
                            if self.quest_manager.quests.contains_key(q_id) {
                                target_q_id = Some(*q_id);
                            }
                        }
                        if let Some(q_id) = target_q_id {
                            self.set_quest_script_variable(q_id, sub, val as f64);
                        } else {
                            // 参照元のクエストが見つからない場合 (CG00MomREF など)、
                            // locals.clear() で消えないように globals に永続化する
                            let key = format!("{}.{}", prefix, sub);
                            self.globals.insert(key.clone(), val);
                            self.locals.insert(key, val);
                            self.locals.insert(sub.to_string(), val);
                        }
                    } else {
                        // 3. Local variable set
                        if let Some(q_id) = self_id {
                            if self.quest_manager.quests.contains_key(&q_id) {
                                self.set_quest_script_variable(q_id, &lower_var, val as f64);
                            }
                        }
                        self.locals.insert(lower_var, val);
                    }
                }
            }
            "disableplayercontrols" => {
                // 引数順・省略時の扱いは `ScriptVm::apply_player_controls` 参照
                // (実スクリプトのコメントで実証された GECK 仕様)。
                let args: Vec<f32> = parts[1..]
                    .iter()
                    .map(|p| p.parse::<f32>().unwrap_or(0.0))
                    .collect();
                self.apply_player_controls(&args, false);
                println!(
                    "[Script] DisablePlayerControls: プレイヤー操作無効化 (flags: {:?})",
                    self.player_controls
                );
            }
            "enableplayercontrols" => {
                // 引数順・省略時の扱いは `ScriptVm::apply_player_controls` 参照
                // (実スクリプトのコメントで実証された GECK 仕様)。
                let args: Vec<f32> = parts[1..]
                    .iter()
                    .map(|p| p.parse::<f32>().unwrap_or(0.0))
                    .collect();
                self.apply_player_controls(&args, true);
                println!(
                    "[Script] EnablePlayerControls: プレイヤー操作有効化 (flags: {:?})",
                    self.player_controls
                );
            }
            "imod" => {
                if parts.len() >= 2 {
                    let imod_name = parts[1].to_string();
                    println!("[Script] imod (ImageSpaceModifier 適用): {}", imod_name);
                    self.active_imods.push(imod_name);
                }
            }
            "rimod" => {
                if parts.len() >= 2 {
                    let imod_name = parts[1];
                    println!("[Script] rimod (ImageSpaceModifier 解除): {}", imod_name);
                    self.active_imods
                        .retain(|m| !m.eq_ignore_ascii_case(imod_name));
                }
            }
            "playsound" => {
                if parts.len() >= 2 {
                    let sound_id = parts[1].to_string();
                    println!("[Script] PlaySound: {}", sound_id);
                    self.sound_queue.push(sound_id);
                }
            }
            "triggerscreenblood" => {
                if parts.len() >= 2 {
                    println!("[Script] TriggerScreenBlood: {}", parts[1]);
                }
            }
            "getplayername" => {
                println!("[Script] GetPlayerName: プレイヤー名入力ダイアログ要求");
                self.chargen_events.push("GetPlayerName".to_string());
            }
            "showracemenu" => {
                println!("[Script] ShowRaceMenu: プレイヤー容姿・性別カスタマイズ要求");
                self.chargen_events.push("ShowRaceMenu".to_string());
            }
            // SSBMP (idx 494): SPECIAL ブックメニューを開く。引数は
            // SPECIAL 合計の目標値 (実スクリプト: CG01SpecialBookSCRIPT
            // の OnActivate が `ssbmp 40` を呼ぶ)。SCDA 経路
            // (scda.rs の idx 494 アーム) と同じイベント形式に積む。
            "ssbmp" => {
                let total = if parts.len() >= 2 {
                    parts[1].parse::<i32>().ok()
                } else {
                    None
                };
                match total {
                    Some(n) => {
                        println!("[Script] SSBMP: SPECIAL ブック要求 (合計目標 {})", n);
                        self.chargen_events.push(format!("ssbmp:{}", n));
                    }
                    None => {
                        println!("[Script] SSBMP: SPECIAL ブック要求 (合計目標なし)");
                        self.chargen_events.push("ssbmp".to_string());
                    }
                }
            }
            // SetSPECIALPoints (idx 536): CharGenMenu の SPECIAL
            // ページを開く。引数は合計目標値 (実スクリプト:
            // Vault101ExitScript が `SetSPECIALPoints 40` を呼ぶ)。
            "setspecialpoints" => {
                let total = if parts.len() >= 2 {
                    parts[1].parse::<i32>().ok()
                } else {
                    None
                };
                match total {
                    Some(n) => {
                        println!("[Script] SetSPECIALPoints: CharGen SPECIAL ページ要求 (合計目標 {})", n);
                        self.chargen_events.push(format!("setspecialpoints:{}", n));
                    }
                    None => {
                        println!("[Script] SetSPECIALPoints: CharGen SPECIAL ページ要求 (合計目標なし)");
                        self.chargen_events.push("setspecialpoints".to_string());
                    }
                }
            }
            // AddSpecialPoints (idx 537): CharGenMenu の SPECIAL
            // ページを「追加配分」形で開く。実スクリプト: クエスト
            // Generic (0x000038B2) のステージ 101-110 (Intense
            // Training パーク) が `AddSpecialPoints 1` を呼ぶ。
            // クエストステージ結果は本経路で実行されるため、
            // 本番の発火はこのアームが担う。
            "addspecialpoints" => {
                let extra = if parts.len() >= 2 {
                    parts[1].parse::<i32>().ok()
                } else {
                    None
                };
                match extra {
                    Some(n) => {
                        println!("[Script] AddSpecialPoints: CharGen SPECIAL ページ要求 (追加 {} 点)", n);
                        self.chargen_events.push(format!("addspecialpoints:{}", n));
                    }
                    None => {
                        self.chargen_events.push("addspecialpoints".to_string());
                    }
                }
            }
            // SetTagSkills (idx 538): CharGenMenu のタグページを開く。
            // 引数はタグ指定数 (実スクリプト: Vault101ExitScript が
            // `SetTagSkills 3` を呼ぶ)。
            "settagskills" => {
                let count = if parts.len() >= 2 {
                    parts[1].parse::<u32>().ok()
                } else {
                    None
                };
                match count {
                    Some(n) => {
                        println!("[Script] SetTagSkills: CharGen タグページ要求 ({} 個)", n);
                        self.chargen_events.push(format!("settagskills:{}", n));
                    }
                    None => {
                        println!("[Script] SetTagSkills: CharGen タグページ要求 (個数なし)");
                        self.chargen_events.push("settagskills".to_string());
                    }
                }
            }
            // AddToFaction (idx 383) / RemoveFromFaction (idx 384):
            // テキスト経路センサスで無言消失が判明した分
            // (TEXTPATH-CENSUS-REPORT)。本体は VM ヘルパに共通化し、
            // AST ディスパッチ (functions/ai_combat.rs) と共有する。
            "addtofaction" => {
                if parts.len() >= 2 {
                    if let Ok(faction) = self.resolve_form_id(parts[1]) {
                        let rank = if parts.len() >= 3 {
                            self.eval_expr(parts[2], effective_self_id)
                        } else {
                            0.0
                        };
                        let target = effective_self_id.unwrap_or(FormId(0x14));
                        self.add_to_faction(target, faction, rank);
                    }
                }
            }
            "removefromfaction" => {
                let target = effective_self_id.unwrap_or(FormId(0x14));
                let faction = if parts.len() >= 2 {
                    self.resolve_form_id(parts[1]).ok()
                } else {
                    None
                };
                self.remove_from_faction(target, faction);
            }
            // RewardKarma (idx 516): 金額は数値・変数・クエスト変数
            // 参照 (DialogueRivetCity.Donation 等) のいずれでも来る。
            "rewardkarma" => {
                if parts.len() >= 2 {
                    let amount = self.eval_expr(parts[1], effective_self_id);
                    self.reward_karma(amount);
                }
            }
            // SetPlayerTagSkill (idx 461): (スキル名 | AV 番号, スロット)。
            "setplayertagskill" => {
                if parts.len() >= 3 {
                    let av_index = fo3_esm::actor_values::av_index_of(parts[1])
                        .map(|i| i as u32)
                        .or_else(|| parts[1].parse::<u32>().ok());
                    if let (Some(av), Ok(slot)) = (av_index, parts[2].parse::<u32>()) {
                        self.set_player_tag_skill(av, slot);
                    }
                }
            }
            // EquipItem (idx 238) / UnequipItem (idx 239): VM 内の
            // 装備ストアへ記録する (GetEquipped が読む)。
            "equipitem" => {
                if parts.len() >= 2 {
                    if let Ok(item) = self.resolve_form_id(parts[1]) {
                        let target = effective_self_id.unwrap_or(FormId(0x14));
                        self.equip_item(target, item);
                    }
                }
            }
            "unequipitem" => {
                if parts.len() >= 2 {
                    if let Ok(item) = self.resolve_form_id(parts[1]) {
                        let target = effective_self_id.unwrap_or(FormId(0x14));
                        self.unequip_item(target, item);
                    }
                }
            }
            // ShowMap (idx 85) / ShowAllMapMarkers / ForceTerminalBack
            // (idx 547): S-TP-1 / S-TP-2 のテキスト経路。本体は VM
            // ヘルパにあり、AST ディスパッチ (functions/control.rs) と
            // SCDA 経路 (scda.rs) と共有する。ShowMap の末尾フラグは
            // 出荷データでは 0 しか現れないため受け取るだけにする。
            "showmap" => {
                if parts.len() >= 2 {
                    if let Ok(marker) = self.resolve_form_id(parts[1]) {
                        self.show_map_marker(marker);
                    }
                }
            }
            "showallmapmarkers" => {
                let flag = if parts.len() >= 2 {
                    self.eval_expr(parts[1], effective_self_id)
                } else {
                    1.0
                };
                if flag != 0.0 {
                    self.show_all_map_markers();
                }
            }
            "forceterminalback" => {
                self.request_terminal_back();
            }
            // メニュー系の記録スタブ (ShowBarterMenu / ShowRepairMenu の
            // 既存先例と同じ形): 受信側 UI が無いコマンドは表示キューへ
            // 記録し、無言で消さない。OpenTeammateContainer (idx 456)、
            // ShowBarberMenu (idx 497)、ShowPlasticSurgeonMenu
            // (idx 498) は会話 INFO 開始スクリプトに実使用がある。
            // ShowTutorialMenu は正典表に無く、出荷データの実使用
            // (QUST 0x00059C85 ステージ 212) が根拠。
            "openteammatecontainer" => {
                self.show_messages.push("[TeammateContainer]".to_string());
            }
            "showbarbermenu" => {
                self.show_messages.push("[BarberMenu]".to_string());
            }
            "showplasticsurgeonmenu" => {
                self.show_messages.push("[PlasticSurgeonMenu]".to_string());
            }
            "showtutorialmenu" => {
                self.show_messages.push("[TutorialMenu]".to_string());
            }
            // MatchRace (idx 485): dot 記法の対象 (effective_self_id)
            // の種族を引数のアクターへ合わせる。実スクリプト: CG00
            // ステージ 65 と Vault101ExitScript GameMode。
            "matchrace" => {
                if parts.len() >= 2 {
                    if let (Some(target), Ok(source)) = (
                        effective_self_id,
                        self.resolve_form_id(parts[1]),
                    ) {
                        if !self.apply_match_race(target, source) {
                            println!(
                                "[Script] MatchRace: 複写元の種族が未解決のため記録しません (対象 {:08X})",
                                target.0
                            );
                        }
                    }
                }
            }
            // MatchFaceGeometry (idx 479): 引数は (複写元, 顔テンプ
            // レート) の順。実スクリプト: CG00 ステージ 65。
            "matchfacegeometry" => {
                if parts.len() >= 3 {
                    if let (Some(target), Ok(source), Ok(template)) = (
                        effective_self_id,
                        self.resolve_form_id(parts[1]),
                        self.resolve_form_id(parts[2]),
                    ) {
                        self.apply_match_face_geometry(target, source, template);
                    }
                }
            }
            "addscriptpackage" | "player.addscriptpackage" => {
                if parts.len() >= 2 {
                    let pkg_name = parts[1].to_string();
                    let target = self_id.unwrap_or(FormId(0x00000014));
                    println!(
                        "[Script] AddScriptPackage: {} (target={:?})",
                        pkg_name, target
                    );
                    self.script_package_requests.push((Some(target), pkg_name));
                }
            }
            "removescriptpackage" | "player.removescriptpackage" => {
                println!("[Script] RemoveScriptPackage");
            }
            "setinchargen" => {
                if parts.len() >= 2 {
                    let flag = parts[1] == "1";
                    self.in_chargen = flag;
                    println!("[Script] SetInCharGen: {} (in_chargen={})", parts[1], flag);
                }
            }
            "setpcyoung" | "player.setpcyoung" => {
                // 原典ハンドラ FUN_0052f5a0: 整数引数 != 0 を若年フラグとして
                // プレイヤーへ設定する。本ポートは要求として記録し、
                // エンジン側の消費者が適用する。
                let on = parts
                    .get(1)
                    .and_then(|p| p.parse::<f32>().ok())
                    .unwrap_or(0.0)
                    != 0.0;
                self.player_age_requests.push(PlayerAgeRequest::SetYoung(on));
                println!("[Script] SetPCYoung: {} (要求を記録)", on);
            }
            "setpctoddler" | "player.setpctoddler" => {
                // 原典ハンドラ FUN_0052f600: 整数引数 != 0 を幼児フラグとして
                // プレイヤーへ設定する (セッター FUN_0076e040 は変更時に
                // アニメーションリセットを伴う)。適用はエンジン側の消費者。
                let on = parts
                    .get(1)
                    .and_then(|p| p.parse::<f32>().ok())
                    .unwrap_or(0.0)
                    != 0.0;
                self.player_age_requests
                    .push(PlayerAgeRequest::SetToddler(on));
                println!("[Script] SetPCToddler: {} (要求を記録)", on);
            }
            "agerace" | "player.agerace" => {
                // 原典ハンドラの本体 FUN_0052f3b0: 種族フォームの年齢連鎖
                // (年長/ 年少リンク) を引数の段数だけ辿り、終端でクランプ
                // してから種族を設定しアクターをリフレッシュする。
                // 連鎖の走査はエンジン側の消費者が種族レコードで行う。
                let steps = parts
                    .get(1)
                    .and_then(|p| p.parse::<f32>().ok())
                    .unwrap_or(0.0) as i32;
                self.player_age_requests
                    .push(PlayerAgeRequest::AgeRace(steps));
                println!("[Script] AgeRace: {} (要求を記録)", steps);
            }
            "additem" | "player.additem" => {
                if parts.len() >= 3 {
                    let item_id = parse_form_id(parts[1])?;
                    let count = parts[2].parse::<u32>().unwrap_or(1);
                    self.add_item(item_id, count);
                }
            }
            "removeitem" | "player.removeitem" => {
                if parts.len() >= 3 {
                    let item_id = parse_form_id(parts[1])?;
                    let count = parts[2].parse::<u32>().unwrap_or(1);
                    self.remove_item(item_id, count);
                }
            }
            "unlock" => {
                if let Some(id) = self_id {
                    self.unlock(id);
                } else if parts.len() >= 2 {
                    let id = parse_form_id(parts[1])?;
                    self.unlock(id);
                }
            }
            "setobjectivecompleted" => {
                // SetObjectiveCompleted <QuestID> <ObjectiveIndex> <Flag>
                if parts.len() >= 4 {
                    let q_id = self.resolve_form_id(parts[1])?;
                    let obj_idx = parts[2]
                        .parse::<u32>()
                        .map_err(|e| ScriptError::ParseError(e.to_string()))?;
                    let obj_text = self
                        .quest_manager
                        .get_objective_text(q_id, obj_idx)
                        .unwrap_or("");
                    println!(
                        "[QuestManager] クエスト 0x{:08X} 目標 {} (\"{}\") 完了",
                        q_id.0, obj_idx, obj_text
                    );
                    if !obj_text.is_empty() {
                        self.quest_manager
                            .notifications
                            .push(format!("[Objective Completed] {}", obj_text));
                    }
                }
            }
            "showmessage" => {
                if parts.len() >= 2 {
                    let msg_id = parts[1];
                    println!("[Script] ShowMessage: {}", msg_id);
                    if !self
                        .show_messages
                        .iter()
                        .any(|m| m.eq_ignore_ascii_case(msg_id))
                    {
                        self.show_messages.push(msg_id.to_string());
                    }
                }
            }
            "playgroup" => {
                // PlayGroup (正典 ScriptFunction テーブル index 19)。
                // ドット記法の対象解決 (effective_self_id) と第 1 引数の
                // グループ名から、SCDA 経路と共通の接続点
                // queue_playgroup へ積む。テキスト経路のディスパッチ
                // (functions::actor) と同じ意味論。
                if let (Some(target), Some(group)) = (effective_self_id, parts.get(1)) {
                    self.queue_playgroup(target, group);
                }
            }
            "playbink" => {
                let bink_file = if let Some(first_quote) = trimmed.find('"') {
                    if let Some(second_quote) = trimmed[first_quote + 1..].find('"') {
                        trimmed[first_quote + 1..first_quote + 1 + second_quote].to_string()
                    } else {
                        trimmed[first_quote + 1..].trim().to_string()
                    }
                } else if parts.len() >= 2 {
                    parts[1].trim_matches('"').to_string()
                } else {
                    String::new()
                };
                if !bink_file.is_empty() {
                    println!("[Script] PlayBink ムービー再生要求: \"{}\"", bink_file);
                    self.play_bink_queue.push(bink_file);
                }
            }
            "moveto" => {
                if parts.len() >= 2 {
                    let target_marker = parts[1].to_string();
                    println!(
                        "[Script] MoveTo 要求: subject={:?}, target={}",
                        effective_self_id, target_marker
                    );
                    self.teleport_requests
                        .push((effective_self_id, target_marker));
                }
            }
            "evaluatepackage" | "evp" => {
                println!(
                    "[Script] EvaluatePackage (AI パッケージ再評価要求): subject={:?}",
                    effective_self_id
                );
                self.evaluate_package_requests.push(effective_self_id);
            }
            "say" => {
                if parts.len() >= 2 {
                    let topic = parts[1].to_string();
                    println!(
                        "[Script] Say (台詞発言要求): topic={:?}, speaker={:?}",
                        topic, effective_self_id
                    );
                    self.push_say(effective_self_id, topic, None);
                }
            }
            "sayto" => {
                // SayTo <Target> <Topic> [Force]
                // 参照元: GECK Wiki `SayTo` — Target に発話させる (Speaker は self_id)
                if parts.len() >= 3 {
                    let topic = parts[2].to_string();
                    // parts[1] = Target (話しかける相手の FormID/EditorID)
                    // Speaker は自分自身 (self_id) が Target に向かって発話
                    let target_id = self.resolve_form_id(parts[1]).ok();
                    println!(
                        "[Script] SayTo (台詞発言要求): topic={:?}, speaker={:?}, target_str={:?}",
                        topic, effective_self_id, parts[1]
                    );
                    self.push_say(effective_self_id, topic, target_id);
                } else if parts.len() == 2 {
                    let topic = parts[1].to_string();
                    println!(
                        "[Script] SayTo (台詞発言要求): topic={:?}, speaker={:?}",
                        topic, effective_self_id
                    );
                    self.push_say(effective_self_id, topic, None);
                }
            }
            "startquest" => {
                // 参照元: 原典 FUN_00525000 — TESQuest::SetEnabled(true)。
                // ステージには触れない (旧実装の stage=10 書込は発明だった)。
                if parts.len() >= 2 {
                    let q_id = self.resolve_form_id(parts[1])?;
                    println!("[Script] StartQuest: 0x{:08X}", q_id.0);
                    self.quest_manager.set_quest_enabled(q_id, true);
                }
            }
            "stopquest" => {
                // 参照元: 原典 FUN_00525050 — TESQuest::SetEnabled(false)。
                // CompleteQuest とは別コマンドで、完了ビットは立てない。
                if parts.len() >= 2 {
                    let q_id = self.resolve_form_id(parts[1])?;
                    println!("[Script] StopQuest: 0x{:08X}", q_id.0);
                    self.quest_manager.set_quest_enabled(q_id, false);
                }
            }
            "completequest" => {
                // 参照元: 原典 FUN_005250a0 → FUN_0055c6b0 — 完了ビット (+0x3C bit1)。
                if parts.len() >= 2 {
                    let q_id = self.resolve_form_id(parts[1])?;
                    println!("[Script] CompleteQuest: 0x{:08X}", q_id.0);
                    self.quest_manager.complete_quest(q_id);
                }
            }
            "enable" => {
                // 対象は dot 記法で解決した subject (effective_self_id)。
                // 以前は self_id を見ており、`RadioEnclaveRef.Enable`
                // のような参照指定の行が無言で無効だった
                // (DLC02OA1 ステージ 0 Result Script の行そのもの)。
                if let Some(id) = effective_self_id {
                    self.enabled_objects.insert(id);
                    self.disabled_objects.remove(&id);
                }
            }
            "disable" => {
                if let Some(id) = effective_self_id {
                    self.disabled_objects.insert(id);
                    self.enabled_objects.remove(&id);
                }
            }
            "return" => {
                // Return は execute_block で中断フラグとして検出される
            }
            _ => {
                // スクリプト被覆拡大モジュールへの橋渡し: AST 経路では
                // functions::dispatch が先に受けるため通常ここへは
                // 来ないが、execute_statement を直接叩く呼び出しでも
                // 同じ実装へ届くようにする。引数トークンは数値なら
                // Number、それ以外 (引用符は外す) は Variable として
                // 渡し、解決は各アームの寛容ヘルパーに委ねる。
                let bridged = if !cmd.contains('.') {
                    let exprs: Vec<crate::parser::Expr> = parts[1..]
                        .iter()
                        .map(|t| {
                            let t = t.trim_matches('"');
                            // 0x 形式の FormID リテラルは数値として渡す
                            // (AST パーサが 0x リテラルを Number 化する
                            // のと等価)。
                            if let Ok(fid) = parse_form_id(t) {
                                if t.len() > 2 && (t.starts_with("0x") || t.starts_with("0X")) {
                                    return crate::parser::Expr::Number(fid.0 as f32);
                                }
                            }
                            let numeric = t
                                .chars()
                                .next()
                                .map(|c| c.is_ascii_digit() || c == '-')
                                .unwrap_or(false);
                            match t.parse::<f32>() {
                                Ok(n) if numeric => crate::parser::Expr::Number(n),
                                _ => crate::parser::Expr::Variable(t.to_string()),
                            }
                        })
                        .collect();
                    matches!(
                        crate::functions::dispatch(cmd, &exprs, effective_self_id, self),
                        Ok(Some(_))
                    )
                } else {
                    false
                };
                if !bridged {
                    // 正典テーブルに実在するのにハンドラが無いコマンドは、
                    // 無言で消さず記録する (SCDA 経路の seam 記録と同方針。
                    // TEXTPATH-CENSUS-REPORT の残シーム一覧が対象)。
                    // ドット再帰の場合は葉側の呼び出しが自分を記録する。
                    if !cmd.contains('.')
                        && crate::scda_table::FUNCTION_TABLE
                            .iter()
                            .any(|f| f.name == cmd)
                    {
                        self.record_dropped_text_command(cmd);
                    }
                    // ドット呼び出し対応 (例: player.moveto, TargetRef.Unlock, TargetRef.SetStage)
                    if let Some((target_str, sub_cmd)) = cmd.split_once('.') {
                        let target_id = if target_str.eq_ignore_ascii_case("player") {
                            Some(FormId(0x00000014))
                        } else if let Ok(fid) = self.resolve_form_id(target_str) {
                            Some(fid)
                        } else {
                            parse_form_id(target_str).ok()
                        };
                        let mut sub_parts = vec![sub_cmd];
                        sub_parts.extend_from_slice(&parts[1..]);
                        let sub_line = sub_parts.join(" ");
                        return self.execute_statement(&sub_line, target_id);
                    }
                }
            }
        }

        Ok(())
    }

    /// GECK スクリプトの単純な二項比較条件式 (例: `bLocked == 1`, `timer > 0`) を評価する。
    pub fn eval_condition_str(&self, expr: &str, self_id: Option<FormId>) -> bool {
        // 前後のカッコや空白を除去
        let clean = expr.trim().trim_matches(|c| c == '(' || c == ')').trim();
        if clean.is_empty() {
            return true;
        }

        // 演算子の検出 (順序重要: ==, !=, <=, >= を優先)
        let op_opt = if let Some(pos) = clean.find("==") {
            Some((pos, 2, "=="))
        } else if let Some(pos) = clean.find("!=") {
            Some((pos, 2, "!="))
        } else if let Some(pos) = clean.find("<=") {
            Some((pos, 2, "<="))
        } else if let Some(pos) = clean.find(">=") {
            Some((pos, 2, ">="))
        } else if let Some(pos) = clean.find('<') {
            Some((pos, 1, "<"))
        } else if let Some(pos) = clean.find('>') {
            Some((pos, 1, ">"))
        } else {
            None
        };

        if let Some((pos, len, op)) = op_opt {
            let left_str = clean[..pos].trim();
            let right_str = clean[pos + len..].trim();

            let left_val = self.eval_expr(left_str, self_id);
            let right_val = self.eval_expr(right_str, self_id);

            match op {
                "==" => (left_val - right_val).abs() < 1e-4,
                "!=" => (left_val - right_val).abs() >= 1e-4,
                "<" => left_val < right_val,
                ">" => left_val > right_val,
                "<=" => left_val <= right_val + 1e-4,
                ">=" => left_val >= right_val - 1e-4,
                _ => true,
            }
        } else {
            // 単一値 (ブール評価): 0 以外なら true
            self.eval_expr(clean, self_id).abs() > 1e-4
        }
    }

    /// 算術式 (加算・減算) または単一トークンを評価して float 値を算出する。
    pub fn eval_expr(&self, expr: &str, self_id: Option<FormId>) -> f32 {
        let clean = expr.trim();
        if let Some((left, right)) = clean.split_once(" - ") {
            return self.eval_expr(left, self_id) - self.eval_expr(right, self_id);
        }
        if let Some((left, right)) = clean.split_once(" + ") {
            return self.eval_expr(left, self_id) + self.eval_expr(right, self_id);
        }
        self.resolve_value(clean, self_id)
    }

    /// 変数名、関数式、または数値リテラルから float 値を解決する。
    pub fn resolve_value(&self, token: &str, self_id: Option<FormId>) -> f32 {
        let trimmed = token.trim();
        let lower = trimmed.to_ascii_lowercase();

        // 1. GECK 組み込み関数の解決
        if lower == "getsecondspassed" {
            return self.delta_time;
        }
        if lower == "getbuttonpressed" {
            // 参照元: GECK Wiki `GetButtonPressed`
            // ボタンが押されていればインデックス (0, 1, ...) を返し、直後に -1 にリセットされる。未押下は -1。
            return self
                .last_button_pressed
                .take()
                .map(|b| b as f32)
                .unwrap_or(-1.0);
        }
        if lower == "getinchargen" {
            // 参照元: GECK Wiki `GetInCharGen`
            return if self.in_chargen { 1.0 } else { 0.0 };
        }
        if lower.starts_with("getstage ") {
            let q_str = lower["getstage ".len()..].trim();
            if let Ok(qid) = self.resolve_form_id(q_str) {
                return self.get_stage(qid) as f32;
            }
        }
        if lower.starts_with("getincell ") {
            // 主語なし GetInCell (自参照が対象)。F-17。
            let cell_str = lower["getincell ".len()..].trim();
            if let (Some(self_ref), Ok(arg_id)) =
                (self_id, self.resolve_form_id(cell_str))
            {
                return self.get_in_cell(self_ref, arg_id) as i32 as f32;
            }
            return 0.0;
        }
        if lower.starts_with("getdeadcount ") {
            // GetDeadCount <ベース> (F-22): VM が保持する
            // ベース単位の死亡数。従来は未実装で 0 を返し、
            // CG04 ローチ全滅のステージ 30 が発火しなかった。
            let base_str = lower["getdeadcount ".len()..].trim();
            if let Ok(base_id) = self.resolve_form_id(base_str) {
                return self.dead_count(base_id) as f32;
            }
            return 0.0;
        }

        // 2. 数値リテラル (小数の先頭ドット .01 に対応)
        let normalized = if trimmed.starts_with('.') {
            format!("0{}", trimmed)
        } else if trimmed.starts_with("-.") {
            format!("-0{}", &trimmed[1..])
        } else {
            trimmed.to_string()
        };
        if let Ok(v) = normalized.parse::<f32>() {
            return v;
        }

        // 3. ローカル変数 / クエスト変数 / アクター相互参照変数
        if let Some((prefix, sub)) = lower.split_once('.') {
            // 参照元: GECK Wiki: Cross-Script Variable Reference (`Reference.Variable` または `Quest.Variable`)
            if let Ok(target_id) = self.resolve_form_id(prefix) {
                // `<参照>.GetInCell <セル>` (F-17): 変数解決より前に
                // 関数形を判定する。
                if let Some(cell_str) = sub.strip_prefix("getincell ") {
                    if let Ok(arg_id) = self.resolve_form_id(cell_str.trim()) {
                        return self.get_in_cell(target_id, arg_id) as i32 as f32;
                    }
                    return 0.0;
                }
                // クエスト変数の解決 (SCDA インスタンス優先)
                if self.quest_manager.quests.contains_key(&target_id) {
                    if let Some(v) = self.get_quest_script_variable(target_id, sub) {
                        return v as f32;
                    }
                }
                // オブジェクトスクリプト変数の解決 (SCDA インスタンス優先)
                if let Some(v) = self.get_attached_script_variable(target_id, sub) {
                    return v as f32;
                }
                // アクター / Placed Reference の正規化キー ("{:08X}.var") で globals および locals を検索
                let hex_key = format!("{:08X}.{}", target_id.0, sub);
                if let Some(&v) = self.globals.get(&hex_key).or_else(|| self.locals.get(&hex_key)) {
                    return v;
                }
                if Some(target_id) == self_id {
                    if let Some(&v) = self.locals.get(sub) {
                        return v;
                    }
                }
            }
            // 通常のキー ("prefix.sub") で globals または locals を検索
            let full_key = format!("{}.{}", prefix, sub);
            if let Some(&v) = self.globals.get(&full_key).or_else(|| self.locals.get(&full_key)) {
                return v;
            }
            if let Some(&v) = self.locals.get(sub) {
                return v;
            }
        } else {
            // プレフィックスなし変数 (timer等) -> locals を優先確認 (同一ブロック内での更新を反映)
            if let Some(&v) = self.locals.get(&lower) {
                return v;
            }
            if let Some(q_id) = self_id {
                if self.quest_manager.quests.contains_key(&q_id) {
                    if let Some(v) = self.get_quest_script_variable(q_id, &lower) {
                        return v as f32;
                    }
                }
            }
        }

        // 4. グローバル変数 (case-insensitive 検索)
        // 参照元: GECK Wiki — スクリプト変数は大文字小文字を区別しない
        if let Some((_, &v)) = self
            .globals
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(trimmed))
        {
            return v;
        }

        // 5. 裸の参照名 (EDID) はその FormID の値として解決する。
        // 原典では参照名は式位置でそのまま参照を表す。従来は
        // ここへ落ちて 0.0 になっており、functions::dispatch 側の
        // form_arg 経由で EDID 引数を取るコマンドが無言で
        // FormId(0) を受け取っていた (実測: CG02 ステージ 35 の
        // `CG02DinerIntercomREF.setTalkingActivatorActor
        // CG02JonasREF` が talker を None に戻し、インターコム
        // 会話が開かなかった)。ローカル/グローバル変数の解決
        // (手順 3/4) より後に置くため、同名変数が優先される。
        if let Ok(id) = self.resolve_form_id(trimmed) {
            return id.0 as f32;
        }

        0.0
    }

    /// 複数行のスクリプトブロック (If / ElseIf / Else / EndIf / Return / Activate 対応) を実行する。
    /// 戻り値: スクリプト内で明示的に `Activate` 命令が実行されたかどうか
    pub fn execute_block(
        &mut self,
        lines: &[String],
        self_id: Option<FormId>,
    ) -> Result<bool, ScriptError> {
        let joined = lines.join("\n");
        let mut parser = crate::parser::Parser::new(&joined);
        let stmts = match parser.parse_statements() {
            Ok(s) => s,
            Err(e) => {
                println!("[VM] AST Parse Error: {:?} in script:\n{}", e, joined);
                return Err(ScriptError::ParseError(e));
            }
        };

        let mut activated = false;
        for stmt in stmts {
            let res = self.execute_ast_statement(&stmt, self_id)?;
            if res.activated {
                activated = true;
            }
            if res.returned {
                break;
            }
        }
        Ok(activated)
    }

    pub fn execute_result_script(
        &mut self,
        script: &str,
        self_id: Option<FormId>,
    ) -> Result<(), ScriptError> {
        let lines: Vec<String> = script.lines().map(|s| s.to_string()).collect();
        self.execute_block(&lines, self_id)?;
        Ok(())
    }

    /// PlayGroup (正典 ScriptFunction テーブル index 19) の再生要求を
    /// 共通キューへ積む。SCDA バイトコード経路 (scda.rs の idx 19) と
    /// テキスト経路 (functions のディスパッチ / execute_statement) は
    /// この接続点を共有し、エンジン側
    /// `fo3_engine::action::process_playgroup_requests` が対象参照の
    /// NiControllerManager 内蔵シーケンス (または KF) を再生する。
    ///
    /// グループ名は Gamebryo のアニメーショングループ語彙であり、
    /// SCDA 経路が列挙値 3 / 4 から生成する "Forward" / "Backward" と
    /// 同じ綴りへ寄せる (テキスト側は小文字で書かれることがある)。
    /// それ以外のグループ名はスクリプトの字面のまま渡す
    /// (シーケンス名照合は fo3_render 側で大文字小文字を区別しない)。
    pub fn queue_playgroup(&mut self, target: FormId, group: &str) {
        let name = if group.eq_ignore_ascii_case("forward") {
            "Forward".to_string()
        } else if group.eq_ignore_ascii_case("backward") {
            "Backward".to_string()
        } else {
            group.to_string()
        };
        self.playgroup_queue.push((target, name));
    }

    /// コンパイル済みバイトコード (`SCDA`) をデコードして実行。
    ///
    pub fn execute_bytecode(
        &mut self,
        bytecode: &[u8],
        self_id: Option<FormId>,
    ) -> Result<(), ScriptError> {
        // The original engine executes the SCDA bytecode, never the
        // SCTX source text. Decode with full grammar validation and
        // run the real interpreter (crate::scda). This low-level
        // entry has no reference list, so reference operands stay
        // unresolved; full execution goes through execute_scpt_block.
        let program = crate::scda::decode(bytecode)
            .map_err(|e| ScriptError::ParseError(e.to_string()))?;
        let ctx = crate::scda::ScriptContext {
            refs: Vec::new(),
            self_ref: self_id,
            action_ref: None,
        };
        let mut instance = crate::scda::ScriptInstance::default();
        crate::scda::execute_all(self, &program, &ctx, &mut instance);
        Ok(())
    }

    /// Execute one block of an SCPT record's SCDA bytecode — the
    /// engine's real runtime path for compiled scripts. The decoded
    /// program is cached per SCPT FormID and the variable instance
    /// persists per (script, attached reference) pair.
    pub fn execute_scpt_block(
        &mut self,
        record: &fo3_esm::ScptRecord,
        self_ref: Option<FormId>,
        block_type: u16,
        action_ref: Option<FormId>,
    ) -> Result<crate::scda::ExecReport, ScriptError> {
        let program = match self.scda_programs.get(&record.form_id) {
            Some(p) => p.clone(),
            None => {
                let decoded = crate::scda::decode(&record.bytecode)
                    .map_err(|e| ScriptError::ParseError(e.to_string()))?;
                let arc = std::sync::Arc::new(decoded);
                self.scda_programs.insert(record.form_id, arc.clone());
                arc
            }
        };
        let ctx = crate::scda::ScriptContext {
            refs: crate::scda::ref_entries(&record.ref_objects, &record.ref_vars),
            self_ref,
            action_ref,
        };
        let key = (record.form_id, self_ref.unwrap_or(record.form_id));
        let mut instance = self
            .scda_instances
            .remove(&key)
            .unwrap_or_else(|| crate::scda::ScriptInstance::new(record.local_vars.len()));
        let report = crate::scda::execute_block(self, &program, &ctx, &mut instance, Some(block_type));
        self.scda_instances.insert(key, instance);
        Ok(report)
    }

    /// Decode (or fetch from the per-record cache) the SCDA program
    /// for a script record. Used by the event dispatcher to inspect
    /// `Begin` blocks (types and parameters) before dispatching.
    pub fn scda_program(
        &mut self,
        record: &fo3_esm::ScptRecord,
    ) -> Result<std::sync::Arc<crate::scda::Program>, ScriptError> {
        match self.scda_programs.get(&record.form_id) {
            Some(p) => Ok(p.clone()),
            None => {
                let decoded = crate::scda::decode(&record.bytecode)
                    .map_err(|e| ScriptError::ParseError(e.to_string()))?;
                let arc = std::sync::Arc::new(decoded);
                self.scda_programs.insert(record.form_id, arc.clone());
                Ok(arc)
            }
        }
    }

    /// Like [`Self::execute_scpt_block`], but only the blocks of the
    /// requested type for which `gate` returns true are entered. The
    /// event dispatcher uses this to honour `Begin` parameters (the
    /// activator restriction of `Begin OnActivate <ref>`, the menu
    /// type of `Begin MenuMode <type>`).
    pub fn execute_scpt_block_where(
        &mut self,
        record: &fo3_esm::ScptRecord,
        self_ref: Option<FormId>,
        block_type: u16,
        action_ref: Option<FormId>,
        gate: &dyn Fn(&crate::scda::Block, &crate::scda::ScriptContext) -> bool,
    ) -> Result<crate::scda::ExecReport, ScriptError> {
        let program = self.scda_program(record)?;
        let ctx = crate::scda::ScriptContext {
            refs: crate::scda::ref_entries(&record.ref_objects, &record.ref_vars),
            self_ref,
            action_ref,
        };
        let key = (record.form_id, self_ref.unwrap_or(record.form_id));
        let mut instance = self
            .scda_instances
            .remove(&key)
            .unwrap_or_else(|| crate::scda::ScriptInstance::new(record.local_vars.len()));
        let report =
            crate::scda::execute_block_where(self, &program, &ctx, &mut instance, block_type, gate);
        self.scda_instances.insert(key, instance);
        Ok(report)
    }

    /// Execute a decoded SCDA program's top level (INFO / TERM /
    /// QUST-stage result scripts) with a caller-supplied context.
    pub fn execute_scda(
        &mut self,
        program: &crate::scda::Program,
        ctx: &crate::scda::ScriptContext,
        instance: &mut crate::scda::ScriptInstance,
    ) -> crate::scda::ExecReport {
        crate::scda::execute_block(self, program, ctx, instance, None)
    }
}

/// 文字列から FormID をパース (0x16進数または10進数)。
fn parse_form_id(s: &str) -> Result<FormId, ScriptError> {
    let clean = s.trim();
    if let Some(hex) = clean
        .strip_prefix("0x")
        .or_else(|| clean.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16)
            .map(FormId)
            .map_err(|e| ScriptError::ParseError(e.to_string()))
    } else {
        clean
            .parse::<u32>()
            .map(FormId)
            .map_err(|e| ScriptError::ParseError(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GUI レーン (2026-12-16): ステージ結果スクリプト経路
    /// (execute_statement) の chargen 系コマンド配線。
    /// 実スクリプト: CG00 ステージ 65 の MatchRace /
    /// MatchFaceGeometry、クエスト Generic ステージ 101 の
    /// AddSpecialPoints、本の OnActivate と同じ SSBMP 形式。
    #[test]
    fn test_chargen_statement_arms() {
        let mut vm = ScriptVm::new();
        let dad_ref = FormId(0x0002EA4D);
        vm.edid_map
            .insert("CG01DADREF".to_string(), dad_ref);
        vm.edid_map
            .insert("CGMATCHFACE".to_string(), FormId(0x00071F09));
        vm.player_race = FormId(0x000038E6); // Asian

        // MatchRace: 対象の種族上書きがプレイヤー種族で記録される
        vm.execute_statement("CG01DadREF.MatchRace player", None)
            .unwrap();
        assert_eq!(vm.actor_race_overrides.get(&dad_ref), Some(&FormId(0x000038E6)));

        // MatchFaceGeometry: (対象, 複写元, テンプレート) で記録される
        vm.execute_statement(
            "CG01DadREF.MatchFaceGeometry player CGMatchFace",
            None,
        )
        .unwrap();
        assert_eq!(
            vm.face_match_requests,
            vec![(dad_ref, FormId(0x14), FormId(0x00071F09))]
        );

        // SSBMP / AddSpecialPoints: 引数付きイベントが積まれる
        vm.execute_statement("ssbmp 40", None).unwrap();
        vm.execute_statement("AddSpecialPoints 1", None).unwrap();
        assert_eq!(
            vm.chargen_events,
            vec!["ssbmp:40".to_string(), "addspecialpoints:1".to_string()]
        );

        // プレイヤー種族が未初期化なら MatchRace は記録しない
        let mut vm2 = ScriptVm::new();
        vm2.edid_map.insert("CG01DADREF".to_string(), dad_ref);
        vm2.execute_statement("CG01DadREF.MatchRace player", None)
            .unwrap();
        assert!(vm2.actor_race_overrides.is_empty());
    }

    #[test]
    fn test_playgroup_text_paths_enqueue() {
        // PlayGroup (ScriptFunction テーブル index 19) は SCDA 経路では
        // 実装済みだったが、テキスト経路 (INFO 開始/終了スクリプトや
        // クエストのステージ結果スクリプトが通る AST / 文字列実行) に
        // ハンドラが無く、実データの 9 件が無言で落ちていた
        // (遺伝子プロジェクターの昇降ほか)。両経路とも共通キューへ
        // 積まれることを固定する。
        let target = FormId(0x000438EA);
        let mut vm = ScriptVm::new();
        vm.edid_map
            .insert("CG00GENEPROJECTORREF".to_string(), target);
        vm.edid_map
            .insert("CG00GeneProjectorREF".to_string(), target);

        // AST 経路 (execute_result_script = 会話結果スクリプトの実行口):
        // 小文字の字面が SCDA と同じ "Forward" へ寄せられる。
        vm.execute_result_script("CG00GeneProjectorREF.playgroup forward 0", None)
            .unwrap();
        assert_eq!(vm.playgroup_queue, vec![(target, "Forward".to_string())]);

        // 文字列経路 (execute_statement 直呼び) でも同じ結果になる。
        vm.playgroup_queue.clear();
        vm.execute_statement("CG00GeneProjectorREF.playgroup backward 0", None)
            .unwrap();
        assert_eq!(vm.playgroup_queue, vec![(target, "Backward".to_string())]);

        // 主語なし (対象スクリプト自身への発行) は self_id が対象になる。
        vm.playgroup_queue.clear();
        vm.execute_result_script("playgroup Forward 0", Some(target))
            .unwrap();
        assert_eq!(vm.playgroup_queue, vec![(target, "Forward".to_string())]);
    }

    #[test]
    fn test_script_vm_statement_execution() {
        let mut vm = ScriptVm::new();
        let quest_id = FormId(0x00014E89);
        let item_id = FormId(0x0000000F); // Caps

        // SetStage テスト
        vm.execute_statement("SetStage 0x00014E89 10", None)
            .unwrap();
        assert_eq!(vm.get_stage(quest_id), 10);

        // AddItem テスト
        vm.execute_statement("player.additem 0x0000000F 100", None)
            .unwrap();
        assert_eq!(vm.get_item_count(item_id), 100);

        // Unlock テスト
        let door_id = FormId(0x00035DA9);
        vm.execute_statement("Unlock", Some(door_id)).unwrap();
        assert!(vm.is_unlocked(door_id));

        // Result Script テスト
        let script = "SetStage 0x00014E89 20\nplayer.additem 0x0000000F 50";
        vm.execute_result_script(script, None).unwrap();
        assert_eq!(vm.get_stage(quest_id), 20);
        assert_eq!(vm.get_item_count(item_id), 150);

        // EditorID 逆引き & SetObjectiveDisplayed テスト
        vm.edid_map.insert("MQ01".to_string(), quest_id);
        vm.execute_statement("SetStage MQ01 30", None).unwrap();
        assert_eq!(vm.get_stage(quest_id), 30);
        assert!(vm.quest_manager.get_stage_done(quest_id, 30));

        vm.execute_statement("SetObjectiveDisplayed MQ01 10 1", None)
            .unwrap();
        assert!(vm.quest_manager.is_objective_displayed(quest_id, 10));

        // ステージスクリプト自動連鎖実行テスト
        let q_mq01 = FormId(0x00014E87);
        let mut test_quest = fo3_esm::QuestRecord {
            form_id: q_mq01,
            editor_id: "MQ01".to_string(),
            name: "Following in His Footsteps".to_string(),
            ..Default::default()
        };
        test_quest.stages.push(fo3_esm::QuestStage {
            index: 20,
            flags: 0,
            script_sources: vec![
                "player.additem 0x0000000F 25\nSetObjectiveDisplayed MQ01 20 1".to_string(),
            ],
            entries: Vec::new(),
        });
        test_quest.objectives.push(fo3_esm::QuestObjective {
            index: 20,
            text: "Speak to Colin Moriarty".to_string(),
            targets: Vec::new(),
        });
        vm.quest_manager.register_quest(test_quest);
        vm.edid_map.insert("MQ01".to_string(), q_mq01);

        // SetStage MQ01 20 を実行 → Result Script は pending_stage_scripts へ積まれる (遅延実行)
        vm.execute_statement("SetStage MQ01 20", None).unwrap();
        assert_eq!(vm.get_stage(q_mq01), 20);

        // pending_stage_scripts を手動で消化 (app.rs の update() が行う処理を模倣)
        while let Some((_quest_id, _stage, script)) = vm.pending_stage_scripts.pop_front() {
            let lines: Vec<String> = script.lines().map(|s| s.to_string()).collect();
            let _ = vm.execute_block(&lines, Some(q_mq01));
        }

        assert_eq!(vm.get_item_count(item_id), 175); // 150 + 25
        assert!(vm.quest_manager.is_objective_displayed(q_mq01, 20));
        assert!(vm
            .quest_manager
            .notifications
            .iter()
            .any(|n| n.contains("Speak to Colin Moriarty")));
    }
}
