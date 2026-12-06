use crate::measured_b::*;
use crate::measured_a::Vec4;
#[test] fn scale_skips_unit() { use std::cell::Cell; let n=Cell::new(0); scale_then_base(1.0, true, &mut |_| n.set(n.get()+1), &mut |_| n.set(n.get()+10), &mut || n.set(n.get()+100)); assert_eq!(n.get(),100); }
#[test] fn read_swaps_when_not_native() { let (d,pos)=read_two_vec4(Some(([0x01020304,0,0,0],[0,0,0,0])), 0, &mut ||{}, &mut |buf| { buf[0]=buf[0]; 16 }); assert_eq!(d.first[0],0x04030201); assert_eq!(pos,32); }
#[test] fn copy_block_fields() { let s=CopySrc{f50:11,f30:22,f5d:true,..Default::default()}; let mut d=CopyDst::default(); copy_block(Some(&s), &mut d, &mut |_|{}); assert_eq!(d.f30,11); assert_eq!(d.f10,22); assert!(d.f3d); }
#[test] fn locked_factory_order() { let mut log=vec![]; let v: i32 = locked_factory(3, &mut |on| log.push(if on {1} else {0}), &mut |o: &mut i32, a| *o=a); assert_eq!(v,3); assert_eq!(log,vec![1,0]); }
#[test] fn node_translation_scale() { let mut c=[0.0f64;15]; c[12]=1.0; c[13]=2.0; assert_eq!(node_translation(&c),[SCALE_951, 2.0*SCALE_951, 0.0]); }
#[test] fn stream_fixup_swaps() { let mut b=[0u32;16]; b[12]=0x01020304; stream_fixup(0, Some(&mut b), &mut ||{}, &mut ||{}, &mut |_|{}); assert_eq!(b[12],0x04030201); }
#[test] fn profiled_no_holder() { use std::cell::Cell; let n=Cell::new(0); profiled_effect(false, false, &mut || n.set(n.get()+1), &mut |_| n.set(n.get()+1), &mut || n.set(n.get()+1)); assert_eq!(n.get(),0); }
#[test] fn sweep_no_hit() { let r=sweep_cast(1.0, 2.0, [1.0,0.0,0.0], [0.0;3], [0.0;3], &mut |_,_| CastHit{hit:false,fraction:0.0,normal:[0.0;3]}); assert!(r.is_none()); }
#[test] fn copy_child_grows() { let src=vec![Vec4::default();3]; let mut flags=1; let mut out=vec![]; copy_child_vectors(Some(&src), &mut flags, &mut out, &mut ||{}, &mut ||{}, &mut |_|{}); assert_eq!(out.len(),3); assert_eq!(flags & 0x3fffffff, 3); }
