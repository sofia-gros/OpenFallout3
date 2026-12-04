//! # 効果適用モデル (Phase 10a)
//!
//! MGEF 定義 + 効果項目 (EFIT) を Phase 9 の [`ActorValueSet`] へ適用する
//! 意味論。原典の規則として実データ相関で確定した部分:
//!
//! - 作用先 AV: EFIT の actor value が優先され、-1 のとき MGEF DATA +68
//!   の actor value を使う (実例: RestoreHealth 系は EFIT -1 → MGEF
//!   側の 16 (Health))。なおバニラ薬物 8 件の中毒タイマー項目が指す
//!   EFID 0x0000014F は出荷データに存在しない宙吊り参照であり、
//!   解決時に unresolved として数える (中毒自体は ENIT の addiction
//!   spell + chance で駆動される)。
//! - 符号: 値修正アーキタイプ (archetype 0) では Detrimental フラグが
//!   符号を反転させる (ChemInc* flags 0x72 → 正、AddictRed* 0x76 → 負。
//!   両者は同じ archetype 0 で、違いはこのビットだけ)。
//! - 作用層: Hostile な値はダメージ層 (火・毒などの蓄積) へ、
//!   Recover ビットの無い非敵対の値は回復としてダメージ層を減らし、
//!   それ以外は一時修正層へ入る (AttackHealth は Hostile のため
//!   ダメージ層、RestoreHealth / RestoreLimb* は回復、ChemInc* は
//!   一時修正、AddictRed* は負の一時修正、という実例群と一致する)。
//!   この層規則はデータ相関によるモデルであり、原典 exe の
//!   ActiveEffect 実装そのものの逆解析ではない (未証明事項として明示)。
//! - 持続: duration 0 = 即時。duration > 0 の一時修正は期間中だけ残り、
//!   ダメージ/回復は毎秒 magnitude 分ずつ作用する (薬物の 240 秒など)。
//! - スペルのコスト (SPIT) とエンチャントのチャージ (ENIT) は実データ
//!   全件 0 で、FO3 の運用 (魔力プール無し、チャージ消費無し) と一致
//!   するため、消費処理は存在しない。
//! - 効果項目の CTDA 条件は適用可否を決める (例: Stimpak の回復量は
//!   Medicine 条件で 2 項目が切り替わる)。評価は Phase 3 の条件
//!   エンジンの仕事なので、適用関数はゲート述語を受け取る形で配線する
//!   (PACK の CTDA と同じ分担)。
//! - スクリプトアーキタイプ (1) と専用アーキタイプ (24/31/34 等) は
//!   ここでは適用せず、呼び出し側が数えて扱う「継ぎ目」として返す。

use crate::actor_values::ActorValueSet;
use crate::master::EsmMasterContext;
use crate::records::{
    AlchRecord, EffectItem, EnchantmentRecord, MagicEffectRecord, ARCHETYPE_SCRIPT,
    ARCHETYPE_VALUE_MODIFIER, MGEF_FLAG_DETRIMENTAL, MGEF_FLAG_HOSTILE, MGEF_FLAG_RECOVER,
};
use crate::types::FormId;

/// MGEF 定義へ解決済みの効果項目。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedEffect<'a> {
    pub item: &'a EffectItem,
    pub definition: &'a MagicEffectRecord,
}

/// 効果項目列を MGEF 定義へ解決する。解決できなかった件数も返す
/// (無言で落とさない)。
pub fn resolve_effects<'a>(
    ctx: &'a EsmMasterContext,
    items: &'a [EffectItem],
) -> (Vec<ResolvedEffect<'a>>, usize) {
    let mut resolved = Vec::new();
    let mut unresolved = 0;
    for item in items {
        match ctx.magic_effect_map.get(&item.effect_id) {
            Some(definition) => resolved.push(ResolvedEffect { item, definition }),
            None => unresolved += 1,
        }
    }
    (resolved, unresolved)
}

/// 効果が作用する層。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectLayer {
    /// ダメージ層 (ActorValueSet.damage)。攻撃は加算、回復は減算。
    DamagePool,
    /// 一時修正層 (ActorValueSet.temp_mods)。
    ModifierPool,
}

