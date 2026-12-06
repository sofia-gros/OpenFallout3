// m08: activate_cell (0x004e4670), create_phantom (0x004f7b70)
// Trace-faithful drafts; unidentified callees/globals are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev8 {
    ResetRefs,
    SetMode(bool),
    ControllerUpdate,
    ActivateAll,
    Cleanup,
    LockEnter,
    LockExit,
    PreEvent(usize),
    CheckEvent(usize),
    Vf240(usize),
    ProcAdd(usize),
    Vf260(usize),
    LoadRef(usize),
    AttachRef(usize),
    // create_phantom
    ApplyScale1,
    NodeUpdate,
    CreateAabb((f32, f32, f32), (f32, f32, f32), u32),
    CreateBox((f32, f32, f32)),
    CreateSphere(f32),
    CreateSimple(u32),
    PhantomSetTransform,
    CreateCollisionObj,
    NodeAddExtra,
    PhantomAttach,
    PhantomSetWorld,
}

// ================= activate_cell =================

#[derive(Clone, Copy)]
pub struct RefNode {
    pub base_special: bool,
    pub flags08: u32,
    pub vf100: bool,
    pub vf224: bool,
    pub vf1d0: bool,
    pub actor_cast: bool,
    pub base_type: u8,
    pub base_bit30: bool,
}

pub struct CellCtx {
    pub controller_present: bool,
    pub state5: bool,
    pub mgr_check: bool,
    pub settings_flag: bool,
    pub mode_flag: bool,
    pub nodes: Vec<Option<RefNode>>,
    pub state26: u8,
    pub count: i32,
    pub log: Vec<Ev8>,
}

fn process_ref(c: &mut CellCtx, i: usize, r: &RefNode, pass: i32) {
    let special = r.base_special;
    if pass == 0 && !special {
        return;
    }
    if pass == 1 && special {
        return;
    }
    c.count += 1;
    if !c.settings_flag {
        c.log.push(Ev8::PreEvent(i));
        c.log.push(Ev8::CheckEvent(i));
    }
    let disabled = (r.flags08 >> 11) & 1 == 1;
    if !disabled && (r.flags08 >> 5) & 1 == 0 {
        if r.vf100 && !c.mode_flag {
            if r.actor_cast {
                c.log.push(Ev8::Vf240(i));
                c.log.push(Ev8::ProcAdd(i));
            }
        } else if r.vf224 {
            c.log.push(Ev8::Vf260(i));
        }
        c.log.push(Ev8::LoadRef(i));
        if r.vf1d0 {
            let mut proc = true;
            if r.base_type == 0x23 && r.base_bit30 {
                proc = false;
            }
            if proc {
                c.log.push(Ev8::AttachRef(i));
            }
        }
    }
}

pub fn activate_cell(c: &mut CellCtx, arg: bool) {
    c.log.push(Ev8::ResetRefs);
    let state5 = c.state5;
    c.log.push(Ev8::SetMode(state5));
    if c.mgr_check {
        if c.controller_present {
            c.log.push(Ev8::ControllerUpdate);
        }
        c.log.push(Ev8::ActivateAll);
    } else {
        c.log.push(Ev8::LockEnter);
        let n = c.nodes.len();
        let mut node: Option<usize> = if n > 0 { Some(0) } else { None };
        let mut pass: i32 = 0;
        while pass < 2 && node.is_some() {
            let i = node.unwrap();
            let r = c.nodes[i];
            node = if i + 1 < n { Some(i + 1) } else { None };
            if node.is_none() {
                pass += 1;
                if pass < 2 {
                    node = if n > 0 { Some(0) } else { None };
                }
            }
            if let Some(rn) = r {
                process_ref(c, i, &rn, pass);
            }
        }
        c.log.push(Ev8::LockExit);
    }
    if arg {
        c.log.push(Ev8::Cleanup);
    }
    c.state26 = 6;
}

// ================= create_phantom =================

pub struct PhanCtx {
    pub prim_type: i32,
    pub bounds: (f32, f32, f32),
    pub cell_present: bool,
    pub world_present: bool,
    pub layer_present: bool,
    pub layer_val: u32,
    pub rotate_is_identity: bool,
    pub pos: (f32, f32, f32),
    pub phantom_present: bool,
    pub bsx_value: i32,
    pub log: Vec<Ev8>,
}

const NI2HK_K: f32 = 0.1428767293691635;

fn ni2hk(p: (f32, f32, f32)) -> (f32, f32, f32) {
    (p.0 * NI2HK_K, p.1 * NI2HK_K, p.2 * NI2HK_K)
}

pub fn create_phantom(c: &mut PhanCtx) {
    if !c.cell_present || !c.world_present {
        return;
    }
    c.log.push(Ev8::ApplyScale1);
    c.log.push(Ev8::NodeUpdate);
    let layer: u32 = if c.layer_present { c.layer_val } else { 0x16 };
    if layer != 0x17 && c.prim_type == 1 && c.rotate_is_identity {
        let max = ni2hk((c.bounds.0 + c.pos.0, c.bounds.1 + c.pos.1, c.bounds.2 + c.pos.2));
        let min = ni2hk((
            c.bounds.0 * -1.0 + c.pos.0,
            c.bounds.1 * -1.0 + c.pos.1,
            c.bounds.2 * -1.0 + c.pos.2,
        ));
        c.log.push(Ev8::CreateAabb(min, max, layer | 0x50000));
        c.phantom_present = true;
    } else {
        if c.prim_type == 1 {
            c.log.push(Ev8::CreateBox(ni2hk(c.bounds)));
        }
        if c.prim_type == 2 {
            c.log.push(Ev8::CreateSphere(c.bounds.0 * NI2HK_K));
        }
        c.log.push(Ev8::CreateSimple(layer | 0x50000));
        c.phantom_present = true;
        c.log.push(Ev8::PhantomSetTransform);
    }
    c.log.push(Ev8::CreateCollisionObj);
    c.bsx_value = 2;
    c.log.push(Ev8::NodeAddExtra);
    c.log.push(Ev8::PhantomAttach);
    if c.phantom_present {
        c.log.push(Ev8::PhantomSetWorld);
    }
}
