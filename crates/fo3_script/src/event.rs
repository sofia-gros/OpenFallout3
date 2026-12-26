//! # イベントディスパッチャー & スクリプトインスタンス状態管理 (`event`)
//!
//! Fallout 3 のゲーム内イベント (`OnActivate`, `OnAdd`, `GameMode` 等) をキューイングし、
//! アタッチされたスクリプトの対応ブロックへディスパッチする。
//!
//! 実行経路は実機と同じくコンパイル済みバイトコード (`SCDA`) であり、
//! ディスパッチは `ScriptVm::execute_scpt_block` (ブロック引数による絞り込みが
//! 要る場合は `execute_scpt_block_where`) を通る。`SCTX` ソーステキストの
//! 構文解析 (`parsed_blocks`) は参照・デバッグ用のキャッシュとして残すが、
//! 実機が SCTX を実行しない以上、ディスパッチの入力には使わない。
//! スクリプト変数の永続状態は VM 側の SCDA インスタンス
//! (`ScriptVm::scda_instances`, (SCPT, 付着先) キー) が保持する。
//!
//! 参照元:
//! - GECK Wiki "Begin"
//! - `references/openmw/apps/openmw/mwworld/refdata.cpp:19-21` (`Flag_SuppressActivate`, `Flag_OnActivate`)
//! - `references/openmw/apps/openmw/mwlua/engineevents.hpp`

use crate::scda::{block_type, Block, Operand};
use crate::vm::{ScriptError, ScriptVm};
use fo3_esm::records::scpt::{ScptRecord, ScriptBlock};
use fo3_esm::types::FormId;
use std::collections::{HashMap, HashSet, VecDeque};

/// ゲーム内スクリプトイベント。
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
    /// オブジェクトのアクティベート (Eキー操作等)
    /// 参照元: `references/openmw/apps/openmw/mwlua/engineevents.hpp:37`
    OnActivate {
        /// 対象オブジェクトの FormID
        target: FormId,
        /// アクティベートを実行したアクターの FormID (通常はプレイヤー)
        actor: FormId,
    },
    /// コンテナ・インベントリへのアイテム追加
    OnAdd { item: FormId, container: FormId },
    /// アイテムのドロップ
    OnDrop { item: FormId, dropper: FormId },
    /// アイテムの装備
    OnEquip { item: FormId, actor: FormId },
    /// アイテムの装備解除
    OnUnequip { item: FormId, actor: FormId },
    /// 通常フレーム更新ループ
    GameMode,
    /// メニューUI開放中
    MenuMode { menu_type: u32 },
    /// アクターまたはオブジェクトの被弾 (`Begin OnHit` / `Begin OnHitWith`)
    /// 参照元: GECK Wiki `Begin OnHit [ActorRef]` / `Begin OnHitWith [WeaponID]`
    OnHit {
        /// 被弾した対象の FormID (REFR / ACHR)
        target: FormId,
        /// 攻撃者の FormID
        attacker: FormId,
        /// 使用された武器のベース FormID (素手時は None)
        weapon: Option<FormId>,
    },
    /// アクターの死亡
    /// 参照元: GECK Wiki `Begin OnDeath [KillerRef]`
    OnDeath {
        /// 死亡したアクターの FormID
        actor: FormId,
        /// 殺害者の FormID (不明な場合は FormId(0))
        killer: FormId,
    },
    /// アニメーションの完了
    OnAnimationEnd { actor: FormId },
    /// カスタムイベント (SayToDone など)
    Custom(String, Vec<String>),
}

/// 個々のオブジェクトインスタンスに紐づくスクリプト実行コンテキスト。
/// ローカル変数の永続化値やアクティベート抑制状態を保持する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptInstanceContext {
    /// アタッチされたスクリプトの FormID
    pub script_form_id: FormId,
    /// アプリ層向けの名前キー変数ストレージ (変数名小文字 -> 値)。
    /// ビューワの `pending_var_updates` の受け口として残る互換ストレージで、
    /// SCDA 実行系の変数ストアではない (そちらは `ScriptVm::scda_instances`)。
    pub local_vars: HashMap<String, f64>,
    /// アクティベート抑制フラグ (`Flag_SuppressActivate`)
    /// `OnActivate` ブロックが実行されると true になり、スクリプト内で `Activate` が呼ばれると false に戻る。
    pub suppress_activate: bool,
    /// 通常のアクティベート処理要求（ドア開放やコンテナ表示など）がスクリプトから発行されたか
    pub trigger_default_activate: bool,
}

impl ScriptInstanceContext {
    /// 新しいインスタンスコンテキストを作成する。
    pub fn new(script_form_id: FormId) -> Self {
        Self {
            script_form_id,
            local_vars: HashMap::new(),
            suppress_activate: false,
            trigger_default_activate: false,
        }
    }
}

