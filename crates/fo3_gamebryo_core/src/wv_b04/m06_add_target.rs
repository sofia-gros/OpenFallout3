//! Module m06: MagicTarget's add-effect body at 0x006b7bc0. Gate order
//! is the trace: extra-data resist hook, permanence query (only when
//! the effect item is archetype-flagged), effectiveness (skipped for
//! spell type 4 and for permanent effects, both giving exactly 1.0),
//! resist gate, validity gate, script-effect merge, actor duration
//! modifiers for types 10 and 7, the archetype-0x22 modifier hook, the
//! dispel/stack/reset decision, then clone-and-insert. Debug prints
//! happen only when the debug global is set, with "{NULL}" for a
//! missing target reference.

use crate::{ev, Events};

#[derive(Clone)]
pub struct EffectItemView {
    /// Identity used for pointer comparisons.
    pub id: u32,
    pub archetype_flagged: bool,
    /// Result of the item's 0x004023b0 query (hostile/crafting flag).
    pub hostile_flagged: bool,
    /// The effect setting's archetype.
    pub setting_archetype: u32,
    /// The effect setting's flag test for mask 0x30000.
    pub setting_flag_30000: bool,
    /// Setting value printed as the first %d in the added debug line.
    pub print_value_a: i32,
    /// Setting value printed as the second %d in the added debug line.
    pub print_value_b: i32,
    pub name: String,
}

pub struct IncomingEffect {
    pub item: EffectItemView,
    pub magnitude: f32,
    pub duration: f32,
    /// Result of the effect's flagged test.
    pub flagged: bool,
    /// Form type of the effect's source form, when it has one.
    pub source_form_type: Option<u32>,
}

pub struct PotionView {
    pub field_c0: bool,
}

pub struct SpellView {
    pub id: u32,
    pub spell_type: u32,
    /// Result of the spell's permanence query (slot 0x1c); only called
    /// when the incoming item is archetype-flagged.
    pub permanent_query: bool,
    pub fullname: String,
    /// Identity of the spell's first script effect item, when present.
    pub script_effect_id: Option<u32>,
    /// The spell's flags byte; bit 1 matters for type 6.
    pub flags_byte: u8,
    /// Result of casting the spell to a potion item.
    pub potion_cast: Option<PotionView>,
    /// Result of casting the spell to an ingredient item.
    pub is_ingredient: bool,
}

#[derive(Clone)]
pub struct ActiveEffectView {
    pub effect_item_id: u32,
    pub spell_id: u32,
    pub magnitude: f32,
}

#[derive(Clone)]
pub struct ListNode {
    /// An empty node stops every list walk in the original.
    pub empty: bool,
    pub item: Option<ActiveEffectView>,
}

pub struct AddTargetInput {
    /// Target reference name, when the target has a reference.
    pub target_ref_name: Option<String>,
    /// The debug-print global.
    pub debug: bool,
    /// Result of the target's effectiveness computation.
    pub effectiveness: f32,
    pub can_resist_hostile: bool,
    pub valid_target: bool,
    /// Result of the script-effect block check at 0x006b7560.
    pub script_blocked: bool,
    pub is_actor: bool,
    /// Duration after the actor modifier call writes it back (entry
    /// points 0x18 and 0x19 share this seam).
    pub duration_after_actor_mod: f32,
    /// Whether casting the effect to a value-modifier effect succeeds.
    pub modifier_cast_ok: bool,
    /// Result of the 0x006854b0 value call.
    pub modifier_value: i32,
    /// Per-node result of the item-equality callee at 0x00407b80 for
    /// the dispel-others walk, in node order.
    pub same_item_results: Vec<bool>,
    /// Result of the stack callee at 0x006b73b0.
    pub stack_result: bool,
    /// Result of the reset callee at 0x006b7330.
    pub reset_result: bool,
    /// Whether cloning the effect produced a clone.
    pub clone_made: bool,
    /// Whether the target has an active-effect list.
    pub has_list: bool,
    pub list_items: Vec<ListNode>,
    /// Opaque caster id, for event records.
    pub caster: u32,
}

