//! B056 のテスト。期待値は台帳トレース由来の独立リテラル。
#[cfg(test)]
mod tests {
    use crate::b056_box_bv::*;
    use crate::b056_look_at::*;
    use crate::b056_multi_target::*;
    use crate::b056_texture_transform::*;

    struct Blend { range: (f32, f32), last: (f32, f32) }
    impl BlendSeam for Blend {
        fn set_active_time_range(&mut self, a: f32, b: f32) { self.last = (a, b); }
        fn update(&mut self, _t: f32, _target: usize, out: &mut Transform) -> bool { out.translate = Point3 { x: 1.0, y: 2.0, z: 3.0 }; out.scale = -2.5; true }
        fn time_range(&self) -> (f32, f32) { self.range }
        fn clone_to(&self, dest: &mut Self) { dest.range = self.range; }
        fn process_clone(&mut self) {}
    }
    #[test]
    fn blend_offset_is_stride_0x30() {
        assert_eq!(MultiTargetController::<Blend>::blend_offset(0), 0);
        assert_eq!(MultiTargetController::<Blend>::blend_offset(2), 0x60);
        assert_eq!(MultiTargetController::<Blend>::blend_offset_with_params(3), 0x90);
    }
    #[test]
    fn find_by_name_and_invalid() {
        let mut c = MultiTargetController::<Blend>::default();
        c.targets = vec![None, Some(TargetObject { name: "nodeA".into(), ..Default::default() })];
        assert_eq!(c.find_item_index_by_name(Some("nodeA")), 1);
        assert_eq!(c.find_item_index_by_name(Some("none")), INVALID_INDEX);
        assert_eq!(c.find_item_index_by_name(None), INVALID_INDEX);
        assert_eq!(c.target_name_at(1), Some("nodeA"));
    }
    #[test]
    fn time_range_aggregates() {
        let mut c = MultiTargetController::<Blend>::default();
        c.blends = vec![Blend { range: (2.0, 5.0), last: (0.0, 0.0) }, Blend { range: (1.0, 4.0), last: (0.0, 0.0) }];
        c.update_time_range(&mut || panic!("reset should not run"));
        assert_eq!((c.lo_key_time, c.hi_key_time), (1.0, 5.0));
    }
    #[test]
    fn update_targets_writes_abs_scale() {
        let mut c = MultiTargetController::<Blend>::default();
        c.active = true;
        c.targets = vec![Some(TargetObject { selective_update: true, ..Default::default() })];
        c.blends = vec![Blend { range: (0.0, 1.0), last: (0.0, 0.0) }];
        c.update_targets(0.5);
        assert_eq!(c.targets[0].as_ref().unwrap().scale, 2.5);
        assert_eq!(c.targets[0].as_ref().unwrap().translate.x, 1.0);
    }
    #[test]
    fn array_destructor_reverse_order() {
        let mut order = Vec::new(); let mut freed = false;
        let base = scalar_deleting_destructor_array(3, 3, &mut |i| order.push(i), &mut |b| freed = b);
        assert_eq!(order, vec![2, 1, 0]); assert!(base); assert!(freed);
    }
    #[derive(Clone)]
    struct Elem { r: (f32, f32) }
    impl LookAtElement for Elem {
        fn range(&self) -> (f32, f32) { self.r }
        fn set_active_time_range(&mut self, _a: f32, _b: f32) {}
        fn release(&mut self) {}
        fn is_equal(&self, o: &Self) -> bool { self.r == o.r }
    }
    #[test]
    fn look_at_ctor_flags() {
        let a: LookAtInterpolator<Elem> = LookAtInterpolator::new(7, 2, true);
        assert_eq!(a.object_flags, 1 | 4); assert_eq!(a.scale, 1.0); assert_eq!(a.referenced, [0; 3]);
        let b: LookAtInterpolator<Elem> = LookAtInterpolator::new(0, 1, false);
        assert_eq!(b.object_flags, 2);
    }
    #[test]
    fn items_range_and_empty() {
        let mut a: LookAtInterpolator<Elem> = LookAtInterpolator::new(0, 0, false);
        a.elements[0] = Some(Elem { r: (2.0, 3.0) }); a.elements[1] = Some(Elem { r: (1.0, 9.0) });
        assert_eq!(a.items_range(), (1.0, 9.0));
        let empty: LookAtInterpolator<Elem> = LookAtInterpolator::new(0, 0, false);
        assert_eq!(empty.items_range(), (0.0, 0.0));
    }
    #[test]
    fn controller_id_format() {
        let mut c = TextureTransformController { is_bump_map: true, texture_map_index: 3, member: TransformMember::Rotate, ..Default::default() };
        assert_eq!(c.controller_id(), "1-3-TT_ROTATE");
        assert_eq!(c.controller_id(), "1-3-TT_ROTATE");
    }
    #[test]
    fn set_value_dirty_logic() {
        let mut v = SingleValue::default();
        v.set_value(0.0); assert!(!v.dirty);
        v.set_value(2.0); assert!(v.dirty);
    }
    #[test]
    fn texture_value_by_member() {
        let c = TextureTransformController { member: TransformMember::ScaleV, ..Default::default() };
        let t = [1.0, 2.0, 3.0, 4.0, 5.0]; let mut v = 9.0;
        c.texture_transform_value(true, Some(&t), &mut v); assert_eq!(v, 5.0);
        c.texture_transform_value(true, None, &mut v); assert_eq!(v, 0.0);
    }
    #[test]
    fn sphere_inside_box_is_true() {
        let b = BoxBv { extents: [1.0, 1.0, 1.0], ..Default::default() };
        let s = Sphere { center: Vec3::new(0.5, 0.0, 0.0), radius: 0.25 };
        assert!(intersects_sphere_and_box(1.0, &b, Vec3::default(), &s, Vec3::default()));
        let far = Sphere { center: Vec3::new(10.0, 0.0, 0.0), radius: 0.25 };
        assert!(!intersects_sphere_and_box(1.0, &b, Vec3::default(), &far, Vec3::default()));
    }
    #[test]
    fn sqr_dist_pt_box_value() {
        let b = BoxBv { extents: [1.0, 1.0, 1.0], ..Default::default() };
        assert_eq!(sqr_dist_pt_box(Vec3::new(3.0, 0.0, 0.0), &b), 4.0);
        assert_eq!(sqr_dist_pt_box(Vec3::new(0.0, 0.0, 0.0), &b), 0.0);
    }
    #[test]
    fn box_normal_sides() {
        let axes = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)];
        assert_eq!(box_normal(axes, [1, -1, 0], Vec3::default()), Vec3::new(1.0, -1.0, 0.0));
    }
    #[test]
    fn add_string_grows() {
        let mut a = StringArray { growth: 4, ..Default::default() };
        assert_eq!(a.add_string("hello"), 0); assert_eq!(a.capacity, 4); assert_eq!(a.items[0], "hello");
    }
    #[test]
    fn intersector_finish_kinds() {
        let r = IntersectorResult { kind: 3, time: 0.5, point: Vec3::new(1.0, 0.0, 0.0), normal: Vec3::new(0.0, 1.0, 0.0) };
        let (mut t, mut p, mut n, mut nn) = (0.0, Vec3::default(), Vec3::default(), Vec3::default());
        assert!(intersector_finish(&r, &mut t, &mut p, true, &mut n, &mut nn));
        assert_eq!(nn, Vec3::new(0.0, -1.0, 0.0));
        let bad = IntersectorResult { kind: 1, time: 0.0, point: Vec3::default(), normal: Vec3::default() };
        assert!(!intersector_finish(&bad, &mut t, &mut p, false, &mut n, &mut nn));
    }
}
