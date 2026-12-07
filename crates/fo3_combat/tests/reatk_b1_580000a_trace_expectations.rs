//! Trace expectations written from the canon bodies before the draft.
use fo3_combat::reatk_b1_580000a::m01::*;
use fo3_combat::reatk_b1_580000a::m02::*;
use fo3_combat::reatk_b1_580000a::m03::*;
use fo3_combat::reatk_b1_580000a::m04::*;
use fo3_combat::reatk_b1_580000a::m05::*;
use fo3_combat::reatk_b1_580000a::m06::*;
use std::cell::RefCell;

// ---------- m01 ----------
#[test] fn t_distance_formula() {
    let s = DistanceSettings { base: 0.0, base_scale: 100.0, boost_mult: 2.0, pow_exp: 1.0, no_dir_coeff: 1.0, count_coeff: 0.0, first_coeff: 1.0, skill_offset: 0.0, skill_coeff: 0.0 };
    // normalized=(100-50)/100=0.5, power=0.5, second=0.5*4*0*((100-0)/100=1)=0
    assert_eq!(distance_formula(1, 50.0, 0, 5, 3, 4.0, false, &s), 0);
    let s2 = DistanceSettings { count_coeff: 2.0, skill_coeff: 1.0, ..s };
    // count=2*3=6, first=6*(1*0.5)=3, factor=(5+0)*1=5, second=0.5*4*5*1=10 -> 13
    assert_eq!(distance_formula(1, 50.0, 0, 5, 3, 4.0, false, &s2), 13);
    // percent=50 -> (100-50)/100 = 0 in integer division -> second=0 -> 3
    assert_eq!(distance_formula(1, 50.0, 50, 5, 3, 4.0, false, &s2), 3);
    // tiny positive base -> 1
    let s3 = DistanceSettings { base: 0.5, ..s };
    assert_eq!(distance_formula(0, 100.0, 0, 0, 0, 0.0, false, &s3), 1);
    // pow result is rounded to float before use: normalized=0.9032841324806213,
    // first = 39 * (2.0290398597717285 * (float)(1.970851182937622 * pow)) and
    // base 0.75 -> 127 with the canon rounding (128 without it).
    let s4 = DistanceSettings { base: 0.75, base_scale: 1.0, boost_mult: 1.0, pow_exp: 2.0, no_dir_coeff: 1.970851182937622, count_coeff: 39.0, first_coeff: 2.0290398597717285, skill_offset: 0.0, skill_coeff: 0.0 };
    assert_eq!(distance_formula(0, 0.09671586751937866, 100, 0, 1, 0.0, false, &s4), 127);
}
#[test] fn t_hit_formula() {
    let s = HitSettings { base_result: 0.0, range_init: 100.0, weapon_base: 0.0, weapon_stat: 0.0, third_coeff: 1.0, range_mult: 1.0, sight_mult: 1.0, cond_coeff: 1.0, extra_coeff: 1.0, bonus_base: 0.0, spread_add: 0.0, factor_other: 0.0, factor_sight: 0.0, rate_a: 0.0, rate_b: 0.0, scale_lo: 1.0, scale_hi: 1.0, range_boost: 1.0, pow_exp: 1.0, auto_mult: 1.0, status1: 0.0, status2: 0.0, rate_status: 0.0, multi_coeff: 0.0 };
    let (mut o1, mut o2, mut o3) = (0.0, 0.0, 0.0);
    // range=(100-50)/100=0.5, rsq=0.5; e2=0; base=10*0.5*1*0*resist=0; third=0.5*1=0.5
    let r = hit_formula(0, 0, 1, 10, 50.0, 0, 100, false, 0, false, false, false, false, false, 0, 1, false, false, 0, &s, &mut o1, &mut o2, &mut o3);
    assert_eq!((o1, o2), (0.0, 0.0));
    assert!((o3 - 0.5).abs() < 1e-6);
    assert_eq!(r, 1); // total 0.5 is in (0,1) -> canon returns 1
    // resistance 0 -> resist=(100-0)/100=1 (integer division); spread 2 -> cond 2; base=10*0.5*1*2*1=10
    let r = hit_formula(0, 0, 1, 10, 50.0, 2, 0, false, 0, false, false, false, false, false, 0, 1, false, false, 0, &s, &mut o1, &mut o2, &mut o3);
    assert_eq!(o2, 10.0);
    assert_eq!(r, 10);
    // base chain is evaluated in double and rounded once: rsq=0.9262087345123291,
    // factor=0.5725130438804626, cond=1.450305700302124, (float)multiple=2.8867135047912598
    let s2 = HitSettings { range_init: 1.0, factor_other: -0.4274869561195374, spread_add: 0.450305700302124, multi_coeff: 1.8867135047912598, ..s };
    let r = hit_formula(0, 0, 1, 42, 0.0737912654876709, 1, 0, false, 0, true, false, false, false, false, 0, 2, false, false, 0, &s2, &mut o1, &mut o2, &mut o3);
    assert_eq!(o2, 93.24097442626953);
    // total = o2 + third (rsq * rate = 0.9262087345123291) -> 94
    assert_eq!(r, 94);
    // extra: (int)bonus_base * bonus is an integer product (bonus 16777217 is
    // not float-exact; a float product would use 16777216).
    let s3 = HitSettings { range_init: 1.0, bonus_base: 3.0, ..s };
    let _ = hit_formula(0, 0, 1, 0, 0.0, 0, 0, false, 0, false, false, false, false, false, 16777217, 1, false, false, 0, &s3, &mut o1, &mut o2, &mut o3);
    assert_eq!(o1, 50331652.0);
}
#[test] fn t_entry_pair() {
    let mut calls = 0;
    let mut fb = 7.0f32;
    let (a, b) = entry_pair([Some(2.0), Some(4.0), Some(10.0), Some(20.0)], &mut fb, |x, y| x + y, || { calls += 1; u32::MAX / 2 });
    assert_eq!(a, 6.0);
    // b = 10 + (20-10) * (u32::MAX/2 as f32) * 2.3283064365386963e-10 ~= 10 + 10*0.5 = 15
    assert!((b - 15.0).abs() < 0.01, "b={b}");
    assert_eq!(calls, 1);
    assert_eq!(fb, 7.0);
    let (a2, _) = entry_pair([None, None, None, None], &mut fb, |x, y| x + y, || 0);
    assert_eq!(a2, 0.0);
    // absent slots write 0.0 into the shared fallback slot
    assert_eq!(fb, 0.0);
    // (b - a) * (float)i is a float product before the double constant:
    // a=1.5, b=999999.0, i=305419896 -> 71112.4375 (all-double gives ...4296875)
    let (_, b3) = entry_pair([Some(0.0), Some(0.0), Some(1.5), Some(999999.0)], &mut fb, |x, y| x + y, || 305419896);
    assert_eq!(b3, 71112.4375);
}
#[test] fn t_numeric_total() {
    let d = NumericParts { signed_byte: 1, f80: 10.0, f84: 20.0, f88: 30.0, base_coeff: 2.0, base_add: 3.0, mult_first: 4.0, mult_second: 5.0, mult_final: 6.0 };
    // scale=0.5; base=2*0.5+3=4; result=4+(1+10+0+0)=15; *4=60; *6=360
    assert_eq!(numeric_total(&d, 50, true, false, true, false, true), 360.0);
    // no includes: result=4+1=5; *5 (second mult)=25; final mult 1
    assert_eq!(numeric_total(&d, 50, false, false, false, false, false), 25.0);
}
#[test] fn t_chance_roll() {
    let o = ChanceObj { chance: 50, f90: 10.0, f94: 20.0, f100: 1.0, f104: 3.0 };
    // val=(1-0)*3+1=4; total=4+(20+10)+50=84; roll 84 -> true, 85 -> false
    assert!(chance_roll(&o, 0.0, true, true, false, 200.0, || 84));
    assert!(!chance_roll(&o, 0.0, true, true, false, 200.0, || 85));
    assert!(!chance_roll(&o, 0.0, true, true, true, 200.0, || 0));
    assert!(chance_roll(&o, 0.0, false, false, false, 50.0, || 99));
    let o0 = ChanceObj { chance: 0, ..o };
    assert!(!chance_roll(&o0, 0.0, true, true, false, 200.0, || 0));
}
#[test] fn t_weighted_choice() {
    let w = ChoiceWeights { first_alt: 10.0, first_default: 10.0, second_alt: 0.0, second_default: 0.0 };
    let s = ChoiceSettings { weight_scale: 1.0, third_weight: 1.0, ref_lo: 0.5, ref_hi: 2.0 };
    let rolls = RefCell::new(vec![4u32, 0, 0].into_iter());
    // first weight: roll value 4 -> roll=4-0+1=5 -> 10*1*5=50; second=0; third: 0->1 -> 1*1*1=1
    // first>=second && first>third -> 2
    assert_eq!(weighted_choice(&w, false, false, 100.0, 100.0, false, false, 0, 3, &s, || rolls.borrow_mut().next().unwrap()), 2);
    // current < reference*0.5 -> 2 regardless
    let rolls2 = RefCell::new(vec![0u32, 0, 0].into_iter());
    assert_eq!(weighted_choice(&w, false, false, 10.0, 100.0, false, false, 0, 3, &s, || rolls2.borrow_mut().next().unwrap()), 2);
    // fallback path: all weights 0 -> rolls for fallback: 50%100=50 <= chance 60, then 30<=49 and mask bit2 clear -> 4
    let w0 = ChoiceWeights { first_alt: 0.0, first_default: 0.0, second_alt: 0.0, second_default: 0.0 };
    let rolls3 = RefCell::new(vec![0u32, 0, 0, 50, 30].into_iter());
    assert_eq!(weighted_choice(&w0, false, false, 100.0, 100.0, false, false, 0, 60, &s, || rolls3.borrow_mut().next().unwrap()), 4);
}
#[test] fn t_ammo_value() {
    let s = AmmoSettings { melee_mult: 2.0, gun_a: 3.0, gun_b: 4.0, gun_default: 5.0 };
    assert_eq!(ammo_value(false, 9.0, 1, 10, &s), 20.0);
    assert_eq!(ammo_value(false, 9.0, 8, 10, &s), 30.0);
    assert_eq!(ammo_value(false, 9.0, 7, 10, &s), 40.0);
    assert_eq!(ammo_value(false, 9.0, 5, 10, &s), 50.0);
    assert_eq!(ammo_value(false, 9.0, 10, 10, &s), 10.0);
    assert_eq!(ammo_value(true, 9.0, 1, 10, &s), 90.0);
}
#[test] fn t_scaled_cap() {
    let s = CapSettings { scale_const: 0.5, mult_a: 2.0, add_b: 1.0, mult_first: 3.0, mult_second: 4.0, cap: 100.0 };
    // base=(10*0.5)*2+1=11; first -> 33
    assert_eq!(scaled_cap(10, true, false, &s), 33.0);
    assert_eq!(scaled_cap(10, false, true, &s), 44.0);
    assert_eq!(scaled_cap(10, false, false, &s), 11.0);
    assert_eq!(scaled_cap(1000, false, false, &s), 100.0);
}
#[test] fn t_lerp_curve() {
    let s = CurveSettings { hi: [4.0, 2.0, 6.0, 8.0], lo: [40.0, 20.0, 60.0, 80.0], clamp_hi: 1.0 };
    // flag: d=8,c=6,b=2,a=4: t=(|3|-8)/(6-8)=2.5 -> clamp 1 -> 2+(4-2)*1=4
    assert_eq!(lerp_curve(3.0, true, &s), 4.0);
    // t=(|9|-8)/(6-8)=-0.5 -> u=0 -> 2
    assert_eq!(lerp_curve(9.0, true, &s), 2.0);
}
#[test] fn t_source_scale() {
    assert_eq!(source_scale(Some(2.0), 3.0, 4.0, 5.0), 34.0);
    assert_eq!(source_scale(None, 3.0, 4.0, 5.0), 0.0);
}
#[test] fn t_actor_amount() {
    assert_eq!(actor_amount(Some((2.0, 50)), 100.0, |av| { assert_eq!(av, 0x10); 2.0 }), 10000.0);
    assert_eq!(actor_amount(Some((0.0, 50)), 100.0, |_| 0.0), 100.0);
    assert_eq!(actor_amount(Some((2.0, 0)), 100.0, |_| 2.0), 0.0);
    assert_eq!(actor_amount(None, 100.0, |_| 2.0), 0.0);
}
#[test] fn t_round_scale() {
    // level -5 -> scale<0 -> scale=10; value<=0 -> result=value; |value|>=1 -> round seam
    assert_eq!(round_scale(-2.0, -5.0, |v, _| v * 10.0), -20.0);
    // scale=10 -> pow=31.6228; result=0.125+0.5*0.75*0.03162*31.6228 ~= 0.49997 (<1, returned as-is)
    assert!((round_scale(0.5, -5.0, |_, _| 99.0) - 0.49996707).abs() < 1e-6);
    // value>0: scale=(30/10)=3 -> pow(3,1.5)=5.196; result=2*0.25+2*0.75*0.03162*5.196 ~= 0.746
    let r = round_scale(2.0, 30.0, |_, _| 99.0);
    assert!((r - 0.7464).abs() < 0.01, "r={r}");
}

