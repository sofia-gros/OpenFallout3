use fo3_navigation::reatk_b1_560000::measured_c::*;
#[test] fn height_q() { let mut l=Vec::new(); let (ok,h)=height_query_00571ff0(true,true,4.0,9.0,false,false,Some(10.0),1,&|_,_|0.0,(0,0),1.0,5.0,&mut l); assert!(ok); assert_eq!(h,Some(10.0));
 let (ok2,_)=height_query_00571ff0(true,true,10.0,9.0,false,false,None,1,&|_,_|0.0,(0,0),0.0,0.0,&mut l); assert!(!ok2); }
