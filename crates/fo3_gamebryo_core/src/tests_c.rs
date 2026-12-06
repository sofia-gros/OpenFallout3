//! Tests for band_c. Expected values derived in MAPPING.md (band C).
use crate::band_c::*;
use crate::band_c2::*;

#[derive(Default)]
struct ProxMock {
    target: RefId,
    target_world: RefId,
    actor_world: RefId,
    target_cell: RefId,
    actor_cell: RefId,
    interior_cells: Vec<RefId>,
    location: bool,
    location_check: Option<bool>,
    location_radius: i32,
    fallback_calls: u32,
    ref_radius: Option<i32>,
    setting: i32,
    actor_pos: Point3,
    target_pos: Point3,
}
impl ProximitySeams for ProxMock {
    fn target_of(&mut self, _a: RefId) -> RefId {
        self.target
    }
    fn world_of(&mut self, _r: RefId) -> RefId {
        self.target_world
    }
    fn actor_world(&mut self, _a: RefId) -> RefId {
        self.actor_world
    }
    fn cell_of(&mut self, _r: RefId) -> RefId {
        self.target_cell
    }
    fn actor_cell(&mut self, _a: RefId) -> RefId {
        self.actor_cell
    }
    fn cell_interior(&mut self, c: RefId) -> bool {
        self.interior_cells.contains(&c)
    }
    fn has_location(&mut self) -> bool {
        self.location
    }
    fn location_check(&mut self, _a: RefId, _t: RefId) -> Option<bool> {
        self.location_check
    }
    fn location_radius(&mut self) -> i32 {
        self.location_radius
    }
    fn radius_fallback_call(&mut self) {
        self.fallback_calls += 1;
    }
    fn location_ref_radius(&mut self, _a: RefId) -> Option<i32> {
        self.ref_radius
    }
    fn default_radius_setting(&mut self) -> i32 {
        self.setting
    }
    fn package_position(&mut self, _a: RefId) -> Point3 {
        self.actor_pos
    }
    fn position_of(&mut self, _r: RefId) -> Point3 {
        self.target_pos
    }
}

fn prox_base() -> ProxMock {
    ProxMock {
        target: 5,
        target_world: 1,
        actor_world: 1,
        actor_pos: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        target_pos: Point3 {
            x: 3.0,
            y: 4.0,
            z: 99.0,
        },
        ..Default::default()
    }
}

#[test]
fn prox_no_target() {
    let mut m = prox_base();
    m.target = 0;
    assert!(!package_proximity(1, 5.0, &mut m));
}

#[test]
fn prox_worlds_differ() {
    let mut m = prox_base();
    m.actor_world = 2;
    assert!(!package_proximity(1, 5.0, &mut m));
}

#[test]
fn prox_dist_exact() {
    let mut m = prox_base();
    assert!(package_proximity(1, 5.0, &mut m));
}

#[test]
fn prox_dist_radius_4_9() {
    let mut m = prox_base();
    assert!(!package_proximity(1, 4.9, &mut m));
}

#[test]
fn prox_interior_same_cell() {
    let mut m = prox_base();
    m.actor_cell = 7;
    m.target_cell = 7;
    m.interior_cells = vec![7];
    assert!(package_proximity(1, 5.0, &mut m));
}

#[test]
fn prox_interior_actor_target_exterior() {
    let mut m = prox_base();
    m.actor_cell = 7;
    m.target_cell = 8;
    m.interior_cells = vec![7];
    assert!(!package_proximity(1, 5.0, &mut m));
}

#[test]
fn prox_location_check_overrides() {
    let mut m = prox_base();
    m.location = true;
    m.location_check = Some(false);
    assert!(!package_proximity(1, 5.0, &mut m));
}

#[test]
fn prox_negative_radius_setting_fallback() {
    let mut m = prox_base();
    m.location = true;
    m.location_radius = 0;
    m.ref_radius = None;
    m.setting = 100;
    assert!(package_proximity(1, -1.0, &mut m));
    assert_eq!(m.fallback_calls, 1);
}

#[test]
fn prox_negative_radius_location_radius() {
    let mut m = prox_base();
    m.location = true;
    m.location_radius = 30;
    assert!(package_proximity(1, -1.0, &mut m));
    assert_eq!(m.fallback_calls, 0);
}

