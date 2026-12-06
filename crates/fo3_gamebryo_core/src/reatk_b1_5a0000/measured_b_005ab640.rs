// ---- 0x005ab640: package data update --------------------------------------
// Trace: when no target yet and the item location exists and its check
// returns 0 and it has a reference whose object is one of the two global
// forms (seam handles), build a target from the extra data's reference and
// skip the per-item target update; otherwise update the target with the
// item. Finally re-resolve the weapon by id through the form lookup + cast.
pub trait PackageSeams {
    fn item_location(&mut self, item: usize) -> usize;
    fn location_check_zero(&mut self, location: usize) -> bool;
    fn location_reference(&mut self, location: usize) -> usize;
    fn reference_object(&mut self, reference: usize) -> usize;
    fn reference_extra_target(&mut self, reference: usize) -> usize;
    fn make_target(&mut self) -> usize;
    fn target_init_a(&mut self, target: usize);
    fn target_init_b(&mut self, target: usize, reference: usize);
    fn target_update(&mut self, target: usize, item: usize);
    fn form_by_id(&mut self, id: u32) -> usize;
    fn cast_weapon(&mut self, form: usize) -> usize;
}

pub struct PackageData {
    pub target: usize,
    pub weapon: usize,
}

// 0x005ab640
pub fn package_update<S: PackageSeams>(
    data: &mut PackageData,
    item: usize,
    global_form_a: usize,
    global_form_b: usize,
    seams: &mut S,
) {
    let location = seams.item_location(item);
    let mut initialize_target = true;
    if data.target == 0 && location != 0 && seams.location_check_zero(location) {
        let reference = seams.location_reference(location);
        if reference != 0 {
            let object = seams.reference_object(reference);
            if object == global_form_a || object == global_form_b {
                let target_reference = seams.reference_extra_target(reference);
                if target_reference != 0 {
                    data.target = seams.make_target();
                    seams.target_init_a(data.target);
                    seams.target_init_b(data.target, target_reference);
                    initialize_target = false;
                }
            }
        }
    }
    if data.target != 0 && initialize_target {
        seams.target_update(data.target, item);
    }
    let weapon_id = data.weapon as u32;
    let form = seams.form_by_id(weapon_id);
    data.weapon = seams.cast_weapon(form);
}

