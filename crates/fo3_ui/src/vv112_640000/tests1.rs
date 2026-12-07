use crate::vv112_640000::m1::*;
#[test]
fn flag_bit() { let mut f=0u16; candidate_set_flag_bit(&mut f,3,true); assert_eq!(f,8); candidate_set_flag_bit(&mut f,3,false); assert_eq!(f,0); }
#[test]
fn store_value_guard() { let mut v=[0i32;16]; candidate_store_value(&mut v,15,7); assert_eq!(v[15],7); candidate_store_value(&mut v,3,0); assert_eq!(v[3],0); }
#[test]
fn owner_values_guard() { let mut v=[0i32;8]; owner_set_value(&mut v,7,42); assert_eq!(v[7],42); owner_set_value(&mut v,8,1); }
#[test]
fn deadline_pick() { assert_eq!(obj_compute_deadline(true,0,2.0,false,3.0,4.0,10.0,100),80); assert_eq!(obj_compute_deadline(true,1,2.0,true,3.0,4.0,10.0,100),70); assert_eq!(obj_compute_deadline(false,0,2.0,false,3.0,4.0,10.0,100),60); }
#[test]
fn node_append_empty_tail() { let mut a=vec![ListNode{item:1,kind:0,value:0,next:None},ListNode{item:9,kind:2,value:3,next:None}]; node_append(&mut a,0,1); assert_eq!(a.len(),3); }
