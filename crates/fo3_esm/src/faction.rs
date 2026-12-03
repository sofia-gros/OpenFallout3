//! # ファクション反応評価 (Phase 9)
//!
//! FACT レコードの XNAM (他ファクションへの反応) から、戦闘反応を評価する。
//! 反応値の意味論は実データ全数で裏取りした:
//! - 0 = Neutral (商人・町民などの中立ファクションが典型)
//! - 1 = Enemy (敵対ファクション。modifier -100 を伴うことが多い)
//! - 2 = Ally (味方・チーム系。同一ファクション同士も 2)
//! - 3 = Friend (捕虜・追従者などの非戦闘友好)
//!
//! これは原典の GetFactionCombatReaction が返す列挙と一致し、
//! fo3_script の `ConditionContext.faction_combat_reactions`
//! (`HashMap<(FormId, FormId), u32>`、欠落時は 0) が期待する値域である。

use std::collections::HashMap;

use crate::master::EsmMasterContext;
use crate::types::FormId;

/// 中立
pub const REACTION_NEUTRAL: u32 = 0;
/// 敵対
pub const REACTION_ENEMY: u32 = 1;
/// 味方 (戦闘で共闘する)
pub const REACTION_ALLY: u32 = 2;
/// 友好 (非戦闘)
pub const REACTION_FRIEND: u32 = 3;

/// 敵対度ランク (小さいほど敵対的)。複数ファクション間の集約に使う。
fn hostility_rank(reaction: u32) -> u32 {
    match reaction {
        REACTION_ENEMY => 0,
        REACTION_NEUTRAL => 1,
        REACTION_FRIEND => 2,
        REACTION_ALLY => 3,
        _ => 1,
    }
}

impl EsmMasterContext {
    /// ファクション a からファクション b への戦闘反応を評価する。
    ///
    /// 解決順序: (1) a == b なら Ally、(2) a の XNAM に b へのエントリが
    /// あればその flags、(3) b の XNAM に a へのエントリがあればその
    /// flags、(4) どちらも無ければ Neutral。
    pub fn faction_combat_reaction(&self, a: FormId, b: FormId) -> u32 {
        if a == b {
            return REACTION_ALLY;
        }
        if let Some(fa) = self.faction_map.get(&a) {
            if let Some(rel) = fa.relation_to(b) {
                return rel.flags;
            }
        }
        if let Some(fb) = self.faction_map.get(&b) {
            if let Some(rel) = fb.relation_to(a) {
                return rel.flags;
            }
        }
        REACTION_NEUTRAL
    }

    /// 全ファクションペアの戦闘反応マップを構築する。
    /// fo3_script の `ConditionContext.faction_combat_reactions` へ
    /// そのまま渡せる形。XNAM エントリが存在するペアのみを含む
    /// (欠落ペアは評価側で Neutral として扱われる)。
    pub fn build_faction_combat_reactions(&self) -> HashMap<(FormId, FormId), u32> {
        let mut out = HashMap::new();
        for (form_id, faction) in &self.faction_map {
            for rel in &faction.relations {
                let r = self.faction_combat_reaction(*form_id, rel.target);
                out.insert((*form_id, rel.target), r);
                // 逆方向も、直接エントリが無い場合の解決結果で埋める。
                let back = self.faction_combat_reaction(rel.target, *form_id);
                out.entry((rel.target, *form_id)).or_insert(back);
            }
        }
        out
    }

    /// アクター同士の戦闘反応を、所属ファクション集合から集約する。
    /// 同一ファクションを共有すれば Ally。そうでなければ全ペアの中で
    /// 最も敵対的な反応が勝つ (原典 AI の集約規則として実装。実機での
    /// 最終確認は未実施 — モデル化した規則であることを明記する)。
    pub fn actor_combat_reaction(&self, a_factions: &[FormId], b_factions: &[FormId]) -> u32 {
        for fa in a_factions {
            if b_factions.contains(fa) {
                return REACTION_ALLY;
            }
        }
        // 全ペアの最小 (最も敵対的) を採る。ペアが無ければ Neutral。
        let mut worst: Option<u32> = None;
        for fa in a_factions {
            for fb in b_factions {
                let r = self.faction_combat_reaction(*fa, *fb);
                worst = Some(match worst {
                    None => r,
                    Some(w) if hostility_rank(r) < hostility_rank(w) => r,
                    Some(w) => w,
                });
            }
        }
        worst.unwrap_or(REACTION_NEUTRAL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::fact::{FactionRank, FactionRelation};
    use crate::records::FactionRecord;

    fn faction(relations: &[(u32, i32, u32)]) -> FactionRecord {
        FactionRecord {
            form_id: FormId(0),
            edid: String::new(),
            full_name: None,
            flags: 0,
            flags_short_form: false,
            relations: relations
                .iter()
                .map(|(t, m, f)| FactionRelation {
                    target: FormId(*t),
                    modifier: *m,
                    flags: *f,
                })
                .collect(),
            ranks: Vec::<FactionRank>::new(),
            crime_gold_multiplier: None,
        }
    }

    #[test]
    fn reaction_resolution_order() {
        let mut ctx = EsmMasterContext::new();
        let a = FormId(0xA);
        let b = FormId(0xB);
        let c = FormId(0xC);
        ctx.faction_map.insert(a, faction(&[(0xB, -100, REACTION_ENEMY)]));
        ctx.faction_map.insert(b, faction(&[]));
        ctx.faction_map.insert(c, faction(&[(0xA, 100, REACTION_FRIEND)]));
        assert_eq!(ctx.faction_combat_reaction(a, a), REACTION_ALLY);
        assert_eq!(ctx.faction_combat_reaction(a, b), REACTION_ENEMY);
        // 逆方向エントリで解決する
        assert_eq!(ctx.faction_combat_reaction(a, c), REACTION_FRIEND);
        assert_eq!(ctx.faction_combat_reaction(b, c), REACTION_NEUTRAL);
        let map = ctx.build_faction_combat_reactions();
        assert_eq!(map[&(a, b)], REACTION_ENEMY);
        assert_eq!(map[&(b, a)], REACTION_ENEMY);
    }

    #[test]
    fn actor_aggregation_most_hostile_wins() {
        let mut ctx = EsmMasterContext::new();
        let a = FormId(0xA);
        let b = FormId(0xB);
        let c = FormId(0xC);
        ctx.faction_map.insert(a, faction(&[(0xC, 0, REACTION_FRIEND)]));
        ctx.faction_map.insert(b, faction(&[(0xC, 0, REACTION_ENEMY)]));
        ctx.faction_map.insert(c, faction(&[]));
        assert_eq!(ctx.actor_combat_reaction(&[a], &[c]), REACTION_FRIEND);
        assert_eq!(ctx.actor_combat_reaction(&[a, b], &[c]), REACTION_ENEMY);
        assert_eq!(ctx.actor_combat_reaction(&[a], &[a]), REACTION_ALLY);
    }
}
