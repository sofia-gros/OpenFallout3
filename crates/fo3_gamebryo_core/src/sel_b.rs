//! VA 0x005a57a0 (package near-target check) and 0x005ac410 (package pick).
use crate::sel_a::Point;

pub fn test_hour(start: i32, duration: i32, hour: f32) -> bool {
    let current = hour as i32;
    let end = start + duration;
    if current == start { return true; }
    if end > 23 {
        let wrapped = end - 24;
        if (current > start || current < wrapped) && current < end { return true; }
    } else if current > start && current < end { return true; }
    false
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RefKind { Actor, Other }
#[derive(Clone)]
pub struct RefView {
    pub kind: RefKind,
    pub ready: bool,
    pub world: i32,
    pub interior_cell: Option<i32>,
    pub position: Point,
    pub state: i32,
    pub bound: f32,
    pub base_type: u8,
    pub has_process_location: bool,
    pub process_has_location: bool,
    pub process_location: Point,
    pub near_result: bool,
    pub special_base: bool,
    pub process_target_matches: bool,
}
impl Default for RefView {
    fn default() -> Self { Self { kind: RefKind::Other, ready: true, world: 0, interior_cell: None,
        position: Point::default(), state: 0, bound: 0.0, base_type: 0, has_process_location: false,
        process_has_location: false, process_location: Point::default(), near_result: false,
        special_base: false, process_target_matches: false } }
}
pub struct NearPkg {
    pub loc_type: Option<i32>,       // None = no location object
    pub loc_check: Option<bool>,     // location predicate result when it returns Some
    pub loc_radius: i32,
    pub target: Option<RefView>,
    pub package_type: u8,
    pub setting_radius: i32,         // seam: global setting value
}

/// VA 0x005a57a0.
pub fn package_near(pkg: &NearPkg, object: Option<&RefView>, actor: &RefView,
                    ignore_radius: bool, custom_radius: f32, mut use_process: bool) -> bool {
    let object = match object { None => return false, Some(o) => o };
    let seven_a: Option<&RefView> = if object.kind == RefKind::Actor { Some(object) } else { None };
    if pkg.loc_type.is_none() { return true; }
    let loc_type = pkg.loc_type.unwrap();
    if loc_type == 3 && !actor.ready { return true; }
    let a_world = actor.world;
    let p_cell = actor.interior_cell;
    let target_world = object.world;
    let object_cell = object.interior_cell;
    let mut a_same = false;
    if object_cell.is_some() || p_cell.is_some() {
        if object_cell == p_cell {
            a_same = true;
            if loc_type == 1 { return true; }
        }
    } else if target_world == a_world { a_same = true; }
    if !a_same { return false; }
    if let Some(r) = pkg.loc_check { return r; }
    let mut radius = pkg.loc_radius;
    if radius > 0 { use_process = false; }
    if ignore_radius { radius = 0; }
    else if custom_radius != -1.0 { radius = custom_radius as i32; }
    let mut exact = false;
    let mut position = actor.position;
    let target = pkg.target.as_ref();
    if radius == 0 {
        if let Some(t) = target {
            if t.has_process_location && object.process_has_location {
                if !actor.process_has_location { position = actor.process_location; }
                radius = 20; exact = true;
            } else if t.base_type_is_special() {
                radius = 20; exact = true;
            } else if t.kind == RefKind::Actor {
                if t.state == 9 { radius = 90; exact = true; }
                else { radius = t.bound as i32 + 20; }
            } else {
                let mut extra = 20.0f32;
                match t.base_type { 21 | 27 | 32 | 33 => extra = 0.0, _ => {} }
                radius = t.bound as i32 + extra as i32;
                if radius < 0 { radius = 0; }
            }
        } else if loc_type == 3 {
            exact = true; radius = 10;
        }
    }
    if radius == 0 { radius = pkg.setting_radius; }
    if pkg.package_type == 5 && object_cell.is_some() {
        if (object.position.z - actor.position.z).abs() > 100.0 { return false; }
    }
    let mut result = false;
    let excluded = false;
    if use_process {
        if let Some(t) = target {
            if t.has_process_location && object.process_has_location {
                if let Some(sa) = seven_a {
                    if (sa.state == 4 || sa.state == 9) && sa.process_target_is(t) { result = true; }
                }
            }
        }
    }
    if !(use_process && target.map(|t| t.has_process_location && object.process_has_location).unwrap_or(false)) {
        if object.near_result && !excluded { result = true; }
    }
    // position / radius / exact are the arguments of the original's near
    // predicate seam (IsNear), abstracted here by RefView::near_result.
    let _ = (position, radius, exact);
    result
}
impl RefView {
    fn base_type_is_special(&self) -> bool { self.special_base }
    fn process_target_is(&self, _t: &RefView) -> bool { self.process_target_matches }
}

/// Fields kept separate to avoid bloating the literal above.
pub struct Schedule {
    pub start_month: i32, pub start_month_int: i32, pub start_date: i32,
    pub start_day_of_week: i32, pub start_time: i32, pub duration: i32,
}
pub struct CalSeams { pub day: i32, pub month: i32, pub hour: f32, pub overlap_day_of: bool }
pub struct PackView {
    pub id: i32,
    pub valid_for_actor: bool,
    pub flag_a: bool,          // second validity predicate in body
    pub flag_b: bool,          // third predicate (extra-list branch)
    pub in_extra_list: bool,
    pub schedule: Option<Schedule>,
    pub conditions_ok: bool,
    pub pack_type: i32,
    pub procedure_type: i32,
}
pub const PT_FOLLOW: i32 = 1; // seam note: compared against follow type in body via named constant there

/// VA 0x005ac410: walk the package list, return the first usable package or
/// the actor's current one. Side-effect seams are recorded in `events`.
pub fn pick_package(list: &[PackView], actor_present: bool, current_pack: Option<i32>,
                    cal: &CalSeams, follow_type: i32, follow_target_is_actor_extra: bool,
                    events: &mut Vec<String>) -> Option<i32> {
    let current = if actor_present { current_pack } else { None };
    if list.is_empty() { return current; }
    for pack in list {
        let branch = (pack.valid_for_actor && !pack.flag_a && !pack.flag_b)
            || (pack.flag_b && !pack.in_extra_list);
        if !branch { continue; }
        let sched = match &pack.schedule { None => continue, Some(s) => s };
        let mut overlap_month = false;
        let mut overlap_day = false;
        let mut overlap_dayof = false;
        if sched.start_time + sched.duration > 24 {
            overlap_dayof = cal.overlap_day_of;
            let mut day = cal.day - 1; if day < 0 { day = 30; }
            if sched.start_date == day { overlap_day = true; }
            let mut month = cal.month - 1; if month < 0 { month = 12; }
            if sched.start_month == month { overlap_month = true; }
        }
        let month_ok = sched.start_month == -1 || sched.start_month_int == cal.month || overlap_month;
        let date_ok = sched.start_date == 0 || sched.start_date == cal.day || overlap_day;
        let dow_ok = sched.start_day_of_week == -1 || cal.overlap_day_of || overlap_dayof;
        let time_ok = sched.start_time == -1 || test_hour(sched.start_time, sched.duration, cal.hour);
        if !(month_ok && date_ok && dow_ok && time_ok) { continue; }
        if !pack.conditions_ok { continue; }
        events.push(format!("conditions-ok:{}", pack.id));
        if pack.procedure_type == -1 { events.push(format!("init-procedure:{}", pack.id)); }
        if let Some(cur) = current {
            if cur != pack.id {
                if follow_type == PT_FOLLOW && follow_target_is_actor_extra {
                    events.push("follow-extra-add".into());
                }
                events.push(format!("extra-remove:{cur}"));
                events.push(format!("package-ended:{cur}"));
                events.push("process-mode-off".into());
            }
        }
        if current != Some(pack.id) { events.push(format!("extra-add:{}", pack.id)); }
        return Some(pack.id);
    }
    current
}