pub fn add_target(
    input: &AddTargetInput,
    spell: &SpellView,
    effect: &IncomingEffect,
    events: &mut Events,
) -> bool {
    let item = &effect.item;
    if input.target_ref_name.is_some() {
        ev(events, "apply_extra:0x2000");
    }
    let permanent = if item.archetype_flagged {
        ev(events, "spell_permanent_query");
        spell.permanent_query
    } else {
        false
    };
    let effectiveness = if spell.spell_type != 4 && !permanent {
        ev(events, "effectiveness");
        input.effectiveness
    } else {
        1.0
    };
    let ref_name = input.target_ref_name.as_deref().unwrap_or("{NULL}");
    if effectiveness <= 0.0 {
        if input.debug {
            ev(
                events,
                &format!(
                    "print:Target: {} FULLY RESISTED Spell: {} Effect: {}",
                    ref_name, spell.fullname, item.name
                ),
            );
        }
        return false;
    }
    ev(events, "can_resist_hostile");
    if input.can_resist_hostile && item.hostile_flagged {
        return false;
    }
    ev(events, "valid_target");
    if !input.valid_target {
        if input.debug {
            ev(
                events,
                &format!(
                    "print:Invalid Target: Target: {} Spell: {} Effect: {}",
                    ref_name, spell.fullname, item.name
                ),
            );
        }
        return false;
    }
    let mut duration = effect.duration;
    if let Some(script_id) = spell.script_effect_id {
        if item.id == script_id {
            ev(events, "script_check");
            if input.script_blocked {
                return false;
            }
            let mut found = false;
            for node in &input.list_items {
                if node.empty || found {
                    break;
                }
                if let Some(current) = &node.item {
                    if current.effect_item_id == script_id {
                        ev(
                            events,
                            &format!("merge_magnitude:{}", current.magnitude + effect.magnitude),
                        );
                        ev(events, "set_time_elapsed:0");
                        found = true;
                    }
                }
            }
            if found {
                return true;
            }
        }
    }
    if spell.spell_type == 10 {
        if input.is_actor {
            ev(events, &format!("actor_mod:0x18:{duration}"));
            duration = input.duration_after_actor_mod;
            ev(events, &format!("set_duration:{duration}"));
        }
    } else if spell.spell_type == 7 {
        ev(events, "cast_potion");
        if let Some(potion) = &spell.potion_cast {
            if potion.field_c0 && !item.hostile_flagged && input.is_actor {
                ev(events, &format!("actor_mod:0x19:{duration}"));
                duration = input.duration_after_actor_mod;
                ev(events, &format!("set_duration:{duration}"));
            }
        }
    }
    if item.setting_archetype == 0x22 {
        ev(events, "cast_modifier");
        if input.modifier_cast_ok {
            ev(events, &format!("modifier_apply:{}", input.modifier_value));
        }
    }
    let mut dispel = true;
    let mut stack = false;
    let mut reset = false;
    if effect.flagged {
        dispel = false;
        if item.setting_flag_30000 {
            let mut same = input.same_item_results.iter();
            for node in &input.list_items {
                if node.empty {
                    break;
                }
                if let Some(current) = &node.item {
                    let is_same = same.next().copied().unwrap_or(false);
                    ev(events, &format!("same_item:{is_same}"));
                    if is_same {
                        ev(events, &format!("dispel_other:{}", current.spell_id));
                    }
                }
            }
        }
    } else {
        match spell.spell_type {
            5 | 7 => {
                stack = duration > 0.0;
                dispel = false;
            }
            8 => {
                dispel = false;
            }
            6 => {
                if spell.flags_byte & 2 != 0 {
                    dispel = false;
                    reset = true;
                }
                if effect.source_form_type == Some(0x19) {
                    dispel = false;
                }
            }
            _ => {}
        }
    }
    if dispel {
        ev(events, &format!("dispel:{},{}", spell.id, input.caster));
    } else if stack {
        ev(events, &format!("stack:{},{}", spell.id, input.caster));
        if input.stack_result {
            return true;
        }
    } else if reset {
        ev(events, &format!("reset:{},{}", spell.id, input.caster));
        if input.reset_result {
            return true;
        }
    }
    ev(events, "clone");
    if !input.clone_made {
        return false;
    }
    ev(events, "clone_set_target");
    if !spell.is_ingredient {
        ev(events, &format!("clone_effectiveness:{effectiveness}"));
    }
    if input.has_list {
        ev(events, "list_insert_sorted");
        ev(events, "effect_added");
        ev(events, "clone_start");
        if input.debug {
            ev(
                events,
                &format!(
                    "print:Effect {} from spell {} added to {}. Mag: {:.2}/{} Dur: {:.2}/{}",
                    item.name,
                    spell.fullname,
                    ref_name,
                    effect.magnitude,
                    item.print_value_a,
                    duration,
                    item.print_value_b
                ),
            );
        }
        return true;
    }
    ev(events, "delete_clone");
    false
}
