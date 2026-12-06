use crate::band_c::*;
use crate::common::Vec4;

#[test]
fn save_native() {
    let mut o = SaveOwner94d280::default();
    o.frame = [1, 2, 3, 4, 5, 6, 7, 8];
    save_owner_94d280(&mut o, 1);
    assert_eq!(o.written, vec![[1, 2, 3, 4], [5, 6, 7, 8]]);
    assert_eq!(o.frame, [1, 2, 3, 4, 5, 6, 7, 8]);
    assert_eq!(o.log, vec!["save_binary_base"]);
}

#[test]
fn save_foreign() {
    let mut o = SaveOwner94d280::default();
    o.frame = [0x01020304, 0xA0B0C0D0, 0, 1, 2, 3, 4, 5];
    save_owner_94d280(&mut o, 0);
    assert_eq!(o.written[0], [0x04030201, 0xD0C0B0A0, 0, 0x01000000]);
    assert_eq!(o.written[1], [0x02000000, 0x03000000, 0x04000000, 0x05000000]);
    assert_eq!(o.frame, [0x01020304, 0xA0B0C0D0, 0, 1, 2, 3, 4, 5]);
}

#[test]
fn shader_linked() {
    let mut s = Shader951970::default();
    s.has_link = true;
    s.link_inner_target = Some(7);
    apply_shader_951970(&mut s);
    assert_eq!(s.target_set, Some(Some(7)));
    assert_eq!(s.prepare_calls, 2);
    assert_eq!(
        s.log,
        vec!["set_target", "get_block", "prepare", "base_apply", "prepare"]
    );
}

#[test]
fn shader_unlinked() {
    let mut s = Shader951970::default();
    apply_shader_951970(&mut s);
    assert_eq!(s.target_set, Some(None));
    assert_eq!(s.prepare_calls, 2);
}

#[test]
fn rigid_save() {
    let mut b = RigidBody94ffc0::default();
    b.entity_mass = 2.5;
    b.entity_value = Vec4::new(1.0, 2.0, 3.0, 4.0);
    b.linked = 9;
    save_rigid_body_94ffc0(&mut b);
    assert_eq!(b.written_mass, Some(2.5));
    assert_eq!(b.written_value, Some(Vec4::new(1.0, 2.0, 3.0, 4.0)));
    assert_eq!(b.saved_link, Some(9));
    assert_eq!(b.log, vec!["lock", "save_base", "save_link", "unlock"]);
}

fn load_input(version: u32) -> LoadInput949df0 {
    LoadInput949df0 {
        ta: (
            [
                Vec4::new(3.0, 0.0, 0.0, 0.0),
                Vec4::new(0.0, 4.0, 0.0, 0.0),
                Vec4::new(0.0, 0.0, 1.0, 0.0),
            ],
            Vec4::new(0.0, 0.0, 0.0, 0.0),
        ),
        tb: (
            [
                Vec4::new(0.0, 0.0, 5.0, 0.0),
                Vec4::new(2.0, 0.0, 0.0, 0.0),
                Vec4::new(0.0, 1.0, 0.0, 0.0),
            ],
            Vec4::new(0.0, 0.0, 0.0, 0.0),
        ),
        ints: [1, 2, 3, 4, 5],
        f_f8: 0.0,
        version,
        ref_obj: None,
        c_a2: 0,
    }
}

#[test]
fn load_old_version() {
    let mut o = LoadObj949df0::default();
    let input = load_input(0x1d);
    let r = load_object_949df0(&mut o, &input);
    assert!(r.is_none());
    assert_eq!(o.f_f8, 100.0);
    assert_eq!(o.ta_cols[0], Vec4::new(1.0, 0.0, 0.0, 0.0));
    assert_eq!(o.ta_cols[1], Vec4::new(0.0, 1.0, 0.0, 0.0));
    assert_eq!(o.tb_cols[0], Vec4::new(0.0, 0.0, 1.0, 0.0));
    assert_eq!(o.tb_cols[1], Vec4::new(1.0, 0.0, 0.0, 0.0));
    assert_eq!(o.pos, 152);
    assert!(!o.log.contains(&"resolve_ref"));
}

#[test]
fn load_new_version_ref() {
    let mut o = LoadObj949df0::default();
    let mut input = load_input(0x1e);
    input.ref_obj = Some(Ref949df0 { w04: 1, w06: 1, deleted: false });
    input.c_a2 = 0xAB;
    let r = load_object_949df0(&mut o, &input).unwrap();
    assert!(r.deleted);
    assert_eq!(o.c_a2, 0xAB);
    assert_eq!(o.pos, 153);
    assert!(o.log.contains(&"resolve_ref"));
}
