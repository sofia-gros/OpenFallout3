use crate::measured_c::*;
#[test] fn atoms() { assert_eq!(atom_defaults(), [17,1,1,15,1,16,1,0,16,1,0,5]); }
#[test] fn swap_around_restores() { let mut w=[0x01020304u32,0,0,0,0,0]; swap_around_base(0, Some(&mut w), &mut ||{}); assert_eq!(w[0],0x01020304); }
#[test] fn swap_around_native_noop() { let mut w=[0x01020304u32,0,0,0,0,0]; swap_around_base(1, Some(&mut w), &mut ||{}); assert_eq!(w[0],0x01020304); }
#[test] fn fanout_order() { use std::rc::Rc; use std::cell::RefCell; let lists=[vec![1usize],vec![],vec![2,3],vec![]]; let log=Rc::new(RefCell::new(vec![])); let l1=log.clone(); let l2=log.clone(); let l3=log.clone(); callback_fanout(true, true, &lists, &mut move |c| l1.borrow_mut().push((9,c as usize)), &mut move |c,o| l2.borrow_mut().push((c, o)), &mut move || l3.borrow_mut().push((8,8))); assert_eq!(*log.borrow(), vec![(9,0),(9,1),(9,2),(9,3),(0,1),(2,2),(2,3),(8,8)]); }
#[test] fn fanout_disabled() { use std::cell::Cell; let lists=[vec![1usize],vec![],vec![],vec![]]; let n=Cell::new(0); callback_fanout(false, true, &lists, &mut |_| n.set(n.get()+1), &mut |_,_| n.set(n.get()+1), &mut || n.set(n.get()+1)); assert_eq!(n.get(),0); }
#[test] fn clone_block_copies() { let s=[7i32;26]; let mut d=[0i32;26]; let r=clone_block(&s, Some(&mut d), 0, &mut || [0;26], &mut |_,_|{}); assert!(r.is_none()); assert_eq!(d,[7;26]); }
#[test] fn create_and_use_masks() { let v=create_and_use(true, Some(0xff), 3, &mut ||{}, &mut ||{}, &mut ||{}, &mut ||{}); assert_eq!(v,0x1f); }
#[test] fn create_and_use_no_src() { let v=create_and_use(false, Some(0xff), 3, &mut || panic!(), &mut ||{}, &mut ||{}, &mut ||{}); assert_eq!(v,3); }
#[test] fn parents_equal_counts() { assert_eq!(build_parents(3, &[-1,0,1], &[0,1,2]), vec![-1,0,1]); }
#[test] fn parents_remapped() { // skeleton parents [-1,0,1], remap [-, 0, 1] for bones 1,2 (bone0 unmapped)
    let p=build_parents(2, &[-1,0,1], &[-1,0,1]); assert_eq!(p, vec![-1,0]); }
#[test] fn plane_strings_no_shape() { let mut out=vec![]; plane_viewer_strings(false, [1.0,2.0,3.0,4.0], &mut |s| out.push(s), &mut ||{}); assert_eq!(out.len(),3); assert!(out[2].ends_with(":0")); }