/// `Begin OnActivate <参照>` のパラメータ判定: 先頭パラメータが参照の
/// ブロックは、その参照が発火者と一致するときだけ入れる。パラメータ
/// 無し、または参照でないパラメータのブロックは常に入れる。
/// 参照オペランドは SCDA 全体の規約どおり 1 起点 (0 = 無効) で
/// プログラムの参照リストを指す (scda.rs の `resolve_ref` と同一。
/// S-CG01DAD-5: 旧実装は 0 起点で引いており、参照リスト先頭を指す
/// ブロックが 1 つずれた別参照と照合されていた)。
fn activate_block_matches(
    block: &Block,
    refs: &[crate::scda::RefEntry],
    actor: FormId,
) -> bool {
    match block.params.first() {
        None => true,
        Some(Operand::Ref(i)) | Some(Operand::RefVar(i, _)) => {
            // SCRV 要素は固定 FormID と一致しない (F-24)。
            *i >= 1
                && matches!(
                    refs.get((*i - 1) as usize),
                    Some(crate::scda::RefEntry::Form(f)) if *f == actor
                )
        }
        Some(_) => true,
    }
}

/// `Begin MenuMode <種別>` のパラメータ判定: 数値パラメータを持つ
/// ブロックは、その種別のメニューを開いているときだけ入れる。
fn menumode_block_matches(block: &Block, menu_type: u32) -> bool {
    match block.params.first() {
        None => true,
        Some(Operand::Int(n)) => (*n == 1 && menu_type != 0) || *n == menu_type as i32,
        Some(Operand::Float(f)) => (*f == 1.0 && menu_type != 0) || *f == menu_type as f64,
        Some(_) => true,
    }
}

/// カスタムイベント名から SCDA ブロック種別への対応。実機に存在する
/// ブロック種別のうち、専用の `GameEvent` バリアントを持たないものを
/// 引く。対応が無い名前は SCDA 上のブロックを持たないため実行しない。
fn custom_block_type(name: &str) -> Option<u16> {
    Some(match name.to_ascii_lowercase().as_str() {
        "saytodone" => block_type::SAY_TO_DONE,
        "onhit" => block_type::ON_HIT,
        "onhitwith" => block_type::ON_HIT_WITH,
        "oncombatend" => block_type::ON_COMBAT_END,
        "onpackagestart" => block_type::ON_PACKAGE_START,
        "onpackageend" => block_type::ON_PACKAGE_END,
        "onpackagechange" => block_type::ON_PACKAGE_CHANGE,
        "scripteffectstart" => block_type::SCRIPT_EFFECT_START,
        "scripteffectfinish" => block_type::SCRIPT_EFFECT_FINISH,
        "scripteffectupdate" => block_type::SCRIPT_EFFECT_UPDATE,
        "onload" => block_type::ON_LOAD,
        "ontrigger" => block_type::ON_TRIGGER,
        "onstartcombat" => block_type::ON_START_COMBAT,
        "ontriggerenter" => block_type::ON_TRIGGER_ENTER,
        "ontriggerleave" => block_type::ON_TRIGGER_LEAVE,
        "onactorequip" => block_type::ON_ACTOR_EQUIP,
        "onactorunequip" => block_type::ON_ACTOR_UNEQUIP,
        "onopen" => block_type::ON_OPEN,
        "ongrab" => block_type::ON_GRAB,
        "onrelease" => block_type::ON_RELEASE,
        "ondestructionstagechange" => block_type::ON_DESTRUCTION_STAGE_CHANGE,
        _ => return None,
    })
}

/// ゲーム内イベントを収集・順次実行するイベントディスパッチャー。
#[derive(Default)]
pub struct EventDispatcher {
    /// 未処理イベントキュー
    event_queue: VecDeque<GameEvent>,
    /// 各配置オブジェクト FormID ごとのスクリプトインスタンス状態
    pub instances: HashMap<FormId, ScriptInstanceContext>,
    /// キャッシュされたスクリプトレコードマップ (FormID -> ScptRecord)
    pub scripts: HashMap<FormId, ScptRecord>,
    /// SCTX 構文解析済みブロックキャッシュ (FormID -> Vec<ScriptBlock>)。
    /// 参照・デバッグ専用であり、ディスパッチは SCDA を実行する。
    pub parsed_blocks: HashMap<FormId, Vec<ScriptBlock>>,
    /// セルアンロード等で停止中のインスタンス (オブジェクト FormID)。
    /// インスタンス自体 (ローカル変数などの永続状態) は保持したまま、
    /// GameMode の定期実行だけを止める。原典ではアンロードされたセルの
    /// オブジェクトはスクリプト実行対象から外れるが、状態は破棄されない。
    pub suspended: HashSet<FormId>,
}

impl EventDispatcher {
    pub fn get_instance_mut(&mut self, form_id: fo3_esm::FormId) -> Option<&mut ScriptInstanceContext> {
        self.instances.get_mut(&form_id)
    }
    /// 新しいディスパッチャーを作成する。
    pub fn new() -> Self {
        Self::default()
    }