// ---- range check ----
#[derive(Default)]
struct RangeMock {
    resolve_result: RefId,
    resolve_calls: u32,
    actors: Vec<RefId>,
    positions: Vec<(RefId, Point3)>,
    alt: Vec<RefId>,
    alt_pos: Point3,
    worlds: Vec<(RefId, RefId)>,
    cells: Vec<(RefId, RefId)>,
    interior_cells: Vec<RefId>,
    base_radius: f32,
    parents: Vec<(RefId, RefId)>,
    aux: Option<Point3>,
    parent_flag28: bool,
    flag7210: Vec<RefId>,
    base_types: Vec<(RefId, u8)>,
    base_ids: Vec<(RefId, RefId)>,
    special_a: RefId,
    special_b: RefId,
    player: RefId,
    kinds: Vec<(RefId, i32)>,
    radius_values: Vec<(RefId, f32)>,
    in_range_result: bool,
    in_range_args: Vec<(Point3, f32, bool)>,
    magnitude_value: f32,
    current_actor: RefId,
    report_check: bool,
    reports: Vec<(i32, f32)>,
}
impl RangeMock {
    fn lookup<T: Copy>(list: &[(RefId, T)], key: RefId, default: T) -> T {
        list.iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
            .unwrap_or(default)
    }
}
impl RangeSeams for RangeMock {
    fn resolve(&mut self, _s: RefId) -> RefId {
        self.resolve_calls += 1;
        self.resolve_result
    }
    fn is_actor(&mut self, r: RefId) -> bool {
        self.actors.contains(&r)
    }
    fn position_of(&mut self, r: RefId) -> Point3 {
        Self::lookup(&self.positions, r, Point3::default())
    }
    fn has_alt_position(&mut self, r: RefId) -> bool {
        self.alt.contains(&r)
    }
    fn alt_position(&mut self, _r: RefId) -> Point3 {
        self.alt_pos
    }
    fn world_of(&mut self, r: RefId) -> RefId {
        Self::lookup(&self.worlds, r, 0)
    }
    fn cell_of(&mut self, r: RefId) -> RefId {
        Self::lookup(&self.cells, r, 0)
    }
    fn cell_interior(&mut self, c: RefId) -> bool {
        self.interior_cells.contains(&c)
    }
    fn base_radius(&mut self, _s: RefId) -> f32 {
        self.base_radius
    }
    fn parent_of(&mut self, r: RefId) -> RefId {
        Self::lookup(&self.parents, r, 0)
    }
    fn parent_aux_position(&mut self, _p: RefId) -> Option<Point3> {
        self.aux
    }
    fn parent_flag28(&mut self, _p: RefId) -> bool {
        self.parent_flag28
    }
    fn target_flag7210(&mut self, r: RefId) -> bool {
        self.flag7210.contains(&r)
    }
    fn base_type(&mut self, r: RefId) -> Option<u8> {
        self.base_types
            .iter()
            .find(|(k, _)| *k == r)
            .map(|(_, v)| *v)
    }
    fn base_id(&mut self, r: RefId) -> RefId {
        Self::lookup(&self.base_ids, r, 0)
    }
    fn special_base_a(&mut self) -> RefId {
        self.special_a
    }
    fn special_base_b(&mut self) -> RefId {
        self.special_b
    }
    fn player_global(&mut self) -> RefId {
        self.player
    }
    fn kind_of(&mut self, r: RefId) -> i32 {
        Self::lookup(&self.kinds, r, 0)
    }
    fn radius_value(&mut self, r: RefId) -> f32 {
        Self::lookup(&self.radius_values, r, 0.0)
    }
    fn in_range(&mut self, _s: RefId, pos: &Point3, radius: f32, flag: bool) -> bool {
        self.in_range_args.push((*pos, radius, flag));
        self.in_range_result
    }
    fn magnitude(&mut self, _p: &Point3) -> f32 {
        self.magnitude_value
    }
    fn current_actor(&mut self) -> RefId {
        self.current_actor
    }
    fn distance_report_check(&mut self, _d: f64) -> bool {
        self.report_check
    }
    fn distance_report(&mut self, radius: i32, distance: f32) {
        self.reports.push((radius, distance));
    }
}

fn range_base() -> RangeMock {
    RangeMock {
        resolve_result: 5,
        base_radius: 100.0,
        in_range_result: true,
        positions: vec![
            (
                5,
                Point3 {
                    x: 3.0,
                    y: 4.0,
                    z: 0.0,
                },
            ),
            (1, Point3::default()),
        ],
        worlds: vec![(5, 1), (1, 1)],
        special_a: 900,
        special_b: 901,
        ..Default::default()
    }
}

#[test]
fn range_source_absent() {
    let mut m = range_base();
    assert!(!range_check(0, 0, &mut m));
}

