//! Module m08: the cast function at 0x006aee30. Target acquisition runs
//! only when the spell asks for it (its 0x00403550 flag or a touch
//! potion), with the reach test against the current target; the effect
//! loop then creates one active effect per list item, applies the
//! type-specific magnitude/duration rules (type 8 ends the loop after
//! the first item), and routes self/touch effects; finally the area
//! effect, the skill-use reward and the potion consumption run in
//! order. The trailing state reset (spell, target, state) always runs
//! once a spell was present.

use crate::m07_cast::*;
use crate::{ev, Events, Point3};

#[allow(clippy::too_many_arguments)]
pub fn cast_spell(
    input: &CastInput,
    power: f32,
    source: Option<&SourceView>,
    immediate: bool,
    multiplier: f32,
    ab_flag4: bool,
    events: &mut Events,
) {
    ev(events, "get_spell");
    let spell = match &input.spell {
        Some(s) => s,
        None => return,
    };
    ev(events, "set_state:4");
    ev(events, "get_caster_object");
    let caster_object = input.caster_object;
    ev(events, "get_actor");
    let caster_actor = &input.caster_actor;
    let mut target: Option<&TargetView> = None;
    let potion = spell.spell_type == 7;
    let touch_potion = if potion {
        ev(events, "spell_touch_flag");
        spell.touch_flag
    } else {
        false
    };
    let alchemy_flag4 = if potion {
        ev(events, "cast_alchemy");
        input.alchemy_flag4
    } else {
        None
    };
    if spell.flag_3550 || touch_potion {
        let mut did_target = match source {
            Some(s) => {
                ev(events, "source_form_type");
                s.form_type == 0x29
            }
            None => false,
        };
        if !did_target && spell.spell_type == 6 {
            ev(events, "cast_enchantment");
            if let Some(ct) = input.enchantment_casting_type {
                did_target = ct == 2;
            }
        }
        if !did_target {
            let want = if caster_actor.is_some() {
                true
            } else {
                ev(events, "get_current_magic_target");
                input.current_target.is_none()
            };
            if want {
                ev(events, "get_spell_target");
                target = input.spell_target.as_ref();
            }
        }
        if target.is_none() {
            ev(events, "get_current_magic_target");
            target = input.current_target.as_ref();
            if let (Some(t), None) = (target, source) {
                if !did_target {
                    if let Some(tobj) = t.object {
                        let mut reach = input.reach_setting;
                        ev(events, "reach_setting");
                        let mut use_reach = false;
                        if let Some(cobj) = caster_object {
                            if cobj.is_actor {
                                if cobj.is_player || !tobj.is_actor || tobj.actor_type != 9 {
                                    use_reach = true;
                                }
                            }
                        }
                        if use_reach {
                            reach = caster_object.unwrap().reach;
                            ev(events, "get_reach");
                        }
                        reach *= input.reach_factor;
                        ev(events, "reach_factor");
                        ev(events, "distance");
                        if input.distance_to_target > reach {
                            target = None;
                        }
                    }
                }
            }
        }
    }
    let mut release_model = false;
    ev(events, "get_magic_node");
    if let Some(children) = input.magic_node_child_count {
        if children > 0 && source.is_none() {
            release_model = true;
        }
    }
    let target_object: Option<ObjectView> = target.and_then(|t| t.object);
    if target.is_some() {
        ev(events, "target_object");
    }
    let mut did_target = false;
    ev(events, "cast_ingredient");
    let ingredient_is_food = input.ingredient_is_food;
    ev(events, "effect_at:0:false");
    let self_effect = spell.self_effect;
    ev(events, "effect_at:1:false");
    let touch_effect = spell.touch_effect;
    ev(events, "cast_spell_form");
    let spell_form_flag80 = input.spell_form_flag80;
    ev(events, "context_init");
    if let Some(tobj) = target_object {
        ev(
            events,
            &format!("build_context:{},{},{},{}", spell.id, tobj.position.x, tobj.position.y, tobj.position.z),
        );
    } else if let (Some(actor), Some(true)) = (caster_actor, spell_form_flag80) {
        let p = actor.object.position;
        ev(events, &format!("build_context:{},{},{},{}", spell.id, p.x, p.y, p.z));
    }
    for node in &spell.effects {
        ev(events, "list_item");
        let mut effect = node.item;
        if let Some(eff) = effect {
            if spell.spell_type == 6 && source.is_some() {
                ev(events, &format!("source_check:{}", eff.id));
                if !node.source_allows {
                    effect = None;
                }
            }
        }
        if let Some(eff) = effect {
            ev(events, &format!("create_active:{}", eff.id));
            let cost = eff.setting.base_cost;
            if immediate {
                ev(events, "add_flags:4");
                ev(events, "add_flags:16");
            }
            match spell.spell_type {
                8 => {
                    if ingredient_is_food == Some(true) {
                        ev(events, "set_duration:1");
                    } else {
                        let st = eff.setting;
                        if !st.flag7 && !st.flag8 {
                            ev(events, &format!("calc_aa0:{cost},{power}"));
                        } else if !st.flag7 && st.flag8 {
                            ev(events, &format!("calc_d20:{cost},{power}"));
                        } else if st.flag7 && !st.flag8 {
                            ev(events, &format!("calc_e70:{cost},{power}"));
                        }
                        ev(events, &format!("adjust:{}", node.calc_duration));
                        ev(events, &format!("adjust:{}", node.calc_magnitude));
                        ev(events, &format!("set_duration:{}", node.final_duration));
                        ev(events, &format!("set_magnitude:{}", node.final_magnitude));
                    }
                }
                0 => {
                    if !ab_flag4 || eff.hostile_flagged {
                        ev(events, "effectiveness_query");
                        ev(
                            events,
                            &format!("apply_effectiveness:{}", input.effectiveness * multiplier),
                        );
                    }
                }
                7 => {
                    if alchemy_flag4 == Some(true) {
                        ev(events, "actor_potency");
                        ev(
                            events,
                            &format!("apply_effectiveness:{}", input.actor_potency * multiplier),
                        );
                    }
                }
                _ => {}
            }
            if eff.range == 0 && !touch_potion {
                if self_effect.map(|s| s.id) != Some(eff.id) {
                    ev(events, "add_flags:4");
                    ev(events, "add_flags:2");
                    ev(events, "add_flags:8");
                }
                ev(events, &format!("has_active:{}", node.has_active));
                if node.has_active {
                    did_target = true;
                }
            } else if eff.range == 1 || touch_potion {
                let compare = if touch_potion { self_effect } else { touch_effect };
                if compare.map(|s| s.id) != Some(eff.id) {
                    ev(events, "add_flags:4");
                    ev(events, "add_flags:2");
                    ev(events, "add_flags:8");
                }
                if target.is_some() {
                    ev(events, &format!("add_target:{}", node.add_target_result));
                    if node.add_target_result {
                        did_target = true;
                    }
                    if eff.area > 0.0 {
                        if let Some(tobj) = target_object {
                            ev(events, &format!("area_check:{}", node.area_blocked));
                            let _ = tobj;
                            if node.area_blocked {
                                did_target = false;
                            }
                        }
                    }
                } else if !touch_potion && spell_form_flag80 == Some(true) && eff.area > 0.0 {
                    if caster_actor.is_some() {
                        ev(events, &format!("area_check:{}", node.area_blocked));
                        if node.area_blocked {
                            did_target = false;
                        }
                    }
                }
            }
            ev(events, "delete_active");
        }
        if spell.spell_type == 8 {
            break;
        }
    }
    ev(events, "get_art");
    let art = &spell.art;
    ev(events, "effect_at:1:true");
    let area_effect = spell.area_effect;
    let special = spell_form_flag80.is_some() && spell_form_flag80 == Some(true);
    let area_target: Option<ObjectView> = match target_object {
        Some(o) => Some(o),
        None => {
            if special {
                caster_actor.as_ref().map(|a| a.object)
            } else {
                None
            }
        }
    };
    if let Some(at) = area_target {
        let position = if caster_actor.is_some() && source.is_none() {
            ev(events, "actor_magic_node");
            if caster_actor.as_ref().unwrap().has_magic_node {
                input.magic_node_world
            } else {
                at.position
            }
        } else {
            at.position
        };
        if let Some(ae) = area_effect {
            ev(
                events,
                &format!("area_apply:{},{},{},{}", position.x, position.y, position.z, at.parent_cell),
            );
            if let Some(artv) = art {
                if artv.model_len > 0 {
                    let rx = at.rotation_x;
                    let dir = Point3::new(-(-rx).sin(), (-rx).cos(), 0.0);
                    ev(
                        events,
                        &format!("spawn_art:{},{},{},{},{}", at.parent_cell, artv.path, dir.x, dir.y, dir.z),
                    );
                    if let Some(has_node) = input.area_instance_has_node {
                        ev(events, "set_art_id:0xdc0a00");
                        if has_node {
                            let mut scale =
                                (ae.area as f64 * input.area_scale_setting as f64) as f32;
                            if scale > input.area_scale_max {
                                scale = input.area_scale_max;
                            } else if scale < input.area_scale_min {
                                scale = input.area_scale_min;
                            }
                            ev(events, &format!("set_scale:{scale}"));
                        }
                    }
                }
            }
        } else if at.is_actor {
            if let Some(te) = touch_effect {
                if te.setting.flag_1d {
                    ev(events, "touch_actor_check");
                    if input.touch_actor_ok {
                        ev(events, &format!("touch_actor_apply:{}", te.value_2690));
                    }
                }
            }
        }
    }
    ev(events, "context_init");
    if spell.flag_3500 {
        ev(events, "post_cast");
    } else if did_target && caster_actor.is_some() && (spell.spell_type == 0 || spell.spell_type == 5) {
        ev(events, &format!("use_skill:{},1,0", spell.skill));
    }
    if release_model {
        if let Some(artv) = art {
            if artv.path_len > 0 {
                ev(events, &format!("release_model:{}", artv.path));
            }
        }
    }
    ev(events, "set_spell:0");
    ev(events, "set_magic_target:0");
    ev(events, "set_state:0");
    if potion && caster_actor.is_some() {
        ev(events, "cast_alchemy");
        if input.alchemy_flag4.is_some() {
            ev(events, &format!("consume:{}", spell.id));
        }
    }
}