/// 分類済みの効果適用 1 件。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectApplication {
    /// 作用先 AV インデックス
    pub actor_value: u32,
    /// 符号付き効果量 (ダメージ層では正 = ダメージ、負 = 回復)
    pub signed_magnitude: i32,
    /// 作用層
    pub layer: EffectLayer,
    /// 持続時間 (秒; 0 = 即時)
    pub duration: u32,
}

/// 効果項目を分類する。値修正アーキタイプ以外 (スクリプト・専用
/// アーキタイプ) と、作用先 AV が定まらない項目は None (= 継ぎ目)。
///
/// スクリプト変数 AV (62..=71 = Variable01..10) を指す実在項目も
/// 通常の AV と同じくプール適用する (実データに EFIT AV=71 が 10 件、
/// MGEF AV=71/65 の定義が 3 件ある。原典がこの範囲を特別扱いする
/// 証拠は無いため、通常 AV として扱うのが実データに忠実)。
pub fn classify(effect: &ResolvedEffect) -> Option<EffectApplication> {
    let data = effect.definition.data.as_ref()?;
    if data.archetype != ARCHETYPE_VALUE_MODIFIER {
        return None;
    }
    let av = if effect.item.actor_value >= 0 {
        effect.item.actor_value
    } else {
        data.actor_value
    };
    if av < 0 {
        return None;
    }
    let actor_value = av as u32;
    let magnitude = effect.item.magnitude;
    let (signed_magnitude, layer) = if data.flags & MGEF_FLAG_HOSTILE != 0 {
        (magnitude, EffectLayer::DamagePool)
    } else if data.flags & MGEF_FLAG_DETRIMENTAL != 0 {
        (-magnitude, EffectLayer::ModifierPool)
    } else if data.flags & MGEF_FLAG_RECOVER == 0 {
        // 回復系: ダメージ層を減らす
        (-magnitude, EffectLayer::DamagePool)
    } else {
        (magnitude, EffectLayer::ModifierPool)
    };
    Some(EffectApplication {
        actor_value,
        signed_magnitude,
        layer,
        duration: effect.item.duration,
    })
}

/// 持続中の効果 1 件。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedEffect {
    /// 作用先 AV インデックス
    pub actor_value: u32,
    /// ModifierPool: 一時修正の寄与そのもの。
    /// DamagePool: 毎秒の変化量 (正 = ダメージ、負 = 回復)。
    pub magnitude: f32,
    /// 作用層
    pub layer: EffectLayer,
    /// 残り時間 (秒)。INFINITY = ソースが外れるまで (防具など)。
    pub remaining_secs: f32,
}

/// 適用済み効果の集合。tick で時間を進め、remove_all で打ち消す。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AppliedEffects {
    pub timed: Vec<TimedEffect>,
    /// 分類できず適用しなかった件数 (継ぎ目: スクリプト効果等)
    pub unmodelled: usize,
    /// MGEF へ解決できなかった件数
    pub unresolved: usize,
}

impl AppliedEffects {
    /// 時間を進める。ダメージ層の毎秒効果を適用し、期限切れの
    /// 一時修正を取り除く。
    pub fn tick(&mut self, set: &mut ActorValueSet, dt_secs: f32) {
        let mut i = 0;
        while i < self.timed.len() {
            let t = self.timed[i];
            if t.layer == EffectLayer::DamagePool && t.remaining_secs.is_finite() {
                // 残り時間を超えて適用しない (最後の tick は残量で頭打ち)。
                let effective = dt_secs.min(t.remaining_secs);
                let dmg = set.damage.entry(t.actor_value).or_insert(0.0);
                *dmg = (*dmg + t.magnitude * effective).max(0.0);
            }
            if t.remaining_secs.is_finite() {
                self.timed[i].remaining_secs -= dt_secs;
                if self.timed[i].remaining_secs <= 0.0 {
                    let expired = self.timed.remove(i);
                    if expired.layer == EffectLayer::ModifierPool {
                        let m = set
                            .temp_mods
                            .entry(expired.actor_value)
                            .or_insert(0.0);
                        *m -= expired.magnitude;
                    }
                    continue;
                }
            }
            i += 1;
        }
    }

    /// 全ての持続効果を打ち消す (防具を外す・スペルが切れる等)。
    pub fn remove_all(&mut self, set: &mut ActorValueSet) {
        for t in self.timed.drain(..) {
            if t.layer == EffectLayer::ModifierPool {
                let m = set.temp_mods.entry(t.actor_value).or_insert(0.0);
                *m -= t.magnitude;
            }
        }
    }
}