// ---------- m02 ----------
#[test] fn t_resist_formula() {
    let s = ResistSettings { level_cap: 100.0, mult_sum1: 2.0, mult_sum2: 3.0, av_coeff: 1.0, ratio_lo: 0.0, level_coeff: 1.0, ratio_boost: 1.0, level_boost: 1.0, ratio_default: 1.0, flag_a_mult: 1.0 };
    // sum=(1-1)+(1-0)=1 -> mult=2; value=10; ratio=(0+50)/(100-0)=0.5; level=1*10*2=20; else ratio*=1; level=(1-0.5)*20=10
    assert_eq!(resist_formula(50.0, false, false, false, false, &s, |i| if i == 30 { 1.0 } else { 0.0 }, |_| false, |_| 10.0), 10.0);
    // perk present and not skip -> mult reset to 1 -> level=(0.5)*10=5
    assert_eq!(resist_formula(50.0, false, false, false, false, &s, |i| if i == 30 { 1.0 } else { 0.0 }, |_| true, |_| 10.0), 5.0);
}
#[test] fn t_skill_value() {
    let s = SkillSettings { bonus_hi: 110.0, bonus_lo: 10.0, extra_coeff: 1.0, cap_hi: 210.0, cap_lo: 10.0 };
    // a=100/10=10,b=50/10=5; bonus=(110-10)*50/100=50; extra=min(10,5)*1=5; cap=(200*50/100)+10=110
    // total=10+10+50+5=75; result=min(75,110)=75 -> *10=750
    assert_eq!(skill_value(50, 100.0, 50.0, None, &s, |v, _| v), 750.0);
    // output: old=round(10*100)=1000, new=round(75*100)=7500; new>old -> no write
    let mut out = -1;
    skill_value(50, 100.0, 50.0, Some(&mut out), &s, |v, _| v);
    assert_eq!(out, -1);
    // reversed magnitudes: a=5,b=10 -> high=10,total=5+10+50+5=70... use skill 0: bonus 0, cap 10, total=10+10+0+5=25 -> result 10
    let mut out2 = -1;
    let r = skill_value(0, 100.0, 50.0, Some(&mut out2), &s, |v, _| v);
    assert_eq!(r, 100.0);
    // old=1000, new=1000 -> new<=old -> out = (10+0.10000000149011612-10)*100/200 = 0 (truncation)
    assert_eq!(out2, 0);
    // range is the float subtraction widened to double: cap_hi-cap_lo in
    // float is 2.0302838683128357; total 10 exceeds cap 1.4782192707061768,
    // so the result is the cap -> *10 = 14.78219223022461 (double-subtraction
    // range would give 14.782191276550293).
    let s2 = SkillSettings { bonus_hi: 0.0, bonus_lo: 0.0, extra_coeff: 0.0, cap_hi: 2.9603264331817627, cap_lo: 0.930042564868927 };
    assert_eq!(skill_value(27, 100.0, 50.0, None, &s2, |v, _| v), 14.78219223022461);
}
#[test] fn t_dual_adjust() {
    let s = DualSettings { base_coeff: 2.0, exp_base: 1.0, second_divisor: 4.0, mod_a: 3.0, mod_b: 5.0, alt_first: 7.0, alt_second: 11.0, mod_c: 13.0, mod_d: 17.0, mod_e: 19.0, shared: 23.0 };
    let (mut f, mut sec) = (0.0, 0.0);
    // base=2*8/2=8; exponent=1/2; scaled=sqrt(8)=2.828; second=2.828/2/4=0.3536
    // mode 3: first += 23*2*first -> first*47; second likewise
    dual_adjust(&mut f, &mut sec, 2.0, 8.0, 3, false, 1.0, 1.0, 2.0, false, &s);
    assert!((f - 2.8284271 * 47.0).abs() < 0.01, "f={f}");
    assert!((sec - 0.3535534 * 47.0).abs() < 0.01, "sec={sec}");
    // mode 2 without alternate: unchanged after base assignment
    let (mut f2, mut s2) = (0.0, 0.0);
    dual_adjust(&mut f2, &mut s2, 2.0, 8.0, 2, false, 1.0, 1.0, 2.0, false, &s);
    assert!((f2 - 2.8284271).abs() < 1e-5);
    // mode 1 no alternate no skip: first += 3*1*first -> *4; second += 5*1*second -> *6
    let (mut f3, mut s3) = (0.0, 0.0);
    dual_adjust(&mut f3, &mut s3, 2.0, 8.0, 1, false, 1.0, 9.0, 9.0, false, &s);
    assert!((f3 - 2.8284271 * 4.0).abs() < 1e-4);
    assert!((s3 - 0.3535534 * 6.0).abs() < 1e-4);
}
#[test] fn t_single_adjust() {
    let s = SingleSettings { divisor: 2.0, plain_c8: 3.0, plain_bc: 5.0, mod_ac: 7.0, mod_c4: 11.0, mod_b8: 13.0 };
    let mut out = 0.0;
    // t=10/5/2=1; mode3: out = 1*2*5+1 = 11
    single_adjust(&mut out, 5.0, 10.0, 3, false, 1.0, 1.0, 2.0, false, &s);
    assert_eq!(out, 11.0);
    // mode1 no alt no skip: out += out*primary*mod_ac = 1+7=8
    single_adjust(&mut out, 5.0, 10.0, 1, false, 1.0, 1.0, 2.0, false, &s);
    assert_eq!(out, 8.0);
    // mode1 alternate -> shared alt branch: out = t*secondary*plain_c8 + t = 1*4*3+1=13
    single_adjust(&mut out, 5.0, 10.0, 1, true, 1.0, 4.0, 2.0, false, &s);
    assert_eq!(out, 13.0);
    // mode2 no alternate: out stays t=1
    single_adjust(&mut out, 5.0, 10.0, 2, false, 1.0, 4.0, 2.0, false, &s);
    assert_eq!(out, 1.0);
}
#[test] fn t_pow_adjust() {
    let s = PowSettings { divisor: 1.0, recip: 2.0, plain_ec: 3.0, plain_e0: 5.0, mod_d0: 7.0, mod_e8: 11.0, mod_dc: 13.0 };
    let mut out = 0.0;
    // x=16/4/1=4; y=1/2; r=2; mode3: out += out*3*5 = 2+30=32
    pow_adjust(&mut out, 4.0, 16.0, 3, false, 1.0, 1.0, 3.0, false, &s);
    assert_eq!(out, 32.0);
    // mode1, b5=true -> falls into case2: b5 && !b9 -> out += out*f7*plain_ec = 2+2*2*3=14
    pow_adjust(&mut out, 4.0, 16.0, 1, true, 1.0, 2.0, 3.0, false, &s);
    assert_eq!(out, 14.0);
    // mode1, b5=false, b9=false: out += out*f6*mod_d0 = 2+2*2*7=30
    pow_adjust(&mut out, 4.0, 16.0, 1, false, 2.0, 1.0, 3.0, false, &s);
    assert_eq!(out, 30.0);
    // mode 9: no change beyond base
    pow_adjust(&mut out, 4.0, 16.0, 9, false, 2.0, 1.0, 3.0, false, &s);
    assert_eq!(out, 2.0);
}
#[test] fn t_scale_setting() {
    let mut fb = 7.0f32;
    assert_eq!(scale_setting(2.0, Some(3.0), &mut fb), 6.0);
    assert_eq!(fb, 7.0);
    assert_eq!(scale_setting(2.0, None, &mut fb), 0.0);
    // absent setting writes 0.0 into the shared fallback slot
    assert_eq!(fb, 0.0);
}
#[test] fn t_rotation_from_values() {
    let s = RotationSettings { sentinel: -999.0, lo: -1.0, hi: 1.0, identity: [1.0, 0.0, 0.0, 0.0] };
    let mut vals = [0.0f32; 17];
    vals[14] = 0.5; vals[15] = -999.0; vals[16] = 2.0;
    // a1=get(16)=2 -> clamp 1; a0=get(15)=sentinel -> 0; a2=get(14)=0.5
    let seen = RefCell::new((0.0, 0.0, 0.0));
    let r = rotation_from_values(&vals, &s, |x, y, z| { *seen.borrow_mut() = (x, y, z); [1.0, 0.0, 0.0, 0.0] });
    assert_eq!(r, 0);
    assert_eq!(*seen.borrow(), (1.0, 0.0, 0.5));
    let r2 = rotation_from_values(&vals, &s, |_, _, _| [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(r2, 1);
    // short slice: all gets default 0
    let r3 = rotation_from_values(&[0.0; 3], &s, |x, y, z| { assert_eq!((x, y, z), (0.0, 0.0, 0.0)); [1.0, 0.0, 0.0, 0.0] });
    assert_eq!(r3, 0);
}
#[test] fn t_fade_toggle() {
    let mut st = FadeState::default();
    let log = RefCell::new(Vec::new());
    fade_toggle(&mut st, true, false, |v, a, b, c, d, e| log.borrow_mut().push((v, a, b, c, d, e)));
    assert_eq!(*log.borrow(), vec![(1.0, true, true, true, true, true)]);
    assert!(st.f18e && st.f18b);
    fade_toggle(&mut st, true, false, |_, _, _, _, _, _| panic!());
    fade_toggle(&mut st, false, true, |v, a, b, c, d, e| log.borrow_mut().push((v, a, b, c, d, e)));
    assert_eq!(log.borrow()[1], (0.0, true, true, true, true, false));
    assert!(!st.f18e && st.f189);
}
#[test] fn t_dispatch_pair() {
    let log = RefCell::new(Vec::new());
    dispatch_pair(1, 2, 3, 4, |a, b, c, d| log.borrow_mut().push(format!("first:{a}{b}{c}{d}")), |a, b, c, d| log.borrow_mut().push(format!("second:{a}{b}{c}{d}")));
    assert_eq!(*log.borrow(), vec!["first:1234", "second:1234"]);
}
#[test] fn t_best_fraction() {
    // i=-1: 0.5 valid best; i=0: 0.7 best; i=1: 2.0 invalid; rest 0
    assert_eq!(best_fraction_index(|i| match i { -1 => 0.5, 0 => 0.7, 1 => 2.0, _ => 0.0 }), 0);
    assert_eq!(best_fraction_index(|_| 0.0), -1);
    assert_eq!(best_fraction_index(|i| if i == 14 { 1.0 } else { 0.0 }), 14);
}
#[test] fn t_stick_normalize() {
    let s = StickSettings { gx: 2.0, gy: 4.0, scale_const: 1.0, hi: 10.0, sat: 8.0, ratio: 0.5 };
    let mut st = StickState { values: vec![0.0; 12], x: 0.0, y: 0.0 };
    // range x: tmp=2 -> max 2, min 1; range y: tmp=4 -> max 4, min 2
    // newX=3 -> clamp 2; >=0: set(10, 2/2=1), set(9,0). newY=-3 -> clamp -2? minY=2, -3<2 -> newY=2?? no: newY<minY -> newY=minY=2
    stick_normalize(&mut st, true, 3.0, -3.0, &s);
    assert_eq!(st.values[10], 1.0);
    assert_eq!((st.x, st.y), (2.0, 2.0));
    // disabled: no change
    let mut st2 = StickState { values: vec![0.0; 12], x: 0.0, y: 0.0 };
    stick_normalize(&mut st2, false, 3.0, 3.0, &s);
    assert_eq!(st2.values, vec![0.0; 12]);
    // negative branch: newX=-1.5 within [minX=1? no -1.5 < 1 -> clamped to 1]... use gx negative range instead:
    let s2 = StickSettings { gx: -2.0, ..s };
    let mut st3 = StickState { values: vec![0.0; 12], x: 0.0, y: 0.0 };
    // range x: tmp=-2 -> max=0 (tmp<0), min=0*0.5=0; newX=-1 -> <min 0? no, -1<0 -> newX=minX=0
    stick_normalize(&mut st3, true, -1.0, 0.0, &s2);
    assert_eq!(st3.x, 0.0);
}
#[test] fn t_bounded_get_15() {
    assert_eq!(bounded_get_15(&[1.0, 2.0, 3.0], 1), 2.0);
    assert_eq!(bounded_get_15(&[1.0], 15), 0.0);
    assert_eq!(bounded_get_15(&[1.0], -1), 0.0);
    let v: Vec<f32> = (0..20).map(|i| i as f32).collect();
    assert_eq!(bounded_get_15(&v, 14), 14.0);
    assert_eq!(bounded_get_15(&v, 16), 0.0);
}

