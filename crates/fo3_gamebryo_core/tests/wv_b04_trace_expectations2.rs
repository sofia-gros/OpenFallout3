//! Trace expectations for m06 (add target) and m07/m08 (cast),
//! derived from the original traces before implementation.

use fo3_gamebryo_core::wv_b04::m06_add_target::*;
use fo3_gamebryo_core::wv_b04::m07_cast::*;
use fo3_gamebryo_core::wv_b04::m08_cast_fn::*;
use fo3_gamebryo_core::wv_b04::m09_music::*;
use fo3_gamebryo_core::wv_b04::{Events, Point3};

// ---------- m06 ----------

fn item(id: u32) -> EffectItemView {
    EffectItemView {
        id,
        archetype_flagged: false,
        hostile_flagged: false,
        setting_archetype: 0,
        setting_flag_30000: false,
        print_value_a: 10,
        print_value_b: 20,
        name: "Eff".to_string(),
    }
}

fn spell(spell_type: u32) -> SpellView {
    SpellView {
        id: 42,
        spell_type,
        permanent_query: false,
        fullname: "Spell".to_string(),
        script_effect_id: None,
        flags_byte: 0,
        potion_cast: None,
        is_ingredient: false,
    }
}

fn add_input() -> AddTargetInput {
    AddTargetInput {
        target_ref_name: Some("Ref".to_string()),
        debug: false,
        effectiveness: 0.5,
        can_resist_hostile: false,
        valid_target: true,
        script_blocked: false,
        is_actor: false,
        duration_after_actor_mod: 0.0,
        modifier_cast_ok: false,
        modifier_value: 0,
        same_item_results: vec![],
        stack_result: false,
        reset_result: false,
        clone_made: true,
        has_list: true,
        list_items: vec![],
        caster: 3,
    }
}

fn incoming(it: EffectItemView) -> IncomingEffect {
    IncomingEffect {
        item: it,
        magnitude: 2.0,
        duration: 5.0,
        flagged: false,
        source_form_type: None,
    }
}

#[test]
fn add_target_resisted_prints_and_stops() {
    // 0x006b7bc0: effectiveness <= 0 returns false after the debug
    // print; the resist gate is never reached.
    let mut input = add_input();
    input.effectiveness = 0.0;
    input.debug = true;
    let mut e: Events = Vec::new();
    let out = add_target(&input, &spell(0), &incoming(item(1)), &mut e);
    assert!(!out);
    assert_eq!(
        e,
        vec![
            "apply_extra:0x2000",
            "effectiveness",
            "print:Target: Ref FULLY RESISTED Spell: Spell Effect: Eff"
        ]
    );
}

#[test]
fn add_target_script_effect_merges() {
    // 0x006b7bc0: a script effect already present merges magnitude and
    // resets elapsed time, then returns true without cloning.
    let mut sp = spell(0);
    sp.script_effect_id = Some(9);
    let mut input = add_input();
    input.list_items = vec![ListNode {
        empty: false,
        item: Some(ActiveEffectView {
            effect_item_id: 9,
            spell_id: 42,
            magnitude: 1.5,
        }),
    }];
    let mut e: Events = Vec::new();
    let out = add_target(&input, &sp, &incoming(item(9)), &mut e);
    assert!(out);
    assert!(e.contains(&"merge_magnitude:3.5".to_string()));
    assert!(e.contains(&"set_time_elapsed:0".to_string()));
    assert!(!e.contains(&"clone".to_string()));
}

#[test]
fn add_target_type5_stacks_and_type10_modifies_duration() {
    // 0x006b7bc0: unflagged type 5 with duration > 0 stacks (dispel
    // off); type 10 on an actor rewrites the duration first.
    let mut input = add_input();
    input.stack_result = true;
    let mut e: Events = Vec::new();
    let out = add_target(&input, &spell(5), &incoming(item(1)), &mut e);
    assert!(out);
    assert!(e.contains(&"stack:42,3".to_string()));
    assert!(!e.contains(&"dispel:42,3".to_string()));

    let mut input2 = add_input();
    input2.is_actor = true;
    input2.duration_after_actor_mod = 8.0;
    let mut e2: Events = Vec::new();
    let out2 = add_target(&input2, &spell(10), &incoming(item(1)), &mut e2);
    assert!(out2);
    assert!(e2.contains(&"actor_mod:0x18:5".to_string()));
    assert!(e2.contains(&"set_duration:8".to_string()));
    assert!(e2.contains(&"clone_start".to_string()));
}

#[test]
fn add_target_clone_without_list_is_deleted() {
    // 0x006b7bc0: with no active-effect list the clone is deleted and
    // the result is false.
    let mut input = add_input();
    input.has_list = false;
    let mut e: Events = Vec::new();
    let out = add_target(&input, &spell(0), &incoming(item(1)), &mut e);
    assert!(!out);
    assert_eq!(e.last().unwrap(), "delete_clone");
}

