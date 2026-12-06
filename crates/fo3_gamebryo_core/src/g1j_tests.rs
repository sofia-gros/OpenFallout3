use super::*;
use crate::g1j::{BranchConfig, BranchEntry, BranchNode, ChildRef, CurveSet};
use std::cell::RefCell;

    #[derive(Default)]
    struct BH {
        submitted: RefCell<Vec<u16>>,
        groups: RefCell<usize>,
        emitted: RefCell<Vec<f32>>,
        normals: RefCell<Vec<u16>>,
        vertices_set: RefCell<Vec<u16>>,
    }
    impl BranchHost for BH {
        fn animation_active(&self) -> bool { false }
        fn animation_level(&self) -> i32 { 0 }
        fn global_id(&self) -> i32 { 99 }
        fn next_seed_id(&mut self) -> u32 { 0 }
        fn config(&self, _level: usize) -> BranchConfig {
            BranchConfig {
                sides: 2,
                segments: 1,
                lower: 0.0,
                upper: 1.0,
                children: 0.0,
                width: 1.0,
                height: 1.0,
                fixed_width: true,
                fixed_height: true,
                animate: false,
                twist: 0.0,
                exponent: 1.0,
                curves: CurveSet { length: 1, thickness: 2, material: 3, radius: 4, variation: 5, base: 6, bend: 7, noise: 8, orientation: 9 },
            }
        }
        fn config_count(&self) -> usize { 3 }
        fn curve(&self, curve: usize, _t: f32) -> f32 {
            match curve {
                1 => 2.0, // length curve -> angle = 2*scale
                2 => 1.0, // thickness
                3 => 1.0, // material
                4 => 0.5, // radius
                _ => 0.5,
            }
        }
        fn curve2(&self, _c: usize, _t: f32) -> f32 { 0.0 }
        fn rng_range(&mut self, lo: f32, _hi: f32) -> f32 { lo }
        fn rng_seed(&mut self, _s: u32) {}
        fn rng_angle_min(&self) -> f32 { 0.0 }
        fn rng_angle_max(&self) -> f32 { 360.0 }
        fn degrees_factor(&self) -> f64 { 57.295780181884766 }
        fn width_factor(&self) -> f32 { 1.0 }
        fn axis_angle(&self, _m: &mut Mat3, _a: f32, _axis: V3) {}
        fn pitch_roll(&self, _m: &mut Mat3, _p: f32, _r: f32) {}
        fn gravity_rotate(&self, _m: &mut Mat3, _a: f32, _axis: V3) {}
        fn mat_mul(&self, a: &Mat3, _b: &Mat3) -> Mat3 { *a }
        fn transform_vector(&self, _m: &Mat3, v: V3) -> V3 { v }
        fn rotate_by(&self, _m: &Mat3, v: V3) -> V3 { v }
        fn forward_vector(&self) -> V3 { V3::new(0.0, 0.0, 1.0) }
        fn up_vector(&self) -> V3 { V3::new(0.0, 1.0, 0.0) }
        fn angle_between(&self, _a: V3, _b: V3) -> f32 { 0.0 }
        fn mesh_vertices(&self) -> u16 { 0 }
        fn mesh_set_vertices(&mut self, n: u16) { self.vertices_set.borrow_mut().push(n); }
        fn mesh_set_diameter(&mut self, _f: f32) {}
        fn mesh_set_start(&mut self, _f: f32) {}
        fn mesh_submit(&mut self, _k: i32, indices: &[u16], _c: u16) { *self.submitted.borrow_mut() = indices.to_vec(); }
        fn mesh_groups_inc(&mut self) { *self.groups.borrow_mut() += 1; }
        fn emit_entry(&mut self, _e: &BranchEntry, fraction: f32, _f: f32, _s: u16, _sh: V3, _w: f32, _id: u32, _st: f32, _l: i32) {
            self.emitted.borrow_mut().push(fraction);
        }
        fn anim_reset(&mut self) {}
        fn anim_emit(&mut self, _p: V3, _m: Mat3, _w: f32, _id: u32) {}
        fn anim_finish(&mut self, _b: f32) {}
        fn compute_normals(&mut self, sides: u16) { self.normals.borrow_mut().push(sides); }
        fn prepare_node(&mut self) {}
        fn prepare_entries(&mut self, _c: &BranchConfig) {}
        fn find_child(&mut self, _o: f32) -> ChildRef { ChildRef { idx: 0, t: 0.0, object: None } }
        fn spawn_leaf(&mut self, _s: f32, _l: i32, _o: V3, _a: f32, _m: Mat3, _e: usize, _w: f32, _id: u32) {}
        fn clear_markers(&mut self) {}
        fn finish_node(&mut self) {}
        fn blend_flag(&self) -> bool { false }
        fn modern_flag(&self) -> bool { false }
    }

    #[test]
    fn branch_indices_and_entries() {
        let mut h = BH::default();
        let mut node = BranchNode::new(None);
        generate_branch(
            &mut h, &mut node, 0, 1.0, 0, V3::new(0.0, 0.0, 0.0), 0.0, 0.0,
            Mat3::identity(), V3::new(0.0, 0.0, 1.0), true, 1.0, 0, 0.0,
        );
        // index_count = (2-1)*(2*2+4) = 8; pattern [3,0,4,1,5,2,3,3] with column 0
        assert_eq!(*h.submitted.borrow(), vec![3, 0, 4, 1, 5, 2, 3, 3]);
        assert_eq!(*h.groups.borrow(), 1);
        assert_eq!(node.entries.len(), 2);
        assert_eq!(*h.normals.borrow(), vec![2]);
        assert_eq!(h.emitted.borrow().len(), 2);
    }