/// 効果項目列をアクター値セットへ適用する。
/// `gate` は効果項目の CTDA 条件評価 (Phase 3 エンジン側) の差し込み口。
pub fn apply_effects(
    set: &mut ActorValueSet,
    effects: &[ResolvedEffect],
    gate: impl Fn(&EffectItem) -> bool,
) -> AppliedEffects {
    let mut out = AppliedEffects::default();
    for effect in effects {
        if !gate(effect.item) {
            continue;
        }
        let Some(app) = classify(effect) else {
            out.unmodelled += 1;
            continue;
        };
        let mag = app.signed_magnitude as f32;
        match (app.layer, app.duration) {
            (EffectLayer::DamagePool, 0) => {
                let dmg = set.damage.entry(app.actor_value).or_insert(0.0);
                *dmg = (*dmg + mag).max(0.0);
            }
            (EffectLayer::DamagePool, _) => {
                out.timed.push(TimedEffect {
                    actor_value: app.actor_value,
                    magnitude: mag,
                    layer: app.layer,
                    remaining_secs: app.duration as f32,
                });
            }
            (EffectLayer::ModifierPool, 0) => {
                // 持続時間なしの修正はソース (スペル/装備) が生きる限り残る
                *set.temp_mods.entry(app.actor_value).or_insert(0.0) += mag;
                out.timed.push(TimedEffect {
                    actor_value: app.actor_value,
                    magnitude: mag,
                    layer: app.layer,
                    remaining_secs: f32::INFINITY,
                });
            }
            (EffectLayer::ModifierPool, _) => {
                *set.temp_mods.entry(app.actor_value).or_insert(0.0) += mag;
                out.timed.push(TimedEffect {
                    actor_value: app.actor_value,
                    magnitude: mag,
                    layer: app.layer,
                    remaining_secs: app.duration as f32,
                });
            }
        }
    }
    out
}

/// 摂取アイテム (ALCH) の使用結果。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IngestibleOutcome {
    /// アイテム自体の効果
    pub applied: AppliedEffects,
    /// 中毒が成立した場合の (中毒スペル FormID, その適用結果)
    pub addiction: Option<(FormId, AppliedEffects)>,
}

/// 薬品・食料を使用する。効果リストを適用し、中毒スペルがあれば
/// `addiction_roll` (0.0..1.0 の一様乱数、呼び出し側が供給) と
/// addiction_chance を比べて中毒を成立させる — 原典の「使用ごとに
/// 確率で中毒」を、乱数源だけ継ぎ目にして再現する。
pub fn apply_ingestible(
    ctx: &EsmMasterContext,
    set: &mut ActorValueSet,
    alch: &AlchRecord,
    addiction_roll: f32,
    gate: impl Fn(&EffectItem) -> bool + Copy,
) -> IngestibleOutcome {
    let (resolved, unresolved) = resolve_effects(ctx, &alch.effects);
    let mut applied = apply_effects(set, &resolved, gate);
    applied.unresolved += unresolved;
    let mut addiction = None;
    if let Some(spel_id) = alch.addiction_spel {
        if addiction_roll < alch.addiction_chance {
            if let Some(spel) = ctx.spell_map.get(&spel_id) {
                let (res2, unres2) = resolve_effects(ctx, &spel.effects);
                let mut add_applied = apply_effects(set, &res2, gate);
                add_applied.unresolved += unres2;
                addiction = Some((spel_id, add_applied));
            }
        }
    }
    IngestibleOutcome {
        applied,
        addiction,
    }
}

/// 防具エンチャント (ENIT type 3) を装備として適用する。
/// 戻り値の AppliedEffects を remove_all すると装備を外したことになる。
/// 武器エンチャント (type 2) は装備では適用されないため空を返す。
pub fn apply_apparel_enchantment(
    ctx: &EsmMasterContext,
    set: &mut ActorValueSet,
    ench: &EnchantmentRecord,
    gate: impl Fn(&EffectItem) -> bool,
) -> AppliedEffects {
    let mut out = AppliedEffects::default();
    let Some(enit) = &ench.enit else {
        return out;
    };
    if !enit.is_apparel() {
        return out;
    }
    let (resolved, unresolved) = resolve_effects(ctx, &ench.effects);
    out = apply_effects(set, &resolved, gate);
    out.unresolved += unresolved;
    out
}

