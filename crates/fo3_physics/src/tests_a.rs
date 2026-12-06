use crate::measured_a::*;
#[test] fn candidate_fields() { let mut s=[0u32;32]; s[12]=1.0f32.to_bits(); let c=candidate_new(&s, 7, Vec4::default()); assert_eq!(c.flag06,1); assert_eq!(c.value_a0.x,1.0); assert_eq!(c.value90,0.0); }
#[test] fn normalize_zero() { let mut r=[0.0,0.0,0.0,5.0]; normalize_row(&mut r); assert_eq!(r,[0.0,0.0,0.0,0.0]); }
#[test] fn normalize_unit() { let mut r=[3.0,0.0,0.0,0.0]; normalize_row(&mut r); assert_eq!(r[0],1.0); }
#[test] fn cross_basic() { assert_eq!(cross_row([1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0]),[0.0,0.0,1.0,0.0]); }
#[test] fn endian_native_skips() { let mut d=[1u32,2,3,4,5,6]; endian_fixup(1, &mut ||{}, Some(&mut d)); assert_eq!(d[0],1); }
#[test] fn endian_swaps() { let mut d=[0x01020304u32,0,0,0,0,0]; endian_fixup(0, &mut ||{}, Some(&mut d)); assert_eq!(d[0],0x04030201); }
#[test] fn record_counter() { let mut e=Entry{time:0.0,counter:Some(Counter{active:true,hits:2})}; record_event(Some(&mut e), 9.0, &mut ||{}); assert_eq!(e.time,9.0); assert_eq!(e.counter.unwrap().hits,3); }
#[test] fn lazy_existing() { let c=Child{f00:5,f04:0.0,p08:0,p0c:0,f10:0,p14:0,p18:0,f1c:0}; let (r,created)=lazy_child(Some(c.clone()), true, 1.0, &mut |_|{}); assert!(!created); assert_eq!(r,c); }
#[test] fn lazy_creates() { let (r,created)=lazy_child(None, false, 2.5, &mut |_|{}); assert!(created); assert_eq!(r.f10,0x80000000); assert_eq!(r.f04,2.5); }
#[test] fn replace_slot_incs() { let mut objs=[RefObj{size_and_flags:4,ref_count:1,remove_calls:0}, RefObj::default()]; let mut slots=[Some(1usize), None]; replace_slot(&mut slots, &mut objs, 0, Some(0)); assert_eq!(objs[0].ref_count,2); assert_eq!(objs[1].remove_calls,1); assert_eq!(slots[0],Some(0)); }
#[test] fn set_owner_refcounts() { let mut objs=[RefObj2{active:1,ref_count:1,destroy_calls:0}, RefObj2{active:1,ref_count:0,destroy_calls:0}]; let mut st=OwnerState{owner:Some(0),state:0,substate:0}; set_owner(&mut st, &mut objs, Some(1), &mut || (70000, -1), &mut ||{}); assert_eq!(objs[0].destroy_calls,1); assert_eq!(objs[1].ref_count,1); assert_eq!(st.state,(70000i32 as u16)); assert_eq!(st.substate,(-1i32 as u16)); }
#[test] fn property_order() { let mut l=ListW{cap:10,count:0,grow_by:4,items:vec![]}; property_list(Some((1.0,2.0,3.0,4.0,5.0,6.0,7.0,8.0,9.0,10.0,20.0)), &mut l, &mut |_|{}, &mut |_|{}); assert!(l.items[0].starts_with("AxleInB:7")); assert!(l.items[4].starts_with("MaxAngle:20")); assert_eq!(l.count,5); }
#[test] fn expand_pairs_interleaves() { let mut out=VecArray{data:vec![],capacity_and_flags:10}; expand_pairs(&[(Vec4{x:1.0,..Default::default()},Vec4{x:2.0,..Default::default()})], &mut out, &mut ||{}, &mut |_|{}); assert_eq!(out.data.len(),2); assert_eq!(out.data[1].x,2.0); }
#[test] fn lookup_found() { let data=[[[1.0;4];3],[[2.0;4];3]]; let mut out=vec![]; lookup_copy(&["a","b"], &["b","zz"], &data, 0, &mut out); assert_eq!(out[0][0][0],2.0); assert!(out[1][0][0].is_nan()); }