#[test]
fn range_resolve_absent() {
    let mut m = range_base();
    m.resolve_result = 0;
    assert!(!range_check(1, 0, &mut m));
}

#[test]
fn range_plain_radius_plus_extra() {
    let mut m = range_base();
    assert!(range_check(1, 5, &mut m));
    assert_eq!(m.resolve_calls, 2);
    assert_eq!(m.in_range_args.len(), 1);
    assert_eq!(m.in_range_args[0].1, 105.0);
    assert!(m.in_range_args[0].2);
}

#[test]
fn range_base_type_30() {
    let mut m = range_base();
    m.base_types = vec![(5, 0x30)];
    range_check(1, 5, &mut m);
    assert_eq!(m.in_range_args[0].1, 15.0);
    assert!(!m.in_range_args[0].2);
}

#[test]
fn range_kind9_radius90() {
    let mut m = range_base();
    m.base_radius = 15.0;
    m.actors = vec![5];
    m.kinds = vec![(5, 9)];
    m.player = 77;
    range_check(1, 0, &mut m);
    assert_eq!(m.in_range_args[0].1, 90.0);
}

#[test]
fn range_source_kind4_radius200() {
    let mut m = range_base();
    m.base_radius = 15.0;
    m.actors = vec![5];
    m.kinds = vec![(5, 5), (1, 4)];
    m.player = 77;
    range_check(1, 0, &mut m);
    assert_eq!(m.in_range_args[0].1, 200.0);
}

#[test]
fn range_radius_from_target() {
    let mut m = range_base();
    m.base_radius = 15.0;
    m.actors = vec![5];
    m.kinds = vec![(5, 5), (1, 1)];
    m.radius_values = vec![(5, 30.7)];
    m.player = 77;
    range_check(1, 0, &mut m);
    assert_eq!(m.in_range_args[0].1, 50.0);
}

#[test]
fn range_special_base() {
    let mut m = range_base();
    m.base_ids = vec![(5, 42)];
    m.special_a = 42;
    range_check(1, 0, &mut m);
    assert_eq!(m.in_range_args[0].1, 20.0);
    assert!(!m.in_range_args[0].2);
}

#[test]
fn range_parent_branch_kind4() {
    let mut m = range_base();
    m.flag7210 = vec![5];
    m.parents = vec![(1, 9)];
    m.aux = Some(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    m.actors = vec![1];
    m.kinds = vec![(1, 4)];
    m.magnitude_value = 50.0;
    m.in_range_result = false;
    assert!(range_check(1, 0, &mut m));
    assert_eq!(m.in_range_args[0].1, 10.0);
    assert_eq!(
        m.in_range_args[0].0,
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0
        }
    );
}

#[test]
fn range_parent_flag28_keeps_pos() {
    let mut m = range_base();
    m.flag7210 = vec![5];
    m.parents = vec![(1, 9)];
    m.aux = Some(Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    });
    m.parent_flag28 = true;
    range_check(1, 0, &mut m);
    assert_eq!(m.in_range_args[0].1, 10.0);
    assert_eq!(
        m.in_range_args[0].0,
        Point3 {
            x: 3.0,
            y: 4.0,
            z: 0.0
        }
    );
}

#[test]
fn range_distance_report() {
    let mut m = range_base();
    m.actors = vec![1];
    m.current_actor = 1;
    m.report_check = true;
    range_check(1, 5, &mut m);
    assert_eq!(m.reports, [(105, 5.0)]);
}

#[test]
fn range_incompatible_cells() {
    let mut m = range_base();
    m.cells = vec![(1, 7), (5, 8)];
    m.interior_cells = vec![7];
    // target cell 8 exterior -> nulled; source interior -> not exterior,
    // source cell 7 != 0 -> incompatible
    assert!(!range_check(1, 0, &mut m));
}