/// スクリプトアーキタイプかどうか (継ぎ目の判別用)。
pub fn is_script_effect(effect: &ResolvedEffect) -> bool {
    effect
        .definition
        .data
        .as_ref()
        .map(|d| d.archetype == ARCHETYPE_SCRIPT)
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::records::{EffectItem, MagicEffectData};

    fn mgef(flags: u32, archetype: i32, av: i32) -> MagicEffectRecord {
        MagicEffectRecord {
            form_id: FormId(0x100),
            edid: "Test".into(),
            full_name: None,
            description: None,
            model: None,
            data: Some(MagicEffectData {
                flags,
                base_cost: 0.0,
                associated_item: FormId(0),
                school: -1,
                resist_actor_value: -1,
                counter_effect_count: 0,
                unused_u16: 0,
                light: FormId(0),
                projectile_speed: 1.0,
                effect_shader: FormId(0),
                object_shader: FormId(0),
                impact_data: FormId(0),
                field_f32_44: 0.0,
                casting_sound: FormId(0),
                bolt_sound: FormId(0),
                hit_sound: FormId(0),
                area_sound: FormId(0),
                archetype,
                actor_value: av,
                raw: vec![0; 72],
            }),
        }
    }

    fn item(magnitude: i32, duration: u32, av: i32) -> EffectItem {
        EffectItem {
            effect_id: FormId(0x100),
            magnitude,
            area: 0,
            duration,
            range: 0,
            actor_value: av,
            conditions: Vec::new(),
        }
    }

    #[test]
    fn fortify_then_expire() {
        // ChemInc 型: flags 0x72 (Recover あり) → 一時修正、240 秒で切れる
        let def = mgef(0x72, 0, 5);
        let it = item(2, 240, -1);
        let eff = ResolvedEffect {
            item: &it,
            definition: &def,
        };
        let mut set = ActorValueSet::new();
        set.set_base(5, 5.0);
        let mut applied = apply_effects(&mut set, &[eff], |_| true);
        assert_eq!(set.get(5), 7.0);
        applied.tick(&mut set, 100.0);
        assert_eq!(set.get(5), 7.0);
        applied.tick(&mut set, 200.0);
        assert_eq!(set.get(5), 5.0);
    }

    #[test]
    fn detrimental_subtracts_and_restore_heals() {
        // AddictRed 型: Detrimental → 負の一時修正
        let def = mgef(0x76, 0, 8);
        let it = item(2, 0, -1);
        let eff = ResolvedEffect {
            item: &it,
            definition: &def,
        };
        let mut set = ActorValueSet::new();
        set.set_base(8, 5.0);
        let mut applied = apply_effects(&mut set, &[eff], |_| true);
        assert_eq!(set.get(8), 3.0);
        applied.remove_all(&mut set);
        assert_eq!(set.get(8), 5.0);

        // RestoreHealth 型: flags 0x70 → ダメージ層を減らす
        let def = mgef(0x70, 0, 16);
        let it = item(30, 0, -1);
        let eff = ResolvedEffect {
            item: &it,
            definition: &def,
        };
        set.damage.insert(16, 50.0);
        let _ = apply_effects(&mut set, &[eff], |_| true);
        assert_eq!(*set.damage.get(&16).unwrap(), 20.0);
    }

    #[test]
    fn hostile_damage_over_time() {
        // FireDamage 型: Hostile → 毎秒ダメージ
        let def = mgef(0x475, 0, 16);
        let it = item(5, 10, -1);
        let eff = ResolvedEffect {
            item: &it,
            definition: &def,
        };
        let mut set = ActorValueSet::new();
        let mut applied = apply_effects(&mut set, &[eff], |_| true);
        applied.tick(&mut set, 3.0);
        assert_eq!(*set.damage.get(&16).unwrap(), 15.0);
        applied.tick(&mut set, 100.0);
        assert_eq!(*set.damage.get(&16).unwrap(), 50.0);
    }

    #[test]
    fn script_archetype_is_a_seam() {
        let def = mgef(0x170, 1, -1);
        let it = item(0, 0, -1);
        let eff = ResolvedEffect {
            item: &it,
            definition: &def,
        };
        assert!(classify(&eff).is_none());
        assert!(is_script_effect(&eff));
    }
}
