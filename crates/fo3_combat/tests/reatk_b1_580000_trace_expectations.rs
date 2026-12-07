//! Trace expectations written from the canon bodies before the draft.
use fo3_combat::reatk_b1_580000::m01::*;
use fo3_combat::reatk_b1_580000::m02::*;
use fo3_combat::reatk_b1_580000::m03::*;
use fo3_combat::reatk_b1_580000::m04::*;
use std::cell::RefCell;

#[test] fn t_normalize_adjust() { assert_eq!(normalize_value(50.0,false,100.0,2.0,3.0),0.5); assert_eq!(normalize_value(50.0,true,100.0,2.0,300.0),4.0); assert_eq!(normalize_value(730.0950317382812,true,999.0,4.597577095031738,5392.96533203125),8.758392333984375); }
#[test] fn t_quad_ne() { assert_eq!(quad_not_equal([1.0,2.0,3.0,4.0],[1.0,2.0,3.0,4.0]),0); assert_eq!(quad_not_equal([1.0,2.0,3.0,4.0],[1.0,2.0,3.0,9.0]),1); }
#[test] fn t_any_in_open_unit() { assert!(any_in_open_unit(&[0.0,0.5])); assert!(any_in_open_unit(&[1.0])); assert!(!any_in_open_unit(&[0.0,2.0,-1.0])); assert!(!any_in_open_unit(&[])); }
#[test] fn t_level_floor() { assert_eq!(level_floor(|av|{assert_eq!(av,5);10.0},0x11,1.0,2.0),22.0); assert_eq!(level_floor(|_|10.0,3,1.0,2.0),0.0); assert_eq!(level_floor(|_|-10.0,0x11,1.0,2.0),0.0); }
#[test] fn t_av_formula() { assert_eq!(av_rank_formula(|av|{assert_eq!(av,9);15},2,100),120); assert_eq!(av_rank_formula(|_|5,2,100),108); }
#[test] fn t_power_formula() { assert!((power_formula(2.0,3,2,4,true,0.5,3.0,2.0,10.0)-2880.0).abs()<0.01); assert!((power_formula(2.0,0,0,0,false,0.5,3.0,2.0,10.0)-6.0).abs()<0.01); }
#[test] fn t_power_formula_pow_in_double() {
    // 005856a0: z = (float)pow((float)d, exp). d=720, exp=2.3 では
    // f32 powf だと 0x4a63be29 になるが、正典の double pow では
    // 0x4a63be28 になる (a=1, b=0 -> x=1, c=1 -> y=1, e=false -> m=1
    // なので戻り値は z そのもの)。
    assert_eq!(power_formula(1.0, 0, 1, 720, false, 0.5, 1.0, 2.3, 10.0).to_bits(), 0x4a63be28);
}
#[test] fn t_clamp_pair() { let mut a=0.0; let mut b=0.0; clamp_pair(10.0,2.0,20.0,5.0,0.5,&mut a,&mut b); assert_eq!(b,20.0); assert_eq!(a,10.0); let mut a=0.0; let mut b=0.0; clamp_pair(-10.0,2.0,20.0,5.0,0.5,&mut a,&mut b); assert_eq!(b,0.0); assert_eq!(a,0.0); }
#[test] fn t_scaled_level() { assert_eq!(scaled_level(10,2,4.0,3,1.0,2.0,5.0),-43.0); assert_eq!(scaled_level(10,0,4.0,3,1.0,2.0,5.0),-3.0); }
#[test] fn t_actor_clamp_val() { assert_eq!(actor_clamp_value(|av|{assert_eq!(av,0x15);10.0},1.0,2.0,1.0,3.0,0.5),20.5); assert_eq!(actor_clamp_value(|_|0.0,1.0,2.0,1.0,3.0,0.5),0.5); }
#[test] fn t_ranged_pow() { assert_eq!(ranged_pow_value(2.0,5.0,10.0,20.0,false,3.0,false,0.0,4.0,2.0,10.0,0.5),0.0); assert!((ranged_pow_value(1.0,6.0,0.0,12.0,true,2.0,true,10.0,3.0,0.5,9.0,0.25)-2.4609375).abs()<1e-5); }
#[test] fn t_band_index() { assert_eq!(band_index(0.0,1.0,0.0,10.0,20.0,30.0,40.0),0); assert_eq!(band_index(15.0,1.0,0.0,10.0,20.0,30.0,40.0),1); assert_eq!(band_index(100.0,1.0,0.0,10.0,20.0,30.0,40.0),4); }
#[test] fn t_angle_clamp() { let (a,b)=angle_pair(90.0,180.0); assert!((b-1.5707963).abs()<1e-6); assert!((a+1.5707963).abs()<1e-6); let (a,b)=angle_pair(30.0,90.0); assert!((b-30.0*0.01745329238474369f32).abs()<1e-5); assert!(a<0.0); }
#[test] fn t_entry_select() { let mut fb=7.0f32; assert_eq!(entry_select(0,0x18,Some(7.0),Some(8.0),Some(9.0),false,&mut fb),9.0); assert_eq!(entry_select(0,0x10,Some(7.0),Some(8.0),Some(9.0),true,&mut fb),7.0); assert_eq!(entry_select(0,0x10,Some(7.0),Some(8.0),Some(9.0),false,&mut fb),8.0); assert_eq!(entry_select(0,99,Some(7.0),Some(8.0),Some(9.0),false,&mut fb),1.0); assert_eq!(fb,7.0); assert_eq!(entry_select(0,0x18,None,None,None,false,&mut fb),0.0); assert_eq!(fb,0.0); }
#[test] fn t_series_sum() { assert_eq!(series_sum(1,10,3),0); assert_eq!(series_sum(2,10,3),10); assert_eq!(series_sum(4,10,3),39); }
#[test] fn t_random_range_pair() { let calls=RefCell::new(0); let (f,s)=random_range_pair(100,1,200.0,||{*calls.borrow_mut()+=1; -1i32 as u32}); assert_eq!(*calls.borrow(),2); assert!(f>=0.0 && s<=0.0); let (_,s2)=random_range_pair(117,5,481.14752197265625,||542587089); assert_eq!(s2,-12.278430938720703); }
#[test] fn t_random_count() { assert_eq!(random_count(0.0,1.0,2.0,3.0,4.0,10.0,|lo,hi|{assert!(lo<hi);0.0}),4); assert_eq!(random_count(0.0,0.0,0.0,0.0,4.0,10.0,|_,_|-100.0),0); }
#[test] fn t_round_count() { assert_eq!(round_count(50,1.0,2.0,1.0,2.0,3.0,|u,_|u as i32),1); assert_eq!(round_count(0,10.0,20.0,1.0,2.0,3.0,|u,_|u as i32),0); assert_eq!(round_count(63,5.4501876,1.0,2.56976056098938,7.141871929168701,1000000.0,|u,step|fo3_combat::round_to_step(u,step) as i32),3); }
#[test] fn t_field_weighted() { assert_eq!(field_weighted(1,2,3.0,true,10.0,20.0,30.0,40.0,50.0,60.0),3600.0); assert_eq!(field_weighted(1,2,3.0,false,10.0,20.0,30.0,40.0,50.0,60.0),4320.0); }
#[test] fn t_total_score() { assert_eq!(total_score(1,10,2,3,4,5,6,7,8,9,false,1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,10.0,11.0),2052); }
#[test] fn t_growth_random() { let mut fb=7.0f32; let v=growth_random(0,Some(10.0),Some(2.0),2.0,3.0,0.5,&mut fb,|m|{assert_eq!(m,u32::MAX);0}); assert_eq!(v,10.0); assert_eq!(fb,7.0); let v=growth_random(1,None,Some(2.0),2.0,3.0,0.5,&mut fb,|_|u32::MAX/2); assert_eq!(v,0.0); assert_eq!(fb,0.0); }