    /// スクリプトレコードを登録する。SCTX 構文解析は参照用キャッシュとして
    /// 事前に行うが、ディスパッチはレコードの SCDA を実行する。
    pub fn register_script(&mut self, scpt: ScptRecord) {
        let blocks = scpt.parse_blocks();
        let form_id = scpt.form_id;
        self.parsed_blocks.insert(form_id, blocks);
        self.scripts.insert(form_id, scpt);
    }

    /// 登録済みスクリプトの SCDA ブロックを 1 種別分実行する共通経路。
    /// レコードが無い / バイトコードが空 (コンパイル済みブロックが存在しない)
    /// 場合は `Ok(None)`。`self_ref` はスクリプトの付着先、`action_ref` は
    /// イベントを引き起こした参照 (発火者・追加アイテム等)。
    fn run_scda(
        &self,
        vm: &mut ScriptVm,
        script_id: FormId,
        self_ref: FormId,
        block_type: u16,
        action_ref: Option<FormId>,
    ) -> Result<Option<crate::scda::ExecReport>, ScriptError> {
        let Some(record) = self.scripts.get(&script_id) else {
            return Ok(None);
        };
        if record.bytecode.is_empty() {
            return Ok(None);
        }
        vm.execute_scpt_block(record, Some(self_ref), block_type, action_ref)
            .map(Some)
    }

    /// `run_scda` のゲート付き版 (`Begin` パラメータでブロックを絞り込む)。
    fn run_scda_where(
        &self,
        vm: &mut ScriptVm,
        script_id: FormId,
        self_ref: FormId,
        block_type: u16,
        action_ref: Option<FormId>,
        gate: &dyn Fn(&Block, &crate::scda::ScriptContext) -> bool,
    ) -> Result<Option<crate::scda::ExecReport>, ScriptError> {
        let Some(record) = self.scripts.get(&script_id) else {
            return Ok(None);
        };
        if record.bytecode.is_empty() {
            return Ok(None);
        }
        vm.execute_scpt_block_where(record, Some(self_ref), block_type, action_ref, gate)
            .map(Some)
    }

    /// オブジェクトにスクリプトをアタッチする。
    /// 再アタッチは停止状態の解除も兼ねる (セル再ロード時の復帰経路)。
    pub fn attach_script(&mut self, object_id: FormId, script_id: FormId) {
        let entry = self
            .instances
            .entry(object_id)
            .or_insert_with(|| ScriptInstanceContext::new(script_id));
        entry.script_form_id = script_id;
        self.suspended.remove(&object_id);
    }

    /// オブジェクトのスクリプト実行を停止する (インスタンス状態は保持)。
    /// セルアンロード時に呼び、対象セルのスクリプトが GameMode で
    /// 実行され続けるのを防ぐ。
    pub fn suspend_script(&mut self, object_id: FormId) {
        if self.instances.contains_key(&object_id) {
            self.suspended.insert(object_id);
        }
    }

    /// 停止中のスクリプト実行を再開する。
    pub fn resume_script(&mut self, object_id: FormId) {
        self.suspended.remove(&object_id);
    }

    /// オブジェクトのスクリプトが停止中かどうか。
    pub fn is_suspended(&self, object_id: FormId) -> bool {
        self.suspended.contains(&object_id)
    }

    /// イベントをキューに追加する。
    pub fn push_event(&mut self, event: GameEvent) {
        self.event_queue.push_back(event);
    }

    /// オブジェクトのアクティベートイベントを即時ディスパッチする。
    /// 戻り値:
    /// - `true`: スクリプトの `OnActivate` ブロックが実行され、デフォルト動作が抑制された（または遅延実行フラグが立った）。
    /// - `false`: スクリプトが存在しないか `OnActivate` がないため、直ちにデフォルト動作を実行してよい。
    pub fn dispatch_activate(
        &mut self,
        target: FormId,
        actor: FormId,
        vm: &mut ScriptVm,
    ) -> Result<bool, ScriptError> {
        let Some(instance) = self.instances.get(&target) else {
            return Ok(false);
        };
        let script_id = instance.script_form_id;
        let Some(record) = self.scripts.get(&script_id) else {
            return Ok(false);
        };
        if record.bytecode.is_empty() {
            return Ok(false);
        }

        // OnActivate ブロックの存在確認。`Begin OnActivate <参照>` と
        // 発火者が指定されているブロックは、その発火者のときだけ入れる
        // (実機の仕様)。該当ブロックが無ければスクリプトは関与せず、
        // デフォルト動作を直ちに実行してよい。
        let program = vm.scda_program(record)?;
        let ref_entries = crate::scda::ref_entries(&record.ref_objects, &record.ref_vars);
        let has_block = program.blocks.iter().any(|b| {
            b.block_type == block_type::ON_ACTIVATE
                && activate_block_matches(b, &ref_entries, actor)
        });
        if !has_block {
            return Ok(false);
        }

        // アクティベート抑制フラグをセット
        {
            let instance = self
                .instances
                .get_mut(&target)
                .expect("instance existence checked above");
            instance.suppress_activate = true;
            instance.trigger_default_activate = false;
        }

        // SCDA で OnActivate ブロックを実行 (If/Else/Return/Activate 判定含む)。
        // `Activate` 呼び出しは実世界側の効果であるため SCDA 実行系では
        // シームとして記録され、ここで検出してデフォルト動作を要求する。
        // 実行中は activate_dispatch_target を立て、対象自身への
        // Activate がキューの往復にならずこの検出へ届くように
        // する (F-23 補正)。
        let saved_dispatch = vm.activate_dispatch_target.replace(target);
        let report = vm.execute_scpt_block_where(
            record,
            Some(target),
            block_type::ON_ACTIVATE,
            Some(actor),
            &|block, ctx| activate_block_matches(block, &ctx.refs, actor),
        );
        vm.activate_dispatch_target = saved_dispatch;
        let report = report?;

        let instance = self
            .instances
            .get_mut(&target)
            .expect("instance existence checked above");
        if report
            .seam_calls
            .iter()
            .any(|c| c.name.eq_ignore_ascii_case("activate"))
        {
            instance.trigger_default_activate = true;
            instance.suppress_activate = false;
        }

        Ok(instance.suppress_activate || !instance.trigger_default_activate)
    }

