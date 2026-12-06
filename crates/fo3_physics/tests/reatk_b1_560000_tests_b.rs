use fo3_physics::reatk_b1_560000::measured_b::*; use fo3_physics::reatk_b1_560000::measured_c::*;
#[test] fn phantom_filters() { assert_eq!(phantom_00574340(1.0,3,true).filter,(3<<16)|0x28); assert_eq!(phantom_0056c6e0(1.0,3,true).filter,(3<<16)|0x27); }
#[test] fn decal() { let mut l=Vec::new(); assert_eq!(decal_caster_00569f30(2,true,true,&mut l),(2<<16)|0x27); assert!(l.iter().any(|s|s.contains("DecalCaster"))); }