// ---------- m03 ----------
#[test] fn t_bounded_sets() {
    let mut v = [0.0f32; 20];
    set_bounded_17(&mut v, 16, 5.0); assert_eq!(v[16], 5.0);
    set_bounded_17(&mut v, 17, 9.0); assert_eq!(v[17], 0.0);
    set_bounded_17(&mut v, -1, 9.0);
    set_bounded_16(&mut v, 15, 7.0); assert_eq!(v[15], 7.0);
    set_bounded_16(&mut v, 16, 9.0); assert_eq!(v[16], 5.0);
    let mut w = [0.0f32; 4];
    set_bounded_1(&mut w, 0, 3.0); assert_eq!(w[0], 3.0);
    set_bounded_1(&mut w, 1, 9.0); assert_eq!(w[1], 0.0);
}
#[test] fn t_bounded_gets() {
    let v: Vec<f32> = (0..20).map(|i| i as f32 + 100.0).collect();
    assert_eq!(bounded_get_16(&v, 15), 115.0);
    assert_eq!(bounded_get_16(&v, 16), 0.0);
    assert_eq!(bounded_get_16(&v, -2), 0.0);
    assert_eq!(first_only_get(&v, 0), 100.0);
    assert_eq!(first_only_get(&v, 1), 0.0);
    assert_eq!(first_only_get(&v, -1), 0.0);
}
#[test] fn t_blend_values() {
    let mine = vec![1.0, 2.0];
    let other = BlendSource { usable: true, kind: 7, values: vec![3.0, 4.0] };
    let log = RefCell::new(Vec::new());
    // factor 1 -> direct copy via set seam
    let changed = blend_values(&mine, 7, Some(&other), false, 1.0, true, false, |v, t, e| (v - t).abs() <= e, |i, v| { log.borrow_mut().push((i, v)); true });
    assert!(changed);
    assert_eq!(*log.borrow(), vec![(0, 3.0), (1, 4.0)]);
    // kind mismatch -> false, no sets
    let bad = BlendSource { kind: 8, ..BlendSource { usable: true, kind: 8, values: vec![3.0, 4.0] } };
    assert!(!blend_values(&mine, 7, Some(&bad), false, 1.0, true, false, |_, _, _| false, |_, _| panic!()));
    // no other -> false
    assert!(!blend_values(&mine, 7, None, false, 1.0, true, false, |_, _, _| false, |_, _| panic!()));
    // factor 0.5 blend: mixed = mine*0.5 + other*0.5
    let log2 = RefCell::new(Vec::new());
    blend_values(&mine, 7, Some(&other), false, 0.5, true, false, |_, _, _| false, |i, v| { log2.borrow_mut().push((i, v)); true });
    assert_eq!(*log2.borrow(), vec![(0, 2.0), (1, 3.0)]);
    // includeZero=false and source value ~0 -> skipped
    let zero_src = BlendSource { usable: true, kind: 7, values: vec![0.0, 4.0] };
    let log3 = RefCell::new(Vec::new());
    blend_values(&mine, 7, Some(&zero_src), false, 1.0, false, false, |v, t, e| (v - t).abs() <= e, |i, v| { log3.borrow_mut().push((i, v)); true });
    assert_eq!(*log3.borrow(), vec![(1, 4.0)]);
}
#[test] fn t_copy_values() {
    let mut target = CopyTarget { values: vec![9.0, 9.0, 9.0] };
    let other = CopySource { ready: true, kind: 5, scalar: 2.5, values: vec![1.0, 2.0] };
    let log = RefCell::new(Vec::new());
    copy_values(&mut target, Some(&other), |e| log.borrow_mut().push(e));
    assert_eq!(target.values, vec![1.0, 2.0]);
    assert_eq!(*log.borrow(), vec!["kind:5", "scalar:2.5", "resize:2:true"]);
    // not ready -> untouched, no events
    let mut target2 = CopyTarget { values: vec![9.0] };
    copy_values(&mut target2, Some(&CopySource { ready: false, ..other }), |_| panic!());
    assert_eq!(target2.values, vec![9.0]);
    copy_values(&mut target2, None, |_| panic!());
}
#[test] fn t_sets_differ() {
    let mine = (3, vec![1.0, 2.0]);
    assert!(!sets_differ(mine.0, &mine.1, Some(&SetView { ready: true, kind: 3, values: vec![1.0, 2.0] })));
    assert!(sets_differ(mine.0, &mine.1, Some(&SetView { ready: true, kind: 3, values: vec![1.0, 9.0] })));
    assert!(sets_differ(mine.0, &mine.1, Some(&SetView { ready: true, kind: 4, values: vec![1.0, 2.0] })));
    assert!(sets_differ(mine.0, &mine.1, None));
    assert!(sets_differ(mine.0, &mine.1, Some(&SetView { ready: true, kind: 3, values: vec![1.0] })));
}
#[test] fn t_max_valid() {
    assert_eq!(max_valid(&[1.0, 5.0, 3.0], |i| i != 1), 3.0);
    assert_eq!(max_valid(&[-1.0], |_| true), 0.0);
    assert_eq!(max_valid(&[], |_| true), 0.0);
}
#[test] fn t_all_nonpositive() {
    assert!(all_accepted_nonpositive(&[0.0, -1.0], |_| true));
    assert!(!all_accepted_nonpositive(&[0.0, 1.0], |_| true));
    assert!(all_accepted_nonpositive(&[5.0], |_| false));
}
#[test] fn t_blend_step() {
    let mine = vec![0.0, 10.0];
    let other = BlendOther { blendable: true, kind: 2, values: vec![3.0, 4.0], rate: 2.0 };
    let log = RefCell::new(Vec::new());
    // step = 1 * (0.5 + 0.25*2) = 1; i0: diff 3, dist 3 >= 1, diff>0 -> set 0+1=1; i1: diff -6, dist>=1, diff<0 -> set 10-1=9
    let ok = blend_step(&mine, 2, Some(&other), 1.0, 0.5, 0.25, || true, |_| true, |i, v| log.borrow_mut().push((i, v)));
    assert!(ok);
    assert_eq!(*log.borrow(), vec![(0, 1.0), (1, 9.0)]);
    // step<=0 -> false
    assert!(!blend_step(&mine, 2, Some(&other), 0.0, 0.5, 0.25, || true, |_| true, |_, _| panic!()));
    // snap when dist < step: big step
    let log2 = RefCell::new(Vec::new());
    blend_step(&mine, 2, Some(&other), 100.0, 1.0, 0.0, || true, |_| true, |i, v| log2.borrow_mut().push((i, v)));
    assert_eq!(*log2.borrow(), vec![(0, 3.0), (1, 4.0)]);
    // incompatible -> false
    assert!(!blend_step(&mine, 2, Some(&other), 1.0, 0.5, 0.25, || false, |_| true, |_, _| panic!()));
}