// ---------- m07 ----------

fn effect_view(id: u32, range: u32) -> EffectView {
    EffectView {
        id,
        range,
        ..Default::default()
    }
}

fn cast_input(spell_view: CastSpellView) -> CastInput {
    CastInput {
        spell: Some(spell_view),
        caster_object: None,
        caster_actor: Some(ActorView {
            object: ObjectView::default(),
            has_magic_node: false,
        }),
        current_target: None,
        spell_target: None,
        magic_node_child_count: None,
        magic_node_world: Point3::default(),
        reach_setting: 0.0,
        reach_factor: 0.0,
        distance_to_target: 0.0,
        effectiveness: 0.25,
        enchantment_casting_type: None,
        alchemy_flag4: None,
        ingredient_is_food: None,
        spell_form_flag80: None,
        actor_potency: 0.0,
        area_instance_has_node: None,
        area_scale_setting: 0.0,
        area_scale_max: 0.0,
        area_scale_min: 0.0,
        touch_actor_ok: false,
    }
}

#[test]
fn cast_no_spell_returns_after_get() {
    // 0x006aee30: no current spell -> immediate return.
    let mut input = cast_input(CastSpellView {
        id: 1,
        spell_type: 0,
        touch_flag: false,
        flag_3550: false,
        flag_3500: false,
        self_effect: None,
        touch_effect: None,
        area_effect: None,
        skill: 0,
        art: None,
        effects: vec![],
    });
    input.spell = None;
    let mut e: Events = Vec::new();
    cast_spell(&input, 1.0, None, false, 1.0, false, &mut e);
    assert_eq!(e, vec!["get_spell"]);
}

#[test]
fn cast_self_effect_grants_skill_use() {
    // 0x006aee30: a self-range effect equal to the self effect adds no
    // flags; an accepted effect marks the target, and a type-0 spell
    // with an actor caster ends in a skill use before the reset.
    let eff = effect_view(7, 0);
    let sp = CastSpellView {
        id: 55,
        spell_type: 0,
        touch_flag: false,
        flag_3550: false,
        flag_3500: false,
        self_effect: Some(eff),
        touch_effect: None,
        area_effect: None,
        skill: 33,
        art: None,
        effects: vec![EffectNodeInput {
            item: Some(eff),
            source_allows: true,
            has_active: true,
            add_target_result: false,
            area_blocked: false,
            calc_magnitude: 0.0,
            calc_duration: 0.0,
            final_magnitude: 0.0,
            final_duration: 0.0,
        }],
    };
    let input = cast_input(sp);
    let mut e: Events = Vec::new();
    cast_spell(&input, 1.0, None, false, 1.0, false, &mut e);
    assert_eq!(
        e,
        vec![
            "get_spell",
            "set_state:4",
            "get_caster_object",
            "get_actor",
            "get_magic_node",
            "cast_ingredient",
            "effect_at:0:false",
            "effect_at:1:false",
            "cast_spell_form",
            "context_init",
            "list_item",
            "create_active:7",
            "effectiveness_query",
            "apply_effectiveness:0.25",
            "has_active:true",
            "delete_active",
            "get_art",
            "effect_at:1:true",
            "context_init",
            "use_skill:33,1,0",
            "set_spell:0",
            "set_magic_target:0",
            "set_state:0"
        ]
    );
}

#[test]
fn cast_type8_processes_only_first_effect() {
    // 0x006aee30: spell type 8 ends the effect loop after the first
    // item, whatever it contained; the calc branch runs the aa0 callee
    // shape when neither setting flag is set.
    let node = |id: u32| EffectNodeInput {
        item: Some(effect_view(id, 2)),
        source_allows: true,
        has_active: false,
        add_target_result: false,
        area_blocked: false,
        calc_magnitude: 4.0,
        calc_duration: 6.0,
        final_magnitude: 4.0,
        final_duration: 6.0,
    };
    let sp = CastSpellView {
        id: 56,
        spell_type: 8,
        touch_flag: false,
        flag_3550: false,
        flag_3500: false,
        self_effect: None,
        touch_effect: None,
        area_effect: None,
        skill: 0,
        art: None,
        effects: vec![node(1), node(2)],
    };
    let input = cast_input(sp);
    let mut e: Events = Vec::new();
    cast_spell(&input, 2.0, None, false, 1.0, false, &mut e);
    assert_eq!(e.iter().filter(|x| x.starts_with("create_active")).count(), 1);
    assert!(e.contains(&"calc_aa0:0,2".to_string()));
    assert!(e.contains(&"set_duration:6".to_string()));
    assert!(e.contains(&"set_magnitude:4".to_string()));
}
