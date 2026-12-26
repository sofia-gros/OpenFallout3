//! V.A.T.S. の対象解決補助 (`GameState` 実装)。
//!
//! 部位一覧の実レコード解決、OBND バウンド、視線判定、部位別
//! 命中率 (`fo3_combat::vats_hit_chance` への接続) と部位
//! コンディション、プレイヤー AP の読み書きを担う。選択操作は
//! [`crate::vats_control`]、再生は [`crate::vats_playback`]、
//! 状態定義と正典根拠は [`crate::vats`] を参照。

use fo3_combat::{
    vats_hit_chance, ActorValues, AvSet, BodyPartTarget, CombatSettings, Posture, VatsTarget,
    VatsWeapon, WeaponAttack,
};
use fo3_esm::FormId;
use glam::Vec3;

use crate::combat::{SubjectActorValues, VmActorValues};
use crate::vats::{VatsState, VatsTargetInfo};
use crate::vats_control::{AV_ACTION_POINTS, PLAYER_FORM_ID};
use crate::GameState;

impl GameState {
    pub(crate) fn vats_player_ap(&self) -> (f32, f32) {
        let vitals = crate::hud_state::player_vitals(self);
        (vitals.ap_current, vitals.ap_max)
    }

    /// プレイヤーの AP を AV ストアへ書く (再生の消費点)。
    /// 提示側の HUD が読むのと同じストア (index 12) へ書くため、
    /// 消費はそのまま AP メーターへ反映される。
    pub(crate) fn vats_set_player_ap(&mut self, value: f32) {
        self.vm
            .actor_values_by_index
            .entry(PLAYER_FORM_ID)
            .or_default()
            .insert(AV_ACTION_POINTS, value as f64);
    }

    /// 対象の部位一覧を実レコードから解決する。
    ///
    /// CREA は PNAM (`body_part_data`)、NPC は原典既定 `0x1D`
    /// (`DEFAULT_NPC_BODY_PART_DATA`) から `BPTD` を引く。
    pub(crate) fn vats_resolve_parts(&self, base_id: FormId) -> Option<Vec<(String, String, String, BodyPartTarget)>> {
        let master = &self.master_context;
        let bptd_id = if let Some(creature) = master.creature_map.get(&base_id) {
            creature.body_part_data?
        } else if master.npc_map.contains_key(&base_id) {
            crate::combat::gunshot::DEFAULT_NPC_BODY_PART_DATA
        } else {
            return None;
        };
        let bptd = master.body_part_map.get(&bptd_id)?;
        let parts: Vec<(String, String, String, BodyPartTarget)> = bptd
            .parts
            .iter()
            .filter_map(|p| {
                p.data.as_ref().map(|d| {
                    (
                        p.name.clone(),
                        p.target_name.clone(),
                        p.node_name.clone(),
                        BodyPartTarget::from(d),
                    )
                })
            })
            .collect();
        if parts.is_empty() {
            None
        } else {
            Some(parts)
        }
    }

    /// 対象ベースの OBND 対角長 (命中率の bound)。
    ///
    /// 原典は `FUN_004e7d40() * 2` (FUN_004e7d40 = OBND の
    /// min/max 対角長 × DAT_00db7de8)。DAT_00db7de8 は exe の
    /// データ定数で写しからは値を確定できないため、対角長その
    /// ものを bound とする (定数が 0.5 なら原典と一致する。
    /// S-PLR-7 残件として報告に明記)。OBND が無いベースでは
    /// 配置側の半径 × 2 (球の直径) へ落とす。
    pub(crate) fn vats_bound_size(&self, base_id: FormId, fallback_radius: f32) -> f32 {
        let master = &self.master_context;
        let bounds = if let Some(c) = master.creature_map.get(&base_id) {
            Some(c.bounds)
        } else if let Some(n) = master.npc_map.get(&base_id) {
            n.bounds
        } else {
            None
        };
        match bounds {
            Some(b) => {
                let dx = (b.max[0] - b.min[0]) as f32;
                let dy = (b.max[1] - b.min[1]) as f32;
                let dz = (b.max[2] - b.min[2]) as f32;
                let diag = (dx * dx + dy * dy + dz * dz).sqrt();
                if diag >= 1.0 {
                    diag
                } else {
                    fallback_radius * 2.0
                }
            }
            None => fallback_radius * 2.0,
        }
    }

    /// 対象への視線が通るか (物理レイキャストで遮蔽を確認)。
    /// 原典の V.A.T.S. 対象は視認できる敵に限られる。レイが
    /// 対象自身か対象より遠方へ届けば可視とみなす。
    pub(crate) fn vats_line_of_sight(&self, eye: Vec3, target_pos: Vec3, target_ref: u32) -> bool {
        let to = target_pos - eye;
        let dist = to.length();
        if dist <= 1.0 {
            return true;
        }
        let dir = to / dist;
        match self
            .player
            .physics()
            .cast_ray_interaction(eye, dir, dist)
        {
            None => true,
            Some(hit) => {
                hit.user_data == target_ref as u128 || hit.distance >= dist - 30.0
            }
        }
    }

