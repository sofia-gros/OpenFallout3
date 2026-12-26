use fo3_esm::types::FormId;
use fo3_esm::{EsmMasterContext, PackRecord, PackType, ScheduleInstant};
use fo3_script::ScriptVm;
use std::collections::HashMap;

pub struct ActorAiState {
    pub form_id: FormId,
    pub base_form_id: FormId,
    /// NPCのベースパッケージ群
    pub base_packages: Vec<FormId>,
    /// スクリプトで追加されたパッケージ群
    pub script_packages: Vec<FormId>,
    /// 現在アクティブなパッケージ
    pub current_package: Option<FormId>,
    /// 描画層へ Idle 適用済みのパッケージ。
    /// `current_package` と異なる間は未適用であり、描画層
    /// (`action::apply_active_package_idles`) がそのパッケージの
    /// Idle Collection (IDLA→IDLE→MODL) を解決してアクターへ適用する。
    pub applied_idle_pack: Option<FormId>,
    /// パッケージ Idle Collection (IDLT) の経過タイマー秒数 (02節 M6 是正)
    pub idle_timer: f32,
    /// パッケージ Idle Collection の現在選択インデックス (IDLF 順次/ランダム切替用)
    pub idle_index: usize,
    /// 敵対 NPC の次回射撃までのクールダウン秒数 (02節 U4 是正)
    pub combat_cooldown: f32,
    /// Patrol パッケージの現在巡回先マーカー (XLKR 連鎖追跡用; 02節 U5 是正)
    pub patrol_target: Option<FormId>,
    /// 現在のパッケージが有効化した通算時刻 (abs hours)。
    /// PSDT の time=Any + duration>0 は開始からの経過で失効するため保持する。
    pub package_started_abs: Option<f64>,
    /// 現在解決されているゴール参照 (Change セクション発火判定用)
    pub current_goal: Option<FormId>,
    /// 直近に発火した手続きセクションの Idle マーカー (IDLE レコード参照。
    /// アニメーション再生は描画層の責務で、ここでは解決結果だけを保持する)
    pub current_idle_marker: Option<FormId>,
    /// 算出された移動経路
    pub current_path: Option<fo3_navigation::NavPath>,
    /// 移動経路の現在の目標インデックス
    pub path_target_index: usize,
    /// パッケージ手続きが完了したか (Travel / Escort の目標到着で確定)。
    /// 原典では Travel パッケージは目標へ到着した時点で手続きが完了し、
    /// End セクションと所有者スクリプトの OnPackageDone ブロック
    /// (SCDA ブロック種別 16、`Begin OnPackageDone <PACK>` のコンパイル
    /// 形。CG01DadSCRIPT の SCDA 実測で確定) が発火する。従来は完了の
    /// 検出自体が無く、到着しても何も起きなかった。
    pub package_completed: bool,
    /// 手続き完了済みのパッケージ集合 (到着 / 会話開始で記録)。
    /// `package_completed` は現在のパッケージ専用の単一ビットであり、
    /// 完了した上位パッケージが次のパッケージの完了後に再選択されて
    /// 経路再算出を繰り返す欠陥 (CG02 Andy の CutCake⇄Patrol 振動、
    /// CG02-DRIVE-REPORT のセンサス参照) を防ぐため、完了は
    /// パッケージ単位でも保持する。原典では手続きの実行状態は
    /// パッケージごとに保持される (decomp BaseProcess の
    /// GetPackageState / SetPackageExecutionState と
    /// TESPackage::IsPackageDoneForActor)。集合からの解除
    /// (再武装) は、そのパッケージ自身の条件・スケジュールが
    /// 一度不成立になったときだけ行う。
    pub completed_packages: std::collections::HashSet<FormId>,
    /// 現在の有効化について End セクションを発火済みか。
    /// 完了時と切替時で二重に発火しないための記録。
    pub end_section_fired: bool,
    /// 経路を算出した対象パッケージ。EvaluatePackage 等で外部から
    /// `current_package` が差し替えられた場合、算出済み経路は旧
    /// パッケージのものであるため、対象が変われば再算出する。
    pub path_for: Option<FormId>,
    /// 経路算出時点の (アクター位置, 目標位置)。どちらかが大きく
    /// 動いた場合のみ再算出する (毎フレームの再算出を避ける)。
    pub path_anchor: (glam::Vec3, glam::Vec3),
    /// 移動層 (`update_actors`) が現在の経路を歩き切ったか。
    /// 経路の終点は目標マーカーそのものではなく目標を含む NavMesh
    /// 三角形の中心であるため、到着判定はこの消費済み信号と
    /// 目標への実距離の併用になる (ai.rs の到着判定参照)。
    pub path_exhausted: bool,
    /// 経路算出時に記録した、経路終点 (目標側 NavMesh 三角形の中心)
    /// から目標位置までの距離。到着判定の許容側に使う実測値。
    pub path_goal_snap: f32,
    /// 現在パッケージの Idle クリップが描画層へ適用済みか
    /// (`action::apply_active_package_idles` が維持する)。
    /// ロコモーション層 (`crate::npc_locomotion`) の所有権判定に使う:
    /// パッケージのクリップが体を駆動している間はロコモーションを
    /// 適用しない。IDLA を持たないパッケージ (CG01 Dad の全
    /// パッケージ等) では false のままとなり、体はロコモーションが
    /// 駆動する (原典では IDLA は手続き用 Idle の指定であり、通常の
    /// 立位/歩行は移動状態から駆動される)。
    pub package_clip_applied: bool,
    /// ロコモーション層が適用した移動ステート。None はロコモーション
    /// 未適用 (パッケージ/スクリプトのクリップが体を所有している)。
    pub locomotion: Option<crate::player::LocomotionState>,
    /// 家具着席の進行状態 (S-NPC-4)。椅子等の FURN 配置を目標とする
    /// パッケージで到着したアクターは `crate::furniture` が着席
    /// シーケンス (進入クリップ→着席アイドル→退出クリップ) を駆動
    /// する。None は未着席。
    pub furniture: Option<crate::furniture::FurnitureUse>,
    /// 現在の有効化で会話開始済みの Dialogue パッケージ (S-NPC-12)。
    /// Dialogue 手続きは目標へ接近して会話を 1 回開始したら完了で
    /// あり、同じ有効化の間は再開始しない (会話の結果スクリプトが
    /// ステージを進め、条件が閉じるのが出荷データ側の連鎖)。
    /// パッケージ切替で初期化される。
    pub dialogue_greeted: Option<FormId>,
    /// 現在再生中のスクリプト/SNAM アイドルの EDID (CG01 Dad しゃがみ等、
    /// KF 内部シーケンス名に `crouch` を含まない持続姿勢の保持判定に使う)。
    pub active_idle_edid: Option<String>,
    /// `PackType::Find` 家具探索パッケージが予約した `(pack_id, chair_refr)`。
    /// 例: `CG03AmataSitInClass` (`PTDT type=2, object_type=0x0B (Furniture)`)。
    pub find_furniture_target: Option<(FormId, FormId)>,
}

/// 配置 (REFR) の静的詳細: 位置・回転・ベースレコード。
///
/// パッケージ目標の位置解決 (`AiManager::refr_positions`) は位置
/// だけを持つが、家具着席 (S-NPC-4) は椅子 REFR の向き (着席時の
/// 体の向き) とベース (FURN 判定) を必要とする。ローダーがロード
/// 結果へ全配置分を記録し (`LoadedSceneResult::refr_placements`)、
/// 世界の取り込み点でここへ吸収する。
#[derive(Clone, Copy, Debug)]
pub struct RefrPlacement {
    /// 配置位置 (ワールド)。
    pub position: glam::Vec3,
    /// 配置回転 (Euler XYZ、REFR レコードの生値。合成は Rz·Ry·Rx)。
    pub rotation: glam::Vec3,
    /// ベースレコードの FormID。
    pub base_object: FormId,
}

