
    use super::*;

    #[test]
    fn scaled_negative_input_uses_link() {
        // input<0 のときだけ差し替え。adjusted = base/(1-ratio)
        // = 50/(1-0.5) = 100。input は 10 に差し替わり 1000、
        // 正の input はそのまま 3*100 = 300。
        let v = scaled_value(-1.0, Some(10.0), 99.0, 50.0, 50.0, 1.0, 0.0);
        assert_eq!(v, 1000.0);
        let v2 = scaled_value(3.0, Some(10.0), 99.0, 50.0, 50.0, 1.0, 0.0);
        assert_eq!(v2, 300.0);
    }

    #[test]
    fn scaled_ratio_default_when_not_below_threshold() {
        // ratio=0.9、閾値 0.5 → !(0.9<0.5) なので既定 0.0 に差し替え。
        let v = scaled_value(2.0, None, 0.0, 30.0, 90.0, 0.5, 0.0);
        assert_eq!(v, 60.0);
    }

    fn reach_seams() -> ReachSeams {
        ReachSeams { has_holder: false, holder_sub_active: false, height: 0.0, reach_base: 0.0, holder_flags: 0, dist_cmp: |d: &Pt3, r: f32| (d.length() - r) as i32 }
    }

    #[test]
    fn reach_z_zeroed_within_height_band() {
        // 高さ 0 → 128。target.z が pos.z-30 〜 pos.z+158 の内側なら d.z=0。
        let s = reach_seams();
        let pos = Pt3 { x: 0.0, y: 0.0, z: 100.0 };
        let target = Pt3 { x: 3.0, y: 4.0, z: 200.0 };
        assert!(within_reach(pos, target, 5.0, false, false, &s));
        let far = Pt3 { x: 3.0, y: 4.0, z: 500.0 };
        assert!(!within_reach(pos, far, 5.0, false, false, &s));
    }

    #[test]
    fn reach_add_reach_minimum_32() {
        // 保持者なしの addReach は +32。
        let s = reach_seams();
        let pos = Pt3 { x: 0.0, y: 0.0, z: 0.0 };
        let target = Pt3 { x: 40.0, y: 0.0, z: 0.0 };
        assert!(!within_reach(pos, target, 0.0, false, false, &s));
        assert!(within_reach(pos, target, 10.0, true, false, &s));
    }

    #[test]
    fn perception_below_lower() {
        // observation<lower: factor = max(0, obs-start)/(lower-start)。
        let s = PerceptionScale { start: 10.0, lower: 50.0, upper: 100.0, amount: 80.0, maximum: 10.0, minimum: 0.5, weight: 0.0, tail_const: 0.0 };
        let mut r = 20.0f32;
        perception_scale(&mut r, 30.0, true, &s, false);
        // clamped=20, denom=40, factor=0.5, min(20,80)*0.5=10 → clamp max 10*20=200, min 0.5*20=10 → 10。
        assert_eq!(r, 10.0);
    }

    #[test]
    fn perception_not_same_group_noop() {
        let s = PerceptionScale { start: 0.0, lower: 1.0, upper: 2.0, amount: 5.0, maximum: 1.0, minimum: 1.0, weight: 1.0, tail_const: 1.0 };
        let mut r = 3.0f32;
        perception_scale(&mut r, 0.0, false, &s, false);
        assert_eq!(r, 3.0);
    }

    #[test]
    fn facing_dir_from_angle() {
        // angle=0: dir=(m12,m22,m32)=(0,1,0)。
        let (pos, dir) = facing_position(Pt3 { x: 1.0, y: 2.0, z: 3.0 }, 10.0, None, None, 0.0, None);
        assert_eq!(pos, Pt3 { x: 1.0, y: 2.0, z: 13.0 });
        assert_eq!(dir, Pt3 { x: 0.0, y: 1.0, z: 0.0 });
        // angle=π/2: dir=(1, 0, 0) 近傍。
        let (_, dir2) = facing_position(Pt3::default(), 0.0, None, None, std::f32::consts::FRAC_PI_2, None);
        assert!((dir2.x - 1.0).abs() < 1e-6);
        assert!(dir2.y.abs() < 1e-6);
    }

    #[test]
    fn rating_halvings() {
        // (1000-500)/(1000-0)=0.5、不可視で半分、隠れでさらに半分。
        assert_eq!(target_rating(500.0, true, false, 0.0, false, 0.0), 0.5);
        assert_eq!(target_rating(500.0, false, false, 0.0, false, 0.0), 0.25);
        assert_eq!(target_rating(500.0, true, true, 2.0, true, 0.0), 0.75);
    }

    #[test]
    fn threshold_flip_cases() {
        let mut calls = vec![];
        threshold_flip(1.0, 0.0, 1.0, &mut |a, b| calls.push((a, b)));
        assert_eq!(calls, vec![(true, false)]);
        let mut calls2 = vec![];
        threshold_flip(0.0, 1.0, 0.5, &mut |a, b| calls2.push((a, b)));
        assert_eq!(calls2, vec![(false, false)]);
        let mut calls3 = vec![];
        threshold_flip(1.0, 1.0, 1.0, &mut |a, b| calls3.push((a, b)));
        assert!(calls3.is_empty());
    }

    #[test]
    fn disposition_clamps() {
        let mut entries = [(7usize, 10i32)];
        // val=90, amount=30 → sum=120, diff=20, amount>20 なので amount=10。
        let (found, amount) = disposition_apply(&mut entries, 7, true, 30.0, &|_| 90);
        assert!(found);
        assert_eq!(amount, 10.0);
        assert_eq!(entries[0].1, 20);
        // val=90, amount=5 → 範囲内、そのまま加算。
        let (found2, amount2) = disposition_apply(&mut entries, 7, true, 5.0, &|_| 90);
        assert!(found2);
        assert_eq!(amount2, 5.0);
        // 対象が居ない場合は新規扱い。
        let (found3, _) = disposition_apply(&mut entries, 8, true, 5.0, &|_| 0);
        assert!(!found3);
        // プレイヤー対象でなければ何もしない。
        let (found4, _) = disposition_apply(&mut entries, 7, false, 5.0, &|_| 90);
        assert!(!found4);
    }
