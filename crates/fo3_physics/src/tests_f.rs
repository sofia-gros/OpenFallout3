use crate::measured_f::*;
#[test] fn cone_math() { assert_eq!(cone_center_half(1.0, 3.0), (2.0, 1.0)); }
#[test] fn swap_twelve_native() { let mut b=[1u32;12]; swap_twelve(1, Some(&mut b), &mut ||{}); assert_eq!(b[0],1); }
#[test] fn swap_twelve_foreign() { let mut b=[0x01020304u32;12]; swap_twelve(0, Some(&mut b), &mut ||{}); assert_eq!(b[11],0x04030201); }
#[test] fn model_pose_root() { let mut model=[0,0]; let mut dirty=[true,false]; let mut internal=[false,false]; let v=model_pose(0, &[-1,-1], &[7,8], &mut model, &mut dirty, &mut internal, &mut |a,b| a+b); assert_eq!(v,7); assert!(!dirty[0]); }
#[test] fn model_pose_chain() { let mut model=[0,0,0]; let mut dirty=[true,true,true]; let mut internal=[false;3]; let v=model_pose(2, &[-1,0,1], &[1,2,3], &mut model, &mut dirty, &mut internal, &mut |a,b| a+b); assert_eq!(v,6); }
#[test] fn desc_fields() { let d=build_descriptors(&[[10,11,12,13,14]]); assert_eq!(d[0].d40,10); assert_eq!(d[0].d38,11); assert_eq!(d[0].d34,12); assert_eq!(d[0].d54,13); assert_eq!(d[0].d30,14); assert_eq!(d[0].d3c,12); assert_eq!(d[0].w26,8); }
#[test] fn ragdoll_count() { let mut n=0; ragdoll_properties(true, [1.0;5], 2.0, 3.0, &mut |_| n+=1, &mut ||{}); assert_eq!(n,12); }
#[test] fn ragdoll_none() { let mut n=0; ragdoll_properties(false, [1.0;5], 2.0, 3.0, &mut |_| n+=1, &mut ||{}); assert_eq!(n,0); }
#[test] fn read_pairs_count() { let mut pairs=0; read_pairs(5, &mut |s| if s=="read_pair" { pairs+=1 }, &mut ||{}); assert_eq!(pairs,3); }
#[test] fn swap_around_restores_f() { let mut b=[0x01020304u32;12]; swap_twelve_around(0, Some(&mut b), &mut ||{}); assert_eq!(b[0],0x01020304); }
#[test] fn clone_point_swaps_ref() { let mut p=[0.0;3]; let mut dst=Some(0usize); let mut rc=[1,5]; let mut del=[0,0]; clone_point(true, [1.0,2.0,3.0], &mut p, &mut dst, Some(1), &mut rc, &mut del, &mut ||{}); assert_eq!(p,[1.0,2.0,3.0]); assert_eq!(del[0],1); assert_eq!(rc[1],6); assert_eq!(dst,Some(1)); }
#[test] fn clone_point_same_ref() { let mut p=[0.0;3]; let mut dst=Some(1usize); let mut rc=[0,5]; let mut del=[0,0]; clone_point(false, [9.0;3], &mut p, &mut dst, Some(1), &mut rc, &mut del, &mut ||{}); assert_eq!(rc[1],5); assert_eq!(p,[0.0;3]); }
