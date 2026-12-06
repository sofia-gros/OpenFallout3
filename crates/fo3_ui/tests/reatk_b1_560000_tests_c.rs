use crate::measured_b::*; use crate::measured_c::*;
#[test] fn precedes_cases() { let ae=|d:f32,z:f32,t:f32| (d-z).abs()<=t; assert!(precedes_00563d20(Some((1.0,0)),Some((1.001,0)),true,&ae));
 assert!(!precedes_00563d20(None,Some((1.0,0)),false,&ae)); assert!(precedes_00563d20(Some((0.0,1)),Some((0.0,2)),false,&ae)); }
#[test] fn group_check() { assert!(check_group_00565aa0(true,Some((false,true)),false,7)); assert!(!check_group_00565aa0(false,Some((true,true)),true,7)); }
#[test] fn qualifies_cases() { assert!(qualifies_0056fdc0(false,0x48)); assert!(!qualifies_0056fdc0(false,0x40)); }
#[test] fn key_dispatch() { let mut l=Vec::new(); dispatch_key_00570f30(&[(5,()),(7,())],7,false,&mut l); assert_eq!(l,vec!["per_key:7","second"]); }
#[test] fn topics() { let mut l=Vec::new(); let mut c=[0u32;8]; c[0]=2; c[3]=1; let n=build_topics_00565360(&c,&|t,i| t==0&&i==0,&mut l); assert_eq!(n,2); }