    /// トリガー体積への侵入・滞在・退出ブロックを実行する。
    ///
    /// 体積判定そのものはエンジン側 (fo3_engine のトリガー台帳) が
    /// 行い、本メソッドは対象配置にアタッチされたスクリプトの
    /// 指定種別ブロック (`OnTriggerEnter` / `OnTrigger` /
    /// `OnTriggerLeave`) を、ブロック先頭の参照パラメータが侵入者と
    /// 一致する場合だけ実行する (`Begin OnTriggerEnter player` の
    /// 意味論。照合規則は OnActivate と同一の
    /// [`activate_block_matches`] を使う)。該当ブロックが無ければ
    /// `Ok(false)`、実行したら `Ok(true)` を返す。
    pub fn dispatch_trigger(
        &mut self,
        target: FormId,
        actor: FormId,
        block_type: u16,
        vm: &mut ScriptVm,
    ) -> Result<bool, ScriptError> {
        let Some(instance) = self.instances.get(&target) else {
            return Ok(false);
        };
        let script_id = instance.script_form_id;
        let Some(record) = self.scripts.get(&script_id) else {
            return Ok(false);
        };
        if record.bytecode.is_empty() {
            return Ok(false);
        }
        let program = vm.scda_program(record)?;
        let ref_entries = crate::scda::ref_entries(&record.ref_objects, &record.ref_vars);
        let has_block = program.blocks.iter().any(|b| {
            b.block_type == block_type && activate_block_matches(b, &ref_entries, actor)
        });
        if !has_block {
            return Ok(false);
        }
        vm.execute_scpt_block_where(
            record,
            Some(target),
            block_type,
            Some(actor),
            &|block, ctx| activate_block_matches(block, &ctx.refs, actor),
        )?;
        Ok(true)
    }

    /// マスター ESM の全スクリプトレコードを一括登録する。
    pub fn register_all_scripts(&mut self, scripts: &HashMap<FormId, ScptRecord>) {
        for scpt in scripts.values() {
            self.register_script(scpt.clone());
        }
    }

