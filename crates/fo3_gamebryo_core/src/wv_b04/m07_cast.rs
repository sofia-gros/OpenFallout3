//! Module m07: view and input types for the cast body at 0x006aee30
//! (the function itself lives in m08_cast_fn).

use super::Point3;

#[derive(Clone, Copy, Default)]
pub struct SettingView {
    pub base_cost: f32,
    pub flag7: bool,
    pub flag8: bool,
    pub flag_1d: bool,
}

#[derive(Clone, Copy, Default)]
pub struct EffectView {
    pub id: u32,
    pub setting: SettingView,
    pub range: u32,
    /// Result of the effect's 0x00402310 value query (area size).
    pub area: f32,
    /// Result of the effect's 0x004023b0 query.
    pub hostile_flagged: bool,
    /// Result of the effect's 0x00402690 value query.
    pub value_2690: f32,
}

#[derive(Clone, Copy, Default)]
pub struct ObjectView {
    pub id: u32,
    pub is_actor: bool,
    pub is_player: bool,
    pub actor_type: i32,
    pub reach: f32,
    pub skill_factor: f32,
    pub position: Point3,
    pub parent_cell: u32,
    pub rotation_x: f32,
}

#[derive(Clone, Copy, Default)]
pub struct TargetView {
    pub object: Option<ObjectView>,
}

#[derive(Clone, Copy)]
pub struct EffectNodeInput {
    pub item: Option<EffectView>,
    /// Result of the source-allows check at 0x004057f0 for this item.
    pub source_allows: bool,
    pub has_active: bool,
    pub add_target_result: bool,
    pub area_blocked: bool,
    /// Spell-power callee outputs for the type-8 branch, and their
    /// values after the 0x0047ca30 adjustment calls.
    pub calc_magnitude: f32,
    pub calc_duration: f32,
    pub final_magnitude: f32,
    pub final_duration: f32,
}

pub struct ArtView {
    /// Result of the model length query at 0x0045a840.
    pub model_len: usize,
    pub path: String,
    pub path_len: usize,
}

pub struct CastSpellView {
    pub id: u32,
    pub spell_type: u32,
    pub touch_flag: bool,
    pub flag_3550: bool,
    pub flag_3500: bool,
    pub self_effect: Option<EffectView>,
    pub touch_effect: Option<EffectView>,
    pub area_effect: Option<EffectView>,
    pub skill: u32,
    pub art: Option<ArtView>,
    pub effects: Vec<EffectNodeInput>,
}

pub struct ActorView {
    pub object: ObjectView,
    pub has_magic_node: bool,
}

pub struct CastInput {
    pub spell: Option<CastSpellView>,
    pub caster_object: Option<ObjectView>,
    pub caster_actor: Option<ActorView>,
    pub current_target: Option<TargetView>,
    pub spell_target: Option<TargetView>,
    /// Child count of the caster's magic node, when it has one.
    pub magic_node_child_count: Option<i32>,
    /// World translate of the caster actor's magic node.
    pub magic_node_world: Point3,
    pub reach_setting: f32,
    /// Result of the 0x00401e20 reach-factor callee.
    pub reach_factor: f32,
    /// Result of the distance callee at 0x007b8c50.
    pub distance_to_target: f32,
    /// Result of the caster effectiveness query with (false, 0).
    pub effectiveness: f32,
    /// Casting type of the spell cast to an enchantment, when it casts.
    pub enchantment_casting_type: Option<u32>,
    /// Flag-4 result of the spell cast to an alchemy item, when it
    /// casts (the same cast result feeds the final consumption).
    pub alchemy_flag4: Option<bool>,
    /// Food result of the spell cast to an ingredient, when it casts.
    pub ingredient_is_food: Option<bool>,
    /// Flag-0x80 result of the spell cast to a spell item, when it
    /// casts.
    pub spell_form_flag80: Option<bool>,
    /// Result of the caster actor's potency query at 0x006fa130.
    pub actor_potency: f32,
    /// Whether the art instance spawn produced an instance, and
    /// whether that instance has a node.
    pub area_instance_has_node: Option<bool>,
    pub area_scale_setting: f32,
    pub area_scale_max: f32,
    pub area_scale_min: f32,
    /// Result of the touch-actor check at 0x006ae070.
    pub touch_actor_ok: bool,
}

pub struct SourceView {
    pub form_type: u32,
}