#[derive(Default)]
pub struct AiManager {
    pub actors: HashMap<FormId, ActorAiState>,
    /// 死亡したアクターの REFR FormID 集合。
    /// 戦闘解決で死亡が確定したアクターは `mark_dead` でここへ入り、
    /// 以後パッケージ評価と経路移動の対象から外れる (死亡伝播。
    /// Step 5 でシームとして残されていた接続)。
    pub dead: std::collections::HashSet<FormId>,
    /// 起動済みラグドールの保持状態 (REFR FormID -> 状態)。
    /// 死亡後の姿勢駆動の所在を示す死亡状態の一部としてここに置く
    /// (Step 18。構築・駆動の本体は `crate::ragdoll`)。
    pub ragdolls: HashMap<FormId, crate::ragdoll::ActiveRagdoll>,
    /// 体がまだ存在しないアクターへの MoveTo 配置の保留分
    /// (配置 FormID -> (位置, マーカー回転 Euler))。
    ///
    /// 原典の MoveTo は参照 (配置レコード) の位置を書き換える操作で
    /// あり、体の有無に依存しない。本ポートではテレポート要求の消化が
    /// 実体化同期より先に走るため、Enable と同じ連鎖で MoveTo される
    /// アクター (実測: CG01 ステージ 0 の CG01DadREF) は消化時点で
    /// 体が無く、要求が無言で消えていた。消化側がここへ保留し、
    /// 実体化 (`materialize_actor`) が構築位置として消費する。
    /// 保留値は (位置, 回転, 移動先セル)。セル跨ぎの MoveTo
    /// (F-25) では移動先セルがアクターの所属セルと異なる
    /// ため、実体化側はこのセルを対象に判定する。
    pub pending_moveto: HashMap<FormId, (glam::Vec3, glam::Vec3, u32)>,
    /// ロード済みセルの全配置 (REFR) の静的位置 (配置 FormID -> 位置)。
    ///
    /// パッケージの移動目標はマーカー等の配置参照が普通であり
    /// (実測: CG01 Dad の全 Travel 目標は XMarkerHeading 配置)、
    /// シーンアクターだけの位置表では目標位置が引けず経路が永遠に
    /// 算出されなかった。ローダーがロード結果へ全配置分を記録し
    /// (`LoadedSceneResult::refr_positions`)、世界の取り込み点で
    /// ここへ吸収する。アクター自身の位置はシーン側の実位置が正
    /// であり、本表はアクターでない配置の解決に使う。
    pub refr_positions: HashMap<FormId, glam::Vec3>,
    /// トリガー体積の台帳 (XPRM を持ちトリガーブロックを含む
    /// スクリプトが付いた配置)。定義と侵入判定・発火は
    /// `crate::triggers` が担い、本フィールドは台帳の置き場
    /// (配置データの保持場所を refr_positions と揃える)。
    pub trigger_volumes: Vec<crate::triggers::TriggerVolume>,
    /// ロード済みセルの全配置 (REFR) の静的詳細 (配置 FormID ->
    /// 位置・回転・ベース)。`refr_positions` と同じ取り込み点で
    /// 吸収し、同じ除去点で落とす (家具着席 S-NPC-4 が消費)。
    pub refr_details: HashMap<FormId, RefrPlacement>,
    /// 配置参照 (REFR) の所有情報 (`XOWN` / `XRNK`: 配置 FormID -> (所有者 FormID, 必要ランク))。
    /// NPC が自身の所有ドアや所属派閥の施錠ドアを開閉できるか判定するために使用する。
    pub refr_owners: HashMap<FormId, (FormId, i32)>,
    /// 会話開始が成立した Dialogue パッケージ手続き (アクター REFR,
    /// 会話相手 REFR) の未発火分 (S-NPC-12)。`update` が接近完了の
    /// 順に積み、`GameState::dispatch_dialogue_starts` が会話状態の
    /// 構築 (相手がプレイヤーの場合は強制挨拶) へ変換して空にする
    /// (`completed_events` と同じ引き渡し形)。
    pub dialogue_events: Vec<(FormId, FormId)>,
    /// 構築済みで殻の引き取り待ちの会話状態 (S-NPC-12)。
    /// `GameState::take_pending_dialog` で殻が 1 回だけ受け取る。
    pub pending_dialog: Option<crate::ui::DialogState>,
    /// スクリプトの Activate 要求から生じた遷移要求 (例: `Vault101ExitDoor` の
    /// セル遷移 `DoorTransition`)。`GameState::take_pending_interact_request` で
    /// 殻が引き取る。
    pub pending_interact_request: Option<crate::action::InteractRequest>,
    /// 視線・対面の目標 (アクター REFR -> 目標 REFR) (S-NPC-1)。
    /// スクリプト `Look` コマンドの VM ローカル (書く側だけが存在し
    /// 読み手が居なかった) と Dialogue パッケージの会話相手から
    /// 供給され、`crate::look_at` が体と頭の向きへ変換する。
    pub look_targets: HashMap<FormId, FormId>,
    /// プレイヤーに対する最大検知レベル (0.0=未検知 .. 1.0=検知; 02節 M4/U4 是正)
    pub player_detection_level: f32,
    /// プレイヤーを検知している NPC 一覧
    pub detected_by: Vec<FormId>,
    /// プロセス階層間引き用のフレームカウンタ (02節 D1 是正)
    pub update_tick: u64,
    /// 家具アイドル集合の解決キャッシュ (S-NPC-4)。出荷 IDLE
    /// レコード群 (SitDown / StandUp グループと ChairDynamicIdle)
    /// から初回に構築し使い回す。
    pub furniture_idles: Option<crate::furniture::FurnitureIdleSet>,
    /// 瞬きドライバのアクター別タイマー (S-NPC-2)。
    /// `crate::look_at` が顔重みの合成点で進める。
    pub blink_states: HashMap<FormId, crate::look_at::BlinkState>,
    /// 完了したパッケージ手続き (アクター REFR, パッケージ) の
    /// 未発火分。`update` が到着を検出した順に積み、`GameState::update`
    /// が OnPackageDone (SCDA ブロック種別 16) として所有者
    /// スクリプトへ発火して空にする。
    pub completed_events: Vec<(FormId, FormId)>,
    /// ロコモーション KF の解決キャッシュ (ステート -> 読み込み済み
    /// (KF, クリップ)。None は読み込み失敗の記録で再試行しない)。
    pub locomotion_clips: HashMap<
        crate::player::LocomotionState,
        Option<(
            std::sync::Arc<fo3_nif::NifFile>,
            std::sync::Arc<fo3_render::AnimationClip>,
        )>,
    >,
    /// プレイヤーが現在着席中の家具 REFR (`GameState::update` が毎フレーム同期)。
    /// `PackType::Find` の家具探索で NPC がプレイヤーの席を奪わないために使う。
    pub player_sitting_chair: Option<FormId>,
    /// 現在発話中のアクター REFR 集合 (`SoundEngine::is_speaking` と毎フレーム同期)。
    /// 発話中の NPC が会話完了前にパッケージを切り替えて歩き去るのを防ぐ。
    pub speaking_actors: std::collections::HashSet<FormId>,
}

/// VM の時計グローバルからスケジュール評価用の瞬間を構築する。
///
/// 原典の暦は GameClock が保持する 6 つの GLOB そのものである
/// (FUN_006e28b0 が GameYear / GameMonth / GameDay / GameHour /
/// GameDaysPassed / TimeScale を進行させる。Step 13 で接続済み)。
/// そのため月・日・時刻は GLOB 実値をそのまま使う:
/// - month / day_of_month: GameMonth (0 始まり) / GameDay GLOB。
///   PACK の PSDT は実データ全 4,567 件で month=Any / date=Any のため
///   ゲートへの影響は無いが、値は原典の暦状態と一致させる。
/// - day_of_week: 原典の曜日取得 FUN_006e2b60 = (unsigned)GameDaysPassed % 7
///   (fo3_script の GetDayOfWeek / clock.rs と同一規則)。PSDT の曜日
///   エンコーディング (0=日曜..6=土曜、7=平日 等) は同じ暦の曜日番号を
///   参照する。旧実装の「開始日が火曜」という位相仮定 (監査 A7) は
///   この規則で置換され解消した。
/// - hour のフォールバック 12.0 は原典の取得側フォールバック
///   DAT_00db99e8 (FUN_006e2a90、Step 13 実読) と一致させる。
///   GameDaysPassed の不在時フォールバック 1.0 も FUN_006e2b60 の
///   ソース不在時値と一致する。
pub fn schedule_instant_from_vm(vm: &ScriptVm) -> ScheduleInstant {
    let hour_raw = vm.globals.get("GameHour").copied().unwrap_or(12.0);
    let hour = hour_raw.rem_euclid(24.0);
    let days = vm.globals.get("GameDaysPassed").copied().unwrap_or(1.0);
    let month = vm.globals.get("GameMonth").copied().unwrap_or(7.0);
    let day = vm.globals.get("GameDay").copied().unwrap_or(17.0);
    ScheduleInstant {
        month: month.clamp(0.0, 255.0) as u8,
        day_of_week: (days.max(0.0) as u32 % 7) as u8,
        day_of_month: day.clamp(0.0, 255.0) as u8,
        hour,
        abs_day: days.max(0.0) as i64,
    }
}

