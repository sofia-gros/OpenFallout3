use crate::measured_d::*;
use crate::measured_a::Vec4;
#[test] fn scale_fields_unit_skips() { let mut f=[2.0f32;11]; scale_fields(&mut f, 1.0, &mut ||{}); assert_eq!(f,[2.0;11]); }
#[test] fn scale_fields_double() { let mut f=[2.0f32;11]; scale_fields(&mut f, 2.0, &mut ||{}); assert_eq!(f,[4.0;11]); }
#[test] fn remap_direct_when_equal() { let s=vec![Vec4{x:1.0,..Default::default()}]; let (o,remapped)=remap_or_direct(1,1,&[0],&s); assert!(!remapped); assert_eq!(o,s); }
#[test] fn remap_scatters() { let s=vec![Vec4{x:1.0,..Default::default()},Vec4{x:2.0,..Default::default()}]; let (o,remapped)=remap_or_direct(2,3,&[1,0],&s); assert!(remapped); assert_eq!(o[0].x,2.0); assert_eq!(o[1].x,1.0); }
#[test] fn scale_or_query_done() { let mut f=[1.0f32;4]; let mut n=0; scale_or_query(&mut f, 1.0, false, false, &mut || n+=1, &mut ||{}); assert_eq!(n,0); }
#[test] fn unused() { assert_eq!(unused_indices(4, &[0,2,-1]), vec![1,3]); }
#[test] fn gated_blocks() { assert!(!gated_walk(1, &mut |_| false, &mut |_,_| panic!())); }
#[test] fn process_stops_on_false() { let mut calls=0; let r=process_children(true, &[Some(true),Some(true),Some(true)], &mut || { calls+=1; calls<2 }); assert!(!r); assert_eq!(calls,2); }
#[test] fn profiled_swap() { let mut e=(0.0,0.0); profiled_pair(true, true, 1.0, 2.0, Some(&mut e), &mut |_|{}, &mut |_,_| panic!()); assert_eq!(e,(2.0,1.0)); }
#[test] fn choose_result_below() { let (is_a,_)=choose_result(0.5, Some(3), None, false, &mut |_,_|{}); assert!(!is_a); }
#[test] fn create_item_order() { let mut log=vec![]; create_item(true, &mut |s| log.push(s.to_string())); assert_eq!(log, vec!["create","set_bound","set_fields","add","release","finish"]); }
#[test] fn create_shape_null() { let mut n=0; create_shape(false, &mut |_| n+=1); assert_eq!(n,0); }
