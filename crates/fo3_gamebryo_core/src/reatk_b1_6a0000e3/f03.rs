//! テクスチャ効果データの生成・適用と、アドオンモデルの生成。
//! メイン処理（f02）から順序どおりに呼ばれる後段2節。

use crate::reatk_b1_6a0000e3::common::*;

/// 節: フラグ1が立っていないとき、テクスチャ効果データを作って木へ適用する。
pub fn tex_effect_phase(inp: &HitInput, st: &mut HitState, shaders: i32, mut ev: impl FnMut(String)) {
    if inp.shader.flag1 {
        return;
    }
    if st.tex_data.is_none() {
        if inp.fill_texture_len > 0 {
            ev(format!("texture:create:fill:{}", inp.fill_texture_name));
        }
        if inp.holes_texture_len > 0 {
            ev(format!("texture:create:holes:{}", inp.holes_texture_name));
        }
        st.tex_data = if inp.created_tex_present {
            Some(inp.created_tex_has_texture)
        } else {
            None
        };
        ev(format!("tex_data:create:{shaders}"));
        if st.tex_data == Some(true)
            && inp.has_target
            && inp.target_is_actor
            && inp.target_light_value > 0.9900000095367432
        {
            ev("actor:get_light:0.99".to_string());
            ev("actor:update_presentation".to_string());
        }
    }
    let data = if st.tex_data.is_some() { "data" } else { "null" };
    ev(format!("shader:apply_to_tree:{shaders}:{data}"));
}

/// 節: リセットでなく、アドオン未生成で、最初のプロパティに object があるとき、
/// debris リストを重み付きリスト化し、各シーンノードへモデル複製を付ける。
pub fn addon_phase(inp: &HitInput, st: &mut HitState, reset: bool, mut ev: impl FnMut(String)) {
    if reset
        || !st.addon_objects.is_empty()
        || !inp.has_shader
        || !inp.shader.has_addon_models
        || st.properties.is_empty()
        || inp.addon_objects.is_empty()
    {
        return;
    }
    for entry in &inp.addon_entries {
        if entry.empty {
            break;
        }
        ev(format!("loader:load_file:{}", entry.filename));
        ev(format!("weighted:add:{}:{}", entry.filename, entry.chance));
    }
    for obj in &inp.addon_objects {
        if let Some(sn) = obj.scene_node {
            ev(format!("loader:load_model:{}", inp.weighted_pick));
            if inp.model_present {
                if let Some(_controllers) = inp.model_controllers {
                    ev("clone_process:create:1".to_string());
                    if let Some(clone) = inp.clone_obj {
                        if inp.condition_met {
                            ev(format!("queue:queue_task:{clone}:{sn}:true,false"));
                        } else {
                            ev(format!("scene_node:attach_child:{sn}:{clone}:true"));
                        }
                        st.addon_timer = 0.0;
                        st.addon_scale = inp.addon_scale_result;
                        // SetScale は fabs を適用する
                        ev(format!("clone:set_scale:{}", f(inp.addon_scale_result.abs())));
                        ev(format!("controllers:update:{clone}"));
                        st.addon_objects.push(clone);
                        ev(format!("addon:add:{clone}"));
                    }
                    // clone が無い場合は原典では後続が無ガード解参照（未定義動作、記録のみ）
                }
            }
        }
    }
}
