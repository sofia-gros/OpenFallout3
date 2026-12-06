// m09: on_physics_move (0x004f31a0), add_item (0x004ee8a0)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev9 {
    AttachNode,
    SetPosition((f32, f32, f32)),
    NodeSetTranslate((f32, f32, f32)),
    NodeSetRotate,
    NodeFlag,
    NodeUpdate,
    BodySet(f32),
    Signal(i32),
    WarnDisable,
    SetPosEeae0((f32, f32, f32)),
    Notify4,
    SetFlag220,
    NodeEvent270,
    LightEvent,
    ActorEvent,
    SrcSetTranslate((f32, f32, f32)),
    MoveCell,
    CellAddRef,
    DynAddRef,
    SetRotation((f32, f32, f32)),
    RemoveSceneObject,
    // add_item
    CheckEvent(i32),
    InvAdd(i32),
    PlayerEvent,
    ProcUpdate,
    EquipA,
    EquipB,
    CellDetach,
}

pub type P3 = (f32, f32, f32);

// ================= on_physics_move =================

pub struct Move2Ctx {
    pub ref_present: bool,
    pub cell_present: bool,
    pub cell_interior: bool,
    pub src_pos: P3,
    pub ref_pos: P3,
    pub finite_ok: (bool, bool, bool),
    pub nan_extra: (bool, bool, bool),
    pub node3_present: bool,
    pub bound_center: P3,
    pub bound_radius: f32,
    pub world_present: bool,
    pub world_height_x: f32,
    pub center_out: P3,
    pub node_present: bool,
    pub body_present: bool,
    pub body_val: f32,
    pub param_flags: u16,
    pub toggle_bit: bool,
    pub base_type: u8,
    pub flag7: bool,
    pub threshold_z: f32,
    pub light_present: bool,
    pub tes_unk34: bool,
    pub is_actor: bool,
    pub current_kind: i32, // 0 = same cell, 1 = none, 2 = other
    pub dyn_present: bool,
    pub queue_mode: bool,
    pub src_euler: P3,
    pub log: Vec<Ev9>,
}

fn toggle_set(c: &mut Move2Ctx, v: bool) -> bool {
    let ret = !c.toggle_bit;
    if !v {
        c.toggle_bit = true;
    } else {
        c.toggle_bit = false;
    }
    ret
}

pub fn on_physics_move(c: &mut Move2Ctx, flags: u32) {
    if !c.ref_present {
        return;
    }
    c.log.push(Ev9::AttachNode);
    if (flags & 1) != 0 {
        let cell = c.cell_present;
        if cell {
            let mut j = false;
            let mut p = false;
            if !c.finite_ok.0
                || !c.finite_ok.1
                || !c.finite_ok.2
                || c.nan_extra.0
                || c.nan_extra.1
                || c.nan_extra.2
            {
                j = true;
            } else if c.cell_interior {
                if c.node3_present && c.bound_center != (0.0, 0.0, 0.0) {
                    if c.bound_center.2 - c.src_pos.2 > c.bound_radius {
                        j = true;
                        if c.bound_center.2 - c.ref_pos.2 > c.bound_radius {
                            p = true;
                        }
                    }
                }
            } else if c.world_present {
                let height = c.world_height_x - 128.0;
                if height > c.src_pos.2 {
                    j = true;
                    if height > c.ref_pos.2 {
                        p = true;
                    }
                }
            }
            if j {
                if p {
                    c.log.push(Ev9::SetPosition(c.center_out));
                    c.ref_pos = c.center_out;
                }
                if c.node_present {
                    c.log.push(Ev9::NodeSetTranslate(c.ref_pos));
                    c.log.push(Ev9::NodeSetRotate);
                }
                c.log.push(Ev9::NodeFlag);
                if c.node_present {
                    c.log.push(Ev9::NodeUpdate);
                }
                if c.body_present {
                    let value = c.body_val * 0.25;
                    if value > 5.0 {
                        c.log.push(Ev9::BodySet(value));
                    } else {
                        c.log.push(Ev9::Signal(6));
                        c.param_flags &= !4;
                        c.log.push(Ev9::WarnDisable);
                    }
                }
            }
        }
        let old_position = c.ref_pos;
        let old = toggle_set(c, false);
        c.log.push(Ev9::SetPosEeae0(c.src_pos));
        c.ref_pos = c.src_pos;
        toggle_set(c, old);
        c.log.push(Ev9::Notify4);
        if c.base_type == 0x1e && !c.flag7 && c.ref_pos.2 < c.threshold_z {
            c.log.push(Ev9::SetFlag220);
            c.log.push(Ev9::NodeEvent270);
            if c.light_present {
                c.log.push(Ev9::LightEvent);
            }
        }
        if !c.tes_unk34 {
            if c.is_actor {
                c.log.push(Ev9::ActorEvent);
            }
            if c.current_kind != 0 {
                if c.current_kind == 1 {
                    let old2 = toggle_set(c, false);
                    c.log.push(Ev9::SetPosEeae0(old_position));
                    c.ref_pos = old_position;
                    toggle_set(c, old2);
                    c.log.push(Ev9::SrcSetTranslate(old_position));
                    c.log.push(Ev9::Signal(6));
                } else {
                    c.log.push(Ev9::MoveCell);
                    if !c.is_actor && c.node_present && c.dyn_present {
                        if !c.queue_mode {
                            c.log.push(Ev9::CellAddRef);
                        } else {
                            c.log.push(Ev9::DynAddRef);
                        }
                    }
                }
            }
        }
    }
    if (flags & 2) != 0 {
        let old = toggle_set(c, false);
        c.log.push(Ev9::SetRotation(c.src_euler));
        toggle_set(c, old);
    }
    c.log.push(Ev9::RemoveSceneObject);
}

// ================= add_item =================

pub struct AddCtx {
    pub arg_present: bool,
    pub base_type: Option<u8>,
    pub is_actor: bool,
    pub cell_present: bool,
    pub be0_first: bool,
    pub be0_second: bool,
    pub inv_result: i32,
    pub check: bool,
    pub arg_type: u8,
    pub part_is55: bool,
    pub pred8650: bool,
    pub process_present: bool,
    pub dead: bool,
    pub is_player_ref: bool,
    pub global_b30: bool,
    pub flag_f8: bool,
    pub entry_present: bool,
    pub global_9160: bool,
    pub flag181: bool,
    pub log: Vec<Ev9>,
}

pub fn add_item(c: &mut AddCtx, count: i32) -> i32 {
    if !c.arg_present {
        return 0;
    }
    let container = matches!(c.base_type, Some(0x1b) | Some(0x2a) | Some(0x2b));
    if !container {
        return 0;
    }
    let mut changed = false;
    if !c.is_actor && c.cell_present {
        changed = c.be0_first;
    }
    c.log.push(Ev9::CheckEvent(4));
    let result = c.inv_result;
    c.log.push(Ev9::InvAdd(count));
    if c.is_actor {
        if c.check && c.arg_type == 40 && c.part_is55 && !c.pred8650 {
            c.log.push(Ev9::PlayerEvent);
        }
        if c.process_present && !c.dead && !c.is_player_ref && !c.global_b30 {
            c.log.push(Ev9::ProcUpdate);
            if c.arg_type == 40 && !c.flag_f8 && c.entry_present {
                if c.global_9160 && c.flag181 {
                    c.log.push(Ev9::EquipA);
                } else {
                    c.log.push(Ev9::EquipB);
                }
            }
        }
    }
    if changed && !c.be0_second {
        c.log.push(Ev9::CellDetach);
    }
    result
}
