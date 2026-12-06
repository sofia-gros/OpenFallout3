use fo3_gamebryo_core::reatk_b1_560000::measured_a::*;
#[test] fn reset_choice() { let mut h = ResetHolder{value:0,state:9,first:9,second:9,initial:2.0,current:9.0,scale:9.0,elapsed:9.0,flags:0b1011,has_a:true,has_b:false};
 let mut ps=7; let mut c=Vec::new(); reset_0057dd70(&mut h,5,true,&mut ps,&mut c);
 assert_eq!((h.value,h.second,h.first,h.state),(5,5,0,0)); assert_eq!(h.flags,0b0010); assert_eq!(ps,0);
 assert_eq!(c,vec!["self_update_0057d5c0","a_reset_00576050"]); assert_eq!(h.current,2.0); }
#[test] fn chain_null() { assert_eq!(chain_value_00568690(false,None),None); assert_eq!(chain_value_00568690(true,Some(Some(Some(3)))),Some(3)); }
#[test] fn apply_gating() { let mut l=Vec::new(); assert_eq!(apply_0057fea0(Some(8.0),true,true,2.0,&mut l),Some(8.0)); assert_eq!(l[0],"scope_set_33"); assert_eq!(l.last().unwrap(),"scope_restore");
 let mut l2=Vec::new(); assert_eq!(apply_0057fea0(Some(8.0),false,true,2.0,&mut l2),None); }
#[test] fn group_update() { let mut u=Vec::new(); update_group_00569670(3,&[Some(true),None,Some(true)],Some(1),&mut u); assert_eq!(u,vec![0,2]);
 let mut u2=Vec::new(); update_group_00569670(3,&[Some(true),None,Some(true)],Some(0),&mut u2); assert!(u2.is_empty()); }
#[test] fn lookup_consts() { assert_eq!(lookup_0057a400(1,0,0,&|_,_|99),0x9B9B9B); assert_eq!(lookup_0057a400(3,0,-1,&|_,_|99),0x1C140F);
 assert_eq!(lookup_0057a400(0,0,0,&|_,_|99),0x5B4B46); assert_eq!(lookup_0057a400(2,0,0,&|_,_|99),0x5B4B46+0x110E0D);
 assert_eq!(lookup_0057a400(0,7,3,&|s,k| (s*10+k) as u32),0); }
#[test] fn fade_flag() { let mut f=0x200; let mut s=1.0f32; assert_eq!(fade_value_0057a490(&mut f,Some(50),25.0,&mut s),2.0); assert_eq!(f,0);
 let mut f2=0x200; let mut s2=3.0f32; assert_eq!(fade_value_0057a490(&mut f2,None,25.0,&mut s2),3.0); assert_eq!(f2,0x200); }
