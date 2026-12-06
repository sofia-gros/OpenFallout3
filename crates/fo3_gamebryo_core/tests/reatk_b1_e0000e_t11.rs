// Tests derived from canon traces BEFORE implementation.
// m11: create_body_from_package (0x004f8140)
use fo3_gamebryo_core::reatk_b1_e0000e::m11::*;

fn base() -> PkgCtx {
    PkgCtx {
        package_present: true,
        pkg_type: 1,
        pkg_size: (10.0, 20.0, 30.0),
        cell_present: true,
        world_present: true,
        conversion: 0.5,
        const_y: 42.0,
        shape_payload: 0x77,
        layer_present: false,
        layer_val: 0,
        pos: (100.0, 200.0, 300.0),
        src_quat: (1.0, 2.0, 3.0, 4.0),
        node_scale: 9.0,
        quality: 0,
        motion_flags: 0,
        filter_val: 0,
        log: Vec::new(),
    }
}

#[test]
fn pkg_no_world_returns() {
    let mut c = base();
    c.world_present = false;
    create_body_from_package(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn pkg_no_package_returns() {
    let mut c = base();
    c.package_present = false;
    create_body_from_package(&mut c);
    assert!(c.log.is_empty());
}

#[test]
fn pkg_type1_box() {
    let mut c = base();
    create_body_from_package(&mut c);
    // converted size = size * 0.5 = (5,10,15); filter = 0x30000 | 3 (default layer)
    // translation = pos*0.5 = (50,100,150); rotation = (src.y, src.z, src.w, src.x) = (2,3,4,1)
    assert_eq!(
        c.log,
        vec![
            Ev11::ApplyScale1,
            Ev11::NodeUpdate,
            Ev11::ComputeBounds,
            Ev11::CreateBoxShape((5.0, 10.0, 15.0)),
            Ev11::SetFilter(0x30003),
            Ev11::CreateMotion,
            Ev11::NodeAddMotion,
            Ev11::CreateBody,
            Ev11::BodySetTranslation((50.0, 100.0, 150.0)),
            Ev11::BodySetRotation((2.0, 3.0, 4.0, 1.0)),
            Ev11::BodyAttachNode,
            Ev11::BodySetWorld,
            Ev11::CreateController,
            Ev11::ControllerAttach,
        ]
    );
    assert_eq!(c.node_scale, 1.0);
    assert_eq!(c.quality, 7);
    assert_eq!(c.motion_flags, 2);
    assert_eq!(c.filter_val, 0x30003);
}

#[test]
fn pkg_type3_uses_const_y() {
    let mut c = base();
    c.pkg_type = 3;
    create_body_from_package(&mut c);
    assert!(c.log.contains(&Ev11::CreateBoxShape((5.0, 42.0, 15.0))));
}

#[test]
fn pkg_type2_sphere() {
    let mut c = base();
    c.pkg_type = 2;
    create_body_from_package(&mut c);
    assert!(c.log.contains(&Ev11::CreateSphereShape(5.0)));
}

#[test]
fn pkg_layer_from_holder() {
    let mut c = base();
    c.layer_present = true;
    c.layer_val = 0x16;
    create_body_from_package(&mut c);
    assert!(c.log.contains(&Ev11::SetFilter(0x30016)));
}

#[test]
fn pkg_unknown_type_no_shape() {
    let mut c = base();
    c.pkg_type = 9;
    create_body_from_package(&mut c);
    assert!(!c.log.iter().any(|e| matches!(e, Ev11::CreateBoxShape(_))));
    assert!(c.log.contains(&Ev11::CreateBody));
}