/// パッケージの移動ゴール参照を解決する。
/// Follow/Escort/Accompany/UseItemAt/UseWeapon は対象 (PTDT) が主、
/// それ以外はロケーション (PLDT) が主で、欠けた側はもう一方で補う。
/// 第 2 ロケーション/ターゲット (PLD2/PTD2) は主が無い場合の代替。
fn goal_form_id(pack: &PackRecord) -> Option<FormId> {
    let loc = pack
        .location
        .as_ref()
        .and_then(|l| l.form_id)
        .or_else(|| pack.locations2.iter().find_map(|l| l.form_id));
    let tgt = pack
        .target
        .as_ref()
        .and_then(|t| t.form_id)
        .or_else(|| pack.target2.as_ref().and_then(|t| t.form_id));
    let target_first = matches!(
        pack.pack_type,
        PackType::Follow
            | PackType::Escort
            | PackType::Accompany
            | PackType::UseItemAt
            | PackType::UseWeapon
    );
    if target_first {
        tgt.or(loc)
    } else {
        loc.or(tgt)
    }
}

impl AiManager {
    pub fn new() -> Self {
        Self {
            actors: HashMap::new(),
            dead: std::collections::HashSet::new(),
            ragdolls: HashMap::new(),
            pending_moveto: HashMap::new(),
            refr_positions: HashMap::new(),
            trigger_volumes: Vec::new(),
            refr_details: HashMap::new(),
            refr_owners: HashMap::new(),
            dialogue_events: Vec::new(),
            pending_dialog: None,
            pending_interact_request: None,
            look_targets: HashMap::new(),
            player_detection_level: 0.0,
            detected_by: Vec::new(),
            update_tick: 0,
            furniture_idles: None,
            blink_states: HashMap::new(),
            completed_events: Vec::new(),
            locomotion_clips: HashMap::new(),
            player_sitting_chair: None,
            speaking_actors: std::collections::HashSet::new(),
        }
    }

    /// ロード結果の配置位置を取り込む (ストリーミングのマージ用。
    /// 同一配置の再取り込みは同じレコード位置で上書きされ冪等)。
    pub fn absorb_refr_positions(&mut self, positions: &[(u32, [f32; 3])]) {
        for (fid, pos) in positions {
            self.refr_positions
                .insert(FormId(*fid), glam::Vec3::from_array(*pos));
        }
    }

    /// 世界の丸ごと置換 (ドア遷移／ロード再構築) に合わせて配置位置を
    /// 入れ替える。実体化の保持データ (`MaterializationState::
    /// replace_builds`) と同じ置換点で呼ばれる。
    pub fn replace_refr_positions(&mut self, positions: &[(u32, [f32; 3])]) {
        self.refr_positions.clear();
        self.absorb_refr_positions(positions);
    }

    /// ロード結果の配置詳細を取り込む (ストリーミングのマージ用。
    /// `absorb_refr_positions` と同じ取り込み点で呼ばれる)。
    pub fn absorb_refr_details(&mut self, placements: &[(u32, [f32; 3], [f32; 3], u32)]) {
        for (fid, pos, rot, base) in placements {
            self.refr_details.insert(
                FormId(*fid),
                RefrPlacement {
                    position: glam::Vec3::from_array(*pos),
                    rotation: glam::Vec3::from_array(*rot),
                    base_object: FormId(*base),
                },
            );
        }
    }

    /// 世界の丸ごと置換に合わせて配置詳細を入れ替える
    /// (`replace_refr_positions` と同じ置換点で呼ばれる)。
    pub fn replace_refr_details(&mut self, placements: &[(u32, [f32; 3], [f32; 3], u32)]) {
        self.refr_details.clear();
        self.absorb_refr_details(placements);
    }

    /// アクターの死亡を AI 管理へ伝播する。
    /// 現在のパッケージ・経路・ゴールを破棄し、以後 `update` の
    /// 評価対象から外す。End セクションの発火は行わない
    /// (死亡時の手続き発火規則は未同定のため、発明せず止めるだけにする)。
    pub fn mark_dead(&mut self, form_id: FormId) {
        self.dead.insert(form_id);
        if let Some(state) = self.actors.get_mut(&form_id) {
            state.current_package = None;
            state.current_path = None;
            state.path_target_index = 0;
            state.current_goal = None;
            state.package_completed = false;
            state.completed_packages.clear();
            state.path_for = None;
            state.path_exhausted = false;
            state.package_clip_applied = false;
            state.locomotion = None;
            state.furniture = None;
            state.dialogue_greeted = None;
        }
        self.look_targets.remove(&form_id);
        self.blink_states.remove(&form_id);
    }

    /// アクターが死亡済みか。
    pub fn is_dead(&self, form_id: FormId) -> bool {
        self.dead.contains(&form_id)
    }

    /// アクターをAI管理下に登録する
    pub fn register_actor(
        &mut self,
        form_id: FormId,
        base_form_id: FormId,
        master: &EsmMasterContext,
    ) {
        let mut base_packages = Vec::new();
        if let Some(npc) = master.npc_map.get(&base_form_id) {
            base_packages.clone_from(&npc.ai_packages);
        } else if let Some(crea) = master.creature_map.get(&base_form_id) {
            // クリーチャーのベースも NPC と同じく PKID の
            // パッケージ列を持つ (実測: CG02Andy 0x00020456 は
            // CutCake / Patrol / HoldPosition の 3 件)。従来は
            // NPC しか引いておらず、クリーチャーのアクターは
            // パッケージを一切持てなかった。
            base_packages.clone_from(&crea.packages);
        }
        self.actors.insert(
            form_id,
            ActorAiState {
                form_id,
                base_form_id,
                base_packages,
                script_packages: Vec::new(),
                current_package: None,
                applied_idle_pack: None,
                idle_timer: 0.0,
                idle_index: 0,
                combat_cooldown: 0.0,
                patrol_target: None,
                package_started_abs: None,
                current_goal: None,
                current_idle_marker: None,
                current_path: None,
                path_target_index: 0,
                package_completed: false,
                completed_packages: std::collections::HashSet::new(),
                end_section_fired: false,
                path_for: None,
                path_anchor: (glam::Vec3::ZERO, glam::Vec3::ZERO),
                path_exhausted: false,
                path_goal_snap: 0.0,
                package_clip_applied: false,
                locomotion: None,
                furniture: None,
                dialogue_greeted: None,
                active_idle_edid: None,
                find_furniture_target: None,
            },
        );
    }

