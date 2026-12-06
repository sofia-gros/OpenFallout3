// Tests derived from canon traces BEFORE implementation.
// m05: set_enabled_sound (0x004f5f00), update_activate_lines (0x004ecbe0)
use fo3_gamebryo_core::reatk_b1_e0000e::m05::*;

fn snd_base() -> SndCtx {
    SndCtx {
        base_present: true,
        base_type: 23,
        flag11: false,
        flag23: false,
        flag30: false,
        flag27: false,
        effect_present: false,
        effect_loop: None,
        sound74: Some(55),
        sound80: None,
        sound50: None,
        soundb8: None,
        base_sound_id: 99,
        pred_df30: 0,
        global_flag2: false,
        game_flag: false,
        prim_present: false,
        prim_point2: (0.0, 0.0, 0.0),
        prim_point3: (0.0, 0.0, 0.0),
        position: (10.0, 20.0, 30.0),
        rotation: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        handle_valid: false,
        has_3d: true,
        log: Vec::new(),
    }
}

#[test]
fn snd_no_base_returns_fully() {
    let mut c = snd_base();
    c.base_present = false;
    set_enabled_sound(&mut c, true);
    assert!(c.log.is_empty());
}

#[test]
fn snd_enable_type23_plays() {
    let mut c = snd_base();
    set_enabled_sound(&mut c, true);
    assert_eq!(
        c.log,
        vec![
            Ev5::PlaySound(55, 0x2012, (10.0, 20.0, 30.0)),
            Ev5::ExtraStoreHandle,
            Ev5::ApplyEnable(true),
        ]
    );
}

#[test]
fn snd_enable_flag11_skips_sound_block() {
    let mut c = snd_base();
    c.flag11 = true;
    set_enabled_sound(&mut c, true);
    assert_eq!(c.log, vec![Ev5::ApplyEnable(true)]);
}

#[test]
fn snd_enable_handle_valid_stops_first() {
    let mut c = snd_base();
    c.handle_valid = true;
    set_enabled_sound(&mut c, true);
    assert_eq!(
        c.log[..3],
        [Ev5::HandleStop, Ev5::HandleReset, Ev5::ExtraClearType(0x4f)]
    );
}

#[test]
fn snd_enable_type21_links_and_plays74() {
    let mut c = snd_base();
    c.base_type = 21;
    c.sound80 = Some(7);
    c.pred_df30 = 1;
    set_enabled_sound(&mut c, true);
    assert_eq!(
        c.log,
        vec![
            Ev5::EnableLinked(true),
            Ev5::PlaySound(55, 0x2012, (10.0, 20.0, 30.0)),
            Ev5::ExtraStoreHandle,
            Ev5::ApplyEnable(true),
        ]
    );
}

#[test]
fn snd_enable_type13_primitive_positions() {
    let mut c = snd_base();
    c.base_type = 13;
    c.prim_present = true;
    c.prim_point2 = (1.0, 2.0, 3.0);
    c.prim_point3 = (4.0, 5.0, 6.0);
    set_enabled_sound(&mut c, true);
    // soundPos: -(1,2,3) rot I -> (-1,-2,-3) -> assigned position (10,20,30)
    // altPos: (4,5,6) rot I -> + saved (10,20,30) = (14,25,36); swap y: soundPos.y=25, altPos.y=20
    assert_eq!(
        c.log,
        vec![
            Ev5::PlaySound(99, 0x10002012, (14.0, 20.0, 36.0)),
            Ev5::HandleSetPos((10.0, 25.0, 30.0)),
            Ev5::ExtraStoreHandle,
            Ev5::ApplyEnable(true),
        ]
    );
}

#[test]
fn snd_enable_type35_blocked_by_flag30() {
    let mut c = snd_base();
    c.base_type = 35;
    c.flag30 = true;
    c.effect_present = true;
    c.effect_loop = Some(3);
    set_enabled_sound(&mut c, true);
    assert_eq!(c.log, vec![Ev5::ApplyEnable(true)]);
}

#[test]
fn snd_disable_type21_fades_and_unlinks() {
    let mut c = snd_base();
    c.base_type = 21;
    c.sound80 = Some(7);
    c.handle_valid = true;
    set_enabled_sound(&mut c, false);
    assert_eq!(
        c.log,
        vec![
            Ev5::HandleFade(1000),
            Ev5::ExtraClearType(0x4f),
            Ev5::EnableLinked(false),
            Ev5::ApplyEnable(false),
        ]
    );
}

#[test]
fn snd_disable_other_type_no_fade() {
    let mut c = snd_base();
    c.base_type = 99;
    c.handle_valid = true;
    set_enabled_sound(&mut c, false);
    assert_eq!(c.log, vec![Ev5::ApplyEnable(false)]);
}

// ---------- update_activate_lines ----------
fn act_base() -> ActCtx {
    ActCtx {
        scene_present: true,
        root_present: true,
        find_present: true,
        container_present: true,
        links: vec![],
        this_pos: (0.0, 0.0, 0.0),
        start_vec: (0.0, 0.0, 0.0),
        flat: false,
        mat: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        inv_mat: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        inv_ok: true,
        base_value: 2.0,
        form_type: 0,
        scale1d4: 1.0,
        scale13c: 1.0,
        log: Vec::new(),
    }
}

#[test]
fn act_disable_clears_and_detaches() {
    let mut c = act_base();
    update_activate_lines(&mut c, false);
    assert_eq!(c.log, vec![Ev5::ClearChildren, Ev5::DetachContainer]);
}

#[test]
fn act_enable_builds_line_scaled() {
    let mut c = act_base();
    c.links = vec![(4.0, 0.0, 0.0)];
    update_activate_lines(&mut c, true);
    // delta (4,0,0) * inv I * (1/2.0) = (2,0,0); container exists -> no create
    assert_eq!(
        c.log,
        vec![
            Ev5::ClearChildren,
            Ev5::BuildLine((2.0, 0.0, 0.0)),
            Ev5::AttachBuilt,
            Ev5::RootRefresh,
            Ev5::RootUpdate,
        ]
    );
}

#[test]
fn act_enable_creates_container_when_missing() {
    let mut c = act_base();
    c.container_present = false;
    c.find_present = false;
    c.links = vec![(0.0, 4.0, 0.0), (0.0, 8.0, 0.0)];
    c.form_type = 0x2b;
    c.scale13c = 2.0; // scale = 2.0 * 2.0 = 4 -> factor 0.25
    update_activate_lines(&mut c, true);
    assert_eq!(
        c.log,
        vec![
            Ev5::BuildLine((0.0, 1.0, 0.0)),
            Ev5::CreateContainer,
            Ev5::AttachBuilt,
            Ev5::BuildLine((0.0, 2.0, 0.0)),
            Ev5::AttachBuilt,
            Ev5::RootRefresh,
            Ev5::RootUpdate,
        ]
    );
}

#[test]
fn act_no_root_nothing() {
    let mut c = act_base();
    c.root_present = false;
    update_activate_lines(&mut c, true);
    assert!(c.log.is_empty());
}

#[test]
fn act_inverse_failure_zero_matrix() {
    let mut c = act_base();
    c.inv_ok = false;
    c.links = vec![(4.0, 4.0, 4.0)];
    update_activate_lines(&mut c, true);
    // inverse falls back to zero matrix -> delta (0,0,0)
    assert!(c.log.contains(&Ev5::BuildLine((0.0, 0.0, 0.0))));
}
