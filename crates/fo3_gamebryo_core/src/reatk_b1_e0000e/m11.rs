// m11: create_body_from_package (0x004f8140)
// Trace-faithful draft; unidentified callees/globals/constants are named seams.

#[derive(Clone, PartialEq, Debug)]
pub enum Ev11 {
    ApplyScale1,
    NodeUpdate,
    ComputeBounds,
    CreateBoxShape((f32, f32, f32)),
    CreateSphereShape(f32),
    SetFilter(u32),
    CreateMotion,
    NodeAddMotion,
    CreateBody,
    BodySetTranslation((f32, f32, f32)),
    BodySetRotation((f32, f32, f32, f32)),
    BodyAttachNode,
    BodySetWorld,
    CreateController,
    ControllerAttach,
}

pub struct PkgCtx {
    pub package_present: bool,
    pub pkg_type: i32,
    pub pkg_size: (f32, f32, f32),
    pub cell_present: bool,
    pub world_present: bool,
    pub conversion: f64,
    pub const_y: f32,
    pub shape_payload: u32,
    pub layer_present: bool,
    pub layer_val: u32,
    pub pos: (f32, f32, f32),
    pub src_quat: (f32, f32, f32, f32),
    pub node_scale: f32,
    pub quality: u8,
    pub motion_flags: u32,
    pub filter_val: u32,
    pub log: Vec<Ev11>,
}

pub fn create_body_from_package(c: &mut PkgCtx) {
    if !c.cell_present || !c.world_present || !c.package_present {
        return;
    }
    c.log.push(Ev11::ApplyScale1);
    c.node_scale = 1.0f32.abs();
    c.log.push(Ev11::NodeUpdate);
    c.log.push(Ev11::ComputeBounds);
    let conv = c.conversion;
    let mut shape_filter: u32 = 0;
    match c.pkg_type {
        3 => {
            let converted = (
                (c.pkg_size.0 as f64 * conv) as f32,
                c.const_y,
                (c.pkg_size.2 as f64 * conv) as f32,
            );
            c.log.push(Ev11::CreateBoxShape(converted));
            shape_filter = c.shape_payload;
        }
        1 => {
            let converted = (
                (c.pkg_size.0 as f64 * conv) as f32,
                (c.pkg_size.1 as f64 * conv) as f32,
                (c.pkg_size.2 as f64 * conv) as f32,
            );
            c.log.push(Ev11::CreateBoxShape(converted));
            shape_filter = c.shape_payload;
        }
        2 => {
            let radius = (c.pkg_size.0 as f64 * conv) as f32;
            c.log.push(Ev11::CreateSphereShape(radius));
            shape_filter = c.shape_payload;
        }
        _ => {}
    }
    let _ = shape_filter; // stored into body info filter fields in canon
    let layer: u32 = if c.layer_present { c.layer_val } else { 3 };
    let filter: u32 = 0x30000 | layer;
    c.filter_val = filter;
    c.log.push(Ev11::SetFilter(filter));
    c.quality = 5 + 2;
    c.log.push(Ev11::CreateMotion);
    c.motion_flags |= 2;
    c.log.push(Ev11::NodeAddMotion);
    c.log.push(Ev11::CreateBody);
    let translation = (
        (c.pos.0 as f64 * conv) as f32,
        (c.pos.1 as f64 * conv) as f32,
        (c.pos.2 as f64 * conv) as f32,
    );
    let rotation = (c.src_quat.1, c.src_quat.2, c.src_quat.3, c.src_quat.0);
    c.log.push(Ev11::BodySetTranslation(translation));
    c.log.push(Ev11::BodySetRotation(rotation));
    c.log.push(Ev11::BodyAttachNode);
    c.log.push(Ev11::BodySetWorld);
    c.log.push(Ev11::CreateController);
    c.log.push(Ev11::ControllerAttach);
}
