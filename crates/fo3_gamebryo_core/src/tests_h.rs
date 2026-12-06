//! Tests for band_h. Expected values derived in MAPPING.md (band H).
use crate::band_h::*;

#[derive(Default)]
struct ModelMock {
    calls: Vec<String>,
    manager: bool,
    shared_result: u32,
    clone_result: u32,
    form: Option<u32>,
    attachment: u32,
    transform_scale: Option<f32>,
    time: f32,
}
impl ModelSetupSeams for ModelMock {
    fn load_model(&mut self, _p: &str) -> u32 {
        self.calls.push("load".into());
        5
    }
    fn shared_manager_present(&mut self) -> bool {
        self.manager
    }
    fn shared_assign(&mut self, _s: u32) -> u32 {
        self.calls.push("shared".into());
        self.shared_result
    }
    fn clone_assign(&mut self, _s: u32) -> u32 {
        self.calls.push("clone".into());
        self.clone_result
    }
    fn reference_form(&mut self) -> Option<u32> {
        self.form
    }
    fn form_attachment(&mut self, _f: u32) -> u32 {
        self.attachment
    }
    fn attach(&mut self, _a: u32, _m: u32) {
        self.calls.push("attach".into());
    }
    fn set_model_transform(&mut self, _m: u32, _t: [f32; 3], _r: [f32; 9], scale: f32) {
        self.calls.push("xform".into());
        self.transform_scale = Some(scale);
    }
    fn global_option5(&mut self, _m: u32) {
        self.calls.push("opt5".into());
    }
    fn owner_setup(&mut self, _s: u32) {
        self.calls.push("setup".into());
    }
    fn refresh(&mut self, _m: u32) {
        self.calls.push("refresh".into());
    }
    fn global_time(&mut self) -> f32 {
        self.time
    }
    fn update(&mut self, _m: u32, _t: f32) {
        self.calls.push("update".into());
    }
    fn apply_a(&mut self, _m: u32, _v: u32) {
        self.calls.push("applyA".into());
    }
    fn apply_b(&mut self, _m: u32, _v: u32) {
        self.calls.push("applyB".into());
    }
    fn register_owner(&mut self) {
        self.calls.push("register".into());
    }
    fn notify(&mut self) {
        self.calls.push("notify".into());
    }
    fn flush(&mut self) {
        self.calls.push("flush".into());
    }
}

fn owner(notify: bool) -> ModelOwner {
    ModelOwner {
        path: "model.nif".into(),
        has_reference: true,
        notify,
        model: 0,
    }
}

const ROT: [f32; 9] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

#[test]
fn model_shared_manager_absent_resets() {
    let mut o = owner(false);
    let mut m = ModelMock {
        manager: false,
        ..Default::default()
    };
    model_setup(&mut o, 1, [0.0; 3], ROT, 2, 3, 1.0, true, &mut m);
    assert_eq!(o.model, 0);
    assert_eq!(m.calls, ["load"]);
}

#[test]
fn model_shared_assign() {
    let mut o = owner(false);
    o.has_reference = false;
    let mut m = ModelMock {
        manager: true,
        shared_result: 8,
        ..Default::default()
    };
    model_setup(&mut o, 1, [0.0; 3], ROT, 2, 3, 1.0, true, &mut m);
    assert_eq!(o.model, 8);
    assert_eq!(m.calls, ["load", "shared"]);
}

#[test]
fn model_full_order_and_notify() {
    let mut o = owner(true);
    let mut m = ModelMock {
        clone_result: 8,
        form: Some(3),
        attachment: 4,
        time: 1.5,
        ..Default::default()
    };
    model_setup(&mut o, 1, [0.0; 3], ROT, 2, 3, -2.5, false, &mut m);
    assert_eq!(
        m.calls,
        [
            "load",
            "clone",
            "attach",
            "xform",
            "opt5",
            "setup",
            "refresh",
            "update",
            "applyA",
            "applyB",
            "register",
            "notify",
            "flush"
        ]
    );
    assert_eq!(m.transform_scale, Some(2.5));
}

#[test]
fn model_no_attachment_no_notify() {
    let mut o = owner(false);
    let mut m = ModelMock {
        clone_result: 8,
        form: Some(3),
        attachment: 0,
        ..Default::default()
    };
    model_setup(&mut o, 1, [0.0; 3], ROT, 2, 3, 1.0, false, &mut m);
    assert!(!m.calls.iter().any(|c| c == "attach"));
    assert!(!m.calls.iter().any(|c| c == "notify"));
    assert!(m.calls.iter().any(|c| c == "register"));
}