// ---------- m04 ----------
#[test] fn t_copy_if_kind() {
    let mut mine = KindCopy { values: vec![9.0, 9.0, 9.0] };
    let other = KindSource { kind: 4, scalar: 1.5, values: vec![7.0, 8.0] };
    let log = RefCell::new(Vec::new());
    copy_if_kind_matches(&mut mine, 4, &other, |e| log.borrow_mut().push(e));
    assert_eq!(mine.values, vec![7.0, 8.0]);
    assert_eq!(*log.borrow(), vec!["scalar:1.5", "resize:2:true"]);
    let mut mine2 = KindCopy { values: vec![9.0] };
    copy_if_kind_matches(&mut mine2, 5, &other, |_| panic!());
    assert_eq!(mine2.values, vec![9.0]);
}
#[test] fn t_lookup_transform() {
    // node present, object with data, transform yields 5, lookup yields 9
    assert_eq!(lookup_transform(true, || Some(true), || Some(5), |v| { assert_eq!(v, 5); Some(9) }), Some(9));
    // no data -> None, transform/lookup never called
    assert_eq!(lookup_transform(true, || Some(false), || panic!(), |_| panic!()), None);
    // transform yields nothing -> None
    assert_eq!(lookup_transform(true, || Some(true), || None, |_| panic!()), None);
    // no node -> None
    assert_eq!(lookup_transform(false, || panic!(), || panic!(), |_| panic!()), None);
}
#[test] fn t_copy_strided() {
    let src = vec![[1, 2, 3], [4, 5, 6]];
    let mut dest = vec![[0, 0, 0]; 4];
    let log = RefCell::new(Vec::new());
    copy_strided(true, Some(&src), Some((&mut dest, 2)), 2, true, |f| log.borrow_mut().push(f));
    assert_eq!(dest, vec![[1, 2, 3], [0, 0, 0], [4, 5, 6], [0, 0, 0]]);
    assert_eq!(*log.borrow(), vec![1]);
    // no geometry -> nothing
    let mut dest2 = vec![[0, 0, 0]; 2];
    copy_strided(false, Some(&src), Some((&mut dest2, 1)), 2, true, |_| panic!());
    // no extra -> nothing
    copy_strided(true, None, Some((&mut dest2, 1)), 2, true, |_| panic!());
    // no dest -> nothing (and no notify)
    copy_strided(true, Some(&src), None, 2, true, |_| panic!());
}
#[test] fn t_gated_update() {
    let log = RefCell::new(Vec::new());
    gated_update(Some(()), 5.0, || { log.borrow_mut().push("manager".into()); true },
        |n| { log.borrow_mut().push(format!("acquire:{n}")); true },
        || { log.borrow_mut().push("snapshot".into()); (3, 0, false) },
        |v| log.borrow_mut().push(format!("update:{v}")),
        || log.borrow_mut().push("release".into()));
    assert_eq!(*log.borrow(), vec!["manager", "acquire:1", "snapshot", "update:5", "release"]);
    // negative value -> nothing
    gated_update(Some(()), -1.0, || panic!(), |_| panic!(), || panic!(), |_| panic!(), || panic!());
    // no object -> nothing
    gated_update(None::<()>, 5.0, || panic!(), |_| panic!(), || panic!(), |_| panic!(), || panic!());
    // lock denied -> no snapshot/update/release
    let log2 = RefCell::new(Vec::<String>::new());
    gated_update(Some(()), 5.0, || true, |_| false, || panic!(), |_| panic!(), || log2.borrow_mut().push("release".into()));
    assert!(log2.borrow().is_empty());
    // state.first == 0 -> snapshot but no update, still release
    let log3 = RefCell::new(Vec::<String>::new());
    gated_update(Some(()), 5.0, || true, |_| true, || (0, 0, false), |_| panic!(), || log3.borrow_mut().push("release".into()));
    assert_eq!(*log3.borrow(), vec!["release"]);
}
#[test] fn t_bounding_sphere() {
    // min/max loop covers points[0..count-1]; radius loop covers all points.
    let pts = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [100.0, 0.0, 0.0]];
    let (center, radius) = bounding_sphere(&pts, 3, [0.0, 0.0, 0.0]);
    // min/max over first 2 points: min 0, max 2 -> center 1; radius over all: max dist from 1 is 99
    assert_eq!(center, [1.0, 0.0, 0.0]);
    assert_eq!(radius, 99.0);
    let (c0, r0) = bounding_sphere(&pts, 0, [7.0, 8.0, 9.0]);
    assert_eq!((c0, r0), ([7.0, 8.0, 9.0], 0.0));
    let (c1, r1) = bounding_sphere(&[[3.0, 4.0, 0.0]], 1, [0.0; 3]);
    assert_eq!((c1, r1), ([3.0, 4.0, 0.0], 0.0));
}
#[test] fn t_map_lookup_pair() {
    let log = RefCell::new(Vec::new());
    let (mut inner, mut leaf) = (None, None);
    let found = map_lookup_pair(&mut inner, &mut leaf, || Some((11, 22)), |e| log.borrow_mut().push(e));
    assert!(found);
    assert_eq!((inner, leaf), (Some(11), Some(22)));
    assert_eq!(*log.borrow(), vec!["enter", "leave"]);
    let (mut i2, mut l2) = (None, None);
    assert!(!map_lookup_pair(&mut i2, &mut l2, || None, |_| {}));
    assert_eq!((i2, l2), (None, None));
}
#[test] fn t_name_lookup() {
    let log = RefCell::new(Vec::new());
    // direct hit
    assert!(name_lookup(Some("abc"), ".nif", |n| { log.borrow_mut().push(n.to_string()); if n == "abc" { Some(1) } else { None } }, |_| {}));
    assert_eq!(*log.borrow(), vec!["abc"]);
    // extension fallback: "a.b" -> try "a" + ".nif" = "a.nif"
    let log2 = RefCell::new(Vec::new());
    assert!(name_lookup(Some("a.b"), ".nif", |n| { log2.borrow_mut().push(n.to_string()); if n == "a.nif" { Some(2) } else { None } }, |t| log2.borrow_mut().push(format!("touch:{t}"))));
    assert_eq!(*log2.borrow(), vec!["a.b", "a.nif", "touch:2"]);
    assert!(!name_lookup(Some(""), ".nif", |_| panic!(), |_| panic!()));
    assert!(!name_lookup(None, ".nif", |_| panic!(), |_| panic!()));
}
#[test] fn t_total_by_type() {
    let entries = vec![(10u32, 1u32), (20, 2), (30, 3)];
    assert_eq!(total_by_type(&entries, 0, |_| {}), 60);
    assert_eq!(total_by_type(&entries, 1, |_| {}), 6);
    assert_eq!(total_by_type(&entries, 9, |_| {}), 0);
}
#[test] fn t_sweep_entries() {
    let entries = vec![
        SweepEntry { key: 5, refs: 1, present: true, alive: true },
        SweepEntry { key: 6, refs: 2, present: true, alive: false },
        SweepEntry { key: 7, refs: 2, present: true, alive: true },
        SweepEntry { key: 8, refs: 2, present: false, alive: false },
    ];
    let log = RefCell::new(Vec::new());
    let mut active = true;
    sweep_entries(&entries, &mut active, |e| log.borrow_mut().push(e));
    // key5 removed; key6 not alive -> busy + cleanup; key7 cleanup; key8 skipped
    assert_eq!(*log.borrow(), vec!["enter", "remove:5", "cleanup:6", "cleanup:7", "leave"]);
    assert!(active); // busy -> stays active
    let entries2 = vec![SweepEntry { key: 1, refs: 3, present: true, alive: true }];
    let mut active2 = true;
    sweep_entries(&entries2, &mut active2, |_| {});
    assert!(!active2);
}
#[test] fn t_ensure_capacity() {
    // context with amount>0 for both -> no growth
    let counts = RefCell::new([0u32, 0]);
    ensure_capacity([0, 0], Some((5, 5)), |_| {}, |i| counts.borrow()[i], |_| panic!());
    // context amount 0 for slot 0 -> margin 10; count 0 + 10 > capacity 5 -> grow until count reaches 10
    let counts2 = RefCell::new([0u32, 100]);
    let grows = RefCell::new(Vec::new());
    ensure_capacity([5, 200], Some((0, 5)),
        |e| { let _ = e; },
        |i| counts2.borrow()[i],
        |i| { grows.borrow_mut().push(i); });
    assert_eq!(*grows.borrow(), vec![0]);
    // no context: margin 0; count == capacity -> no growth; count > capacity -> grow once then count unchanged -> break
    let grows2 = RefCell::new(0);
    ensure_capacity([5, 5], None, |_| {}, |_| 7, |_| { *grows2.borrow_mut() += 1; });
    assert_eq!(*grows2.borrow(), 2);
}
#[test] fn t_forward_retained() {
    let log = RefCell::new(Vec::new());
    forward_retained(Some(42), |o| log.borrow_mut().push(format!("call:{o:?}")), |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["retain:42", "call:Some(42)", "release:42"]);
    let log2 = RefCell::new(Vec::new());
    forward_retained(None, |o| log2.borrow_mut().push(format!("call:{o:?}")), |e| log2.borrow_mut().push(e));
    assert_eq!(*log2.borrow(), vec!["call:None"]);
}
#[test] fn t_cache_lookup() {
    let log = RefCell::new(Vec::new());
    let (mut model, mut dirty) = (None, false);
    let found = cache_lookup(&mut model, &mut dirty, || Some(77), || { log.borrow_mut().push("tick".into()); 1234 }, |e| log.borrow_mut().push(e));
    assert!(found);
    assert_eq!(model, Some(77));
    assert!(dirty);
    assert_eq!(*log.borrow(), vec!["enter", "tick", "growcache", "use", "flag", "leave"]);
    let (mut m2, mut d2) = (None, false);
    assert!(!cache_lookup(&mut m2, &mut d2, || None, || panic!(), |_| {}));
    assert_eq!((m2, d2), (None, false));
}