#[test] fn t_thread_dispatch() { let log=RefCell::new(Vec::new()); let r=thread_dispatch(7,11,5,|k|{log.borrow_mut().push(format!("lookup:{k}"));None},| |{log.borrow_mut().push("create".into());9},|t,i,v|{log.borrow_mut().push(format!("call:{t}:{i}:{v}"));42}); assert_eq!(r,42); assert_eq!(*log.borrow(),vec!["lookup:7","create","call:9:11:5"]); let r2=thread_dispatch(7,11,5,|_|Some(3),||panic!(),|t,_,_|t); assert_eq!(r2,3); }
#[test] fn t_global_child_call() { assert_eq!(global_child_call(Some(true)),true); assert_eq!(global_child_call(Some(false)),false); assert_eq!(global_child_call(None),false); }
#[test] fn t_two_step_output() { let log=RefCell::new(Vec::new()); two_step_output(|a|log.borrow_mut().push(format!("first:{a}")),|a,b|log.borrow_mut().push(format!("second:{a}:{b}")),|s|log.borrow_mut().push(format!("final:{s}"))); assert_eq!(log.borrow().len(),3); }
#[test] fn t_vec_last_index() { assert_eq!(vec_last_index(None,||[[[0usize;2];2];4],2,1),usize::MAX); assert_eq!(vec_last_index(Some(&[[[3usize,0],[0,0]],[[0,0],[0,0]],[[0,0],[0,0]],[[0,0],[0,0]]]),||panic!(),0,0),2); }
#[test] fn t_axis_values() { let mut ens=0; let out=axis_values(1,99,3.5,|i,k|{assert_eq!(k,99);i as f32},| |{ens+=1;},|k,vs|{assert_eq!(k,99);let _=vs;}); assert_eq!(out,[0.0,3.5]); assert_eq!(ens,2); }
#[test] fn t_read_or_release() { let rel=RefCell::new(0); read_or_release(|_,_|false,5,Some(7),|it,f|{*rel.borrow_mut()=it+f}); assert_eq!(*rel.borrow(),8); read_or_release(|_,_|true,5,Some(7),|_,_|panic!()); }
#[test] fn t_assign_slot() { let mut s=None; assign_slot(&mut s,Some(4)); assert_eq!(s,Some(4)); }
#[test] fn t_array_len() { assert_eq!(array_len(false,5),0); assert_eq!(array_len(true,5),5); }
#[test] fn t_state_ctor() { let s=state_ctor(2.5); assert_eq!(s.weight,2.5); assert_eq!(s.first,[0.0,0.0,0.0,0.0]); assert_eq!(s.second,[1.0,0.0,0.0,0.0]); }
#[test] fn t_member_ctor_log() { let log=member_ctor(148); assert_eq!(log,vec!["table:init","alloc:148","memset:0:148","flag:1","table:member","field18:268435456","field1c:268435456","field20:0"]); }
#[test] fn t_stored_or_none() { assert_eq!(stored_or_none(true,Some(9)),Some(9)); assert_eq!(stored_or_none(false,Some(9)),None); }