    /// 部位別命中率を原典の合成 (`fo3_combat::vats_hit_chance`)
    /// で算出する。入力の対応は原典 `Menu::FUN_0068f570`
    /// (`f3blk_00680000_o2.cpp:14454-14461`) および `FUN_005830a0`
    /// (`f3blk_00580000_o2.cpp:21097-21141`) に従う:
    /// - `ammo_count`: BPTD 部位の `to_hit_chance` (0..=100 の整数)。
    ///   原典では `FUN_005830a0` 第 7 引数へ部位エントリが渡り、
    ///   `ammo->count` 相当として `odds` に乗算される。
    /// - `weapon_condition`: 画面上の部位可視率 (`Chance::weight`,
    ///   0..=1)。可視部位では `1.0`。
    /// 拡散ボーナス引数 (`FUN_00701c60(3)`) は未同定のため `0.0`。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn vats_part_chance(
        &self,
        settings: &CombatSettings,
        weapon: &WeaponAttack,
        target_subject: &fo3_script::conditions::ConditionSubject,
        distance: f32,
        bound_size: f32,
        part_to_hit: u8,
        part_weight: f32,
    ) -> f32 {
        let empty = AvSet::new();
        let vm = self
            .vm
            .actor_values_by_index
            .get(&PLAYER_FORM_ID)
            .map(VmActorValues);
        let attacker: &dyn ActorValues = match &vm {
            Some(v) => v,
            None => &empty,
        };
        let posture = Posture::default();
        let spread = self.combat.spread_deg(weapon, attacker, &posture);
        let vats_weapon = VatsWeapon {
            weapon_type: weapon.weapon_type as i8,
            explosion_proximity: None,
            range: weapon.range_max,
            spread,
            limited_range: false,
            skill_av: weapon.skill_av,
        };
        let target_avs = SubjectActorValues(target_subject);
        let target = VatsTarget {
            is_actor: true,
            destructible: false,
            thrown: false,
            values: Some(&target_avs),
        };
        let input = fo3_combat::VatsChanceInput {
            attacker,
            target: Some(&target),
            weapon: Some(&vats_weapon),
            spread_bonus: 0.0,
            ammo_count: Some(part_to_hit),
            mod_ammo_count: None,
            weapon_condition: part_weight,
            distance,
            target_bound_size: bound_size,
            chance_log: None,
        };
        vats_hit_chance(&input, settings)
    }

    /// 部位コンディション割合 (蓄積ダメージ / 部位プール)。
    /// 部位プールは原典の部位体力配分 (最大体力 × BPTD
    /// health_percent / 100) で、解決器の部位蓄積と同じ台帳。
    pub(crate) fn vats_part_condition(
        &mut self,
        ref_id: u32,
        max_health: f32,
        part: &BodyPartTarget,
    ) -> f32 {
        let pool = max_health * part.health_percent as f32 / 100.0;
        if pool <= 0.0 {
            return 1.0;
        }
        let taken = self.combat.actor_state_mut(ref_id).limb_damage_taken(part);
        (1.0 - taken / pool).clamp(0.0, 1.0)
    }

    /// V.A.T.S. の対象適格 (入場時の列挙条件)。
    ///
    /// 原典の V.A.T.S. は戦闘開始判定とは別に対象を列挙する
    /// (CG02 の練習ラッドローチは AIDT 攻撃性 0 / RadRoachFaction
    /// の対 PlayerFaction 反応は中立 0 だが、原典では正規の
    /// V.A.T.S. 対象になる — 実 ESM 全数実測で、クリーチャーの
    /// 基礎ファクションが PlayerFaction へ Enemy (1) を返す
    /// ケースは皆無で、デスクローやフェラルグールですら中立 0)。
    /// そのため戦闘開始モデル (`npc_attack::is_hostile_to_player`)
    /// は使わず、味方 (Ally 2) / 友好 (Friend 3) のみを除外する。
    /// Vats オブジェクト側の列挙述語そのもの (FUN_007cxxxx 台)
    /// の同定は S-PLR-7 残件。
    pub(crate) fn vats_is_targetable(&self, base_id: FormId) -> bool {
        let master = &self.master_context;
        let player_factions = crate::combat::npc_attack::player_faction_ids(master);
        if player_factions.is_empty() {
            return true;
        }
        let subject = crate::actor_state::subject_for_base(master, base_id);
        if subject.factions.is_empty() {
            return true;
        }
        let facs: Vec<FormId> = subject.factions.keys().copied().collect();
        let reaction = master.actor_combat_reaction(&facs, &player_factions);
        reaction != fo3_esm::faction::REACTION_ALLY
            && reaction != fo3_esm::faction::REACTION_FRIEND
    }

    /// 対象取得時の初期フォーカス部位 (原典 VATSMenu の
    /// スキャン完了処理 FUN_006931c0 の実測規則):
    /// (1) 直前と同じ対象なら前回の部位 (AV 番号) を復元する。
    /// (2) 頭部 (AV 25) の位置がプレイヤーから 300 単位未満
    /// なら頭部。(3) それ以外は胴 (AV 26)。どれも無ければ
    /// 先頭の部位。頭部位置は対象の頂点 (位置 + 高さ) で
    /// 近似する (原典は BPTD ノードのワールド位置)。
    pub(crate) fn vats_default_part(&self, vats: &VatsState, target: &VatsTargetInfo) -> usize {
        if vats.last_target_ref == Some(target.ref_id) {
            if let Some(av) = vats.last_part_av {
                if let Some(i) = target.parts.iter().position(|p| p.target.actor_value == av) {
                    return i;
                }
            }
        }
        if let Some(i) = target.parts.iter().position(|p| p.target.actor_value == 25) {
            let head_pos = target.position + Vec3::new(0.0, 0.0, target.height);
            let player_pos = self.player.character_controller.feet_position();
            if player_pos.distance(head_pos) < 300.0 {
                return i;
            }
        }
        if let Some(i) = target.parts.iter().position(|p| p.target.actor_value == 26) {
            return i;
        }
        0
    }

}