// ---- action range ----
#[derive(Default)]
struct ActionMock {
    actors: Vec<RefId>,
    kinds: Vec<(RefId, i32)>,
    special: Vec<RefId>,
    has_mode: bool,
    mode_kind: i32,
    mode_radius: u32,
    mode_location_check: Option<bool>,
    actor_world: RefId,
    mapped: RefId,
    world: RefId,
    cell: RefId,
    interior_cells: Vec<RefId>,
    amounts: Vec<i32>,
    amount_calls: u32,
    pkg_pos: Point3,
    positions: Vec<(RefId, Point3)>,
    target: RefId,
    flag7210: Vec<RefId>,
    forms: Vec<(RefId, RefId)>,
    special_a: RefId,
    special_b: RefId,
    form_types: Vec<(RefId, u8)>,
    radius_values: Vec<(RefId, f32)>,
    secondary: RefId,
    other_pos: Option<Point3>,
    secondary_flag28: bool,
    apply_result: bool,
    apply_args: Vec<(f32, bool)>,
    magnitude_value: f32,
    default_amount: i32,
    bonus: f32,
}
impl ActionMock {
    fn lookup<T: Copy>(list: &[(RefId, T)], key: RefId, default: T) -> T {
        list.iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
            .unwrap_or(default)
    }
}
impl ActionSeams for ActionMock {
    fn is_actor(&mut self, r: RefId) -> bool {
        self.actors.contains(&r)
    }
    fn actor_kind(&mut self, r: RefId) -> i32 {
        Self::lookup(&self.kinds, r, 0)
    }
    fn is_special(&mut self, r: RefId) -> bool {
        self.special.contains(&r)
    }
    fn mode_kind(&mut self) -> i32 {
        self.mode_kind
    }
    fn mode_radius(&mut self) -> u32 {
        self.mode_radius
    }
    fn mode_location_check(&mut self, _o: RefId) -> Option<bool> {
        self.mode_location_check
    }
    fn has_mode(&mut self) -> bool {
        self.has_mode
    }
    fn actor_world(&mut self, _o: RefId) -> RefId {
        self.actor_world
    }
    fn mapped_cell(&mut self, _o: RefId) -> RefId {
        self.mapped
    }
    fn world_of(&mut self, _r: RefId) -> RefId {
        self.world
    }
    fn cell_of(&mut self, _r: RefId) -> RefId {
        self.cell
    }
    fn cell_interior(&mut self, c: RefId) -> bool {
        self.interior_cells.contains(&c)
    }
    fn base_amount(&mut self, _o: RefId) -> i32 {
        self.amount_calls += 1;
        self.amounts[0]
    }
    fn package_position(&mut self, _a: RefId) -> Point3 {
        self.pkg_pos
    }
    fn position_of(&mut self, r: RefId) -> Point3 {
        Self::lookup(&self.positions, r, Point3::default())
    }
    fn target_of(&mut self, _o: RefId) -> RefId {
        self.target
    }
    fn target_flag7210(&mut self, r: RefId) -> bool {
        self.flag7210.contains(&r)
    }
    fn target_form(&mut self, r: RefId) -> RefId {
        Self::lookup(&self.forms, r, 0)
    }
    fn special_form_a(&mut self) -> RefId {
        self.special_a
    }
    fn special_form_b(&mut self) -> RefId {
        self.special_b
    }
    fn form_type_byte(&mut self, f: RefId) -> u8 {
        Self::lookup(&self.form_types, f, 0)
    }
    fn radius_value(&mut self, r: RefId) -> f32 {
        Self::lookup(&self.radius_values, r, 0.0)
    }
    fn secondary_of(&mut self, _o: RefId) -> RefId {
        self.secondary
    }
    fn secondary_other_position(&mut self, _s: RefId) -> Option<Point3> {
        self.other_pos
    }
    fn secondary_flag28(&mut self, _s: RefId) -> bool {
        self.secondary_flag28
    }
    fn apply_range(&mut self, _o: RefId, _p: &Point3, amount: f32, flag: bool) -> bool {
        self.apply_args.push((amount, flag));
        self.apply_result
    }
    fn magnitude(&mut self, _p: &Point3) -> f32 {
        self.magnitude_value
    }
    fn default_amount(&mut self) -> i32 {
        self.default_amount
    }
    fn bonus_constant(&mut self) -> f32 {
        self.bonus
    }
}

fn action_base() -> ActionMock {
    ActionMock {
        actor_world: 1,
        world: 1,
        amounts: vec![5],
        apply_result: true,
        special_a: 900,
        special_b: 901,
        ..Default::default()
    }
}

#[test]
fn action_object_absent() {
    let mut m = action_base();
    assert!(!action_range(0, false, -1.0, false, &mut m));
}

#[test]
fn action_mode3_early_true() {
    let mut m = action_base();
    m.has_mode = true;
    m.mode_kind = 3;
    assert!(action_range(9, false, -1.0, false, &mut m));
    assert!(m.apply_args.is_empty());
}

#[test]
fn action_cell_mismatch() {
    let mut m = action_base();
    m.cell = 7;
    m.mapped = 8;
    m.interior_cells = vec![7, 8];
    assert!(!action_range(9, false, -1.0, false, &mut m));
}

