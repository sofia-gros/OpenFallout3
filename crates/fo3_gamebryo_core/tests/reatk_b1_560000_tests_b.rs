use fo3_gamebryo_core::reatk_b1_560000::measured_b::*;
#[test] fn ctor_queue() { let q=construct_0057f120(); assert_eq!(q.queue_args,(100,1,1)); assert_eq!(q.unk20,0.0); }
#[test] fn route_modes() { let mut n=Vec::new(); route_005678d0(Some(true),Some(0x100),0x100,&|_|0,0,&mut n); assert_eq!(n,vec![0]);
 let mut n2=Vec::new(); route_005678d0(None,None,0,&|_|0,0,&mut n2); assert!(n2.is_empty());
 let mut n3=Vec::new(); route_005678d0(Some(false),None,0x10,&|a|a,0x20,&mut n3); assert_eq!(n3,vec![0]); }
#[test] fn find_item() { let items=vec![ListItem{serialized:false,first_loaded:None,second_loaded:None,first_id:1,second_id:2}];
 assert_eq!(find_or_create_00565120(&items,2).unwrap().first_id,1); assert_eq!(find_or_create_00565120(&items,9).unwrap().first_id,9);
 assert_eq!(find_or_create_00565120(&items,0),None); }
