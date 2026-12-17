//! スクリプト被覆拡大 (S-TP / blk52 バーンダウン) で追加した
//! ScriptVm 状態へのアクセサ群。
//!
//! 各コマンドの正典セマンティクスは対応する保持フィールドの DOC
//! (vm.rs) とディスパッチ側 (functions/coverage.rs 等) に引く。
//! ここは「値の読み書きの形」を 1 箇所へ寄せるための薄い層で、
//! 判定ロジックは持たない。

use crate::vm::{AssaultAlarmEvent, ScriptVm, SpawnRequest};
use fo3_esm::FormId;

/// プレイヤーのベースフォーム (NPC_ 0x00000007)。
/// SetOwnership / SetCellOwnership の原典本体は引数が 0 (省略) の
/// とき所有者をこのフォームにする (FUN_0051e640 が
/// DAT_0107a104->unk1c を読む)。
pub const PLAYER_BASE_FORM: FormId = FormId(0x00000007);

/// プレイヤー対派閥フラグのビット: 追放 (SetPCExpelled)。
pub const PC_FACTION_EXPELLED: u32 = 8;
/// プレイヤー対派閥フラグのビット: 敵対 (SetPCEnemyofFaction)。
pub const PC_FACTION_ENEMY: u32 = 16;
/// プレイヤー対派閥フラグのビット: 攻撃 (SetPCFactionAttack)。
pub const PC_FACTION_ATTACK: u32 = 32;
/// プレイヤー対派閥フラグのビット: 殺人 (SetPCFactionMurder)。
pub const PC_FACTION_MURDER: u32 = 64;

impl ScriptVm {
    /// SetCombatStyle (idx 177): 対象アクターの戦闘スタイル上書きを
    /// 設定する。None は上書き解除 (元の CSTY 値 0 への設定)。
    pub fn set_combat_style(&mut self, actor: FormId, style: Option<FormId>) {
        match style {
            Some(s) => {
                self.combat_styles.insert(actor, s);
            }
            None => {
                self.combat_styles.remove(&actor);
            }
        }
    }

    /// アクターの戦闘スタイル上書き (スクリプト設定分のみ)。
    pub fn combat_style_of(&self, actor: FormId) -> Option<FormId> {
        self.combat_styles.get(&actor).copied()
    }

    /// 新規スポーン参照 ID を 1 件割り当てる。
    /// 0xFF 台 (原典の実行時生成参照の帯域) を 0x100 刻みで使う:
    /// テキスト経路の戻り値は f32 を経由するため、1 刻みでは
    /// 0xFF000001 が f32 で 0xFF000000 へ丸まって別参照と衝突する。
    /// 0x100 刻みの値は f32 で正確に往復でき、SCDA 経路
    /// (Value::Ref) とも同じ ID を共有できる。
    fn alloc_spawn_id(&mut self) -> FormId {
        let id = FormId(self.next_spawn_id);
        self.next_spawn_id = self.next_spawn_id.wrapping_add(0x100);
        id
    }

    /// PlaceAtMe (idx 37): スポーン要求を記録し、割り当てた新規
    /// 参照 ID を返す (原典は生成した参照の FormID を返す)。
    pub fn place_at_me(
        &mut self,
        subject: FormId,
        base_form: FormId,
        count: u32,
        distance: i32,
        direction: i32,
    ) -> FormId {
        let new_ref = self.alloc_spawn_id();
        self.spawn_requests.push(SpawnRequest {
            subject,
            base_form,
            count,
            distance,
            direction,
            leveled: false,
            level_modifier: 0,
            forced_zone: None,
            new_ref,
        });
        new_ref
    }

    /// PlaceLeveledActorAtMe (idx 465): leveled スポーン要求を記録し、
    /// 割り当てた新規参照 ID を返す。
    pub fn place_leveled_actor_at_me(
        &mut self,
        subject: FormId,
        base_form: FormId,
        level_modifier: i32,
        forced_zone: Option<FormId>,
    ) -> FormId {
        let new_ref = self.alloc_spawn_id();
        self.spawn_requests.push(SpawnRequest {
            subject,
            base_form,
            count: 1,
            distance: 0,
            direction: 0,
            leveled: true,
            level_modifier,
            forced_zone,
            new_ref,
        });
        new_ref
    }

    /// IgnoreCrime (idx 171): 対象アクターの犯罪無視フラグを設定する。
    pub fn set_ignore_crime(&mut self, actor: FormId, ignore: bool) {
        if ignore {
            self.ignore_crime_actors.insert(actor);
        } else {
            self.ignore_crime_actors.remove(&actor);
        }
    }

