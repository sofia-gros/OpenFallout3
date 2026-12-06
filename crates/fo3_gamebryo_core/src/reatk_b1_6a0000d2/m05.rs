//! その5: 魔法の一括適用と、装備の遅延確定。

/// 一括適用のアイテム入力。
#[derive(Clone, Debug)]
pub struct CastItem {
    pub is_type2: bool,
}

/// 一括適用の対象入力。
#[derive(Clone, Debug)]
pub struct CastTarget {
    pub has_magic_target: bool,
    pub is_caster_ref: bool,
    pub is_actor: bool,
}

/// 一括適用の発動者入力。
#[derive(Clone, Debug)]
pub struct CastSource {
    pub caster_ref_present: bool,
    pub stats_primary: bool,
}

/// 一括適用の入力。
#[derive(Clone, Debug)]
pub struct CastInput {
    pub spell_type: i32,
    pub effectiveness: f32,
    pub magnitude: f32,
    pub caster_effectiveness: f32,
    pub items: Vec<CastItem>,
    pub notified_idx: Option<usize>,
    pub target: Option<CastTarget>,
    pub source: CastSource,
    pub source_present: bool,
    pub allows: bool,
    pub apply_added: bool,
    pub secondary_present: bool,
    pub notified_present: bool,
    pub notified_setting: bool,
    pub gate2: bool,
}

/// 一括適用の結果。
#[derive(Clone, Debug, PartialEq)]
pub struct CastOut {
    pub entry_factor: f32,
    pub modifier: bool,
}

/// 0x006af9e0: 実効係数を決め、種別2のアイテムごとに効果を生成して
/// 対象へ適用し、分配呼び出しを行い、最後に二次経路を処理する。
/// 発動者が無い場合の原典の無条件参照は未定義動作（MAPPING 参照）で、
/// ここでは source を必須の seam として受ける。
pub fn cast_spell(inp: CastInput, event: &mut dyn FnMut(&str)) -> CastOut {
    let mut entry_factor = if inp.spell_type == 0 {
        inp.caster_effectiveness
    } else {
        1.0
    };
    entry_factor *= inp.effectiveness;
    event("special_init");
    event("area_query");
    let mut modifier = false;
    for (idx, item) in inp.items.iter().enumerate() {
        if item.is_type2 {
            event("create_effect");
            if inp.notified_idx != Some(idx) {
                event("add_flags");
            }
            event("set_entry");
            let target_ok = match &inp.target {
                Some(t) => {
                    t.has_magic_target
                        && !t.is_caster_ref
                        && (!inp.source_present || inp.allows)
                }
                None => false,
            };
            if target_ok {
                if inp.apply_added {
                    let ref_ok = inp.source.caster_ref_present;
                    if (ref_ok && !modifier && inp.spell_type == 0) || inp.spell_type == 5 {
                        modifier = true;
                        event("notify");
                    }
                }
            }
            event("dispatch");
            event("delete_effect");
        }
    }
    let primary = inp.source.stats_primary;
    if !primary {
        if inp.secondary_present {
            event("secondary_cast");
        } else if let Some(t) = &inp.target {
            if t.is_actor && inp.notified_present && inp.notified_setting {
                if inp.gate2 {
                    event("apply_notified");
                }
            }
        }
    }
    event("special_clear");
    CastOut {
        entry_factor,
        modifier,
    }
}

/// 装備確定のアクター入力。
#[derive(Clone, Debug)]
pub struct EquipActor {
    pub has_process: bool,
    pub is_weapon: bool,
    pub is_player: bool,
    pub process_busy: bool,
    pub actor_flag: bool,
    pub slot: Option<EquipSlot>,
}

/// 装備スロットの入力。
#[derive(Clone, Debug)]
pub struct EquipSlot {
    pub same_form: bool,
    pub equip_present: bool,
}

/// 装備確定の入力。
#[derive(Clone, Debug)]
pub struct EquipInput {
    pub actor: Option<EquipActor>,
    pub is_armor: bool,
    pub entry_present: bool,
}

/// 装備確定の保持状態。
#[derive(Clone, Debug, PartialEq)]
pub struct EquipState {
    pub started: bool,
    pub pending: bool,
    pub elapsed: f32,
    pub delay: f32,
}

/// 0x006a5510: 未開始なら遅延到達で開始し、開始後は武器の装着と
/// 保留中の確定処理、または防具経路の確定処理を行う。
pub fn equip_update(
    inp: EquipInput,
    st: &mut EquipState,
    event: &mut dyn FnMut(&str),
) {
    if !st.started {
        if st.elapsed >= st.delay {
            event("begin");
            st.started = true;
        }
    } else {
        let actor = inp.actor.as_ref();
        let weapon_ok = match actor {
            Some(a) => a.has_process && a.is_weapon,
            None => false,
        };
        if weapon_ok {
            let a = actor.unwrap();
            event("set_weapon");
            if st.pending {
                if let Some(slot) = &a.slot {
                    if slot.same_form && slot.equip_present {
                        st.pending = false;
                        event("mark_equip");
                    }
                }
            }
            if a.is_player && !a.process_busy && !a.actor_flag {
                event("notify");
            }
        } else if st.pending {
            if inp.is_armor {
                event("changes_lookup");
                if inp.entry_present {
                    st.pending = false;
                    event("mark_entry");
                }
            }
        }
    }
}
