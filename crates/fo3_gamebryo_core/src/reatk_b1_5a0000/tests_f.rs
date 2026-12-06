//! Tests for module group F. Expectations derived from the canon traces
//! (see MAPPING.md derivation table) before any test run.
use crate::reatk_b1_5a0000::measured_f_005b4a00::*;


#[derive(Default)]
struct AttRec {
    loaded: usize,
    mgr: Option<usize>,
    refs: i32,
    clone: usize,
    span: f32,
    log: Vec<String>,
}
impl AttachModelSeams for AttRec {
    fn load_model(&mut self) -> usize { self.loaded }
    fn manager_load(&mut self, _l: usize) -> Option<usize> { self.mgr }
    fn refs_of(&mut self, _o: usize) -> i32 { self.refs }
    fn process_clone(&mut self, _l: usize) -> usize { self.clone }
    fn child_node(&mut self, _o: usize) -> usize { 0 }
    fn child_fixup(&mut self, _c: usize) { self.log.push("fixup".into()); }
    fn set_pos(&mut self, _o: usize, _p: [f32; 3]) { self.log.push("pos".into()); }
    fn set_rot(&mut self, _o: usize, _r: [f32; 9]) { self.log.push("rot".into()); }
    fn set_scale(&mut self, _o: usize, s: f32) { self.log.push(format!("scale:{s}")); }
    fn world_toggle(&mut self) -> bool { false }
    fn world_register(&mut self, _o: usize, _n: usize) { self.log.push("register".into()); }
    fn attach_to_node(&mut self, _n: usize, _o: usize) { self.log.push("attach".into()); }
    fn post_attach(&mut self, _o: usize) { self.log.push("post_attach".into()); }
    fn post_routine_a(&mut self, _o: usize) { self.log.push("a".into()); }
    fn post_routine_b(&mut self, _o: usize) { self.log.push("b".into()); }
    fn parent_world_inverse(&mut self, _p: usize) -> usize { 0 }
    fn compose_relative(&mut self, _i: usize, _r: [f32; 9], _p: [f32; 3], _s: f32) -> usize { 0 }
    fn span_of(&mut self, _o: usize) -> f32 { self.span }
}

#[test]
fn attach_model_cases() {
    // load fails -> nothing
    let mut owner = AttachOwner { object: 0, distance: 0.0, parent: 0, relative: 0 };
    let mut rec = AttRec { loaded: 0, ..Default::default() };
    attach_loaded_model(&mut owner, 1, [0.0; 9], [0.0; 3], -2.0, 0, false, &mut rec);
    assert!(rec.log.is_empty());
    // refs <= 2: adopt loaded; scale |-2| = 2; attach branch
    let mut owner2 = AttachOwner { object: 0, distance: 0.0, parent: 0, relative: 0 };
    let mut rec2 = AttRec { loaded: 50, refs: 2, span: -1.0, ..Default::default() };
    attach_loaded_model(&mut owner2, 1, [0.0; 9], [0.0; 3], -2.0, 0, false, &mut rec2);
    assert_eq!(owner2.object, 50);
    assert_eq!(rec2.log, vec!["pos", "rot", "scale:2", "attach", "post_attach", "a", "b"]);
    // refs > 2 with flag 2: clone adopted; flag 4 span 0.05 -> distance clamped 0.1
    let mut owner3 = AttachOwner { object: 0, distance: 0.0, parent: 0, relative: 0 };
    let mut rec3 = AttRec { loaded: 50, refs: 5, clone: 60, span: 0.05, ..Default::default() };
    attach_loaded_model(&mut owner3, 1, [0.0; 9], [0.0; 3], 1.0, 2 | 4, false, &mut rec3);
    assert_eq!(owner3.object, 60);
    assert_eq!(owner3.distance, 0.1);
    // refs > 2 without flag 2: no object -> early return after clear
    let mut owner4 = AttachOwner { object: 99, distance: 0.0, parent: 0, relative: 0 };
    let mut rec4 = AttRec { loaded: 50, refs: 5, clone: 60, span: -1.0, ..Default::default() };
    attach_loaded_model(&mut owner4, 1, [0.0; 9], [0.0; 3], 1.0, 0, false, &mut rec4);
    assert_eq!(owner4.object, 0);
    assert!(rec4.log.is_empty());
}
