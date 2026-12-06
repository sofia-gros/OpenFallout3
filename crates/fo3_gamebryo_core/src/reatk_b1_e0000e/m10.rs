// m10: create_water_body (0x004fa540), reset_sequences_v2 (0x004e9c50)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev10 {
    ReadLow,
    ReadHigh,
    CreateBoxShape((f32, f32, f32), f32),
    CreateFilter,
    CreateList,
    CreateBody((f32, f32, f32), (f32, f32, f32, f32), i32, u8),
    CreateWrapper,
    CreateExtra,
    NodeAddExtra,
    WrapperAttach,
    BodyAttachNode,
    BodySetFlag(i32),
    InsertBody,
    ErrorNoColl(u32),
    ErrorNoShape(u32),
    // reset_sequences_v2
    ResetModel,
    PostReset,
    MgrUpdate0,
    ManagerActive(bool),
    MgrActivateIdle,
    IdleSetOffset,
    MgrActivateSpecial,
    SpecialSetOffset,
    MgrActivateFirst,
    FirstSetOffset,
    ObjUpdate(f32),
}

// ================= create_water_body =================

pub struct WaterCtx {
    pub cell_present: bool,
    pub world_present: bool,
    pub is_box: bool,
    pub cell_x: i32,
    pub cell_y: i32,
    pub cell_height: f32,
    pub radius_const: f32,
    pub extra_present: bool,
    pub extra_bits: u32,
    pub coll_present: bool,
    pub shape_present: bool,
    pub shape_type: i32,
    pub quat: (f32, f32, f32, f32),
    pub ref_pos: (f32, f32, f32),
    pub ref_id: u32,
    pub log: Vec<Ev10>,
}

const TO_PHYS: f32 = 0.14287673;

fn to_phys(p: (f32, f32, f32)) -> (f32, f32, f32) {
    (p.0 * TO_PHYS, p.1 * TO_PHYS, p.2 * TO_PHYS)
}

fn finish_body(c: &mut WaterCtx, set_flag: bool) {
    c.log.push(Ev10::CreateWrapper);
    if !c.extra_present {
        c.log.push(Ev10::CreateExtra);
        c.log.push(Ev10::NodeAddExtra);
    }
    c.extra_bits |= 2;
    c.log.push(Ev10::WrapperAttach);
    c.log.push(Ev10::BodyAttachNode);
    if set_flag {
        c.log.push(Ev10::BodySetFlag(1));
    }
    c.log.push(Ev10::InsertBody);
}

pub fn create_water_body(c: &mut WaterCtx) {
    if !c.cell_present || !c.world_present {
        return;
    }
    if c.is_box {
        c.log.push(Ev10::ReadLow);
        c.log.push(Ev10::ReadHigh);
        let box_size = to_phys((2048.0, 2048.0, 500.0));
        c.log.push(Ev10::CreateBoxShape(box_size, c.radius_const));
        c.log.push(Ev10::CreateFilter);
        c.log.push(Ev10::CreateList);
        let centre = (
            ((c.cell_x << 12) + 0x800) as f32,
            ((c.cell_y << 12) + 0x800) as f32,
            c.cell_height - 500.0,
        );
        c.log.push(Ev10::CreateBody(to_phys(centre), (0.0, 0.0, 0.0, 1.0), 0x5000b, 7));
        finish_body(c, true);
    } else {
        if !c.coll_present {
            c.log.push(Ev10::ErrorNoColl(c.ref_id));
            return;
        }
        if !c.shape_present {
            c.log.push(Ev10::ErrorNoShape(c.ref_id));
            return;
        }
        if c.shape_type == 0x1a {
            return;
        }
        c.log.push(Ev10::CreateFilter);
        c.log.push(Ev10::CreateList);
        c.log.push(Ev10::CreateBody(to_phys(c.ref_pos), c.quat, 0x5000b, 7));
        finish_body(c, false);
    }
}

// ================= reset_sequences_v2 =================

#[derive(Clone, Copy)]
pub struct SeqS {
    pub state: i32,
    pub last_scaled: f32,
}

pub struct Seq2Ctx {
    pub has_3d: bool,
    pub extra_name_matches: bool,
    pub has_controllers: bool,
    pub manager_found: bool,
    pub named_seq_found: bool,
    pub named_seq_state: i32,
    pub ni_flag: bool,
    pub idle: Option<SeqS>,
    pub special: Option<SeqS>,
    pub first: Option<SeqS>,
    pub manager2_found: bool,
    pub mgr_flags: u16,
    pub log: Vec<Ev10>,
}

fn set_active2(c: &mut Seq2Ctx, b: bool) {
    if b {
        c.mgr_flags |= 8;
    } else {
        c.mgr_flags &= !8u16;
    }
    c.log.push(Ev10::ManagerActive(b));
}

pub fn reset_sequences_v2(c: &mut Seq2Ctx) {
    if c.has_3d {
        let mut reset = false;
        if c.extra_name_matches {
            reset = true;
        }
        if !reset && c.has_controllers && c.manager_found {
            if c.named_seq_found && c.named_seq_state != 0 {
                reset = true;
            }
        }
        if !reset && c.ni_flag {
            reset = true;
        }
        if reset {
            c.log.push(Ev10::ResetModel);
            c.log.push(Ev10::PostReset);
        }
    }
    if c.has_3d {
        if c.has_controllers && c.manager_found {
            c.log.push(Ev10::MgrUpdate0);
            if c.idle.is_some() || c.special.is_some() {
                set_active2(c, true);
                if let Some(idle) = c.idle {
                    if idle.state == 0 {
                        c.log.push(Ev10::MgrActivateIdle);
                    }
                    c.log.push(Ev10::IdleSetOffset);
                    c.log.push(Ev10::ObjUpdate(idle.last_scaled));
                }
                if let Some(sp) = c.special {
                    if sp.state == 0 {
                        c.log.push(Ev10::MgrActivateSpecial);
                    }
                    c.log.push(Ev10::SpecialSetOffset);
                    c.log.push(Ev10::ObjUpdate(sp.last_scaled));
                }
            } else {
                set_active2(c, true);
                if let Some(first) = c.first {
                    c.log.push(Ev10::MgrActivateFirst);
                    c.log.push(Ev10::FirstSetOffset);
                    c.log.push(Ev10::ObjUpdate(first.last_scaled));
                }
                c.log.push(Ev10::MgrUpdate0);
                set_active2(c, false);
            }
        }
        if c.manager2_found {
            c.log.push(Ev10::MgrUpdate0);
        }
    }
}
