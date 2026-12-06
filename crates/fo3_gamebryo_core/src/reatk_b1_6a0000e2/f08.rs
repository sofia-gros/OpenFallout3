//! 0x006a9e40 / 0x006ac670: actor の物理キャラコントローラ装着（双子関数）。
//! プロセスが最高レベルでなければ即 return。コントローラが無ければ生成情報を
//! 組み立てて生成し（filter は無効化大域／リンク先 actor／リンク先 node／
//! 自 node の順で決まる）、cell の world へ装着し直す。
//! 双子の差: フラグ設定順（0x100000→0x80000 とその逆）、phantom 取得 seam、
//! node 更新 seam（update / update_flags）、detach seam（detach / detach_flags）、
//! 位置設定 seam（set_pos_raw / set_pos）。

use crate::reatk_b1_6a0000e2::common::v3;

/// node の衝突 filter: holder と collision があればその system group、
/// 無ければ新規 group（seam 値）を使う。いずれも下位は 7。
pub fn node_filter(holder_collision_group: Option<Option<u32>>, new_group: u32) -> u32 {
    match holder_collision_group {
        Some(Some(group)) => (group << 16) | 7,
        _ => (new_group << 16) | 7,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AttachCell {
    pub interior: bool,
    /// 解決した world の有無（interior は extra 経由、exterior は大域）。
    pub has_world: bool,
    /// cell の重力値（単位倍率を掛けて使う）。
    pub gravity: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct AttachLink {
    pub ref_present: bool,
    pub ref_is_actor: bool,
    /// リンク先 actor の system group。
    pub ref_group: u32,
    /// リンク先が非 actor のときの node filter 結果。
    pub ref_node_filter: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct AttachInput {
    pub process_present: bool,
    pub process_level: i32,
    pub controller_present: bool,
    pub cell: Option<AttachCell>,
    /// 解決した world の id（cell があり world がある場合のみ意味を持つ）。
    pub world_id: i32,
    pub pos: [f32; 3],
    /// 単位変換の大域倍率（seam）。
    pub unit_scale: f32,
    /// filter 無効化大域の判定結果。
    pub filter_disabled: bool,
    pub link: Option<AttachLink>,
    /// 自 node の filter 結果。
    pub self_node_filter: u32,
    /// player 判定大域（フラグ 0x100000 の値）。
    pub player_flag: bool,
    /// cell／world が無い場合の重力既定値（seam）。
    pub default_gravity: f32,
    /// 現在コントローラが属する world（無ければ None）。
    pub current_world: Option<i32>,
    pub world_enabled: bool,
    /// コントローラの node が現在の node と一致するか。
    pub node_matches: bool,
    /// 最終登録に使う filter の system group。
    pub filter_group: u32,
}

fn attach(inp: &AttachInput, variant_b: bool, ev: &mut impl FnMut(String)) {
    if !inp.process_present || inp.process_level != 0 {
        return;
    }
    let world: Option<i32> = match &inp.cell {
        Some(c) if c.has_world => Some(inp.world_id),
        _ => None,
    };
    if !inp.controller_present {
        ev("cinfo:init:1".to_string());
        ev("cinfo:radius:1".to_string());
        ev("cinfo:node".to_string());
        let scaled = [
            inp.pos[0] * inp.unit_scale,
            inp.pos[1] * inp.unit_scale,
            inp.pos[2] * inp.unit_scale,
        ];
        ev(format!("cinfo:pos:{}", v3(scaled)));
        ev(format!(
            "cinfo:world:{}",
            world.map(|w| w.to_string()).unwrap_or_else(|| "null".to_string())
        ));
        ev("cinfo:shape:capsule:1,1".to_string());
        let filter: u32 = if inp.filter_disabled {
            7
        } else {
            match &inp.link {
                Some(l) if l.ref_present => {
                    if l.ref_is_actor {
                        (l.ref_group << 16) | 7
                    } else {
                        l.ref_node_filter
                    }
                }
                _ => inp.self_node_filter,
            }
        };
        ev(format!("cinfo:filter:{filter}"));
        ev("cinfo:mode:6".to_string());
        ev("ctrl:create".to_string());
        if variant_b {
            ev("ctrl:flag:0x80000:true".to_string());
            ev(format!("ctrl:flag:0x100000:{}", inp.player_flag));
        } else {
            ev(format!("ctrl:flag:0x100000:{}", inp.player_flag));
            ev("ctrl:flag:0x80000:true".to_string());
        }
        ev("process:set_controller".to_string());
        ev("ctrl:register:1000".to_string());
    }
    match (&inp.cell, world) {
        (Some(c), Some(_)) => {
            ev(format!("ctrl:gravity:{}", crate::reatk_b1_6a0000e2::common::f(c.gravity * inp.unit_scale)))
        }
        _ => ev(format!("ctrl:gravity:{}", crate::reatk_b1_6a0000e2::common::f(inp.default_gravity))),
    }
    ev(format!(
        "ctrl:set_world:{}",
        world.map(|w| w.to_string()).unwrap_or_else(|| "null".to_string())
    ));
    if !inp.node_matches {
        ev("ctrl:set_node".to_string());
        if world.is_some() && inp.world_enabled {
            ev("ctrl:disable".to_string());
            ev("ctrl:pose_reset:1".to_string());
        }
        ev("node:refresh".to_string());
        ev(if variant_b { "node:update_flags:6,1,0,1".to_string() } else { "node:update:6,1,0,1".to_string() });
    }
    let mut pos = inp.pos;
    if inp.current_world != world {
        if inp.current_world.is_some() {
            ev(if variant_b { "node:detach_flags:1,0".to_string() } else { "node:detach:1,0".to_string() });
        }
        pos[2] += 8.0;
    }
    if world.is_some() {
        ev(format!(
            "{}:{}",
            if variant_b { "ctrl:set_pos" } else { "ctrl:set_pos_raw" },
            v3(pos)
        ));
        ev(format!("world:add:{}", inp.filter_group));
    }
}

/// 0x006a9e40 版。
pub fn attach_controller_a(inp: &AttachInput, mut ev: impl FnMut(String)) {
    attach(inp, false, &mut ev);
}

/// 0x006ac670 版。
pub fn attach_controller_b(inp: &AttachInput, mut ev: impl FnMut(String)) {
    attach(inp, true, &mut ev);
}