    /// キュー内のイベントをすべて順次ディスパッチする。
    pub fn process_queue(&mut self, vm: &mut ScriptVm) -> Result<(), ScriptError> {
        while let Some(event) = self.event_queue.pop_front() {
            match event {
                GameEvent::OnActivate { target, actor } => {
                    self.dispatch_activate(target, actor, vm)?;
                }
                GameEvent::GameMode => {
                    // 0. ステージ Result Script の遅延実行キューを消化する。
                    //    SCDA 経由の SetStage は同フレームで連鎖させず、結果
                    //    スクリプトを pending_stage_scripts へ積む設計
                    //    (vm.rs の set_stage のドキュメント参照)。消化は
                    //    GameMode ループ開始時が原典の「次フレームで処理」に
                    //    対応する。消化しなければ Result Script が永遠に
                    //    実行されず、タイマー再装填に依存するクエスト
                    //    (CG00 等) が進行しなくなる。
                    //    消化単位は「1 クエストにつき 1 件 / GameMode」:
                    //    原典ではステージ Result Script は各クエスト自身の
                    //    処理に属し、無関係なクエストの SetStage に遅延
                    //    させられることはない。単一グローバル 1 件/フレーム
                    //    だと、開始時有効な全クエスト (実 ESM で 142 件) の
                    //    スクリプトが走る原典ゲート (S12-1 解消後) の下で
                    //    他クエストの登録が CG00 のタイマー再装填を追い越し、
                    //    10 秒タイマーが空転する (Step 13 で実測・回帰)。
                    {
                        let snapshot = std::mem::take(&mut vm.pending_stage_scripts);
                        let mut drained: std::collections::HashSet<FormId> =
                            std::collections::HashSet::new();
                        let mut leftovers: std::collections::VecDeque<(
                            FormId,
                            u16,
                            String,
                        )> = std::collections::VecDeque::new();
                        for (q_id, stage, script) in snapshot {
                            if !drained.insert(q_id) {
                                leftovers.push_back((q_id, stage, script));
                                continue;
                            }
                            let lines: Vec<String> =
                                script.lines().map(|s| s.to_string()).collect();
                            if let Err(e) = vm.execute_block(&lines, Some(q_id)) {
                                eprintln!("[Script] 遅延 ResultScript エラー: {:?}", e);
                            }
                        }
                        // 未消化分を、実行中に新規登録された分より前へ戻す。
                        leftovers.append(&mut vm.pending_stage_scripts);
                        vm.pending_stage_scripts = leftovers;
                    }

                    // 1. 各アタッチインスタンスの GameMode ブロックを実行
                    //    (停止中 = 所属セルがアンロード済みのインスタンスは除く)
                    //    無効状態の配置も除く: 原典では Disable された配置は
                    //    処理対象から外れ、Enable されるまでスクリプトは
                    //    走らない。初期無効はレコードフラグ 0x800 / XESP から
                    //    登録時に種付けされ (fo3_engine の script_setup)、
                    //    Enable / Disable の各実行経路が集合を維持する。
                    //    実測の裏付け: CG01DadREF (初期無効) の CG01DadSCRIPT は
                    //    ステージ 5 の enable の後に初めて doTalk を消費する
                    //    設計であり、無効中に走ると会話が前倒しになる。
                    let instance_keys: Vec<FormId> = self.instances.keys().copied().collect();
                    for target in instance_keys {
                        if self.suspended.contains(&target) {
                            continue;
                        }
                        if vm.disabled_objects.contains(&target) {
                            continue;
                        }
                        let Some(instance) = self.instances.get(&target) else {
                            continue;
                        };
                        let script_id = instance.script_form_id;
                        if let Err(e) =
                            self.run_scda(vm, script_id, target, block_type::GAME_MODE, None)
                        {
                            println!(
                                "Script Execution Error on target {:?}: {:?}",
                                target, e
                            );
                        }
                    }

                    // 2. 実行中クエストのスクリプトの GameMode ブロックを実行。
                    // クエストスクリプトの変数は SCDA インスタンスが
                    // (SCPT, クエスト) キーで永続保持する。
                    // 原典のゲートは TESQuest フラグ (+0x3C) の enabled ビット
                    // (Step 12: SetEnabled FUN_0055c690 / GetQuestRunning
                    // FUN_0050fbe0)。ステージ到達の有無ではない: StartQuest
                    // だけで有効化され SetStage されていないクエストも
                    // GameMode スクリプトが毎フレーム走る (旧実装は
                    // current_stages で絞っており該当クエストが沈黙した)。
                    let active_quests: Vec<(FormId, FormId)> = vm
                        .quest_manager
                        .quests
                        .iter()
                        .filter_map(|(&q_id, quest)| {
                            if vm.quest_manager.is_quest_running(q_id) {
                                quest.script_form_id.map(|s_id| (q_id, s_id))
                            } else {
                                None
                            }
                        })
                        .collect();

                    for (q_id, script_id) in active_quests {
                        let _ = self.run_scda(vm, script_id, q_id, block_type::GAME_MODE, None);
                    }
                }
                GameEvent::OnAdd { item, container } => {
                    // コンテナに紐づくスクリプトの OnAdd ブロックをディスパッチ
                    // 参照元: GECK Wiki `Begin OnAdd [ContainerRef]`
                    if let Some(instance) = self.instances.get(&container) {
                        let script_id = instance.script_form_id;
                        let _ = self.run_scda(
                            vm,
                            script_id,
                            container,
                            block_type::ON_ADD,
                            Some(item),
                        );
                    }
                }
                GameEvent::OnEquip { item, actor } => {
                    // アイテムに紐づくスクリプトの OnEquip ブロックをディスパッチ
                    // 参照元: GECK Wiki `Begin OnEquip [ActorRef]`
                    if let Some(instance) = self.instances.get(&item) {
                        let script_id = instance.script_form_id;
                        let _ = self.run_scda(
                            vm,
                            script_id,
                            item,
                            block_type::ON_EQUIP,
                            Some(actor),
                        );
                    }
                }
                GameEvent::OnUnequip { item, actor } => {
                    // 参照元: GECK Wiki `Begin OnUnequip [ActorRef]`
                    if let Some(instance) = self.instances.get(&item) {
                        let script_id = instance.script_form_id;
                        let _ = self.run_scda(
                            vm,
                            script_id,
                            item,
                            block_type::ON_UNEQUIP,
                            Some(actor),
                        );
                    }
                }
                GameEvent::OnDrop { item, dropper } => {
                    // 参照元: GECK Wiki `Begin OnDrop [ActorRef]`
                    if let Some(instance) = self.instances.get(&item) {
                        let script_id = instance.script_form_id;
                        let _ = self.run_scda(
                            vm,
                            script_id,
                            item,
                            block_type::ON_DROP,
                            Some(dropper),
                        );
                    }
                }
                GameEvent::OnHit {
                    target,
                    attacker,
                    weapon,
                } => {
                    if let Some(instance) = self.instances.get(&target) {
                        let script_id = instance.script_form_id;
                        let _ = self.run_scda_where(
                            vm,
                            script_id,
                            target,
                            block_type::ON_HIT,
                            Some(attacker),
                            &|block, ctx| activate_block_matches(block, &ctx.refs, attacker),
                        );
                        if let Some(weap) = weapon {
                            let _ = self.run_scda_where(
                                vm,
                                script_id,
                                target,
                                block_type::ON_HIT_WITH,
                                Some(attacker),
                                &|block, ctx| activate_block_matches(block, &ctx.refs, weap),
                            );
                        }
                    }
                }
                GameEvent::OnDeath { actor, killer } => {
                    // GetDeadCount の台帳加算 (F-22): 原典では死亡は
                    // OnDeath ブロック実行時点で既に数えられている
                    // (3 体目のローチ自身の OnDeath が
                    // `getDeadCount >= 3` を見る)。ブロック実行の
                    // 前に、ベース FormID へ解決して加算する。
                    if let Some(&base) = vm.refr_base_map.get(&actor) {
                        vm.note_actor_death(base);
                    }
                    // アクターに紐づくスクリプトの OnDeath ブロックをディスパッチ
                    // 参照元: GECK Wiki `Begin OnDeath [KillerRef]`
                    if let Some(instance) = self.instances.get(&actor) {
                        let script_id = instance.script_form_id;
                        let _ = self.run_scda(
                            vm,
                            script_id,
                            actor,
                            block_type::ON_DEATH,
                            Some(killer),
                        );
                    }
                }
                GameEvent::MenuMode { menu_type } => {
                    // MenuMode ブロックを持つスクリプトをディスパッチ。
                    // `Begin MenuMode <種別>` のブロックはその種別の
                    // メニュー中だけ入れる (引数なしは全 MenuMode)。
                    // 参照元: GECK Wiki `Begin MenuMode [MenuType]`
                    // CG00 で使われる RaceSexMenu (1036), TextEditMenu (1051) など
                    // (fo3_ui の実証定数。旧記載の 1007 / 1011 は誤り)
                    let instance_keys: Vec<FormId> = self.instances.keys().copied().collect();
                    for target in instance_keys {
                        let Some(instance) = self.instances.get(&target) else {
                            continue;
                        };
                        let script_id = instance.script_form_id;
                        let _ = self.run_scda_where(
                            vm,
                            script_id,
                            target,
                            block_type::MENU_MODE,
                            None,
                            &|block, _ctx| menumode_block_matches(block, menu_type),
                        );
                    }

                    // 実行中クエストのスクリプトの MenuMode ブロックも実行
                    // する。GameMode 側にはクエスト走行ループがあるのに
                    // MenuMode 側に無いと、クエストスクリプトの MenuMode
                    // ブロックは永久に発火しない (例: CG00SCRIPT の
                    // `getstage CG00 == 60 → setstage CG00 61` は
                    // RaceSexMenu 表示中に進むのが原典の契約)。
                    // 原典ではメニュー表示中もクエストスクリプトの
                    // MenuMode ブロックは毎フレーム評価される。
                    let active_quests: Vec<(FormId, FormId)> = vm
                        .quest_manager
                        .quests
                        .iter()
                        .filter_map(|(&q_id, quest)| {
                            if vm.quest_manager.is_quest_running(q_id) {
                                quest.script_form_id.map(|s_id| (q_id, s_id))
                            } else {
                                None
                            }
                        })
                        .collect();

                    for (q_id, script_id) in active_quests {
                        let _ = self.run_scda_where(
                            vm,
                            script_id,
                            q_id,
                            block_type::MENU_MODE,
                            None,
                            &|block, _ctx| menumode_block_matches(block, menu_type),
                        );
                    }
                }
                GameEvent::OnAnimationEnd { actor: _ } => {
                    // Fallout 3 の SCDA に OnAnimationEnd ブロック種別は
                    // 存在しない (ブロック種別表は実データで確定済み)。
                    // 実機でも発火しないため、何も実行しない。
                }
                GameEvent::Custom(event_name, args) => {
                    // 01節 I-3 是正: 先頭引数が FormID/EDID として解決できる場合は、
                    // `Begin SayToDone <Topic>` 等の参照パラメータと照合して絞り込む。
                    if let Some(bt) = custom_block_type(&event_name) {
                        let param_fid: Option<FormId> = args.first().and_then(|s| {
                            if s.len() == 8 {
                                u32::from_str_radix(s, 16).ok().map(FormId)
                            } else {
                                None
                            }
                            .or_else(|| vm.resolve_form_id(s).ok())
                        });
                        let instance_keys: Vec<FormId> =
                            self.instances.keys().copied().collect();
                        for target in instance_keys {
                            let Some(instance) = self.instances.get(&target) else {
                                continue;
                            };
                            let script_id = instance.script_form_id;
                            if let Some(fid) = param_fid {
                                let _ = self.run_scda_where(
                                    vm,
                                    script_id,
                                    target,
                                    bt,
                                    None,
                                    &|block, ctx| activate_block_matches(block, &ctx.refs, fid),
                                );
                            } else {
                                let _ = self.run_scda(vm, script_id, target, bt, None);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scda::{ScriptInstance, Value};
    use fo3_esm::records::scpt::{ScriptHeader, ScriptLocalVar};

    // `Begin OnActivate` (パラメータ無し):
    //   if ( bLocked == 1 ) Return endif / Activate
    // をコンパイルした SCDA (ヘッダ + Begin/If/Return/EndIf/Activate/End)。
    const BLOB_ONACTIVATE_LOCK: &[u8] = &[
        0x1d, 0x00, 0x00, 0x00, // ScriptHeader marker
        0x10, 0x00, 0x08, 0x00, 0x02, 0x00, 0x23, 0x00, 0x00, 0x00, 0x00, 0x00, // Begin OnActivate, body 35, 0 params
        0x16, 0x00, 0x0d, 0x00, 0x01, 0x00, 0x09, 0x00, 0x20, 0x73, 0x01, 0x00, 0x20, 0x31, 0x20,
        0x3d, 0x3d, // If skip=1: var1 == 1
        0x1e, 0x00, 0x00, 0x00, // Return
        0x19, 0x00, 0x00, 0x00, // EndIf
        0x0d, 0x10, 0x02, 0x00, 0x00, 0x00, // Activate (fn 13), 0 params
        0x11, 0x00, 0x00, 0x00, // End
    ];

    // `Begin OnActivate <参照リスト1番>` : Activate のみ。
    // パラメータの参照が発火者と一致するときだけブロックに入れる。
    const BLOB_ONACTIVATE_GATED: &[u8] = &[
        0x1d, 0x00, 0x00, 0x00, // ScriptHeader marker
        0x10, 0x00, 0x0b, 0x00, 0x02, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x01, 0x00, 0x72, 0x01,
        0x00, // Begin OnActivate, body 10, 1 param: ref 1
        0x0d, 0x10, 0x02, 0x00, 0x00, 0x00, // Activate (fn 13), 0 params
        0x11, 0x00, 0x00, 0x00, // End
    ];

    // `Begin GameMode` : SetStage <参照リスト1番> 11 のみ。
    const BLOB_GAMEMODE_SETSTAGE: &[u8] = &[
        0x1d, 0x00, 0x00, 0x00, // ScriptHeader marker
        0x10, 0x00, 0x06, 0x00, 0x00, 0x00, 0x12, 0x00, 0x00, 0x00, // Begin GameMode, body 18
        0x39, 0x10, 0x0a, 0x00, 0x02, 0x00, 0x72, 0x01, 0x00, 0x6e, 0x0b, 0x00, 0x00,
        0x00, // SetStage (fn 57): ref 1, 11
        0x11, 0x00, 0x00, 0x00, // End
    ];

    fn make_scpt(
        form_id: FormId,
        bytecode: &[u8],
        local_vars: Vec<ScriptLocalVar>,
        ref_objects: Vec<FormId>,
    ) -> ScptRecord {
        ScptRecord {
            form_id,
            edid: "TestScript".to_string(),
            header: ScriptHeader {
                ref_count: ref_objects.len() as u32,
                compiled_size: bytecode.len() as u32,
                variable_count: local_vars.len() as u32,
                script_type: fo3_esm::records::scpt::ScriptType::Object,
                flags: 1,
            },
            bytecode: bytecode.to_vec(),
            source_text: None,
            local_vars,
            ref_objects,
            ref_vars: Vec::new(),
        }
    }

    #[test]
    fn test_suspend_resume_preserves_instance_state() {
        let mut dispatcher = EventDispatcher::new();
        let object = FormId(0x100);
        let script = FormId(0x200);
        dispatcher.attach_script(object, script);
        dispatcher
            .get_instance_mut(object)
            .unwrap()
            .local_vars
            .insert("counter".to_string(), 42.0);

        dispatcher.suspend_script(object);
        assert!(dispatcher.is_suspended(object));
        // 停止してもインスタンスとローカル変数は残る
        assert_eq!(
            dispatcher.instances[&object].local_vars["counter"],
            42.0,
            "永続状態はアンロードを跨いで保持されること"
        );

        // 再アタッチで停止解除 (セル再ロード経路)
        dispatcher.attach_script(object, script);
        assert!(!dispatcher.is_suspended(object));
        assert_eq!(dispatcher.instances[&object].local_vars["counter"], 42.0);

        // resume でも解除できる / 未登録オブジェクトの suspend は無害
        dispatcher.suspend_script(object);
        dispatcher.resume_script(object);
        assert!(!dispatcher.is_suspended(object));
        dispatcher.suspend_script(FormId(0x999));
        assert!(!dispatcher.is_suspended(FormId(0x999)));
    }

    #[test]
    fn test_event_dispatcher_on_activate_suppression() {
        let mut dispatcher = EventDispatcher::new();
        let mut vm = ScriptVm::default();

        let scpt = make_scpt(
            FormId(0x100),
            BLOB_ONACTIVATE_LOCK,
            vec![ScriptLocalVar {
                index: 1,
                var_type: 0,
                name: "bLocked".to_string(),
            }],
            Vec::new(),
        );
        dispatcher.register_script(scpt);

        let door_id = FormId(0x200);
        let player_id = FormId(0x14);
        dispatcher.attach_script(door_id, FormId(0x100));

        // 初期状態 (bLocked = 0): Activate が実行され、suppress されない
        // (false = 通常通り開く)
        let suppressed = dispatcher
            .dispatch_activate(door_id, player_id, &mut vm)
            .unwrap();
        assert!(!suppressed, "Activate が呼ばれたため抑制は解除されるべき");

        // bLocked = 1 を SCDA インスタンス変数に設定
        let mut instance = ScriptInstance::new(1);
        instance.set(1, Value::Num(1.0));
        vm.scda_instances.insert((FormId(0x100), door_id), instance);

        // 再実行: Activate に到達せず Return するため抑制される
        // (true = 通常開閉をブロック)
        let suppressed_locked = dispatcher
            .dispatch_activate(door_id, player_id, &mut vm)
            .unwrap();
        assert!(
            suppressed_locked,
            "bLocked == 1 のため Activate が呼ばれず抑制されるべき"
        );
    }

    #[test]
    fn test_event_dispatcher_on_activate_actor_gate() {
        let mut dispatcher = EventDispatcher::new();
        let mut vm = ScriptVm::default();

        // 参照リスト 1 番 = プレイヤー。ブロックはプレイヤーが
        // 発火者のときだけ入れる。
        let player_id = FormId(0x14);
        let scpt = make_scpt(
            FormId(0x101),
            BLOB_ONACTIVATE_GATED,
            Vec::new(),
            vec![player_id],
        );
        dispatcher.register_script(scpt);

        let door_id = FormId(0x201);
        dispatcher.attach_script(door_id, FormId(0x101));

        // プレイヤーが発火: ブロックが実行され Activate に到達する
        let suppressed = dispatcher
            .dispatch_activate(door_id, player_id, &mut vm)
            .unwrap();
        assert!(!suppressed, "プレイヤー発火では Activate が実行されるべき");

        // 別アクターが発火: ブロック自体に入らないため、スクリプトは
        // 関与せずデフォルト動作が直ちに実行される (false)
        let other_id = FormId(0x999);
        let suppressed_other = dispatcher
            .dispatch_activate(door_id, other_id, &mut vm)
            .unwrap();
        assert!(
            !suppressed_other,
            "発火者がパラメータ参照と異なる場合、ブロックは実行されないべき"
        );
        assert!(
            !dispatcher.instances[&door_id].suppress_activate,
            "ゲートで弾かれた場合、抑制フラグは立たないべき"
        );
    }

    #[test]
    fn test_activate_block_matches_uses_one_based_ref_operands() {
        // S-CG01DAD-5: SCDA の参照オペランドは 1 起点 (0 = 無効) で、
        // 実行系の resolve_ref と同じ規約。旧実装は 0 起点で引いて
        // いたため、参照リストの 2 番目以降を指す OnActivate
        // ブロックが常に対象外 (または 1 つずれた参照と照合) に
        // なっていた。
        let first = FormId(0xAAAA);
        let second = FormId(0xBBBB);
        let refs = vec![
            crate::scda::RefEntry::Form(first),
            crate::scda::RefEntry::Form(second),
        ];
        let block = |i: u16| Block {
            block_type: 0,
            params: vec![Operand::Ref(i)],
            body: Vec::new(),
        };
        // raw 1 = refs[0]
        assert!(activate_block_matches(&block(1), &refs, first));
        assert!(!activate_block_matches(&block(1), &refs, second));
        // raw 2 = refs[1]
        assert!(activate_block_matches(&block(2), &refs, second));
        assert!(!activate_block_matches(&block(2), &refs, first));
        // raw 0 = 無効 (誰にも一致しない)
        assert!(!activate_block_matches(&block(0), &refs, first));
        assert!(!activate_block_matches(&block(0), &refs, second));
    }

    #[test]
    fn test_event_dispatcher_gamemode_runs_scda() {
        let mut dispatcher = EventDispatcher::new();
        let mut vm = ScriptVm::default();

        let quest_id = FormId(0x300);
        let scpt = make_scpt(
            FormId(0x102),
            BLOB_GAMEMODE_SETSTAGE,
            Vec::new(),
            vec![quest_id],
        );
        dispatcher.register_script(scpt);

        let object_id = FormId(0x202);
        dispatcher.attach_script(object_id, FormId(0x102));

        dispatcher.push_event(GameEvent::GameMode);
        dispatcher.process_queue(&mut vm).unwrap();

        assert_eq!(
            vm.get_stage(quest_id),
            11,
            "GameMode ブロックの SetStage が SCDA 経由で実行されるべき"
        );
    }
}