    /// 手続きセクション (Begin/End/Change) を発火する:
    /// TNAM トピックを say_queue へ、埋め込みスクリプトを実行し、
    /// INAM アイドルマーカーをアクター状態へ記録する。
    fn fire_section(
        vm: &mut ScriptVm,
        master: &EsmMasterContext,
        state: &mut ActorAiState,
        pack_id: FormId,
        section: &fo3_esm::PackSection,
        which: &str,
    ) {
        if let Some(idle_id) = section.idle_marker.filter(|id| id.0 != 0) {
            state.current_idle_marker = Some(idle_id);
        }
        if let Some(topic_id) = section.topic {
            // Topic FormID から EDID を逆引き
            if let Some((dial, _)) = master
                .topic_map
                .values()
                .find(|(d, _)| d.form_id == topic_id)
            {
                println!(
                    "[AiManager] NPC 0x{:08X} のパッケージ 0x{:08X} {} セクション発火。Topic: {}",
                    state.form_id.0, pack_id.0, which, dial.edid
                );
                vm.push_say(Some(state.form_id), dial.edid.clone(), None);
            }
        }
        if let Some(script) = &section.script {
            if !script.bytecode.is_empty() {
                // 埋め込みスクリプトは自身の参照リスト (SCRO) と共に
                // 実行する。従来使っていた `execute_bytecode` は参照
                // リストを持たない低レベル入口であり、`setstage CG01 16`
                // (CG01DadCloseGate の End スクリプト、実データ実測) の
                // クエスト参照が FormId 0 へ落ちて無言で無効化されて
                // いた。実行形式は execute_bytecode と同一 (decode +
                // execute_all) で、参照リストだけをスクリプト自身の
                // ものへ差し替える。
                if let Ok(program) = fo3_script::scda::decode(&script.bytecode) {
                    let ctx = fo3_script::scda::ScriptContext {
                        refs: fo3_script::scda::ref_entries(
                            &script.ref_objects,
                            &script.ref_vars,
                        ),
                        self_ref: Some(state.form_id),
                        action_ref: None,
                    };
                    let mut instance = fo3_script::scda::ScriptInstance::default();
                    fo3_script::scda::execute_all(vm, &program, &ctx, &mut instance);
                }
            }
        }
    }

    /// パッケージがこの瞬間に実行可能か (スケジュール AND 条件)。
    /// 本体の評価順どおり、条件は Phase 3 評価器で AND/OR 順に評価する。
    fn package_runnable(
        pack: &PackRecord,
        now: &ScheduleInstant,
        started_abs: Option<f64>,
        cond_ctx: &fo3_script::ConditionContext,
        vm: &ScriptVm,
    ) -> bool {
        pack.schedule_active(now, started_abs)
            && fo3_script::evaluate_conditions(&pack.conditions, cond_ctx, vm)
    }

    /// パッケージの Idle Collection (IDLT/IDLF) タイマーを `dt` 秒進め、
    /// 切替時刻に達したアクターの `idle_index` を更新して `applied_idle_pack` を
    /// リセットする (02節 M6 是正)。
    pub fn tick_package_idle_timers(&mut self, master: &EsmMasterContext, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        for state in self.actors.values_mut() {
            if self.dead.contains(&state.form_id) || state.furniture.is_some() {
                continue;
            }
            let Some(pack_id) = state.current_package else {
                continue;
            };
            if state.applied_idle_pack != Some(pack_id) {
                continue;
            }
            let Some(col) = master
                .pack_map
                .get(&pack_id)
                .and_then(|p| p.idle_collection.as_ref())
            else {
                continue;
            };
            let n = col.animation_form_ids.len();
            // IDLF bit2 (0x04) = Do Once は初回再生後に切り替えない
            if n <= 1 || col.timer_seconds <= 0.0 || (col.flags & 0x04 != 0) {
                continue;
            }
            state.idle_timer += dt;
            if state.idle_timer >= col.timer_seconds {
                state.idle_timer = 0.0;
                if col.flags & 0x01 != 0 {
                    // IDLF bit0 (0x01) = Run in Sequence
                    state.idle_index = (state.idle_index + 1) % n;
                } else {
                    // ランダム選択 (同値連続を避けるため最低 +1 回転)
                    let step = 1 + ((state.idle_index.wrapping_mul(1103515245)
                        .wrapping_add(12345)
                        ^ (state.form_id.0 as usize))
                        % (n - 1).max(1));
                    state.idle_index = (state.idle_index + step) % n;
                }
                state.applied_idle_pack = None;
            }
        }
    }

