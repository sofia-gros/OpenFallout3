//! 0x006b61b0 の補助処理: シーングラフデータ取得。
//! actor 解決時の biped アニメーション取得、対象ノード取得、
//! actor／武器判定と武器時の extent 計算、アクター粒子経路のプロセス通知を行う。

use crate::reatk_b1_6a0000e3::common::*;

/// シーングラフ取得の出力（is_actor / is_weapon / extent / shader・particle 共通 object）。
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneOut {
    pub is_actor: bool,
    pub is_weapon: bool,
    pub extent: f32,
    pub object: Option<i32>,
}

pub fn scene_graph_data(inp: &HitInput, third_person: bool, mut ev: impl FnMut(String)) -> SceneOut {
    let mut out = SceneOut::default();
    // 対象から actor が引けたら biped アニメーション側を先に触る。
    if let Some(actor) = inp.target_actor {
        if !inp.target_is_player {
            ev(format!("biped_anim:get:{actor}"));
        } else if !inp.player_has_active_effect || !inp.player_field_is_this {
            // 短絡: アクティブ効果が無い時点で第2項は評価されない
            ev(format!("player:biped_animation:{}", !third_person));
        }
    }
    if !inp.use_actor_particles {
        if inp.has_target {
            out.object = inp.target_node;
            if inp.target_is_actor {
                if inp.target_is_player {
                    ev(format!("player:get_node:{}", !third_person));
                    out.object = inp.player_node_persp;
                }
                out.is_actor = true;
            } else if inp.target_base_is_weapon {
                out.is_weapon = true;
                if inp.node_world_radius <= 0.0 {
                    ev(format!("node:update:{}", id(out.object)));
                }
                out.extent = inp.node_extent;
                ev(format!("node:compute_extent:{}", id(out.object)));
            }
        }
    } else if inp.has_target && inp.target_is_actor {
        if inp.target_process_present {
            ev("process:v148".to_string());
        }
    }
    out
}
