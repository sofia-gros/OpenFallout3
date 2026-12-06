use crate::measured_e::*;
#[test] fn descendants_chain() { assert_eq!(descendants(&[-1,0,1,0], 0), vec![1,2,3]); }
#[test] fn descendants_none() { assert_eq!(descendants(&[-1,0,0], 2), Vec::<i16>::new()); }
#[test] fn propagate_clears_flag() { let mut flags=[2u8,0]; let mut model=[10,0]; let r=propagate_pose(false, &mut flags, &[-1,-1], &[5,6], &mut model, &mut |a,b| a+b); assert!(r); assert_eq!(model[0],5); assert_eq!(flags[0],0); }
#[test] fn propagate_parent_mul() { let mut flags=[0u8,2]; let mut model=[10,0]; propagate_pose(false, &mut flags, &[-1,0], &[5,6], &mut model, &mut |a,b| a+b); assert_eq!(model[1],16); }
#[test] fn locked_root() { let mut t=[[0.0;3],[9.0;3]]; locked_translation(&[true,false], &[-1,-1], &[[1.0,2.0,3.0],[0.0;3]], &mut t, &mut |_,v| v); assert_eq!(t[0],[1.0,2.0,3.0]); }
#[test] fn load_array_skips_null() { let mut out=vec![99]; load_array(true, 3, &[Some(1),None,Some(3)], &mut out, &mut ||{}); assert_eq!(out,vec![1,3]); }
#[test] fn save_native_no_swap() { let mut swaps=0; let mut saves=0; save_swapped(1, &mut |_| swaps+=1, &mut |_| saves+=1, &mut ||{}); assert_eq!(swaps,0); assert_eq!(saves,10); }
#[test] fn ragdoll_cross() { let (a,_)=ragdoll_basis([2.0,0.0,0.0,0.0],[0.0,3.0,0.0,0.0],[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0]); assert_eq!(a[0],[1.0,0.0,0.0,0.0]); assert_eq!(a[2],[0.0,0.0,1.0,0.0]); }
#[test] fn scaled_node_vec() { let v=scaled_node(true, true, 0, 2.0, [1.0,2.0,3.0,4.0], &mut |_|{}).unwrap(); assert_eq!(v,[2.0,4.0,6.0,2.0]); }
#[test] fn load_binary_old_version() { let mut log=vec![]; load_binary(1, 0x1d, true, &mut |s| log.push(s.to_string())); assert!(!log.iter().any(|x| x=="load_motor")); }
#[test] fn create_release_destroys() { let mut log=vec![]; let b=create_release(true, 1, 1, &mut |s| log.push(s.to_string())); assert_eq!(b,Some(0)); assert!(log.iter().any(|x| x=="destroy")); }