    /// 毎フレーム呼ばれ、全アクターのAIパッケージの条件を評価する
    pub fn update(
        &mut self,
        vm: &mut ScriptVm,
        master: &EsmMasterContext,
        nav_graph: &fo3_navigation::NavGraph,
        actor_positions: &HashMap<FormId, glam::Vec3>,
    ) {
        let now = schedule_instant_from_vm(vm);
        let now_abs = now.abs_day as f64 * 24.0 + now.hour as f64;
        self.update_tick = self.update_tick.wrapping_add(1);
        let player_pos_opt = actor_positions.get(&FormId(0x14)).copied();
        // 派閥間戦闘反応はフレーム内で不変なのでループ外で 1 回だけ構築する。
        let faction_reactions = master.build_faction_combat_reactions();
        // ベース FormID -> 登録アクター REFR の索引 (Dialogue パッケージの
        // 対象種別 1 (オブジェクト ID) の解決用。ループ外で 1 回だけ構築)。
        let base_to_actor: HashMap<FormId, FormId> = self
            .actors
            .values()
            .map(|s| (s.base_form_id, s.form_id))
            .collect();
        // `PackType::Find` (家具探索) 用: 占有済み・予約済み家具席数を集計。
        let mut claimed_chairs: HashMap<FormId, usize> = HashMap::new();
        for st in self.actors.values() {
            if let Some(ref f) = st.furniture {
                *claimed_chairs.entry(f.chair).or_insert(0) += 1;
            } else if let Some((_, cid)) = st.find_furniture_target {
                *claimed_chairs.entry(cid).or_insert(0) += 1;
            }
        }
        let player_chair = self.player_sitting_chair;
        let speaking_actors = self.speaking_actors.clone();

        for state in self.actors.values_mut() {
            // 死亡したアクターまたは AI 無効化アクターはパッケージ評価を行わない。
            if self.dead.contains(&state.form_id)
                || vm.world_state.actors_ai_disabled.contains(&state.form_id)
            {
                continue;
            }
            // 発話中のアクターは現在パッケージと対面状態を保持し、
            // 台詞の途中で次のパッケージへ切り替わって歩き去るのを防ぐ。
            if speaking_actors.contains(&state.form_id) {
                state.current_path = None;
                continue;
            }
            // 02節 D1 是正: プレイヤーから 4096 単位超の遠方アクターは Low Process 扱いとし
            // 8 フレームに 1 回だけ評価する。
            if let (Some(p_pos), Some(&a_pos)) =
                (player_pos_opt, actor_positions.get(&state.form_id))
            {
                if a_pos.distance_squared(p_pos) > 4096.0 * 4096.0
                    && ((self.update_tick + state.form_id.0 as u64) % 8 != 0)
                {
                    continue;
                }
            }
            // 条件コンテキストはアクターごとに 1 回だけ構築する。
            // スクリプト変数はここでは投入しない (空マップのまま)。
            // CTDA の GetScriptVariable / GetQuestVariable は
            // (対象 FormID, 変数インデックス) を保持しており、正しい解決は
            // 「インデックス→スクリプトの局所変数名→実ストア (SCDA
            // インスタンス／名前ストア／globals・locals の実キー)」の順で
            // VM 側 (fo3_script の条件評価器) が行う。コンテキスト側マップは
            // VM 側解決より先に引かれるため、ここへ値を入れると誤判定になる
            // (旧実装は globals の EDID.変数名 キーを全て index 0 に潰して
            // 投入しており、index 0 を引く条件が別変数の値で判定されていた)。
            // 他の条件評価の呼び出し箇所 (interact / audio / radio) と同様、
            // 空のまま VM 側解決へ委ねる。
            let mut cond_ctx = fo3_script::ConditionContext {
                speaker: Some(state.form_id),
                target: None,
                speaker_pos: glam::Vec3::ZERO,
                player_pos: glam::Vec3::ZERO,
                // ステージ値は鏡像と QuestManager の大きい方を取る。
                // `vm.quest_stages` は SetStage のたびに無条件で
                // 上書きされる鏡像であり、到達済みステージへの
                // setstage (例: 会話 INFO の Begin スクリプトが
                // 既に通過したステージを再指定する) でマネージャが
                // 拒否しても鏡像だけが若い値へ後退する (実測:
                // CG01 ステージ 16 到達後、INFO の `setstage CG01 10`
                // で鏡像が 10 へ戻り、GetStage >= 16 条件の
                // パッケージが選択から外れた)。マネージャ側は
                // 単調であり `vm.get_stage` がそれを返す。本番では
                // 両ストアは常に対で更新されるため大きい方 = 権威値
                // になり、マネージャ未登録のクエストでは鏡像が
                // 唯一の情報源になる。
                quest_stages: vm
                    .quest_stages
                    .iter()
                    .map(|(q, s)| (*q, (*s).max(vm.get_stage(*q))))
                    .collect(),
                quest_stage_history: vm.quest_manager.get_stage_history_u32(),
                dead_counts: vm.dead_counts.clone(),
                inventory: vm.inventory.clone(),
                is_female: vm.player_is_female,
                speaker_voice_type: None,
                script_vars: Default::default(),
                // Phase 9: アクター自身の派閥・アクター値を subject へ
                // 投入し、派閥間反応マップも渡す。これにより
                // GetInFaction / GetFactionRank / GetActorValue /
                // GetFactionCombatReaction を使うパッケージ条件が
                // 実データで評価される。
                subject: crate::actor_state::subject_for_base(master, state.base_form_id),
                faction_combat_reactions: faction_reactions.clone(),
                ..Default::default()
            };
            cond_ctx.world.game_hour = now.hour;
            cond_ctx.world.day_of_week = now.day_of_week as u32;

            // 完了集合の再武装: 完了済みパッケージは、そのパッケージ
            // 自身の条件・スケジュールが不成立になった時点でだけ
            // 集合から外れる。条件が成立し続ける間は完了のままで
            // あり、後続パッケージの完了後に再選択されることはない
            // (CG02 Andy の CutCake⇄Patrol 振動の修正、F-7)。
            if !state.completed_packages.is_empty() {
                let done: Vec<FormId> =
                    state.completed_packages.iter().copied().collect();
                for pid in done {
                    let still_runnable = master.pack_map.get(&pid).is_some_and(|p| {
                        Self::package_runnable(
                            p,
                            &now,
                            if state.current_package == Some(pid) {
                                state.package_started_abs
                            } else {
                                None
                            },
                            &cond_ctx,
                            vm,
                        )
                    });
                    if !still_runnable {
                        state.completed_packages.remove(&pid);
                    }
                }
            }
            // EvaluatePackage 等の外部差し替えで、完了集合に残る
            // パッケージが未完了の現在パッケージとして差し替え
            // られた場合は新しい有効化として集合から外す
            // (EVP 同期は package_completed を false へ戻す)。
            if !state.package_completed {
                if let Some(cur) = state.current_package {
                    state.completed_packages.remove(&cur);
                }
            }

            // Must Complete: 開始したパッケージは、完了するまで
            // スケジュールと条件が引き続き有効な間は上位候補へ
            // 切り替えない。完了の判定はパッケージ種別ごとであり、
            // Travel / Escort については目標への到着が完了である
            // (到着の検出は本関数の後段の移動ブロックが行い、
            // `package_completed` へ記録する)。
            //
            // Step 17H で是正された保持ピン留め (STEP17H-FACING-REPORT
            // §2.3: 無条件の Start が最初に選ばれると保持が永久に解けず
            // CG00 の Section が進行しない) への対処は、到着検出の
            // 実装で置き換える: 目標位置が引ける場合は実到着でのみ
            // 保持を解く。目標位置が引けない (未ロードセルの配置等)
            // 場合に限り、従来どおり「経路が無い = 完了扱い」で保持を
            // 解く (この場合は到着イベントは発火しない。位置が引けない
            // 以上、到着を証明できないため)。
            // Wander 等の他種別については従来どおり保持する
            // (完了意味論は種別ごとに別途)。
            let mut active_pack = None;
            if let Some(cur_id) = state.current_package {
                if let Some(pack) = master.pack_map.get(&cur_id) {
                    let goal_known = goal_form_id(pack).is_some_and(|g| {
                        actor_positions.contains_key(&g)
                            || self.refr_positions.contains_key(&g)
                    });
                    // 完了の定義は手続き種別ごと: Travel / Escort は
                    // 目標到着、Dialogue は会話開始であり、どちらも
                    // `package_completed` へ記録される。従来は
                    // Travel / Escort の到着しか解放条件に数えて
                    // おらず、Must Complete の Dialogue パッケージ
                    // (実測: CG02DadTowardsPlayerInDiner 0x000309A5、
                    // 条件 GetStage >= 10 で上限なし) が会話開始後も
                    // 永遠にピン留めされ、後続パッケージが一切
                    // 有効化されなかった (F-9)。目標位置が引けない
                    // 場合の「経路が無い = 完了扱い」は Travel /
                    // Escort だけの規則として残す。
                    let travel_completed = state.package_completed
                        || (matches!(
                            pack.pack_type,
                            PackType::Travel | PackType::Escort
                        ) && !goal_known
                            && state.current_path.is_none());
                    if !travel_completed
                        && (pack.flags & fo3_esm::FLAG_MUST_COMPLETE) != 0
                        && Self::package_runnable(
                            pack,
                            &now,
                            state.package_started_abs,
                            &cond_ctx,
                            vm,
                        )
                    {
                        active_pack = Some(cur_id);
                    }
                }
            }


            // 優先度順 (スクリプト追加分 → ベース PKID 順) に評価。
            // 第 1 パスでは「現在のパッケージが手続き完了済み」
            // のものを飛ばす: 原典では到着/会話開始で手続きが
            // 完了したパッケージは、条件が同じでも次の候補へ
            // 評価が進む (実測: CG02DadToIntercom (Travel) と
            // CG02DadTalkToJonasOnIntercom (Dialogue) は同一
            // 条件 GetStage >= 35 で並び、前者の到着完了後に
            // 後者へ進むのが出荷データの設計。到着しても現在の
            // パッケージを再選択し続けると永遠に進まない)。
            // 他に候補が無ければ第 2 パスで完了済みの現行
            // パッケージを保持する (到着地点で待機する挙動)。
            if active_pack.is_none() {
                for pass in 0..2 {
                    for pkg_id in state
                        .script_packages
                        .iter()
                        .chain(state.base_packages.iter())
                    {
                        if pass == 1 && state.current_package != Some(*pkg_id) {
                            // 第 2 パスは完了済みの現行パッケージを
                            // 保持するためのもので、完了済みの別
                            // パッケージへの差し替えはしない。
                            continue;
                        }
                        if pass == 0
                            && (state.completed_packages.contains(pkg_id)
                                || (state.package_completed
                                    && state.current_package == Some(*pkg_id)))
                        {
                            continue;
                        }
                        if let Some(pack) = master.pack_map.get(pkg_id) {
                            let started = if state.current_package == Some(*pkg_id) {
                                state.package_started_abs
                            } else {
                                None
                            };
                            if Self::package_runnable(pack, &now, started, &cond_ctx, vm) {
                                active_pack = Some(*pkg_id);
                                break;
                            }
                        }
                    }
                    if active_pack.is_some() {
                        break;
                    }
                }
            }

            let new_goal = active_pack
                .and_then(|id| master.pack_map.get(&id))
                .and_then(goal_form_id);

            // アクティブなパッケージが切り替わった場合
            let prev_goal = state.current_goal;
            if state.current_package != active_pack {
                // 旧パッケージの End セクション (完了時に発火済みの
                // 場合は二重に発火しない)
                if let Some(old_id) = state.current_package {
                    if !state.end_section_fired {
                        if let Some(old_pack) = master.pack_map.get(&old_id) {
                            if let Some(sections) = &old_pack.sections {
                                Self::fire_section(
                                    vm, master, state, old_id, &sections.end, "End",
                                );
                            }
                        }
                    }
                }
                state.current_package = active_pack;
                state.package_started_abs = active_pack.map(|_| now_abs);
                state.current_goal = new_goal;
                // 新しい有効化では完了状態と経路を初期化する。経路の
                // 算出は後段の移動ブロックが一元的に行う (従来は
                // 切替時にしか算出されず、EvaluatePackage で外部から
                // 差し替えられたパッケージや、目標がアクターでない
                // 配置の場合は経路が永遠に得られなかった)。
                state.package_completed = false;
                state.end_section_fired = false;
                state.dialogue_greeted = None;
                if let Some((_, old_chair)) = state.find_furniture_target.take() {
                    if let Some(c) = claimed_chairs.get_mut(&old_chair) {
                        *c = c.saturating_sub(1);
                    }
                }
                // Dialogue 手続きが設定した視線目標は手続きと共に
                // 終わる。スクリプト Look の目標は VM ローカルから
                // 毎フレーム再同期されるため、ここで落としても
                // 次フレームに戻る (S-NPC-1)。
                self.look_targets.remove(&state.form_id);
                state.path_for = None;
                state.current_path = None;
                state.path_exhausted = false;

                if let Some(pack_id) = active_pack {
                    if let Some(pack) = master.pack_map.get(&pack_id) {
                        // 新パッケージの Begin セクション
                        if let Some(sections) = &pack.sections {
                            Self::fire_section(vm, master, state, pack_id, &sections.begin, "Begin");
                        }
                        // パッケージの有効化で目標が新たに割り当て
                        // られた (無し→目標、または別目標への切替)
                        // 場合、それは目標の変更であり Change
                        // セクションが発火する。実測根拠: 出荷
                        // データで CG02AndyCutCake (0x0009F64C) の
                        // Change セクション "setstage CG02 16" が
                        // CG02 ステージ 16 の唯一の設定者であり、
                        // 同パッケージは GetStageDone(15) で初めて
                        // 有効化されるため、有効化時の目標割当てで
                        // 発火しなければ原典でも進行しない。
                        if new_goal.is_some() && new_goal != prev_goal {
                            if let Some(sections) = &pack.sections {
                                Self::fire_section(
                                    vm, master, state, pack_id, &sections.change, "Change",
                                );
                            }
                        }
                    }
                }
            } else if active_pack.is_some() && state.current_goal != new_goal {
                // 同一パッケージのままゴール対象が変わった場合は Change セクション
                state.current_goal = new_goal;
                if let Some(pack_id) = active_pack {
                    if let Some(pack) = master.pack_map.get(&pack_id) {
                        if let Some(sections) = &pack.sections {
                            Self::fire_section(vm, master, state, pack_id, &sections.change, "Change");
                        }
                    }
                }
            }

            // 移動と完了の判定 (Travel / Escort の到着検出と、全移動
            // パッケージの経路 (再) 算出)。
            //
            // 到着の定義: 目標位置への実距離が到着半径 (PLDT の
            // radius、0 の場合は移動層のウェイポイント許容 10.0)
            // 以内、または経路を歩き切り (path_exhausted) かつ実距離が
            // 「半径 + 経路終点のスナップ距離 + ウェイポイント許容」
            // 以内。経路の終点は目標を含む三角形の中心であり目標
            // そのものではないため、スナップ分は算出時の実測で
            // 補正する (新しい定数の発明はしない)。
            //
            // 完了時: End セクションを発火し (切替時の発火とは
            // end_section_fired で排他)、OnPackageDone の発火を
            // completed_events へ積む。原典ではパッケージ手続きの
            // 完了が所有者スクリプトの `Begin OnPackageDone <PACK>`
            // を駆動する (実測: CG01DadSCRIPT の同ブロックが
            // setstage CG01 18 / 72 を担う)。
            if let Some(pack_id) = active_pack {
                if let Some(pack) = master.pack_map.get(&pack_id) {
                    let actor_pos = actor_positions.get(&state.form_id).copied();
                    let travel_like = matches!(
                        pack.pack_type,
                        PackType::Travel | PackType::Escort | PackType::UseItemAt
                    );
                    let is_furn_target = |fid: FormId| {
                        self.refr_details.get(&fid).is_some_and(|d| {
                            master
                                .model_map
                                .get(&d.base_object)
                                .is_some_and(|info| &info.record_type.0 == b"FURN")
                        })
                    };
                    // `PackType::Find` で家具 (PTDT target_type=2, object_type=0x0B)
                    // を探索するパッケージは、ロケーション半径内の空き椅子/机を予約して
                    // 経路目標および着席目標として使う (CG03 生徒 7 名の着席等)。
                    let is_find_furn_pack = pack.pack_type == PackType::Find
                        && pack
                            .target
                            .as_ref()
                            .is_some_and(|t| t.target_type == 2 && t.object_type == 0x0B);
                    let mut find_furn_goal: Option<FormId> = None;
                    if is_find_furn_pack {
                        let seat_cap = |base_id: FormId| -> usize {
                            let flags = master
                                .furn_map
                                .get(&base_id)
                                .map(|f| f.marker_flags & 0x3FFF_FFFF)
                                .unwrap_or(0);
                            let n = flags.count_ones() as usize;
                            if n > 0 { n } else { 1 }
                        };
                        let owner_ok = |chair_id: FormId| -> bool {
                            match self.refr_owners.get(&chair_id) {
                                None => true,
                                Some((owner, _)) => {
                                    *owner == state.form_id || *owner == state.base_form_id
                                }
                            }
                        };
                        let existing_ok = state.find_furniture_target.and_then(|(p, cid)| {
                            if p != pack_id || player_chair == Some(cid) || !owner_ok(cid) {
                                return None;
                            }
                            let detail = self.refr_details.get(&cid)?;
                            if state.furniture.as_ref().is_some_and(|f| f.chair == cid) {
                                return Some(cid);
                            }
                            let occ = claimed_chairs.get(&cid).copied().unwrap_or(0);
                            if occ <= seat_cap(detail.base_object) {
                                Some(cid)
                            } else {
                                None
                            }
                        });
                        if let Some(cid) = existing_ok {
                            find_furn_goal = Some(cid);
                        } else {
                            if let Some((_, old_chair)) = state.find_furniture_target.take() {
                                if let Some(c) = claimed_chairs.get_mut(&old_chair) {
                                    *c = c.saturating_sub(1);
                                }
                            }
                            let anchor = pack
                                .location
                                .as_ref()
                                .and_then(|l| l.form_id)
                                .and_then(|id| {
                                    actor_positions
                                        .get(&id)
                                        .copied()
                                        .or_else(|| self.refr_positions.get(&id).copied())
                                })
                                .or(actor_pos);
                            let search_radius = pack
                                .location
                                .as_ref()
                                .map(|l| l.radius)
                                .filter(|r| *r > 0)
                                .map(|r| r as f32)
                                .unwrap_or(350.0);
                            if let Some(anchor_pos) = anchor {
                                let picked = self
                                    .refr_details
                                    .iter()
                                    .filter(|(cid, detail)| {
                                        if player_chair == Some(**cid) || !owner_ok(**cid) {
                                            return false;
                                        }
                                        let is_furn = master
                                            .model_map
                                            .get(&detail.base_object)
                                            .is_some_and(|info| &info.record_type.0 == b"FURN");
                                        if !is_furn {
                                            return false;
                                        }
                                        let hdist = ((detail.position.x - anchor_pos.x).powi(2)
                                            + (detail.position.y - anchor_pos.y).powi(2))
                                        .sqrt();
                                        if hdist > search_radius + 64.0
                                            || (detail.position.z - anchor_pos.z).abs() > 160.0
                                        {
                                            return false;
                                        }
                                        let occ = claimed_chairs.get(*cid).copied().unwrap_or(0);
                                        occ < seat_cap(detail.base_object)
                                    })
                                    .min_by(|(aid, ad), (bid, bd)| {
                                        let da = ad.position.distance_squared(anchor_pos);
                                        let db = bd.position.distance_squared(anchor_pos);
                                        da.total_cmp(&db).then_with(|| aid.0.cmp(&bid.0))
                                    })
                                    .map(|(cid, _)| *cid);
                                if let Some(cid) = picked {
                                    state.find_furniture_target = Some((pack_id, cid));
                                    *claimed_chairs.entry(cid).or_insert(0) += 1;
                                    find_furn_goal = Some(cid);
                                }
                            }
                        }
                    }
                    let is_furn_use = find_furn_goal.is_some()
                        || pack
                            .location
                            .as_ref()
                            .and_then(|l| l.form_id)
                            .is_some_and(is_furn_target)
                        || (pack.pack_type == PackType::UseItemAt
                            && pack
                                .target
                                .as_ref()
                                .and_then(|t| (t.target_type == 0).then_some(t.form_id).flatten())
                                .is_some_and(is_furn_target))
                        || pack
                            .locations2
                            .iter()
                            .filter_map(|l| l.form_id)
                            .any(is_furn_target);
                    // 完了判定の目標はロケーション (PLDT) そのもの。
                    // Escort の goal_form_id は護衛対象 (PTDT) を優先
                    // するため到着判定には使わない。また家具使用パッケージは
                    // 歩行到着ではなく furniture 側が着席完了を管理するため
                    // ここでは完了させない。
                    let completion_goal = if travel_like && !is_furn_use {
                        pack.location.as_ref().and_then(|l| l.form_id)
                    } else {
                        None
                    };
                    if let (Some(goal), Some(pos)) = (completion_goal, actor_pos) {
                        let goal_pos = actor_positions
                            .get(&goal)
                            .copied()
                            .or_else(|| self.refr_positions.get(&goal).copied());
                        if let Some(goal_pos) = goal_pos {
                            let pldt_radius =
                                pack.location.as_ref().map(|l| l.radius).unwrap_or(0);
                            let radius = if pldt_radius > 0 {
                                // Travel パッケージで XMarkerHeading 等の配置マーカーへ向かう場合、
                                // 半径が大きすぎると手前の壁際で止まってしまう (CG01DadShowBibleVerse)。
                                if pack.pack_type == PackType::Travel
                                    && self.refr_details.contains_key(&goal)
                                {
                                    (pldt_radius as f32).min(24.0)
                                } else {
                                    pldt_radius as f32
                                }
                            } else {
                                10.0
                            };
                            let dist = pos.distance(goal_pos);
                            let arrived = dist <= radius
                                || (state.path_exhausted
                                    && dist <= radius + state.path_goal_snap + 10.0);
                            if arrived && !state.package_completed {
                                state.package_completed = true;
                                state.completed_packages.insert(pack_id);
                                state.current_path = None;
                                state.path_exhausted = false;
                                if !state.end_section_fired {
                                    if let Some(sections) = &pack.sections {
                                        Self::fire_section(
                                            vm,
                                            master,
                                            state,
                                            pack_id,
                                            &sections.end,
                                            "End",
                                        );
                                    }
                                    state.end_section_fired = true;
                                }
                                self.completed_events.push((state.form_id, pack_id));
                            }
                        }
                    }
                    // 経路の (再) 算出: 未完了で経路が無く、算出対象が
                    // 現在のパッケージと違う (切替直後・EVP による
                    // 外部差し替え) か、算出後にアクター/目標が大きく
                    // 動いた (テレポート等) 場合のみ。移動先は Travel /
                    // Escort ではロケーション (PLDT) であり、Escort の
                    // goal_form_id が返す護衛対象 (PTDT) ではない
                    // (護衛は対象を目的地へ連れて行く手続きのため)。
                    let path_goal = if pack.pack_type == PackType::Patrol {
                        // 02節 U5 是正: Patrol は XLKR (linked_refs) チェーンに沿って巡回先を進める。
                        if state.patrol_target.is_none() {
                            state.patrol_target =
                                pack.location.as_ref().and_then(|l| l.form_id).or(new_goal);
                        }
                        if let (Some(cur_marker), Some(pos)) = (state.patrol_target, actor_pos) {
                            let m_pos = actor_positions
                                .get(&cur_marker)
                                .copied()
                                .or_else(|| self.refr_positions.get(&cur_marker).copied());
                            if let Some(mp) = m_pos {
                                if pos.distance(mp) <= 48.0 {
                                    if let Some(&next_marker) = vm.linked_refs.get(&cur_marker) {
                                        state.patrol_target = Some(next_marker);
                                        state.current_path = None;
                                        state.path_for = None;
                                    }
                                }
                            }
                        }
                        state.patrol_target
                    } else {
                        state.patrol_target = None;
                        find_furn_goal.or(completion_goal).or(new_goal)
                    };
                    // Follow パッケージは追従対象が大きく移動したら経路を再算出する。
                    if pack.pack_type == PackType::Follow && state.current_path.is_some() {
                        if let Some(goal) = path_goal {
                            if let Some(&goal_pos) = actor_positions.get(&goal) {
                                if state.path_anchor.1.distance(goal_pos) > 120.0 {
                                    state.current_path = None;
                                    state.path_for = None;
                                }
                            }
                        }
                    }
                    if !state.package_completed && state.current_path.is_none() {
                        if let (Some(goal), Some(pos)) = (path_goal, actor_pos) {
                            let goal_pos = actor_positions
                                .get(&goal)
                                .copied()
                                .or_else(|| self.refr_positions.get(&goal).copied());
                            if let Some(goal_pos) = goal_pos {
                                // 歩き切り (path_exhausted) は再算出の
                                // 理由にしない: 終点に立っている場合は
                                // 到着判定が完了を決め、未到着でも同じ
                                // 経路が返るだけで毎フレームの再算出に
                                // なる。アクター/目標が算出後に動いた
                                // 場合 (テレポート等) はアンカーのずれで
                                // 検出する。
                                let stale = state.path_for != Some(pack_id)
                                    || state.path_anchor.0.distance(pos) > 50.0
                                    || state.path_anchor.1.distance(goal_pos) > 50.0;
                                if stale {
                                    state.current_path =
                                        Self::compute_path(nav_graph, pos, goal_pos);
                                    state.path_target_index = 0;
                                    state.path_for = Some(pack_id);
                                    state.path_anchor = (pos, goal_pos);
                                    state.path_exhausted = false;
                                    state.path_goal_snap = state
                                        .current_path
                                        .as_ref()
                                        .and_then(|p| p.points.last().copied())
                                        .map(|last| last.distance(goal_pos))
                                        .unwrap_or(0.0);
                                    if let Some(path) = &state.current_path {
                                        println!("[AiManager] NPC 0x{:08X} の経路を算出しました (Waypoints: {})", state.form_id.0, path.points.len());
                                    }
                                }
                            }
                        }
                    }

                    // Wander / Sandbox 手続き: 経路未保持かつ一定周期ごとに PLDT 半径内の
                    // 巡回目標点を算出して NavMesh 経路を生成する (02節 AI 補完)。
                    if matches!(pack.pack_type, PackType::Wander | PackType::Sandbox)
                        && !state.package_completed
                        && state.current_path.is_none()
                    {
                        if let Some(pos) = actor_pos {
                            let phase = (self.update_tick + (state.form_id.0 as u64 & 0x7F)) % 180;
                            if phase == 0 {
                                let anchor = pack
                                    .location
                                    .as_ref()
                                    .and_then(|l| l.form_id)
                                    .and_then(|id| {
                                        actor_positions
                                            .get(&id)
                                            .copied()
                                            .or_else(|| self.refr_positions.get(&id).copied())
                                    })
                                    .unwrap_or(pos);
                                let radius = pack
                                    .location
                                    .as_ref()
                                    .map(|l| l.radius as f32)
                                    .unwrap_or(256.0)
                                    .clamp(96.0, 512.0);
                                let seed = (self.update_tick
                                    .wrapping_mul(6364136223846793005)
                                    ^ (state.form_id.0 as u64).wrapping_mul(1442695040888963407))
                                    as u32;
                                let angle = ((seed & 0xFFFF) as f32 / 65536.0) * std::f32::consts::TAU;
                                let dist = (0.35 + (((seed >> 16) & 0xFFFF) as f32 / 65536.0) * 0.65)
                                    * radius;
                                let dest = anchor + glam::Vec3::new(angle.cos() * dist, angle.sin() * dist, 0.0);
                                if let Some(path) = Self::compute_path(nav_graph, pos, dest) {
                                    state.current_path = Some(path);
                                    state.path_target_index = 0;
                                    state.path_for = Some(pack_id);
                                    state.path_anchor = (pos, dest);
                                    state.path_exhausted = false;
                                }
                            }
                        }
                    }

                    // Dialogue パッケージの実行 (S-NPC-12): 従来は種別
                    // 15 が選択されても接近だけで終わり、会話開始の
                    // 機構そのものが存在しなかった。手続きの意味は
                    // 「ロケーション (PLDT、あれば) へ移動し、対象
                    // (PTDT) の会話距離まで近づいて会話を開始する」
                    // であり (出荷データ実測: CG02 Dad の挨拶 6 件は
                    // 全て対象 = プレイヤー + PTDT 距離 120〜1500、
                    // CG03Dad TalktoJonas は PLDT = 自分の椅子 +
                    // PTDT = Jonas 800)、到着で会話開始イベントを
                    // dialogue_events へ積む。会話距離は PTDT の
                    // distance を正とし、無い場合は PKDD の distance、
                    // それも無い場合はロケーション到着規則 (PLDT
                    // 半径、既定はウェイポイント許容 10.0) を相手へ
                    // 適用する。開始は有効化ごとに 1 回だけ
                    // (dialogue_greeted)。
                    if pack.pack_type == PackType::Dialogue
                        && state.dialogue_greeted != Some(pack_id)
                    {
                        let partner = Self::dialogue_partner(pack, &base_to_actor);
                        if let (Some(partner), Some(pos)) = (partner, actor_pos) {
                            let partner_pos = actor_positions
                                .get(&partner)
                                .copied()
                                .or_else(|| self.refr_positions.get(&partner).copied());
                            if let Some(partner_pos) = partner_pos {
                                // PLDT がある場合はまずロケーションへの
                                // 到着を要する (到着規則は Travel 完了と
                                // 同一式)。
                                let at_location = match pack
                                    .location
                                    .as_ref()
                                    .and_then(|l| l.form_id)
                                {
                                    None => true,
                                    Some(goal) => {
                                        let goal_pos = actor_positions
                                            .get(&goal)
                                            .copied()
                                            .or_else(|| {
                                                self.refr_positions.get(&goal).copied()
                                            });
                                        match goal_pos {
                                            None => false,
                                            Some(goal_pos) => {
                                                let r = pack
                                                    .location
                                                    .as_ref()
                                                    .map(|l| l.radius)
                                                    .unwrap_or(0);
                                                let radius =
                                                    if r > 0 { r as f32 } else { 10.0 };
                                                let d = pos.distance(goal_pos);
                                                d <= radius
                                                    || (state.path_exhausted
                                                        && d <= radius
                                                            + state.path_goal_snap
                                                            + 10.0)
                                            }
                                        }
                                    }
                                };
                                let talk_dist = pack
                                    .target
                                    .as_ref()
                                    .map(|t| t.distance)
                                    .filter(|d| *d > 0)
                                    .map(|d| d as f32)
                                    .or_else(|| {
                                        pack.dialogue
                                            .as_ref()
                                            .map(|d| d.distance)
                                            .filter(|d| *d > 0.0)
                                    })
                                    .unwrap_or(10.0);
                                // 会話距離は水平距離で測る: 相手が壁面の
                                // 通話装置 (TACT) のような配置の場合、
                                // その原点は床から大きく浮いている
                                // (実測: CG02Intercom REFR 0x00031D48 は
                                // 床 Z=7552 に対して原点 Z=7662.6 で
                                // +110 単位) ため、3D 距離では床の
                                // どこからも PTDT 距離 60 以内に入れず、
                                // CG02DadTalkToJonasOnIntercom が永遠に
                                // 開始しない (出荷データで不可能)。
                                // 床面への接近で判定するのが設計と
                                // 両立する唯一の読みである (F-11)。
                                let talk_dx = pos.x - partner_pos.x;
                                let talk_dy = pos.y - partner_pos.y;
                                let talk_plane_dist =
                                    (talk_dx * talk_dx + talk_dy * talk_dy).sqrt();
                                if at_location && talk_plane_dist <= talk_dist {
                                    state.dialogue_greeted = Some(pack_id);
                                    state.package_completed = true;
                                    state.completed_packages.insert(pack_id);
                                    state.current_path = None;
                                    state.path_exhausted = false;
                                    self.look_targets.insert(state.form_id, partner);
                                    self.dialogue_events.push((state.form_id, partner));
                                    // 会話開始直後から完了まで発話中扱いとして対面・停止を維持する。
                                    self.speaking_actors.insert(state.form_id);
                                    println!(
                                        "[AiManager] NPC 0x{:08X} が Dialogue パッケージ 0x{:08X} で 0x{:08X} へ会話を開始",
                                        state.form_id.0, pack_id.0, partner.0
                                    );
                                }
                            }
                        }
                    }
                }
            }

            // スクリプト Look / StopLook の消費 (S-NPC-1): 書く側
            // (fo3_script の movement / dialogue 関数) は VM ローカル
            // "<REFR>.lookat" へ目標 FormID (解除は 0.0) を書くだけで
            // 読み手が存在しなかった。ここで AiManager の視線目標へ
            // 同期し、`crate::look_at` が体と頭の向きへ変換する。
            let look_key = format!("{:08X}.lookat", state.form_id.0);
            if let Some(v) = vm.locals.get(&look_key).copied() {
                if v > 0.5 {
                    self.look_targets
                        .insert(state.form_id, FormId(v as u32));
                } else {
                    self.look_targets.remove(&state.form_id);
                }
            }
        }

        // 会話相手側の対面: Dialogue 開始イベントの相手が登録
        // アクターなら、相手も話者を向く (開始側の挿入はループ内で
        // 済んでいる。ここは借用の都合でループ外に分けた相互分)。
        let started: Vec<(FormId, FormId)> = self.dialogue_events.clone();
        for (actor, partner) in started {
            if self.actors.contains_key(&partner) {
                self.look_targets.insert(partner, actor);
            }
        }
    }

