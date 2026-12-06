//! Band F: package functions 0x005a46f0, 0x005a9540, 0x005a8190.
//! References are ids; 0 = absent.

pub type RefId = u32;

// ---- 0x005a46f0: package post-load init ----------------------------------
// Trace: deleted packages return at once. Sub-object init calls run in
// order: location field, location accessor result, target, schedule
// (embedded, unconditional), idle, data. A nonzero combat style id is
// re-read through the file seam and cast through the RTTI seam; a failed
// cast reports. The three event actions get types 0, 1, 2 and are
// initialized in order. When the warnings counter changed during the
// above, a report fires and pack_flags gains 0x8000. The type switch:
// 9 -> location kind 6 when specific bit1; 14 -> with dialogue bit1,
// create the target when absent and set its kind 3; 13 -> when the data
// flag05 is set, location kind 6, and when there is no location, create
// one, set kind 6, install it and delete the temporary; 12 -> location
// kind 6 when specific bit6. Finally set-modified(true).
// UB notes: canon dereferences data (type 13) and location (types
// 9/12/13) without null checks; the draft passes possibly-absent ids to
// the seams.
pub trait PackageInitSeams {
    fn init_location(&mut self, location: RefId);
    fn init_target(&mut self, target: RefId);
    fn init_schedule(&mut self);
    fn init_idle(&mut self, idle: RefId);
    fn init_data(&mut self, data: RefId);
    fn resolve_style_id(&mut self, id: u32) -> u32;
    fn cast_combat_style(&mut self, form_id: u32) -> RefId;
    fn report_style_missing(&mut self, form_id: u32);
    fn init_event(&mut self, which: u32);
    fn report_warnings(&mut self);
    fn set_location_kind(&mut self, location: RefId, kind: i32);
    fn create_target(&mut self) -> RefId;
    fn set_target_kind(&mut self, target: RefId, kind: i32);
    fn create_location(&mut self) -> RefId;
    fn install_location(&mut self, location: RefId);
    fn delete_location(&mut self, location: RefId);
    fn set_modified(&mut self, value: bool);
}

pub struct PackageInit {
    pub deleted: bool,
    pub location: RefId,
    pub location2: RefId,
    pub target: RefId,
    pub idle: RefId,
    pub data: RefId,
    pub data_flag05: bool,
    pub combat_style: RefId,
    pub specific_flags: u16,
    pub pack_type: i8,
    pub pack_flags: u32,
    pub event_types: [i32; 3],
}

pub fn package_init<S: PackageInitSeams>(pkg: &mut PackageInit, warnings: &mut i32, seams: &mut S) {
    if pkg.deleted {
        return;
    }
    let old_warnings = *warnings;
    if pkg.location != 0 {
        seams.init_location(pkg.location);
    }
    if pkg.location2 != 0 {
        seams.init_location(pkg.location2);
    }
    if pkg.target != 0 {
        seams.init_target(pkg.target);
    }
    seams.init_schedule();
    if pkg.idle != 0 {
        seams.init_idle(pkg.idle);
    }
    if pkg.data != 0 {
        seams.init_data(pkg.data);
    }
    let mut form_id = pkg.combat_style;
    if form_id != 0 {
        form_id = seams.resolve_style_id(form_id);
        pkg.combat_style = seams.cast_combat_style(form_id);
        if pkg.combat_style == 0 {
            seams.report_style_missing(form_id);
        }
    }
    pkg.event_types = [0, 1, 2];
    seams.init_event(0);
    seams.init_event(1);
    seams.init_event(2);
    if old_warnings != *warnings {
        seams.report_warnings();
        pkg.pack_flags |= 0x8000;
    }
    match pkg.pack_type {
        9 => {
            if (pkg.specific_flags >> 1) & 1 != 0 {
                seams.set_location_kind(pkg.location, 6);
            }
        }
        14 => {
            if (pkg.specific_flags >> 1) & 1 != 0 {
                if pkg.target == 0 {
                    pkg.target = seams.create_target();
                }
                seams.set_target_kind(pkg.target, 3);
            }
        }
        13 => {
            if pkg.data_flag05 {
                seams.set_location_kind(pkg.location, 6);
            }
            if pkg.location == 0 {
                let loc = seams.create_location();
                seams.set_location_kind(loc, 6);
                seams.install_location(loc);
                seams.delete_location(loc);
            }
        }
        12 => {
            if (pkg.specific_flags >> 6) & 1 != 0 {
                seams.set_location_kind(pkg.location, 6);
            }
        }
        _ => {}
    }
    seams.set_modified(true);
}

