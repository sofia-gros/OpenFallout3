//! 0x006b61b0: 魔法シェーダ命中効果の開始処理。
//! 効果情報の取り込み → 三人称切替検出 → シーングラフ取得 → 早期リターン →
//! 特定シェーダのサウンド → 粒子プロパティ生成／適用（または除去）→
//! テクスチャ効果（f03）→ アドオンモデル（f03）→ 成否を返す。

use crate::reatk_b1_6a0000e3::common::*;
use crate::reatk_b1_6a0000e3::f01::scene_graph_data;
use crate::reatk_b1_6a0000e3::f03::{addon_phase, tex_effect_phase};

pub fn start_hit_effect(inp: &HitInput, st: &mut HitState, mut ev: impl FnMut(String)) -> bool {
    if let Some(eff) = &inp.effect {
        st.first_float = eff.age;
        st.was_playing = !eff.setting_flag400;
        if eff.flag10 {
            st.shader_scale = 100.0;
        }
    }
    let mut is_actor = false;
    let mut is_weapon = false;
    let mut extent = 0.0f32;
    let mut reset_particles = false;
    if inp.target_is_player && inp.has_target && inp.player_node_present {
        let third = !inp.player_node_culled;
        reset_particles = st.first_float > 0.0 && third != st.third_person;
        st.third_person = third;
    }
    let out = scene_graph_data(inp, st.third_person, &mut ev);
    is_actor = out.is_actor;
    is_weapon = out.is_weapon;
    extent = out.extent;
    let shaders = out.object;
    let particles = out.object;
    if shaders.is_none() || particles.is_none() || !inp.has_shader {
        return false;
    }
    let shaders_id = shaders.unwrap();
    if inp.shader.form_id == 0x852fe || inp.shader.form_id == 0x84a51 {
        ev("sound:get:0x12".to_string());
        ev(format!("sound:set_pos:{}", v3(inp.target_pos)));
        ev("sound:set_volume:1".to_string());
        ev("sound:play:true".to_string());
        ev(format!("sound:follow:{}", id(inp.target_node)));
    }
    let mut particles_ok = true;
    if inp.use_actor_particles && inp.target_is_actor && inp.target_process_present {
        ev("process:v1b0".to_string());
        if inp.process_v1b0 {
            particles_ok = false;
        }
        ev("process:v454".to_string());
        if !inp.process_v454 && !inp.player_field_is_this {
            particles_ok = false;
        }
    }
    if particles_ok && !inp.shader.flag8 {
        if !st.particle_node_present {
            st.particle_node_present = true;
            ev("particle_node:create".to_string());
            ev("particle_node:set_name".to_string());
            ev("particle_node:set_rotate".to_string());
        }
        if st.properties.is_empty() && inp.particle_texture_model_len > 0 {
            ev(format!("texture:create:particle:{}", inp.particle_texture_name));
            let mut i: i32 = 0;
            while i * inp.per_shader_count < inp.particle_total {
                ev(format!("property:create:{}", f(st.shader_scale)));
                st.properties.push(PropertyState::default());
                i += 1;
            }
        }
        for idx in 0..st.properties.len() {
            if is_weapon {
                st.properties[idx].extent = extent;
                st.properties[idx].mode = 2;
                ev(format!("property:set_weapon_extent:{idx}:{}", f(extent)));
            }
            if inp.use_actor_particles {
                st.properties[idx].actor_effect = false;
                ev(format!("property:set_actor_byte:{idx}:0"));
            }
            if inp.has_target && (is_actor || inp.target_base_is_activator) {
                if inp.target_is_player && !st.third_person {
                    st.properties[idx].mode = 0;
                    ev(format!("property:clear_mode:{idx}"));
                } else {
                    st.properties[idx].mode = 1;
                    ev(format!("property:set_actor_mode:{idx}"));
                }
            }
            ev(format!("property:dispatch:{idx}:{shaders_id}"));
            if reset_particles {
                ev(format!("property:set_time:{idx}:0"));
                let t = (st.shader_scale as f64 - inp.reset_time_offset) as f32;
                ev(format!("property:update:{idx}:{}:false,true", f(t)));
                ev(format!("property:update:{idx}:{}:false,true", f(st.shader_scale)));
            }
        }
        if particles_ok && !inp.shader.flag8 {
            ev("self:v_cc".to_string());
        }
    } else if !st.properties.is_empty() && st.particle_node_present {
        for idx in 0..st.properties.len() {
            ev(format!("shader:remove_property:{idx}"));
        }
        st.properties.clear();
        ev("particle_node:assign_parent_null".to_string());
        st.particle_node_present = false;
    }
    tex_effect_phase(inp, st, shaders_id, &mut ev);
    addon_phase(inp, st, reset_particles, &mut ev);
    !(st.properties.is_empty() && st.tex_data.is_none())
}