    /// Dialogue パッケージの会話相手を解決する (S-NPC-12)。
    ///
    /// PTDT (無ければ PTD2) が正: 対象種別 0 (特定参照) と 3
    /// (リンク参照) は FormID そのもの、種別 1 (オブジェクト ID) は
    /// ベースが一致する登録アクターへ解決する。種別 2 (オブジェ
    /// クト種別) は特定の相手を指さないため解決しない。対象が無い
    /// 場合は PLDT が指す登録アクター (会話相手の席等) を相手と
    /// し、それも無ければ解決なし (発明しない)。
    fn dialogue_partner(
        pack: &PackRecord,
        base_to_actor: &HashMap<FormId, FormId>,
    ) -> Option<FormId> {
        let target = pack.target.as_ref().or(pack.target2.as_ref());
        if let Some(t) = target {
            if let Some(fid) = t.form_id {
                match t.target_type {
                    0 | 3 => return Some(fid),
                    1 => return base_to_actor.get(&fid).copied(),
                    _ => return None,
                }
            }
        }
        // 対象が無い場合: PLDT が登録アクター自身を指す場合のみ
        // そのアクターを相手とする (PLDT は配置 REFR を指すのが
        // 普通であり、アクターでなければ会話相手ではない)。
        pack.location
            .as_ref()
            .and_then(|l| l.form_id)
            .filter(|fid| base_to_actor.values().any(|a| a == fid))
    }

