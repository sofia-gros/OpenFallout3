//! Band H: 0x005afa40 model setup.

// ---- 0x005afa40: owner model setup ---------------------------------------
// Trace: load the model node for the owner's path with option tuple
// (false, true, false, false, false). Shared path: when the shared
// model manager exists, it fills the model pointer; otherwise the
// pointer is reset. Non-shared: clone the source under a unit-scale
// clone context (0x101 buckets) and assign. When the model or the owner
// reference is absent, return. The form's attachment (when present)
// attaches the model with update=true. The scale is replaced by its
// fabs, translation/rotation/scale are written to the model, a global
// routine runs with option 5, the owner setup routine runs, a refresh
// runs, an update runs with time = the global time seam and only the
// controllers flag true, two per-node routines run with (update_a, true)
// and (update_b, true), the owner is registered, and when the notify
// flag is set the notify routine and the global flush run.
pub trait ModelSetupSeams {
    fn load_model(&mut self, path: &str) -> u32;
    fn shared_manager_present(&mut self) -> bool;
    fn shared_assign(&mut self, source: u32) -> u32;
    fn clone_assign(&mut self, source: u32) -> u32;
    fn reference_form(&mut self) -> Option<u32>; // form id; 0 inner = none
    fn form_attachment(&mut self, form: u32) -> u32;
    fn attach(&mut self, attachment: u32, model: u32);
    fn set_model_transform(&mut self, model: u32, translation: [f32; 3], rotation: [f32; 9], scale: f32);
    fn global_option5(&mut self, model: u32);
    fn owner_setup(&mut self, setup: u32);
    fn refresh(&mut self, model: u32);
    fn global_time(&mut self) -> f32;
    fn update(&mut self, model: u32, time: f32);
    fn apply_a(&mut self, model: u32, value: u32);
    fn apply_b(&mut self, model: u32, value: u32);
    fn register_owner(&mut self);
    fn notify(&mut self);
    fn flush(&mut self);
}

pub struct ModelOwner {
    pub path: String,
    pub has_reference: bool,
    pub notify: bool,
    pub model: u32,
}

pub fn model_setup<S: ModelSetupSeams>(
    owner: &mut ModelOwner,
    setup: u32,
    translation: [f32; 3],
    rotation: [f32; 9],
    update_a: u32,
    update_b: u32,
    scale: f32,
    shared: bool,
    seams: &mut S,
) {
    let path = owner.path.clone();
    let source = seams.load_model(&path);
    if shared {
        if seams.shared_manager_present() {
            owner.model = seams.shared_assign(source);
        } else {
            owner.model = 0;
        }
    } else {
        owner.model = seams.clone_assign(source);
    }
    if owner.model == 0 || !owner.has_reference {
        return;
    }
    if let Some(form) = seams.reference_form() {
        let attachment = seams.form_attachment(form);
        if attachment != 0 {
            seams.attach(attachment, owner.model);
        }
    }
    let scale = scale.abs();
    seams.set_model_transform(owner.model, translation, rotation, scale);
    seams.global_option5(owner.model);
    seams.owner_setup(setup);
    seams.refresh(owner.model);
    let time = seams.global_time();
    seams.update(owner.model, time);
    seams.apply_a(owner.model, update_a);
    seams.apply_b(owner.model, update_b);
    seams.register_owner();
    if owner.notify {
        seams.notify();
        seams.flush();
    }
}
