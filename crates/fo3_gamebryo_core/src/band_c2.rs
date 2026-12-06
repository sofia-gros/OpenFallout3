//! Band C2: action range check 0x005a5bd0.

pub use crate::band_c::{Point3, RefId};

// ---- 0x005a5bd0: action range check --------------------------------------
// Trace: base amount routine called twice (assignment and the <=20
// recheck, compared UNSIGNED). The process branch dereferences `actor`
// in canon even when absent (UB; draft guards). The non-actor target
// branch dereferences the target form record (UB when absent; draft
// treats an absent form as no bonus-zeroing match).
pub trait ActionSeams {
    fn is_actor(&mut self, r: RefId) -> bool;
    fn actor_kind(&mut self, r: RefId) -> i32;
    fn is_special(&mut self, r: RefId) -> bool;
    fn mode_kind(&mut self) -> i32;
    fn mode_radius(&mut self) -> u32;
    fn mode_location_check(&mut self, object: RefId) -> Option<bool>;
    fn has_mode(&mut self) -> bool;
    fn actor_world(&mut self, object: RefId) -> RefId;
    fn mapped_cell(&mut self, object: RefId) -> RefId;
    fn world_of(&mut self, r: RefId) -> RefId;
    fn cell_of(&mut self, r: RefId) -> RefId;
    fn cell_interior(&mut self, cell: RefId) -> bool;
    fn base_amount(&mut self, object: RefId) -> i32;
    fn package_position(&mut self, actor: RefId) -> Point3;
    fn position_of(&mut self, r: RefId) -> Point3;
    fn target_of(&mut self, object: RefId) -> RefId;
    fn target_flag7210(&mut self, r: RefId) -> bool;
    fn target_form(&mut self, r: RefId) -> RefId;
    fn special_form_a(&mut self) -> RefId;
    fn special_form_b(&mut self) -> RefId;
    fn form_type_byte(&mut self, form: RefId) -> u8;
    fn radius_value(&mut self, r: RefId) -> f32;
    fn secondary_of(&mut self, object: RefId) -> RefId;
    fn secondary_other_position(&mut self, secondary: RefId) -> Option<Point3>;
    fn secondary_flag28(&mut self, secondary: RefId) -> bool;
    fn apply_range(&mut self, object: RefId, pos: &Point3, amount: f32, flag: bool) -> bool;
    fn magnitude(&mut self, p: &Point3) -> f32;
    fn default_amount(&mut self) -> i32;
    fn bonus_constant(&mut self) -> f32;
}

pub fn action_range<S: ActionSeams>(
    object: RefId,
    ignore_radius: bool,
    custom_radius: f32,
    use_process_in: bool,
    seams: &mut S,
) -> bool {
    if object == 0 {
        return false;
    }
    let mut use_process = use_process_in;
    let mut actor = 0;
    if seams.is_actor(object) {
        actor = object;
    }
    if !use_process && actor != 0 && (seams.actor_kind(actor) == 4 || seams.actor_kind(actor) == 9)
    {
        use_process = true;
    }
    let has_mode = seams.has_mode();
    if has_mode && seams.mode_kind() == 3 && !seams.is_special(object) {
        return true;
    }
    let a_world = seams.actor_world(object);
    let mut mapped = seams.mapped_cell(object);
    if mapped != 0 && !seams.cell_interior(mapped) {
        mapped = 0;
    }
    let target_world = seams.world_of(object);
    let mut object_cell = seams.cell_of(object);
    if object_cell != 0 && !seams.cell_interior(object_cell) {
        object_cell = 0;
    }
    let mut a_same = false;
    if object_cell != 0 || mapped != 0 {
        if object_cell == mapped {
            a_same = true;
            if has_mode && seams.mode_kind() == 1 {
                return true;
            }
        }
    } else if target_world == a_world {
        a_same = true;
    } // (cell/world same-space test)
    if !a_same {
        return false;
    }
    if has_mode && seams.mode_radius() == 0 {
        if let Some(res) = seams.mode_location_check(object) {
            return res;
        }
    }
    let mut amount = seams.base_amount(object);
    if ignore_radius {
        amount = 0;
    } else if custom_radius != -1.0 {
        amount += custom_radius as i32;
    }
    if amount > 0 {
        use_process = false;
    }
    let mut exact = false;
    let mut position = seams.package_position(actor);
    let mut target = 0;
    if has_mode {
        target = seams.target_of(object);
    }
    if amount == 0 && has_mode {
        if target != 0 {
            let secondary = seams.secondary_of(object);
            let form = seams.target_form(target);
            if seams.target_flag7210(target)
                && form != 0
                && secondary != 0
                && seams.secondary_other_position(secondary).is_some()
            {
                if !seams.secondary_flag28(secondary) {
                    position = seams.secondary_other_position(secondary).unwrap();
                }
                amount = 20;
                exact = true;
            } else if form == seams.special_form_a() || form == seams.special_form_b() {
                amount = 20;
                exact = true;
            } else if seams.is_actor(target) {
                if seams.actor_kind(target) == 9 {
                    amount = 90;
                    exact = true;
                } else {
                    amount = seams.radius_value(target) as i32 + 20;
                }
            } else {
                let mut bonus = seams.bonus_constant();
                if form != 0 {
                    match seams.form_type_byte(form) {
                        21 | 27 | 32 | 33 => bonus = 0.0,
                        _ => {}
                    }
                }
                amount = seams.radius_value(target) as i32 + bonus as i32;
                if amount < 0 {
                    amount = 0;
                }
            }
        } else if seams.mode_kind() == 3 {
            amount = 10;
            exact = true;
        }
    }
    if (seams.base_amount(object) as u32) <= 20
        && target != 0
        && (seams.target_form(target) == seams.special_form_a()
            || seams.target_form(target) == seams.special_form_b())
    {
        exact = true;
    }
    if amount == 0 {
        amount = seams.default_amount();
    }
    let mut result = false;
    let secondary = seams.secondary_of(object);
    if use_process
        && target != 0
        && seams.target_flag7210(target)
        && secondary != 0
        && seams.secondary_other_position(secondary).is_some()
    {
        // Canon reads the position through `actor` (UB when absent); the
        // draft requires a present actor.
        if actor != 0 {
            let p = seams.position_of(actor);
            let difference = Point3 {
                x: position.x - p.x,
                y: position.y - p.y,
                z: position.z - p.z,
            };
            if seams.magnitude(&difference) < 100.0 && seams.actor_kind(object) == 4 {
                result = true;
            } else if seams.actor_kind(object) == 9 {
                result = true;
            }
        }
    } else if seams.apply_range(object, &position, amount as f32, !exact) {
        result = true;
    }
    result
}
