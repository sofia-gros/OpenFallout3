use crate::vv112_640000::m2::*;
#[test]
fn hash_plate() { let mut l=Vec::new(); let n=crate::vv112_640000::m3::menu_plate_text(&[1,2], "desc", &mut l); assert_eq!(n, ((1u32*33+2)%100000)); }
#[test]
fn map_norm_mode() { let mut l=Vec::new(); let o=map_normalise_point(true,0x1d,(0.5,0.5),(0.0,0.0),(1.0,1.0),&mut l); assert!((o[0]-0.5).abs()<1e-6); assert_eq!(o[2],0.0); }
#[test]
fn amount_int() { let mut l=Vec::new(); show_modified_amount(2,0.3,1.0,0,1,&mut l); assert!(l.iter().any(|s| s.contains("set_text(0xfc4,1,1)"))); }
#[test]
fn enqueue_kind() { let mut l=Vec::new(); enqueue_input(Some(64),true,5,0,&mut l); assert!(l.iter().any(|s| s=="node.kind=2")); let mut l2=Vec::new(); enqueue_input(Some(0),true,5,1,&mut l2); assert!(l2.iter().any(|s| s=="node.kind=0")); assert!(!l2.iter().any(|s| s.contains("dispatch(input)"))); }