#[test] fn t_field_zero_check() { assert_eq!(field_zero_check(0,0,20,30),true); assert_eq!(field_zero_check(0,10,20,30),false); assert_eq!(field_zero_check(2,10,0,30),true); assert_eq!(field_zero_check(3,10,20,0),true); assert_eq!(field_zero_check(9,10,20,30),true); }
#[test] fn t_bounded_set() { let mut v=[0.0;15]; bounded_set(&mut v,14,5.0); assert_eq!(v[14],5.0); bounded_set(&mut v,15,9.0); assert_eq!(v[14],5.0); bounded_set(&mut v,-1,9.0); }
#[test] fn t_vec_len_and_index() { assert_eq!(vec_len(&[1,2,3]),3); assert_eq!(vec_index(&[10,20],1),20); }
#[test] fn t_matrix_copy_ctor() { let (rows,cols,vals,log)=matrix_copy_ctor(2,2,&[1.0,2.0,3.0,4.0]); assert_eq!((rows,cols),(2,2)); assert_eq!(vals,vec![1.0,2.0,3.0,4.0]); assert_eq!(log,vec!["resize:4"]); let (_,_,vals2,_)=matrix_copy_ctor(2,2,&[]); assert_eq!(vals2,vec![0.0;4]); }
#[test] fn t_matrix_assign() { let mut m=MatrixState{rows:0,columns:0,values:vec![]}; matrix_assign(&mut m,false,2,1,&[5.0,6.0],&mut Vec::new()); assert_eq!(m.values,vec![5.0,6.0]); matrix_assign(&mut m,true,9,9,&[1.0],&mut Vec::new()); assert_eq!(m.rows,2); }
#[test] fn t_total_size_calc() { assert_eq!(total_size_calc(None,100,50),0); assert_eq!(total_size_calc(Some(&[vec![2,0],vec![0,1]]),100,50),309); }
#[test] fn t_indexed_get() { assert_eq!(indexed_get(Some(3),Some(&[10,20,30]),2),Some(30)); assert_eq!(indexed_get(Some(3),Some(&[10]),5),None); assert_eq!(indexed_get(None,Some(&[10]),0),None); }
#[test] fn t_gated_forward() { let log=RefCell::new(Vec::new()); gated_forward(true,true,true,2.0,||panic!(),|v,a,b|log.borrow_mut().push((v,a,b))); assert_eq!(log.borrow().len(),1); gated_forward(false,true,false,2.0,||panic!(),|_,_,_|panic!()); let log2=RefCell::new(Vec::new()); gated_forward(true,true,false,2.0,||log2.borrow_mut().push("init"),|_,_,_|log2.borrow_mut().push("call")); assert_eq!(*log2.borrow(),vec!["init","call"]); gated_call_target(true,true,-1.0,|_,_,_|panic!()); gated_call_target(true,true,1.0,|_,_,_|{}); }
#[test] fn t_update_chain() { let log=RefCell::new(Vec::new()); update_chain(| |log.borrow_mut().push("face"),| |log.borrow_mut().push("base")); assert_eq!(*log.borrow(),vec!["face","base"]); let log2=RefCell::new(Vec::new()); downward_chain(1,| |log2.borrow_mut().push("face".to_string()),|f|log2.borrow_mut().push(format!("base:{f}"))); assert_eq!(*log2.borrow(),vec!["base:1".to_string()]); let log3=RefCell::new(Vec::new()); downward_chain(6,| |log3.borrow_mut().push("face".to_string()),|f|log3.borrow_mut().push(format!("base:{f}"))); assert_eq!(*log3.borrow(),vec!["face".to_string(),"base:6".to_string()]); }
#[test] fn t_blend_assign() { let mut o=BlendState{m:[0.0;8]}; blend_assign(&mut o,[1.0,2.0,3.0,4.0],[5.0,6.0,7.0,8.0],9.0); assert_eq!(o.m,[1.0,2.0,3.0,4.0,5.0,6.0,7.0,9.0]); }
#[test] fn t_av_pipeline() { let log=RefCell::new(Vec::new()); av_pipeline(|av|{log.borrow_mut().push(format!("av:{av}"));4.0},|av,v|{log.borrow_mut().push(format!("scale:{av}:{v}"));v*2.0},|v|log.borrow_mut().push(format!("apply:{v}"))); assert_eq!(*log.borrow(),vec!["av:7","scale:7:4","apply:8"]); }
#[test] fn t_compare_image() { assert!(compare_image(2,2,&[1u8;16],2,2,&[1u8;16])); assert!(!compare_image(2,2,&[1u8;16],1,2,&[1u8;16])); assert!(compare_image(0,5,&[],0,5,&[])); }
#[test] fn t_scaled_vector() { assert_eq!(scaled_vector(Some([2.0,3.0,4.0])),Some([2.0*6.999040126800537f32,3.0*6.999040126800537f32,4.0*6.999040126800537f32])); assert_eq!(scaled_vector(None),None); }
#[test] fn t_gated_call() { assert_eq!(gated_call(true,true,5),Some(5)); assert_eq!(gated_call(true,false,5),None); assert_eq!(gated_call(false,true,5),None); }
#[test] fn t_release_state() { let mut st=Some(StateData{has_data:true,count:0}); let log=RefCell::new(Vec::new()); assert!(release_state(&mut st,|_|log.borrow_mut().push("cleanup"),|_|log.borrow_mut().push("free"))); assert_eq!(st,Some(StateData{has_data:false,count:0})); assert_eq!(*log.borrow(),vec!["cleanup","free"]); let mut st2=Some(StateData{has_data:true,count:2}); assert!(!release_state(&mut st2,|_|panic!(),|_|panic!())); }
#[test] fn t_get_settings() { assert_eq!(get_settings(None,0,||panic!()),None); assert_eq!(get_settings(None,1,||Some(7)),Some(7)); assert_eq!(get_settings(Some(3),0,||panic!()),Some(3)); }
#[test] fn t_or_results() { assert_eq!(or_results(0,|_,_,_,_,_|panic!(),|_|panic!()),0); assert_eq!(or_results(1,|a,b,c,d,e|(a+b+c+d+e) as u8,|x|x as u8), (1+2+3+5+6) as u8 | 4); }
#[test] fn t_format_name() { assert_eq!(format_name(10,Some("x"),"A","B"),""); assert_eq!(format_name(31,Some("x"),"A","B"),"B"); assert_eq!(format_name(25,Some("Arm"),"A","B"),"Arm A"); assert_eq!(format_name(26,None,"A","B"),"A"); }
#[test] fn t_scoped_read() { let log=RefCell::new(Vec::new()); let (st,out)=scoped_read("p",None,&mut |o|{log.borrow_mut().push("read");*o=(1,2);Some(9)}); assert_eq!(st,Some(9)); assert_eq!(out,(1,2)); let (_,out2)=scoped_read("p",Some(5),&mut |_|panic!()); assert_eq!(out2,(0,0)); }
#[test] fn t_map_sweep() { let mut counter=0; let log=RefCell::new(Vec::new()); map_sweep(&mut counter,&[(true,true),(false,true),(true,false)],|_|log.borrow_mut().push("entry")); assert_eq!(counter,0); assert_eq!(log.borrow().len(),1); }
#[test] fn t_add_assign_vec() { let mut a=vec![1.0,2.0]; let log=RefCell::new(Vec::new()); add_assign_vec(&mut a,&[10.0,20.0],2,2,2,2,|t,c|log.borrow_mut().push((t.to_string(),c))); assert_eq!(a,vec![11.0,22.0]); assert!(log.borrow().is_empty()); add_assign_vec(&mut a,&[1.0],9,9,2,2,|t,c|log.borrow_mut().push((t.to_string(),c))); assert_eq!(log.borrow().len(),1); }
#[test] fn t_consume_amount() { let mut items=vec![ConsumeItem{value:10.0,typ:1},ConsumeItem{value:5.0,typ:1}]; let mut key=ConsumeKey{value:0.0,typ:1}; let seen=RefCell::new(Vec::new()); let r=consume_amount(12.0,Some(&mut items),&mut key,false,|item,ratio,_,_|{seen.borrow_mut().push(item.value);assert!(ratio==1.0||ratio<1.0);true}); assert!(r); assert_eq!(items.len(),1); assert!((key.value-2.0).abs()<1e-6); assert_eq!(*seen.borrow(),vec![10.0,5.0]); }
#[test] fn t_damage_pipeline() { let log=RefCell::new(Vec::new()); let r=damage_pipeline(Some(DamageObj{flags:2,kind:1}),10.0,|o,i|{log.borrow_mut().push(format!("main:{o}:{i}"));20.0},|o,i|{log.borrow_mut().push(format!("extra:{o}:{i}"));2.0},|v|log.borrow_mut().push(format!("notify:{v}"))); assert_eq!(r,20.0); assert_eq!(log.borrow().len(),2); let r2=damage_pipeline(Some(DamageObj{flags:2,kind:5}),10.0,|_,_|20.0,|_,_|2.0,|_|{}); assert_eq!(r2,40.0); let r3=damage_pipeline(None,10.0,|_,_|20.0,|_,_|2.0,|_|{}); assert_eq!(r3,20.0); }