    /// アクターが犯罪を無視する設定か。
    pub fn ignores_crime(&self, actor: FormId) -> bool {
        self.ignore_crime_actors.contains(&actor)
    }

    /// SendAssaultAlarm (idx 95): 襲撃警報イベントを記録する。
    pub fn record_assault_alarm(&mut self, event: AssaultAlarmEvent) {
        self.assault_alarm_events.push(event);
    }

    /// StopCombatAlarmOnActor (idx 257): 対象アクターの戦闘警報の
    /// 停止を要求する。
    pub fn request_combat_alarm_stop(&mut self, actor: FormId) {
        self.combat_alarm_stops.push(actor);
    }

    /// プレイヤー対派閥フラグの 1 ビットを読む。
    pub fn pc_faction_flag(&self, faction: FormId, mask: u32) -> bool {
        self.pc_faction_flags
            .get(&faction)
            .map(|w| w & mask != 0)
            .unwrap_or(false)
    }

    /// プレイヤー対派閥フラグの 1 ビットを書く
    /// (原典の共通セッタ FUN_005512f0(mask, bool) と同じ形)。
    pub fn set_pc_faction_flag(&mut self, faction: FormId, mask: u32, value: bool) {
        let word = self.pc_faction_flags.entry(faction).or_insert(0);
        if value {
            *word |= mask;
        } else {
            *word &= !mask;
        }
    }

    /// Wait (idx 183): 待機要求を記録する。
    pub fn request_wait(&mut self, actor: FormId, package: FormId) {
        self.wait_requests.push((actor, package));
    }

    /// StopWaiting (idx 184): 待機解除要求を記録する。
    pub fn request_stop_waiting(&mut self, actor: FormId, package: FormId) {
        self.stop_waiting_requests.push((actor, package));
    }

    /// PlayIdle (idx 400): アイドル再生要求を記録する。
    pub fn request_play_idle(&mut self, actor: FormId, idle_name: &str) {
        self.idle_play_requests
            .push((actor, idle_name.to_string()));
    }

    /// SetOwnership (idx 279): 参照の所有者を設定する。
    /// 引数が FormId(0) (省略) のときは原典どおりプレイヤーの
    /// ベースフォームを所有者にする。
    pub fn set_ownership(&mut self, reference: FormId, owner: FormId) {
        let owner = if owner == FormId(0) {
            PLAYER_BASE_FORM
        } else {
            owner
        };
        self.ownership.insert(reference, owner);
    }

    /// SetCellOwnership (idx 281): セルの所有者を設定する
    /// (省略時の扱いは [`ScriptVm::set_ownership`] と同じ)。
    pub fn set_cell_ownership(&mut self, cell: FormId, owner: FormId) {
        let owner = if owner == FormId(0) {
            PLAYER_BASE_FORM
        } else {
            owner
        };
        self.cell_ownership.insert(cell, owner);
    }

    /// MESG フォームのテキストを引く (名前上書きコマンド用)。
    pub fn message_text(&self, message: FormId) -> Option<&str> {
        self.message_texts.get(&message).map(|s| s.as_str())
    }

    /// Autosave (idx 350) の要求を数える。
    pub fn request_autosave(&mut self) {
        self.autosave_requests += 1;
    }

    /// ForceSave (idx 535) の要求を数える。
    pub fn request_force_save(&mut self) {
        self.force_save_requests += 1;
    }

    /// PipBoyRadioOff (idx 548) の要求を数える。
    pub fn request_pipboy_radio_off(&mut self) {
        self.pipboy_radio_off_requests += 1;
    }

    /// ForceRadioStationUpdate (idx 556) の要求を数える。
    pub fn request_radio_station_update(&mut self) {
        self.radio_station_update_requests += 1;
    }

    /// コンソールトグルの現在値を読む (未設定は false)。
    pub fn console_flag(&self, name: &str) -> bool {
        self.console_flags.get(name).copied().unwrap_or(false)
    }

    /// コンソールトグルを設定し、新しい値を返す。
    pub fn set_console_flag(&mut self, name: &str, value: bool) -> bool {
        self.console_flags.insert(name.to_string(), value);
        value
    }

    /// コンソールトグルを反転し、新しい値を返す。
    pub fn toggle_console_flag(&mut self, name: &str) -> bool {
        let next = !self.console_flag(name);
        self.set_console_flag(name, next)
    }
}
