// m05: set_enabled_sound (0x004f5f00), update_activate_lines (0x004ecbe0)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev5 {
    EnableLinked(bool),
    HandleStop,
    HandleReset,
    ExtraClearType(u32),
    PlaySound(u32, u32, (f32, f32, f32)),
    HandleSetPos((f32, f32, f32)),
    ExtraStoreHandle,
    HandleFade(u32),
    ApplyEnable(bool),
    // update_activate_lines
    ClearChildren,
    DetachContainer,
    BuildLine((f32, f32, f32)),
    CreateContainer,
    AttachBuilt,
    RootRefresh,
    RootUpdate,
}

pub type V3 = (f32, f32, f32);

pub struct SndCtx {
    pub base_present: bool,
    pub base_type: u8,
    pub flag11: bool,
    pub flag23: bool,
    pub flag30: bool,
    pub flag27: bool,
    pub effect_present: bool,
    pub effect_loop: Option<u32>,
    pub sound74: Option<u32>,
    pub sound80: Option<u32>,
    pub sound50: Option<u32>,
    pub soundb8: Option<u32>,
    pub base_sound_id: u32,
    pub pred_df30: i32,
    pub global_flag2: bool,
    pub game_flag: bool,
    pub prim_present: bool,
    pub prim_point2: V3,
    pub prim_point3: V3,
    pub position: V3,
    pub rotation: [[f32; 3]; 3],
    pub handle_valid: bool,
    pub has_3d: bool,
    pub log: Vec<Ev5>,
}

fn rot_mul(m: &[[f32; 3]; 3], p: V3) -> V3 {
    (
        p.0 * m[0][0] + p.1 * m[0][1] + p.2 * m[0][2],
        p.0 * m[1][0] + p.1 * m[1][1] + p.2 * m[1][2],
        p.0 * m[2][0] + p.1 * m[2][1] + p.2 * m[2][2],
    )
}

pub fn set_enabled_sound(c: &mut SndCtx, enable: bool) {
    if !c.base_present {
        return;
    }
    if enable {
        if !c.flag11 && !c.flag23 {
            let mut sound: Option<u32> = None;
            let mut primitive = false;
            let mut sound_pos: V3 = (0.0, 0.0, 0.0);
            let mut alt_pos: V3 = (0.0, 0.0, 0.0);
            match c.base_type {
                35 => {
                    if !c.flag30 && !c.flag27 && c.effect_present {
                        sound = c.effect_loop;
                    }
                }
                21 => {
                    if c.sound80.is_some() && c.pred_df30 == 1 && !c.global_flag2 {
                        c.log.push(Ev5::EnableLinked(true));
                    }
                    sound = c.sound74;
                }
                23 => sound = c.sound74,
                34 => sound = c.sound50,
                28 => sound = c.sound80,
                30 => sound = c.soundb8,
                13 => {
                    sound = Some(c.base_sound_id);
                    primitive = c.prim_present;
                    if primitive {
                        let saved = c.position;
                        let neg = (
                            c.prim_point2.0 * -1.0,
                            c.prim_point2.1 * -1.0,
                            c.prim_point2.2 * -1.0,
                        );
                        sound_pos = rot_mul(&c.rotation, neg);
                        sound_pos = c.position;
                        alt_pos = rot_mul(&c.rotation, c.prim_point3);
                        alt_pos = (alt_pos.0 + saved.0, alt_pos.1 + saved.1, alt_pos.2 + saved.2);
                        let saved_y = alt_pos.1;
                        alt_pos.1 = sound_pos.1;
                        sound_pos.1 = saved_y;
                    }
                }
                _ => {}
            }
            if c.handle_valid {
                c.log.push(Ev5::HandleStop);
                c.log.push(Ev5::HandleReset);
                c.log.push(Ev5::ExtraClearType(0x4f));
            }
            if let Some(id) = sound {
                if primitive {
                    c.log.push(Ev5::PlaySound(id, 0x10002012, alt_pos));
                    c.log.push(Ev5::HandleSetPos(sound_pos));
                } else {
                    c.log.push(Ev5::PlaySound(id, 0x2012, c.position));
                }
                c.log.push(Ev5::ExtraStoreHandle);
            }
        }
    } else {
        match c.base_type {
            13 | 21 | 23 | 28 | 30 | 34 | 35 => {
                if c.handle_valid {
                    c.log.push(Ev5::HandleFade(1000));
                    c.log.push(Ev5::ExtraClearType(0x4f));
                }
            }
            _ => {}
        }
        if c.base_type == 21 && c.sound80.is_some() && !c.global_flag2 && !c.game_flag {
            c.log.push(Ev5::EnableLinked(false));
        }
    }
    if c.has_3d {
        c.log.push(Ev5::ApplyEnable(enable));
    }
}

// ================= update_activate_lines =================

pub struct ActCtx {
    pub scene_present: bool,
    pub root_present: bool,
    pub find_present: bool,
    pub container_present: bool,
    pub links: Vec<V3>,
    pub this_pos: V3,
    pub start_vec: V3,
    pub flat: bool,
    pub mat: [[f32; 3]; 3],
    pub inv_mat: [[f32; 3]; 3],
    pub inv_ok: bool,
    pub base_value: f32,
    pub form_type: u8,
    pub scale1d4: f32,
    pub scale13c: f32,
    pub log: Vec<Ev5>,
}

pub fn update_activate_lines(c: &mut ActCtx, enable: bool) {
    if !c.scene_present || !c.root_present {
        return;
    }
    let mut changed = false;
    let mut container = c.find_present && c.container_present;
    if container {
        c.log.push(Ev5::ClearChildren);
        if !enable {
            c.log.push(Ev5::DetachContainer);
            container = false;
        }
    }
    if enable {
        let scale = {
            let mut r = c.base_value;
            match c.form_type {
                0x2a => r *= c.scale1d4,
                0x2b => r *= c.scale13c,
                _ => {}
            }
            r
        };
        let inv = if c.inv_ok { c.inv_mat } else { [[0.0; 3]; 3] };
        for other in c.links.clone() {
            let delta0 = (
                other.0 - c.this_pos.0,
                other.1 - c.this_pos.1,
                other.2 - c.this_pos.2,
            );
            let d = rot_mul(&inv, delta0);
            let f = 1.0f32 / scale;
            let delta = (d.0 * f, d.1 * f, d.2 * f);
            if !container {
                c.log.push(Ev5::BuildLine(delta));
                c.log.push(Ev5::CreateContainer);
                container = true;
            } else {
                c.log.push(Ev5::BuildLine(delta));
            }
            c.log.push(Ev5::AttachBuilt);
            changed = true;
        }
    }
    if changed {
        c.log.push(Ev5::RootRefresh);
        c.log.push(Ev5::RootUpdate);
    }
}