// ---- 0x005a8190: package target resolve ----------------------------------
// Trace: without target data, returns absent. The data's reference kind
// selects: 0 -> the object reference, followed through its extra-data
// chain when present; 3 -> the target's linked reference, same chain;
// 1 -> the acoustic reference: when the player global exists and the
// acoustic result equals the player's acoustic space, the player is the
// result, otherwise a spatial search seam runs and the result is taken
// from the shared found slot (which the seam clears); 2 -> the search
// runs likewise (the type-2 reference is fetched but unused afterwards).
// Post-step: when the result exists, passes its flag test and the global
// 0x800 flag is clear: for package types 1|7 the player special case may
// apply a texture and notify instead of the follow seam; type 2 makes
// the target follow the result when it is not the player.
pub trait TargetResolveSeams {
    fn extra_target(&mut self, r: RefId) -> RefId;
    fn linked_ref(&mut self, target: RefId) -> RefId;
    fn flag39(&mut self, r: RefId) -> bool;
    fn player(&mut self) -> RefId;
    fn player_acoustic(&mut self) -> RefId;
    fn spatial_search(&mut self, target: RefId, option: bool);
    fn take_found(&mut self) -> RefId;
    fn global_flag_800(&mut self) -> bool;
    fn base_texture_id(&mut self, target: RefId) -> u32;
    fn player_can_apply(&mut self, target: RefId) -> bool;
    fn player_value(&mut self) -> f32;
    fn setting_value(&mut self) -> f32;
    fn apply_texture(&mut self, target: RefId);
    fn notify_apply(&mut self);
    fn follow(&mut self, follower: RefId, target: RefId);
}

#[derive(Clone, Copy, Default)]
pub struct TargetData {
    pub ref_kind: i32,
    pub obj_ref: RefId,
    pub acoustic_ref: RefId,
    pub type2_ref: RefId,
}

pub fn package_target_resolve<S: TargetResolveSeams>(
    data: Option<TargetData>,
    pack_type: i32,
    target_obj: RefId,
    option: bool,
    seams: &mut S,
) -> RefId {
    let data = match data {
        Some(d) => d,
        None => return 0,
    };
    let mut secondary: RefId = 0;
    match data.ref_kind {
        0 => {
            if data.obj_ref != 0 {
                secondary = seams.extra_target(data.obj_ref);
            }
        }
        3 => {
            let first = seams.linked_ref(target_obj);
            if first != 0 {
                secondary = seams.extra_target(first);
            }
        }
        1 => {
            let mut acoustic: RefId = 0;
            if data.acoustic_ref != 0 {
                if seams.flag39(data.acoustic_ref) {
                    acoustic = data.acoustic_ref;
                }
            }
            let player = seams.player();
            if player != 0 && acoustic == seams.player_acoustic() {
                secondary = player;
            } else {
                seams.spatial_search(target_obj, option);
                secondary = seams.take_found();
            }
        }
        2 => {
            let _type2 = data.type2_ref;
            seams.spatial_search(target_obj, option);
            secondary = seams.take_found();
        }
        _ => {}
    }
    if secondary != 0 && seams.flag39(secondary) && !seams.global_flag_800() {
        if pack_type == 1 || pack_type == 7 {
            let player = seams.player();
            if secondary == player
                && player != 0
                && seams.base_texture_id(target_obj) != player
                && seams.player_can_apply(target_obj)
                && seams.player_value() > seams.setting_value()
            {
                seams.apply_texture(target_obj);
                seams.notify_apply();
            } else {
                seams.follow(secondary, target_obj);
            }
        } else if pack_type == 2 && secondary != seams.player() {
            seams.follow(target_obj, secondary);
        }
    }
    secondary
}
