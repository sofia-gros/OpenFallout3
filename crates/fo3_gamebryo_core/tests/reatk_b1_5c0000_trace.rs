use fo3_gamebryo_core::reatk_b1_5c0000::m01::*;
use fo3_gamebryo_core::reatk_b1_5c0000::m02::*;
use fo3_gamebryo_core::reatk_b1_5c0000::m03::*;
use fo3_gamebryo_core::reatk_b1_5c0000::m04::*;
use fo3_gamebryo_core::reatk_b1_5c0000::m05::*;
use fo3_gamebryo_core::reatk_b1_5c0000::m06::*;
use std::cell::RefCell;

#[test] fn t_ce4f0() { let (a,b,c)=v005ce4f0(7); assert_eq!((a,b,c),(7,0,0)); }
#[test] fn t_cebd0() { assert_eq!(v005cebd0(9),(9,0)); }
#[test] fn t_cdc40() { assert_eq!(v005cdc40(3),(3,0)); }
#[test] fn t_c3600() { assert_eq!(v005c3600(),(0,f32::MAX,0)); }
#[test] fn t_c4e20() { let r=v005c4e20(11,1.5); assert_eq!(r,(11,0xd000,1.5,0,0,0,0)); }
#[test] fn t_ce520() { let log=RefCell::new(Vec::new()); let r=v005ce520(1,5,|p|log.borrow_mut().push(p)); assert_eq!(r,5); assert_eq!(*log.borrow(),vec![5]); let log2=RefCell::new(Vec::new()); assert_eq!(v005ce520(0,5,|p|log2.borrow_mut().push(p)),5); assert!(log2.borrow().is_empty()); }
#[test] fn t_d2070() { let log=RefCell::new(Vec::new()); v005d2070(Some(3),|v|log.borrow_mut().push(v)); assert_eq!(*log.borrow(),vec![3]); v005d2070(None,|v|log.borrow_mut().push(v)); assert_eq!(log.borrow().len(),1); }
#[test] fn t_cc090_cc010() { assert_eq!(v005cc090(Some(8)),None); assert_eq!(v005cc010(123),123); }
#[test] fn t_cc480() { assert_eq!(v005cc480(4),(4,0,0,0)); }
#[test] fn t_d0e10() { assert_eq!(v005d0e10(),(0xe01268usize,true)); }
#[test] fn t_d2d60() { let r=v005d2d60(); assert_eq!(r.weight,-1.0); assert_eq!(r.slots,[0;4]); assert!(!r.flag); }
#[test] fn t_c4280() { assert_eq!(v005c4280((1,2,3,vec![4,5])),(1,2,3,vec![4,5])); }
#[test] fn t_c4340() { assert_eq!(v005c4340((1.0,2.0,3.0,4.0,7)),(1.0,2.0,3.0,4.0,7)); }
#[test] fn t_c4570() { let a=[1,2,3,4,5,6,7,8,9,10,11,12,13,14]; assert_eq!(v005c4570(a),a); }
#[test] fn t_c4190() { assert_eq!(v005c4190(10,|f|f+100,(2,3,(1.0,2.0,3.0))),(110,2,3,(1.0,2.0,3.0))); }
#[test] fn t_d4a70() { assert_eq!(v005d4a70(1,2,30,40),(1,2,30,40)); }
#[test] fn t_d4830() { assert_eq!(v005d4830(9,| |3), (3,9)); }
#[test] fn t_d4800() { assert_eq!(v005d4800((1,2),| |5),(5,(1,2))); }
#[test] fn t_c16b0() { assert_eq!(v005c16b0(77,|v|v+1),78); }
#[test] fn t_c5cf0() { assert_eq!(v005c5cf0(1,2,| |4),(4,(1,2))); }
#[test] fn t_d4860() { assert_eq!(v005d4860(9,| |2),(2,9)); }
#[test] fn t_d96e0() { assert_eq!(v005d96e0(Some(5),99,|_|7),5); assert_eq!(v005d96e0(None,99,|id|id-92),7); }
#[test] fn t_c26e0() { let mut v=vec![1,2,3]; let log=RefCell::new(Vec::new()); v005c26e0(&mut v,&mut 3,&mut 5,|x|log.borrow_mut().push(x),|d,c|log.borrow_mut().push(100+c)); assert!(v.is_empty()); assert_eq!(*log.borrow(),vec![1,2,3,103]); }
#[test] fn t_c26a0() { let log=RefCell::new(Vec::new()); v005c26a0(2,|i,a|log.borrow_mut().push((i,a))); assert_eq!(*log.borrow(),vec![(2,0),(2,999),(2,1)]); }
#[test] fn t_c2740() { let log=RefCell::new(Vec::new()); v005c2740(10,|_|2,|i,a|log.borrow_mut().push((i,a))); assert_eq!(*log.borrow(),vec![(2,0),(2,999),(2,1)]); let log2=RefCell::new(Vec::new()); v005c2740(10,|_|-1,|i,a|log2.borrow_mut().push((i,a))); assert!(log2.borrow().is_empty()); }
#[test] fn t_ccbc0() { let nodes=vec![(10,1),(20,2),(30,3)]; let (ok,rec,edge)=v005ccbc0(Some(&nodes)); assert!(ok); assert_eq!(rec,vec![30,20,10]); assert_eq!(edge,vec![2,1]); assert!(!v005ccbc0(None).0); }
#[test] fn t_c6180() { let nodes=vec![(10,1),(20,2)]; let (ok,pts,edge)=v005c6180(Some(&nodes)); assert!(ok); assert_eq!(pts,vec![20,10]); assert_eq!(edge,vec![1]); }
#[test] fn t_dc150() { let nodes=vec![(10,1),(20,2),(30,3)]; let (ok,a,b)=v005dc150(Some(&nodes)); assert!(ok); assert_eq!(a,vec![30,20,10]); assert_eq!(b,vec![2,1]); assert!(!v005dc150(None).0); }
#[test] fn t_d9910() { let log=RefCell::new(Vec::new()); v005d9910(false,vec![5,6],|v|log.borrow_mut().push(v)); assert_eq!(*log.borrow(),vec![5,6]); let log2=RefCell::new(Vec::new()); v005d9910(true,vec![5],|v|log2.borrow_mut().push(v)); assert!(log2.borrow().is_empty()); }
#[test] fn t_da2c0() { let log=RefCell::new(Vec::new()); v005da2c0(7,true,|k|if k==7{Some(42)}else{None},|e|log.borrow_mut().push(e)); assert_eq!(*log.borrow(),vec![700,42,1]); }
#[test] fn t_d9b20() { assert_eq!(v005d9b20(11,22,|id|if id==11{Some(100)}else{None},|m,k|if m==100&&k==22{Some(200)}else{None}),Some(200)); assert_eq!(v005d9b20(11,22,|_|None,|_,_|Some(1)),None); }
#[test] fn t_d9f10() { assert_eq!(v005d9f10(None::<(u32,i32)>,|_|0),None); assert_eq!(v005d9f10(Some((0,5)),|x|x),Some((0,5))); assert_eq!(v005d9f10(Some((1,5)),|_|9),Some((1,9))); }
#[test] fn t_d20a0() { assert_eq!(v005d20a0(100,0),None); assert_eq!(v005d20a0(100,2),Some(100+(2*15)*4-0x3c)); }
#[test] fn t_cd9e0() { let w=v005cd9e0((0.0,0.0,0.0),(3.0,4.0,0.0),10.0); assert_eq!(w,5.0); let w2=v005cd9e0((0.0,0.0,0.0),(30.0,0.0,0.0),10.0); assert_eq!(w2,0.0); }
#[test] fn t_c3860() { let r=v005c3860((0.0,0.0),(100.0,50.0),10); assert_eq!(r.count,1); assert_eq!(r.alloc,1); let r2=v005c3860((0.0,0.0),(100.0,50.0),1000); assert_eq!(r2.count,12); assert_eq!(r2.step_x,(1.0f32/12.0)*100.0); }
#[test] fn t_cc250() { assert!(v005cc250(None,(0.0,0.0,0.0),(0.0,0.0,0.0),(1,2),(1,2))); assert!(!v005cc250(None,(0.0,0.0,0.0),(0.0,0.0,0.0),(1,2),(9,2))); assert!(v005cc250(Some((200.0,100.0)),(0.0,0.0,0.0),(1.0,0.0,0.5),(9,9),(9,9))); }
#[test] fn t_c3660() { assert_eq!(v005c3660((5.0,5.0),0.0,10.0,0.0,10.0,2.0,2.0,4),Some(10)); assert_eq!(v005c3660((50.0,5.0),0.0,10.0,0.0,10.0,2.0,2.0,4),None); assert_eq!(v005c3660((9.9,9.9),0.0,10.0,0.0,10.0,2.0,2.0,4),Some(15)); }
#[test] fn t_c29f0_inside() { assert_eq!(v005c29f0(None,(5.0,5.0,5.0),(0.0,0.0,0.0),(10.0,10.0,10.0),(9.0,9.0,9.0)),(0.0,0.0,0.0)); assert_eq!(v005c29f0(None,(15.0,5.0,-1.0),(0.0,0.0,0.0),(10.0,10.0,10.0),(9.0,9.0,9.0)),(5.0,0.0,-1.0)); }
#[test] fn t_ce230() { assert!(!v005ce230(false,None,(0.0,0.0,0.0),(1.0,0.0,0.0),10.0,false,None,(1,1),(0.0,0.0,0.0))); assert!(v005ce230(false,None,(0.0,0.0,0.0),(100.0,0.0,0.0),10.0,false,None,(1,1),(0.0,0.0,0.0))); }
#[test] fn t_c87e0() { assert_eq!(v005c87e0(0),0); assert_eq!(v005c87e0(1<<31),16); assert_eq!(v005c87e0(0x400),4); assert_eq!(v005c87e0((3<<13)|(1<<8)),12); assert_eq!(v005c87e0(1<<6|0x400),5); assert_eq!(v005c87e0(1<<4),14); }
#[test] fn t_d1eb0() { assert_eq!(v005d1eb0(0,2,20,true,false),0); assert_eq!(v005d1eb0(0,0,20,true,false),(15<<16)|(1<<20)); assert_eq!(v005d1eb0(0,1,3,true,false),(3<<22)|(1<<26)); }
#[test] fn t_d8770() { let mut out=Vec::new(); v005d8770(&mut out,1,2,Some(9),3,4,(5,6,7),Some((|o:&mut Vec<u8>|o.extend_from_slice(&[7,7]),2)),1.0,false,|v|v); assert_eq!(out.len(),34); assert_eq!(&out[4..8],&9u32.to_le_bytes()); assert_eq!(v005d8770_swap(0x01020304),0x04030201); }
#[test] fn t_c41f0() { assert_eq!(v005c41f0(0,false,|_|Some(5)),(0,0)); assert_eq!(v005c41f0(7,false,|k|if k==7{Some(42)}else{None}),(42,0)); }
#[test] fn t_cc560() { let mut cache=Vec::new(); assert_eq!(v005cc560(&mut cache,5,1.5),0); assert_eq!(v005cc560(&mut cache,5,2.5),1); assert_eq!(cache.len(),1); assert_eq!(cache[0].1,2.5); }
#[test] fn t_c45e0() { let mut buckets=vec![None,Some((11,Some(12))),None]; assert_eq!(v005c45e0(&mut buckets),Some(11)); assert_eq!(buckets[1],Some((12,None))); }
#[test] fn t_d8b90() { let mut forms=vec![10,0,20]; v005d8b90(&mut forms,|id|if id==10{Some(100)}else if id==20{Some(200)}else{None}); assert_eq!(forms,vec![100,200]); }
#[test] fn t_d9710() { let log=RefCell::new(Vec::new()); v005d9710(Some(3),44,|tag|log.borrow_mut().push(tag)); assert_eq!(*log.borrow(),vec![44]); let log2=RefCell::new(Vec::new()); v005d9710(None,45,|tag|log2.borrow_mut().push(tag)); assert_eq!(*log2.borrow(),vec![45]); }
#[test] fn t_dba10() { let log=RefCell::new(Vec::new()); v005dba10(7,|e|log.borrow_mut().push(e)); assert_eq!(*log.borrow(),vec![70,71,501]); }
#[test] fn t_d0e90() { let r=v005d0e90(2.0,3.0,4.0,5.0); assert_eq!(r,(2.0,5.0,6.0)); }
#[test] fn t_d01b0() { assert!(!v005d01b0(0,3,|_|true)); assert!(v005d01b0(1,3,|a|a==3)); }
#[test] fn t_d3ca0_order() { let mut list=Vec::new(); v005d3ca0(&mut list,(1.0,2.0,10)); v005d3ca0(&mut list,(0.0,1.0,20)); v005d3ca0(&mut list,(5.0,5.0,30)); assert_eq!(list.iter().map(|e|e.1).collect::<Vec<_>>(),vec![20,10,30]); }
#[test] fn t_cc410_order() { let mut list=Vec::new(); v005cc410(&mut list,(1.0,2.0,10)); v005cc410(&mut list,(0.0,1.0,20)); assert_eq!(list.iter().map(|e|e.1).collect::<Vec<_>>(),vec![20,10]); }
#[test] fn t_d3de0() { let mut s=(Some(vec![1]),3,5); v005d3de0(&mut s); assert_eq!(s,(None,0,0)); }
#[test] fn t_c1280() { let (found,out)=v005c1280(99,&[(1,&[0]),(0,&[])],&[99,1]); assert!(found); assert_eq!(out,vec![0]); let (f2,o2)=v005c1280(7,&[(1,&[0])],&[99]); assert!(!f2); assert!(o2.is_empty()); }
#[test] fn t_d4bb0() { let r=v005d4bb0((1.0,2.0,3.0),| |7); assert_eq!(r,(2,(1.0,2.0,3.0),0.0,-1,7)); }
#[test] fn t_c48c0() { assert_eq!(v005c48c0(&[] ,(0.0,0.0,0.0),(1.0,0.0,0.0),0,0),1.0); }
#[test] fn t_cd590() { assert!(!v005cd590(false,Some(1),|_|(false,0.0))); assert!(v005cd590(true,None,|_|(true,3.0))); }
#[test] fn t_d8d70_swap() { assert_eq!(swap_if(0x01020304,true),0x04030201); assert_eq!(swap_if(5,false),5); }
#[test] fn t_d8840_flags() { assert_eq!(v005d8840_has_bounds(0x20),true); assert_eq!(v005d8840_has_bounds(0),false); assert_eq!(v005d8840_reads_tail(9),false); assert_eq!(v005d8840_reads_tail(10),true); }
#[test] fn t_d5130() { let ev=v005d5130(&[(1,(0.0,0.0,0.0),2.0),(2,(1.0,0.0,0.0),4.0)],10.0); assert_eq!(ev.len(),3); assert_eq!(ev[0].kind,4); assert!((ev[0].time-14.0).abs()<1e-3); assert_eq!(ev[2].kind,5); assert!((ev[2].time-13.0).abs()<1e-3); }
#[test] fn t_cbe40() { let log=RefCell::new(Vec::new()); v005cbe40(None,0,|e|log.borrow_mut().push(e)); assert_eq!(log.borrow().last(),Some(&99)); }