// ---------- m05 ----------
#[test] fn t_apply_to_cells() {
    let cells = [[Cell { f10: 1, f14: 1 }, Cell { f10: 0, f14: 1 }], [Cell { f10: 1, f14: 1 }, Cell { f10: 1, f14: 0 }]];
    let log = RefCell::new(Vec::new());
    apply_to_cells(0.5, Some(&cells), false, |g, c, v| log.borrow_mut().push((g, c, v)));
    assert_eq!(*log.borrow(), vec![(0, 0, 0.5), (1, 0, 0.5)]);
    // out-of-range values and missing rows: no calls
    apply_to_cells(1.5, Some(&cells), false, |_, _, _| panic!());
    apply_to_cells(-0.5, Some(&cells), false, |_, _, _| panic!());
    apply_to_cells(0.5, None, false, |_, _, _| panic!());
}
#[test] fn t_matrix_multiply() {
    let a = Matrix { rows: 2, columns: 2, values: vec![1.0, 2.0, 3.0, 4.0] };
    let b = Matrix { rows: 2, columns: 2, values: vec![5.0, 6.0, 7.0, 8.0] };
    let log = RefCell::new(Vec::new());
    let r = matrix_multiply(&a, &b, |_, code| log.borrow_mut().push(code));
    assert_eq!((r.rows, r.columns), (2, 2));
    assert_eq!(r.values, vec![19.0, 22.0, 43.0, 50.0]);
    assert!(log.borrow().is_empty());
    // mismatched inner dims -> error seam with code 0x113, still computes with b.rows as inner bound
    let b2 = Matrix { rows: 3, columns: 1, values: vec![1.0, 1.0, 1.0] };
    let r2 = matrix_multiply(&a, &b2, |_, code| log.borrow_mut().push(code));
    assert_eq!(*log.borrow(), vec![0x113]);
    assert_eq!((r2.rows, r2.columns), (2, 1));
}
#[test] fn t_matrix_transpose() {
    let m = Matrix { rows: 2, columns: 3, values: vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0] };
    let t = matrix_transpose(&m);
    assert_eq!((t.rows, t.columns), (3, 2));
    assert_eq!(t.values, vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
}
#[test] fn t_init_grid_set() {
    let g = init_grid_set(true).unwrap();
    assert_eq!((g[0].rows, g[0].columns, g[0].values.len()), (0x32, 1, 0x32));
    assert_eq!((g[1].rows, g[1].values.len()), (0x1e, 0x1e));
    assert_eq!((g[2].rows, g[2].values.len()), (0x32, 0x32));
    assert!(g[0].values.iter().all(|&v| v == 0.0));
    assert!(init_grid_set(false).is_none());
}
#[test] fn t_copy_grid() {
    let mut src = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    src[0][0] = Matrix { rows: 1, columns: 2, values: vec![5.0, 6.0] };
    src[1][1] = Matrix { rows: 1, columns: 1, values: vec![9.0] };
    let mut dst = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    // first==second (both false) -> copy condition true for every non-empty cell
    copy_grid(Some(&src), Some(&mut dst), false, false);
    assert_eq!(dst[0][0].values, vec![5.0, 6.0]);
    assert_eq!(dst[1][1].values, vec![9.0]);
    // first=true, second=false: copy only row 0; row 1 sized but zero-filled
    let mut dst2 = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    copy_grid(Some(&src), Some(&mut dst2), true, false);
    assert_eq!(dst2[0][0].values, vec![5.0, 6.0]);
    assert_eq!(dst2[1][1].values, vec![0.0]);
    copy_grid(None, Some(&mut dst2), false, false);
    copy_grid(Some(&src), None, false, false);
}
#[test] fn t_combine_grid() {
    let mut a = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    a[0][0] = Matrix { rows: 1, columns: 2, values: vec![1.0, 2.0] };
    let mut b = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    b[0][0] = Matrix { rows: 1, columns: 2, values: vec![10.0, 20.0] };
    let mut out = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    combine_grid(Some(&a), Some(&b), Some(&mut out), false, 0.0);
    assert_eq!(out[0][0].values, vec![11.0, 22.0]);
    // a missing -> copy of b
    let mut out2 = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    combine_grid(None, Some(&b), Some(&mut out2), false, 0.0);
    assert_eq!(out2[0][0].values, vec![10.0, 20.0]);
    // rms cap: values [3,4] rows=1 -> sumsq=25, rms=sqrt(25/1)=5 > max 2.5 -> scale 0.5
    let mut a3 = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    a3[0][0] = Matrix { rows: 1, columns: 2, values: vec![3.0, 4.0] };
    let mut b3 = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    b3[0][0] = Matrix { rows: 1, columns: 2, values: vec![0.0, 0.0] };
    let mut out3 = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    combine_grid(Some(&a3), Some(&b3), Some(&mut out3), false, 2.5);
    assert_eq!(out3[0][0].values, vec![1.5, 2.0]);
}
#[test] fn t_diff_grid() {
    let mut a = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    a[0][1] = Matrix { rows: 1, columns: 2, values: vec![1.0, 5.0] };
    a[1][0] = Matrix { rows: 1, columns: 1, values: vec![7.0] };
    let mut b = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    b[0][1] = Matrix { rows: 1, columns: 2, values: vec![2.0, 1.0] };
    b[1][0] = Matrix { rows: 1, columns: 1, values: vec![8.0] };
    let mut out = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    diff_grid(Some(&a), Some(&b), Some(&mut out), false);
    assert_eq!(out[0][1].values, vec![1.0, -4.0]);
    assert_eq!(out[1][0].values, vec![1.0]);
    // copy=true: row 1 copied from a instead of differenced
    let mut out2 = [[Matrix::empty(), Matrix::empty()], [Matrix::empty(), Matrix::empty()]];
    diff_grid(Some(&a), Some(&b), Some(&mut out2), true);
    assert_eq!(out2[1][0].values, vec![7.0]);
    assert_eq!(out2[0][1].values, vec![1.0, -4.0]);
}
#[test] fn t_sample_front() {
    let sizes = [2usize, 3];
    // slot = b + a*2 = 1 + 0 = 1 -> size 3; index 2 < 3 -> front 42, buffer freed
    let log = RefCell::new(Vec::new());
    let r = sample_front(true, &sizes, 0, 1, 2, |slot, idx| { assert_eq!((slot, idx), (1, 2)); Some((42.0, true)) }, |e| log.borrow_mut().push(e));
    assert_eq!(r, 42.0);
    assert_eq!(*log.borrow(), vec!["free"]);
    // index out of range -> 0, no fetch
    assert_eq!(sample_front(true, &sizes, 0, 1, 3, |_, _| panic!(), |_| panic!()), 0.0);
    // no owner -> 0
    assert_eq!(sample_front(false, &sizes, 0, 1, 0, |_, _| panic!(), |_| panic!()), 0.0);
}
#[test] fn t_set_sample_delta() {
    let log = RefCell::new(Vec::new());
    set_sample_delta(true, 1, 0, 0, 10.0, |slot| { assert_eq!(slot, 2); 5 }, |a, b, i| { assert_eq!((a, b, i), (1, 0, 0)); 4.0 }, |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["assign:2:6"]);
    // index beyond size -> nothing
    set_sample_delta(true, 1, 0, 9, 10.0, |_| 5, |_, _, _| panic!(), |_| panic!());
    // no owner -> nothing
    set_sample_delta(false, 1, 0, 0, 10.0, |_| panic!(), |_, _, _| panic!(), |_| panic!());
}
#[test] fn t_manager_part_call() {
    let log = RefCell::new(Vec::new());
    let r = manager_part_call(true, 10, 20, 30, || log.borrow_mut().push("init".into()), |z, b, c, a| { log.borrow_mut().push(format!("call:{z}:{b}:{c}:{a}")); 99 });
    assert_eq!(r, 99);
    assert_eq!(*log.borrow(), vec!["call:0:20:30:10"]);
    let r2 = manager_part_call(false, 1, 2, 3, || log.borrow_mut().push("init".into()), |_, _, _, _| 7);
    assert_eq!(r2, 7);
    assert_eq!(log.borrow()[1], "init");
}
#[test] fn t_total_size() {
    let g = GrowthGroups { lists: [vec![vec![1, 2], vec![3]], vec![vec![4, 5, 6]]] };
    // 0x24 + (2*16 + (2+1)*6) + (1*16 + 3*6) = 36 + 50 + 34 = 120
    assert_eq!(total_size(Some(&g)), 120);
    assert_eq!(total_size(None), 0);
    let empty = GrowthGroups { lists: [vec![], vec![]] };
    assert_eq!(total_size(Some(&empty)), 36);
}
#[test] fn t_morph_apply() {
    let mut pts = vec![[1.0, 1.0, 1.0], [2.0, 2.0, 2.0], [3.0, 3.0, 3.0]];
    morph_apply(Some(2), &mut pts, &[[10.0, 0.0, 0.0], [0.0, 10.0, 0.0], [0.0, 0.0, 10.0]], 0.5);
    assert_eq!(pts, vec![[6.0, 1.0, 1.0], [2.0, 7.0, 2.0], [3.0, 3.0, 3.0]]);
    // invalid weights: no change
    morph_apply(Some(2), &mut pts, &[[10.0, 0.0, 0.0]], 0.0);
    morph_apply(Some(2), &mut pts, &[[10.0, 0.0, 0.0]], 1.5);
    morph_apply(None, &mut pts, &[[10.0, 0.0, 0.0]], 0.5);
    assert_eq!(pts[0], [6.0, 1.0, 1.0]);
}
#[test] fn t_morph_delta_apply() {
    let mut view = vec![[0.0, 0.0, 0.0], [10.0, 10.0, 10.0]];
    let verts = [[1.0, 1.0, 1.0], [3.0, 3.0, 3.0], [5.0, 5.0, 5.0]];
    // i=0: index=1; delta = verts[0+0] - verts[1] = (1-3) = -2 each; weighted -1; view[1] = 10-1 = 9
    morph_delta_apply(true, Some(&verts), &mut view, &[1], 0, 0.5);
    assert_eq!(view[1], [9.0, 9.0, 9.0]);
    assert_eq!(view[0], [0.0, 0.0, 0.0]);
    morph_delta_apply(false, Some(&verts), &mut view, &[1], 0, 0.5);
    morph_delta_apply(true, None, &mut view, &[1], 0, 0.5);
    morph_delta_apply(true, Some(&verts), &mut view, &[1], 0, 0.0);
    assert_eq!(view[1], [9.0, 9.0, 9.0]);
}
// ---------- m06 ----------
#[test] fn t_gated_helper() {
    let log = RefCell::new(Vec::new());
    let mut loaded = false;
    gated_helper(9, &mut loaded, |av| { assert_eq!(av, 0); 0.5 }, || log.borrow_mut().push("load".into()), |a, b, k, v| log.borrow_mut().push(format!("help:{a}:{b}:{k}:{v}")));
    assert!(loaded);
    assert_eq!(*log.borrow(), vec!["load", "help:3:0:9:0.5"]);
    // already loaded: no load event
    gated_helper(9, &mut loaded, |_| 0.5, || panic!(), |_, _, _, _| log.borrow_mut().push("help2".into()));
    assert_eq!(log.borrow().len(), 3);
    // out-of-range value: nothing
    let mut l2 = false;
    gated_helper(9, &mut l2, |_| 0.0, || panic!(), |_, _, _, _| panic!());
    gated_helper(9, &mut l2, |_| 1.5, || panic!(), |_, _, _, _| panic!());
    assert!(!l2);
}
#[test] fn t_proximity_toggle() {
    let log = RefCell::new(Vec::new());
    // dist 0, threshold 100, delta 10: second branch: 90 > 0 && flag -> set(1)... param=2 avoids forced branches
    proximity_toggle([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 100.0, true, 2, |v| log.borrow_mut().push(v));
    assert_eq!(*log.borrow(), vec![1]);
    // param 0 forces set(0)
    proximity_toggle([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 100.0, true, 0, |v| log.borrow_mut().push(v));
    assert_eq!(log.borrow()[1], 0);
    // far away and not flagged: dist 200 > 110 -> set(0)
    proximity_toggle([200.0, 0.0, 0.0], [0.0, 0.0, 0.0], 100.0, false, 2, |v| log.borrow_mut().push(v));
    assert_eq!(log.borrow()[2], 0);
    // middle distance, param 2: nothing
    proximity_toggle([100.0, 0.0, 0.0], [0.0, 0.0, 0.0], 100.0, false, 2, |_| panic!());
}
#[test] fn t_node_init() {
    let n = node_init();
    assert_eq!(n.f_dc, -1.0);
    assert!(!n.b_d4 && !n.b_d5 && n.b_d6 && n.b_d7 && !n.b_d8);
    assert!(!n.b_e0 && !n.b_e1 && !n.b_e2 && !n.b_ec);
    assert_eq!(n.dw_e8, 0);
    assert!(n.child_none && n.matrix_identity);
}
#[test] fn t_wave_update() {
    let mut st = WaveState { magnitude: 0.0, previous: 0.0, started: false };
    let mut phases = [0.0f32; 4];
    let freqs = [[1.0, 1.0], [1.0, 1.0], [1.0, 1.0], [1.0, 1.0]];
    let table = [0.0f32; 512];
    let s = WaveSettings { period: 512.0, blend4_c: 0.0, fourth_c: 1.0, blend3_c: 0.0, third_c: 1.0, blend2_c: 0.0, blend1_c: 0.0 };
    let waves = RefCell::new(Vec::new());
    let finals = RefCell::new(Vec::new());
    wave_update(&mut st, &mut phases, &freqs, &table, &table, 1.0, &s, |i, x, y| waves.borrow_mut().push((i, x, y)), |a, b, c, d| finals.borrow_mut().push((a, b, c, d)));
    assert_eq!(waves.borrow().len(), 4);
    // magnitude 0: first=blend1*magnitude=0, second=0, third=1*1*blend(0,sum=0)=1, fourth=1*1*1=1
    assert_eq!(*finals.borrow(), vec![(0.0, 0.0, 1.0, 1.0)]);
    assert_eq!(phases, [1.0, 1.0, 1.0, 1.0]);
    // second call with magnitude 2: phases scaled by previous(0)/magnitude -> stays after += step? trace: phases[i]+=step then *= prev/mag = *0/2 = 0
    st.magnitude = 2.0;
    wave_update(&mut st, &mut phases, &freqs, &table, &table, 1.0, &s, |_, _, _| {}, |_, _, _, _| {});
    assert_eq!(phases, [0.0, 0.0, 0.0, 0.0]);
    assert_eq!(st.previous, 2.0);
    // blend evaluates (1.0f - c) and c * sum in float before the double sum:
    // sum = 84872.9140625 (table slot 20 at i==2), c = 0.05743826553225517
    // -> 2438.419189453125 (all-double blend gives 2438.4189453125).
    let mut st2 = WaveState { magnitude: 1.0, previous: 0.0, started: false };
    let mut phases2 = [0.0f32; 4];
    let mut table2 = [0.0f32; 512];
    table2[20] = 84872.9140625;
    let s2 = WaveSettings { period: 512.0, blend4_c: 0.0, fourth_c: 1.0, blend3_c: 0.0, third_c: 1.0, blend2_c: 0.0, blend1_c: 0.05743826553225517 };
    let finals2 = RefCell::new(Vec::new());
    wave_update(&mut st2, &mut phases2, &freqs, &table2, &table, 1.0, &s2, |_, _, _| {}, |a, b, c, d| finals2.borrow_mut().push((a, b, c, d)));
    assert_eq!(*finals2.borrow(), vec![(2438.419189453125, 1.0, 1.0, 1.0)]);
}
#[test] fn t_interface_dispatch() {
    let log = RefCell::new(Vec::new());
    interface_dispatch(7, |v| { assert_eq!(v, 7); (true, Some(55)) }, |v| log.borrow_mut().push(format!("notify:{v}")), |t| log.borrow_mut().push(format!("free:{t}")));
    assert_eq!(*log.borrow(), vec!["notify:7", "free:55"]);
    // query fails: nothing
    interface_dispatch(7, |_| (false, Some(55)), |_| panic!(), |_| panic!());
    // query ok but no result: notify only
    let log2 = RefCell::new(Vec::new());
    interface_dispatch(7, |_| (true, None), |v| log2.borrow_mut().push(format!("notify:{v}")), |_| panic!());
    assert_eq!(*log2.borrow(), vec!["notify:7"]);
}
#[test] fn t_self_destroy() {
    let log = RefCell::new(Vec::new());
    let (mut g1, mut g2, mut flag) = (Some(1i32), Some(2i32), false);
    self_destroy(&mut g1, &mut g2, &mut flag, true, |e| log.borrow_mut().push(e));
    assert_eq!(*log.borrow(), vec!["reset:0", "release:g1", "delete:g1", "release:g2", "flag:true", "cleanup", "delete:member"]);
    assert_eq!((g1, g2, flag), (None, None, true));
    // counts above zero after decrement: release without delete
    let log2 = RefCell::new(Vec::new());
    let (mut h1, mut h2, mut f2) = (Some(3i32), None, false);
    self_destroy(&mut h1, &mut h2, &mut f2, false, |e| log2.borrow_mut().push(e));
    assert_eq!(*log2.borrow(), vec!["reset:0", "release:g1", "flag:true", "cleanup"]);
    assert_eq!(h1, None); // the global itself is nulled after release, as in the canon
}
#[test] fn t_palette_colors() {
    assert_eq!(palette_colors(&[[1.0, 2.0, 3.0, 4.0]], true, || panic!()), vec![[1.0, 2.0, 3.0, 4.0]]);
    assert_eq!(palette_colors(&[], false, || panic!()), Vec::<[f32; 4]>::new());
    assert_eq!(palette_colors(&[], true, || Some(vec![[10u8, 20, 30, 40], [0, 0, 0, 255]])), vec![[10.0, 20.0, 30.0, 40.0], [0.0, 0.0, 0.0, 255.0]]);
    assert_eq!(palette_colors(&[], true, || None), Vec::<[f32; 4]>::new());
}
#[test] fn t_indexed_ptr() {
    assert_eq!(indexed_ptr(Some(3), Some(&[10, 20, 30]), 1), Some(20));
    assert_eq!(indexed_ptr(Some(3), Some(&[10, 20, 30]), 3), None);
    assert_eq!(indexed_ptr(None, Some(&[10]), 0), None);
    assert_eq!(indexed_ptr(Some(3), None, 0), None);
}
