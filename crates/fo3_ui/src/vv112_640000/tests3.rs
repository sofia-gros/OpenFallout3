use crate::vv112_640000::m3::*;
#[test]
fn display_total_clamp() { let mut l=Vec::new(); assert_eq!(tile_display_total([60.0,50.0,0.0],&mut l),100); let mut l2=Vec::new(); assert_eq!(tile_display_total([-5.0,0.0,0.0],&mut l2),0); }
#[test]
fn threshold_marks() { let mut l=Vec::new(); let mut f=0u16; aux_mark_threshold(3,true,&mut f,&mut l); assert_eq!(l.len(),16); assert_eq!(f,0x40); }
#[test]
fn scroll_count() { let mut l=Vec::new(); assert_eq!(scroll_progress_count(Some(2.0),true,4.0,1.0,3.0,&mut l),4); let mut l2=Vec::new(); assert_eq!(scroll_progress_count(None,true,4.0,1.0,3.0,&mut l2),1); }
#[test]
fn find_selection_rev() { assert_eq!(owner_find_selection(Some((3,3,&[(true,10),(false,20),(true,30)])),Some(true),99),30); assert_eq!(owner_find_selection(None,Some(true),99),0); }