#[test]
fn action_mode1_cells_equal_early() {
    let mut m = action_base();
    m.has_mode = true;
    m.mode_kind = 1;
    m.mode_radius = 5;
    m.cell = 7;
    m.mapped = 7;
    m.interior_cells = vec![7];
    assert!(action_range(9, false, -1.0, false, &mut m));
}

#[test]
fn action_location_check_returns() {
    let mut m = action_base();
    m.has_mode = true;
    m.mode_kind = 0;
    m.mode_radius = 0;
    m.mode_location_check = Some(false);
    assert!(!action_range(9, false, -1.0, false, &mut m));
}

#[test]
fn action_custom_radius_amount() {
    let mut m = action_base();
    assert!(action_range(9, false, 10.9, false, &mut m));
    assert_eq!(m.apply_args, [(15.0, true)]);
    assert_eq!(m.amount_calls, 2);
}

#[test]
fn action_special_form_amount20() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_kind = 0;
    m.mode_radius = 5;
    m.target = 3;
    m.forms = vec![(3, 42)];
    m.special_a = 42;
    assert!(action_range(9, false, -1.0, false, &mut m));
    assert_eq!(m.apply_args, [(20.0, false)]);
}

#[test]
fn action_target_actor_kind9() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_radius = 5;
    m.target = 3;
    m.actors = vec![3];
    m.kinds = vec![(3, 9)];
    action_range(9, false, -1.0, false, &mut m);
    assert_eq!(m.apply_args, [(90.0, false)]);
}

#[test]
fn action_target_actor_radius() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_radius = 5;
    m.target = 3;
    m.actors = vec![3];
    m.kinds = vec![(3, 5)];
    m.radius_values = vec![(3, 30.7)];
    action_range(9, false, -1.0, false, &mut m);
    assert_eq!(m.apply_args, [(50.0, true)]);
}

#[test]
fn action_nonactor_bonus_zeroed_type21() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_radius = 5;
    m.target = 3;
    m.forms = vec![(3, 8)];
    m.form_types = vec![(8, 21)];
    m.radius_values = vec![(3, 30.2)];
    m.bonus = 7.5;
    action_range(9, false, -1.0, false, &mut m);
    assert_eq!(m.apply_args, [(30.0, true)]);
}

#[test]
fn action_nonactor_bonus_kept() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_radius = 5;
    m.target = 3;
    m.forms = vec![(3, 8)];
    m.form_types = vec![(8, 1)];
    m.radius_values = vec![(3, 30.2)];
    m.bonus = 7.5;
    action_range(9, false, -1.0, false, &mut m);
    assert_eq!(m.apply_args, [(37.0, true)]);
}

#[test]
fn action_no_target_mode3_amount10() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_kind = 3;
    m.mode_radius = 5;
    m.special = vec![9]; // avoid the early mode-3 return
    action_range(9, false, -1.0, false, &mut m);
    assert_eq!(m.apply_args, [(10.0, false)]);
}

#[test]
fn action_default_amount() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.default_amount = 77;
    action_range(9, false, -1.0, false, &mut m);
    assert_eq!(m.apply_args, [(77.0, true)]);
}

#[test]
fn action_process_branch_type9() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_radius = 5;
    m.target = 3;
    m.forms = vec![(3, 8)];
    m.radius_values = vec![(3, 0.0)];
    m.bonus = 0.0;
    m.default_amount = 0;
    // amount becomes 0 from non-actor branch (0 + 0), then default 0
    m.flag7210 = vec![3];
    m.secondary = 4;
    m.other_pos = Some(Point3::default());
    m.actors = vec![9];
    m.kinds = vec![(9, 9)];
    assert!(action_range(9, false, -1.0, true, &mut m));
    assert!(m.apply_args.is_empty());
}

#[test]
fn action_process_branch_mag_fail() {
    let mut m = action_base();
    m.amounts = vec![0];
    m.has_mode = true;
    m.mode_radius = 5;
    m.target = 3;
    m.forms = vec![(3, 8)];
    m.bonus = 0.0;
    m.default_amount = 0;
    m.flag7210 = vec![3];
    m.secondary = 4;
    m.other_pos = Some(Point3::default());
    m.actors = vec![9];
    m.kinds = vec![(9, 4)];
    m.magnitude_value = 150.0;
    assert!(!action_range(9, false, -1.0, true, &mut m));
    assert!(m.apply_args.is_empty());
}