    /// 開始位置と目標位置に最も近い NavMesh 三角形同士を結ぶ経路を
    /// 算出する (簡易的に全ノードから最も近い三角形を探索する。
    /// 本来は空間分割・レイキャスト)。
    fn compute_path(
        nav_graph: &fo3_navigation::NavGraph,
        start_pos: glam::Vec3,
        end_pos: glam::Vec3,
    ) -> Option<fo3_navigation::NavPath> {
        let mut best_start = None;
        let mut best_start_dist = f32::MAX;
        let mut best_end = None;
        let mut best_end_dist = f32::MAX;

        for (&mesh_id, nodes) in &nav_graph.nodes {
            for node in nodes {
                let s_dist = node.center.distance(start_pos);
                if s_dist < best_start_dist {
                    best_start_dist = s_dist;
                    best_start = Some((mesh_id, node.triangle_idx));
                }
                let e_dist = node.center.distance(end_pos);
                if e_dist < best_end_dist {
                    best_end_dist = e_dist;
                    best_end = Some((mesh_id, node.triangle_idx));
                }
            }
        }

        let (Some((sm, st)), Some((em, et))) = (best_start, best_end) else {
            return None;
        };
        let mut path = fo3_navigation::astar::find_path(nav_graph, sm, st, em, et)?;
        if let Some(last) = path.points.last().copied() {
            let horiz = (end_pos.x - last.x).hypot(end_pos.y - last.y);
            if horiz > 2.0 && horiz <= 192.0 && (end_pos.z - last.z).abs() <= 96.0 {
                path.points.push(glam::Vec3::new(end_pos.x, end_pos.y, last.z));
            }
        }
        Some(path)
    }
}

